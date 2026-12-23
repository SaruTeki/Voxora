//! Local text-to-speech: native Windows voices (SAPI desktop and OneCore, via COM)
//! and downloadable Piper voices (synthesized in Rust with piper-rs, eSpeak NG and
//! ONNX Runtime). Audio is synthesized to WAV and played through WASAPI in this process.

#![cfg(target_os = "windows")]

use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::time::{Duration, Instant};

use piper_rs::Piper;
use serde_json::{json, Value};
use windows::core::{Interface, BSTR, HSTRING, PCWSTR};
use windows::Win32::Foundation::VARIANT_FALSE;
use windows::Win32::Globalization::LCIDToLocaleName;
use windows::Win32::Media::Speech::{
    ISpeechBaseStream, ISpeechFileStream, ISpeechObjectToken, ISpeechObjectTokenCategory,
    ISpeechObjectTokens, ISpeechVoice, SpeechVoiceSpeakFlags, SSFMCreateForWrite, SVSFIsNotXML,
};
use windows::Win32::System::Com::{CoCreateInstance, CLSIDFromProgID, CLSCTX_ALL};

use crate::audio;

const TAIL_SECONDS: f64 = 0.6;

static ORT_LOADED: OnceLock<Result<(), String>> = OnceLock::new();

/// Point eSpeak NG to the folder that contains `espeak-ng-data`.
fn init_speech_environment(app_root: &Path) {
    let installed = app_root.join("espeak-ng-data");
    let parent = if installed.is_dir() {
        Some(app_root.to_path_buf())
    } else {
        let dev = app_root.join("vendor").join("piper_tts");
        dev.join("espeak-ng-data").is_dir().then_some(dev)
    };
    if let Some(parent) = parent {
        std::env::set_var("PIPER_ESPEAKNG_DATA_DIRECTORY", parent);
    }
}

fn ensure_ort(app_root: &Path) -> Result<(), String> {
    ORT_LOADED
        .get_or_init(|| {
            let candidates = [
                app_root.join("onnxruntime.dll"),
                app_root.join("rust").join("vendor").join("ort").join("onnxruntime.dll"),
            ];
            let dll = candidates
                .iter()
                .find(|path| path.is_file())
                .ok_or_else(|| "Bibliothèque ONNX Runtime introuvable. Réinstallez Voxora.".to_string())?;
            let builder = ort::init_from(dll)
                .map_err(|error| format!("Chargement d’ONNX Runtime impossible : {error}"))?;
            let _ = builder.commit();
            Ok(())
        })
        .clone()
}

fn encode_wav(samples: &[f32], sample_rate: u32) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut wav = Vec::with_capacity(44 + samples.len() * 2);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data_len).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&sample_rate.to_le_bytes());
    wav.extend_from_slice(&(sample_rate * 2).to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_len.to_le_bytes());
    for sample in samples {
        let value = (sample.clamp(-1.0, 1.0) * 32767.0).round() as i16;
        wav.extend_from_slice(&value.to_le_bytes());
    }
    wav
}

const TEST_SAMPLES: &[(&str, &str)] = &[
    ("fr", "Bonjour, ceci est un test de la voix de Voxora."),
    ("en", "Hello, this is a test of the Voxora voice."),
    ("de", "Hallo, dies ist ein Test der Voxora-Stimme."),
    ("es", "Hola, esta es una prueba de la voz de Voxora."),
    ("it", "Ciao, questo è un test della voce di Voxora."),
    ("pt", "Olá, este é um teste da voz do Voxora."),
    ("nl", "Hallo, dit is een test van de Voxora-stem."),
    ("pl", "Cześć, to jest test głosu Voxora."),
    ("ru", "Привет, это проверка голоса Voxora."),
    ("uk", "Привіт, це перевірка голосу Voxora."),
    ("ar", "مرحباً، هذا اختبار لصوت فوكسورا."),
    ("zh", "你好，这是 Voxora 语音的测试。"),
    ("ja", "こんにちは。これは Voxora の音声テストです。"),
    ("ko", "안녕하세요. Voxora 음성 테스트입니다."),
    ("tr", "Merhaba, bu Voxora sesinin bir testidir."),
    ("hi", "नमस्ते, यह Voxora आवाज़ का परीक्षण है।"),
    ("cs", "Dobrý den, toto je test hlasu Voxora."),
    ("sv", "Hej, detta är ett test av Voxora-rösten."),
    ("fi", "Hei, tämä on Voxora-äänen testi."),
    ("da", "Hej, dette er en test af Voxora-stemmen."),
    ("el", "Γεια σας, αυτή είναι μια δοκιμή της φωνής Voxora."),
    ("ro", "Bună, acesta este un test al vocii Voxora."),
    ("hu", "Helló, ez a Voxora hangjának tesztje."),
    ("id", "Halo, ini adalah tes suara Voxora."),
    ("vi", "Xin chào, đây là bài kiểm tra giọng nói Voxora."),
];

pub fn test_sample(language: &str) -> &'static str {
    TEST_SAMPLES
        .iter()
        .find(|(code, _)| *code == language)
        .map(|(_, text)| *text)
        .unwrap_or(TEST_SAMPLES[1].1)
}

#[derive(Clone, Debug)]
pub struct VoiceEntry {
    pub name: String,
    pub label: String,
    pub culture: String,
    pub engine: String,
    pub kind: String,
    pub language: String,
    pub quality: String,
}

impl VoiceEntry {
    pub fn to_value(&self, piper: bool) -> Value {
        let mut value = json!({
            "name": self.name,
            "label": self.label,
            "culture": self.culture,
            "engine": self.engine,
            "kind": self.kind,
        });
        if piper {
            value["language"] = json!(self.language);
            value["quality"] = json!(self.quality);
        }
        value
    }
}

fn create_com<T: Interface>(progid: &str) -> Result<T, String> {
    unsafe {
        let wide = HSTRING::from(progid);
        let clsid = CLSIDFromProgID(PCWSTR(wide.as_ptr())).map_err(|error| format!("COM {progid} : {error}"))?;
        CoCreateInstance(&clsid, None, CLSCTX_ALL).map_err(|error| format!("COM {progid} : {error}"))
    }
}

fn bstr(value: &str) -> BSTR {
    BSTR::from(value)
}

fn locale_for_language_attribute(attribute: &str) -> String {
    let first = attribute.split([';', ',']).next().unwrap_or("").trim();
    let Ok(value) = u32::from_str_radix(first, 16) else { return String::new() };
    let mut buffer = [0u16; 85];
    let len = unsafe { LCIDToLocaleName(value, Some(&mut buffer), 0) };
    if len > 1 {
        return String::from_utf16_lossy(&buffer[..(len - 1) as usize]);
    }
    match value {
        0x0409 => "en-US".into(),
        0x040C => "fr-FR".into(),
        0x0407 => "de-DE".into(),
        0x040A => "es-ES".into(),
        0x0410 => "it-IT".into(),
        _ => String::new(),
    }
}

fn token_name(token: &ISpeechObjectToken) -> String {
    unsafe {
        token
            .GetAttribute(&bstr("Name"))
            .map(|value| value.to_string().trim().to_string())
            .unwrap_or_default()
    }
}

fn token_culture(token: &ISpeechObjectToken) -> String {
    unsafe {
        let attribute = token
            .GetAttribute(&bstr("Language"))
            .map(|value| value.to_string())
            .unwrap_or_default();
        locale_for_language_attribute(&attribute)
    }
}

fn collect_tokens(tokens: &ISpeechObjectTokens, engine: &str) -> Vec<VoiceEntry> {
    let mut voices = Vec::new();
    let count = unsafe { tokens.Count().unwrap_or(0) };
    for index in 0..count {
        let Ok(token) = (unsafe { tokens.Item(index) }) else { continue };
        let name = token_name(&token);
        if name.is_empty() {
            continue;
        }
        let culture = token_culture(&token);
        voices.push(VoiceEntry {
            label: name.clone(),
            name,
            culture,
            engine: engine.to_string(),
            kind: "windows".into(),
            language: String::new(),
            quality: String::new(),
        });
    }
    voices
}

fn voice_base(name: &str) -> String {
    let lower = name.trim().to_lowercase();
    lower.strip_suffix(" desktop").map(str::trim).unwrap_or(&lower).to_string()
}

/// List enabled SAPI desktop voices plus OneCore voices, without duplicates
/// (the OneCore list is loaded through the SAPI token category, as in the reference app).
pub fn list_windows_voices() -> Vec<VoiceEntry> {
    audio::init_com();
    let mut voices: Vec<VoiceEntry> = Vec::new();
    if let Ok(voice) = create_com::<ISpeechVoice>("SAPI.SpVoice") {
        if let Ok(tokens) = unsafe { voice.GetVoices(&bstr(""), &bstr("")) } {
            voices = collect_tokens(&tokens, "desktop");
        }
    }
    let mut seen: Vec<String> = voices.iter().map(|v| v.name.to_lowercase()).collect();
    let mut bases: Vec<String> = voices.iter().map(|v| voice_base(&v.name)).collect();
    if let Ok(category) = create_com::<ISpeechObjectTokenCategory>("SAPI.SpObjectTokenCategory") {
        let onecore = unsafe {
            category
                .SetId(&bstr(r"HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Speech_OneCore\Voices"), VARIANT_FALSE)
                .and_then(|_| category.EnumerateTokens(&bstr(""), &bstr("")))
        };
        if let Ok(tokens) = onecore {
            for mut entry in collect_tokens(&tokens, "onecore") {
                let lower = entry.name.to_lowercase();
                let base = voice_base(&entry.name);
                if seen.contains(&lower) || bases.contains(&base) {
                    continue;
                }
                seen.push(lower);
                bases.push(base);
                entry.engine = "onecore".into();
                voices.push(entry);
            }
        }
    }
    voices
}

fn find_windows_token(kind: &str, name: &str) -> Result<ISpeechObjectToken, String> {
    unsafe {
        let tokens = if kind == "onecore" {
            let category: ISpeechObjectTokenCategory = create_com("SAPI.SpObjectTokenCategory")?;
            category.SetId(&bstr(r"HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Speech_OneCore\Voices"), VARIANT_FALSE)
                .map_err(|error| error.to_string())?;
            category.EnumerateTokens(&bstr(""), &bstr("")).map_err(|error| error.to_string())?
        } else {
            let voice: ISpeechVoice = create_com("SAPI.SpVoice")?;
            voice.GetVoices(&bstr(""), &bstr("")).map_err(|error| error.to_string())?
        };
        let count = tokens.Count().unwrap_or(0);
        for index in 0..count {
            if let Ok(token) = tokens.Item(index) {
                if token_name(&token) == name {
                    return Ok(token);
                }
            }
        }
    }
    Err(format!("Voix Windows introuvable : {name}"))
}

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

fn synthesize_sapi(kind: &str, voice_name: &str, text: &str, rate: i32, volume: i32) -> Result<Vec<u8>, String> {
    audio::init_com();
    unsafe {
        let voice: ISpeechVoice = create_com("SAPI.SpVoice")?;
        let token = find_windows_token(kind, voice_name)?;
        voice.putref_Voice(&token).map_err(|error| format!("Voix Windows : {error}"))?;
        voice.SetRate(rate.clamp(-10, 10)).map_err(|error| format!("Voix Windows : {error}"))?;
        voice.SetVolume(volume.clamp(0, 100)).map_err(|error| format!("Voix Windows : {error}"))?;
        let stamp = TEMP_COUNTER.fetch_add(1, Ordering::SeqCst);
        let path = std::env::temp_dir().join(format!("voxora-tts-{}-{stamp}.wav", std::process::id()));
        let stream: ISpeechFileStream = create_com("SAPI.SpFileStream")?;
        let path_bstr = bstr(path.to_string_lossy().as_ref());
        stream
            .Open(&path_bstr, SSFMCreateForWrite, VARIANT_FALSE)
            .map_err(|error| format!("Sortie voix Windows : {error}"))?;
        let base: ISpeechBaseStream = stream.cast().map_err(|error| format!("Sortie voix Windows : {error}"))?;
        voice
            .putref_AudioOutputStream(&base)
            .map_err(|error| format!("Sortie voix Windows : {error}"))?;
        let flags = SpeechVoiceSpeakFlags(SVSFIsNotXML.0 & !1);
        let result = (|| -> Result<(), String> {
            voice
                .Speak(&bstr(text), flags)
                .map_err(|error| format!("La voix Windows n’a pas pu lire le texte : {error}"))?;
            let _ = voice.WaitUntilDone(-1);
            Ok(())
        })();
        let _ = stream.Close();
        drop(base);
        drop(stream);
        drop(voice);
        let bytes = std::fs::read(&path).unwrap_or_default();
        let _ = std::fs::remove_file(&path);
        result?;
        if bytes.is_empty() {
            return Err("La voix Windows n’a pas produit de son.".into());
        }
        Ok(bytes)
    }
}

/// Resolve the voice to use for one phrase, mirroring the reference auto-selection.
pub fn resolve_voice(
    requested: &str,
    language: &str,
    windows: &[VoiceEntry],
    installed_piper: &[String],
) -> (String, String) {
    if let Some(id) = requested.strip_prefix("piper:") {
        if installed_piper.iter().any(|item| item == id) {
            return ("piper".into(), id.to_string());
        }
    }
    if !requested.is_empty() && !requested.starts_with("piper:") {
        if let Some(found) = windows.iter().find(|voice| voice.name == requested) {
            return (found.engine.clone(), requested.to_string());
        }
    }
    let language = language.split('-').next().unwrap_or("").to_lowercase();
    if !language.is_empty() && language != "auto" {
        // Prefer an installed Piper voice in the target language.
        if let Some(id) = crate::voices::preferred_piper_for_language(&language) {
            return ("piper".into(), id);
        }
        if let Some(found) = windows
            .iter()
            .find(|voice| voice.engine == "desktop" && voice.culture.to_lowercase().starts_with(&format!("{language}-")))
        {
            return ("desktop".into(), found.name.clone());
        }
        if let Some(found) = windows
            .iter()
            .find(|voice| voice.engine == "onecore" && voice.culture.to_lowercase().starts_with(&format!("{language}-")))
        {
            return ("onecore".into(), found.name.clone());
        }
    }
    if let Some(found) = windows.iter().find(|voice| voice.engine == "desktop") {
        return ("desktop".into(), found.name.clone());
    }
    if let Some(found) = windows.iter().find(|voice| voice.engine == "onecore") {
        return ("onecore".into(), found.name.clone());
    }
    if let Some(id) = installed_piper.first() {
        return ("piper".into(), id.clone());
    }
    ("desktop".into(), String::new())
}

struct SpeakerInner {
    state: Mutex<SpeakerState>,
    cv: Condvar,
    busy: Arc<AtomicBool>,
    data_dir: PathBuf,
    app_root: PathBuf,
    windows_voices: Vec<VoiceEntry>,
}

struct SpeakerState {
    queue: VecDeque<SpeakJob>,
    generation: u64,
    pending: usize,
    tail_until: Option<Instant>,
    closed: bool,
    current_stop: Option<Arc<AtomicBool>>,
    error: Option<String>,
    spoken: u64,
    voice: String,
    piper: HashMap<String, Piper>,
}

#[derive(Clone)]
struct SpeakJob {
    text: String,
    voice: String,
    language: String,
    rate: i32,
    volume: i32,
    generation: u64,
}

pub struct Speaker {
    inner: Arc<SpeakerInner>,
    busy: Arc<AtomicBool>,
    worker: Mutex<Option<std::thread::JoinHandle<()>>>,
}

impl Speaker {
    pub fn new(data_dir: PathBuf, app_root: PathBuf, windows_voices: Vec<VoiceEntry>) -> Self {
        init_speech_environment(&app_root);
        let busy = Arc::new(AtomicBool::new(false));
        let inner = Arc::new(SpeakerInner {
            state: Mutex::new(SpeakerState {
                queue: VecDeque::new(),
                generation: 0,
                pending: 0,
                tail_until: None,
                closed: false,
                current_stop: None,
                error: None,
                spoken: 0,
                voice: String::new(),
                piper: HashMap::new(),
            }),
            cv: Condvar::new(),
            busy: busy.clone(),
            data_dir,
            app_root,
            windows_voices,
        });
        let worker_inner = inner.clone();
        let handle = std::thread::spawn(move || worker_loop(worker_inner));
        Self { inner, busy, worker: Mutex::new(Some(handle)) }
    }

    pub fn busy_flag(&self) -> Arc<AtomicBool> {
        self.busy.clone()
    }

    pub fn speak(&self, text: &str, voice: &str, language: &str, rate: f64, volume: f64) -> bool {
        let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        if text.is_empty() {
            return false;
        }
        let rate = rate.round().clamp(-4.0, 4.0) as i32;
        let volume = volume.round().clamp(0.0, 100.0) as i32;
        let mut state = self.inner.state.lock().unwrap();
        if state.closed {
            return false;
        }
        let generation = state.generation;
        state.pending += 1;
        state.queue.push_back(SpeakJob {
            text,
            voice: voice.to_string(),
            language: language.to_lowercase().split('-').next().unwrap_or("").to_string(),
            rate,
            volume,
            generation,
        });
        self.busy.store(true, Ordering::SeqCst);
        self.inner.cv.notify_all();
        true
    }

    /// Drop waiting phrases and stop the phrase currently playing.
    pub fn stop(&self) {
        let mut state = self.inner.state.lock().unwrap();
        state.queue.clear();
        state.generation += 1;
        let generation = state.generation;
        if let Some(stop) = state.current_stop.take() {
            stop.store(true, Ordering::SeqCst);
        }
        state.pending = 0;
        state.tail_until = Some(Instant::now() + Duration::from_secs_f64(TAIL_SECONDS));
        self.busy.store(true, Ordering::SeqCst);
        let _ = generation;
        self.inner.cv.notify_all();
    }

    pub fn error(&self) -> Option<String> {
        self.inner.state.lock().unwrap().error.clone()
    }

    pub fn clear_error(&self) {
        self.inner.state.lock().unwrap().error = None;
    }

    /// Development selftest hook (debug builds only): synthesize with a Piper voice to WAV bytes.
    #[cfg(debug_assertions)]
    pub fn debug_piper(&self, voice_id: &str, text: &str) -> Result<Vec<u8>, String> {
        let mut state = self.inner.state.lock().unwrap();
        let stop = AtomicBool::new(false);
        synthesize_piper(&self.inner, &mut state, voice_id, text, 0, 100, &stop)
    }

    pub fn shutdown(&self) {
        {
            let mut state = self.inner.state.lock().unwrap();
            if state.closed {
                return;
            }
            state.closed = true;
            state.queue.clear();
            state.generation += 1;
            state.pending = 0;
            state.tail_until = None;
            if let Some(stop) = state.current_stop.take() {
                stop.store(true, Ordering::SeqCst);
            }
            self.inner.cv.notify_all();
        }
        if let Some(handle) = self.worker.lock().unwrap().take() {
            let _ = handle.join();
        }
    }
}

impl Drop for Speaker {
    fn drop(&mut self) {
        self.shutdown();
    }
}

fn piper_model_files(inner: &SpeakerInner, voice_id: &str) -> Result<(PathBuf, PathBuf), String> {
    let entry = crate::voices::find_entry(&inner.app_root, voice_id)
        .ok_or_else(|| "Voix Piper inconnue.".to_string())?;
    let files = entry.get("files").and_then(Value::as_array).cloned().unwrap_or_default();
    let model_name = files
        .iter()
        .filter_map(|file| file.get("name").and_then(Value::as_str))
        .find(|name| name.ends_with(".onnx"))
        .ok_or_else(|| "Modèle de voix Piper introuvable dans le catalogue.".to_string())?
        .to_string();
    let config_name = files
        .iter()
        .filter_map(|file| file.get("name").and_then(Value::as_str))
        .find(|name| name.ends_with(".onnx.json"))
        .map(str::to_string)
        .unwrap_or_else(|| format!("{model_name}.json"));
    let folder = inner.data_dir.join("voices").join("piper").join(voice_id);
    Ok((folder.join(model_name), folder.join(config_name)))
}

fn synthesize_piper(inner: &SpeakerInner, state: &mut SpeakerState, voice_id: &str, text: &str, rate: i32, volume: i32, stop: &AtomicBool) -> Result<Vec<u8>, String> {
    if stop.load(Ordering::SeqCst) {
        return Err("cancel".into());
    }
    ensure_ort(&inner.app_root)?;
    if !state.piper.contains_key(voice_id) {
        let (model_path, config_path) = piper_model_files(inner, voice_id)?;
        if !model_path.is_file() || !config_path.is_file() {
            return Err("La voix Piper téléchargée est introuvable. Téléchargez-la à nouveau.".into());
        }
        let piper = Piper::new(&model_path, &config_path)
            .map_err(|error| format!("Chargement de la voix Piper impossible : {error}"))?;
        state.piper.insert(voice_id.to_string(), piper);
    }
    let length_scale = 2.0f64.powf(-(rate as f64) / 4.0) as f32;
    let (samples, sample_rate) = {
        let piper = state.piper.get_mut(voice_id).unwrap();
        piper
            .create(text, false, None, Some(length_scale), None, None)
            .map_err(|error| format!("La voix Piper n’a pas pu lire le texte : {error}"))?
    };
    if stop.load(Ordering::SeqCst) {
        return Err("cancel".into());
    }
    let peak = samples.iter().fold(0.0f32, |max, value| max.max(value.abs()));
    if samples.is_empty() || peak <= f32::EPSILON {
        return Err("La voix Piper n’a pas produit de son.".into());
    }
    let gain = (0.95 / peak) * (volume.clamp(0, 100) as f32 / 100.0);
    let scaled: Vec<f32> = samples.iter().map(|value| (value * gain).clamp(-1.0, 1.0)).collect();
    let wav = encode_wav(&scaled, sample_rate);
    if wav.len() <= 44 {
        return Err("La voix Piper n’a pas produit de son.".into());
    }
    Ok(wav)
}

fn installed_piper_ids(data_dir: &Path) -> Vec<String> {
    crate::voices::installed_ids(data_dir)
}

fn worker_loop(inner: Arc<SpeakerInner>) {
    audio::init_com();
    loop {
        let job = {
            let mut state = inner.state.lock().unwrap();
            loop {
                if state.closed {
                    state.piper.clear();
                    return;
                }
                if let Some(job) = state.queue.pop_front() {
                    if job.generation != state.generation {
                        // A cancelled phrase is dropped before synthesis.
                        continue;
                    }
                    let stop = Arc::new(AtomicBool::new(false));
                    state.current_stop = Some(stop.clone());
                    break Some((job, stop));
                }
                if state.tail_until.is_some() {
                    let until = state.tail_until.unwrap();
                    let now = Instant::now();
                    if now >= until {
                        state.tail_until = None;
                        if state.queue.is_empty() && state.pending == 0 {
                            inner.busy.store(false, Ordering::SeqCst);
                        }
                        continue;
                    }
                    let wait = until.saturating_duration_since(now);
                    let (guard, _) = inner.cv.wait_timeout(state, wait).unwrap();
                    state = guard;
                } else {
                    if state.pending == 0 && state.queue.is_empty() {
                        inner.busy.store(false, Ordering::SeqCst);
                    }
                    state = inner.cv.wait(state).unwrap();
                }
            }
        };
        let Some((job, stop)) = job else { continue };
        let installed = installed_piper_ids(&inner.data_dir);
        let (engine, voice_name) = resolve_voice(&job.voice, &job.language, &inner.windows_voices, &installed);
        let outcome: Result<Option<Vec<u8>>, String> = (|| {
            if engine == "piper" && voice_name.is_empty() {
                return Err("Aucune voix Piper installée pour cette langue.".into());
            }
            if engine != "piper" && voice_name.is_empty() {
                return Err("Aucune voix Windows disponible.".into());
            }
            let mut state = inner.state.lock().unwrap();
            let wav = if engine == "piper" {
                match synthesize_piper(&inner, &mut state, &voice_name, &job.text, job.rate, job.volume, &stop) {
                    Ok(wav) => wav,
                    Err(error) if error == "cancel" => return Ok(None),
                    Err(error) => return Err(error),
                }
            } else {
                drop(state);
                match synthesize_sapi(&engine, &voice_name, &job.text, job.rate, job.volume) {
                    Ok(wav) => wav,
                    Err(error) => return Err(error),
                }
            };
            if stop.load(Ordering::SeqCst) {
                return Ok(None);
            }
            let parsed = audio::parse_wav(&wav)?;
            let played = audio::play_wav(&parsed, &stop)?;
            if !played {
                return Ok(None);
            }
            Ok(Some(wav))
        })();
        {
            let mut state = inner.state.lock().unwrap();
            state.current_stop = None;
            state.pending = state.pending.saturating_sub(1);
            let cancelled = stop.load(Ordering::SeqCst);
            match outcome {
                Ok(Some(_)) => {
                    state.voice = if engine == "piper" { format!("piper:{voice_name}") } else { voice_name.clone() };
                    state.spoken += 1;
                    state.error = None;
                }
                Ok(None) | Err(_) if cancelled => {}
                Ok(None) => {}
                Err(error) => {
                    state.error = Some(error);
                }
            }
            if state.queue.is_empty() && state.pending == 0 {
                state.tail_until = Some(Instant::now() + Duration::from_secs_f64(TAIL_SECONDS));
                inner.busy.store(true, Ordering::SeqCst);
            }
            inner.cv.notify_all();
        }
    }
}

/// Build the `tts_voices` list: Windows voices first, then installed Piper voices.
pub fn tts_voice_entries(windows: &[VoiceEntry], data_dir: &Path) -> Vec<VoiceEntry> {
    let mut voices: Vec<VoiceEntry> = windows.to_vec();
    voices.extend(crate::voices::installed_choices(data_dir));
    voices
}

