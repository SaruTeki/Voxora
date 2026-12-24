//! Audio -> Whisper (whisper.cpp) -> Argos (CTranslate2) pipeline in Rust, audio tests and model preparation.

use std::collections::{HashMap, HashSet};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::TrySendError;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::{json, Map, Value};

use crate::audio::{self, CaptureStream, SpeechBuffer, SpeechChunk};
use crate::translate::{self, ArgosClient, ArgosEvent};
use crate::whisper::{self, WhisperEngine};

pub const GPU_UNAVAILABLE_ERROR: &str =
    "Accélération NVIDIA indisponible. Installez les pilotes NVIDIA et le pack CUDA, ou choisissez « Processeur » dans Modèles.";

fn now_seconds() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

fn timestamp() -> String {
    chrono::Local::now().format("%H:%M:%S").to_string()
}

fn code(label: &str) -> &'static str {
    crate::code_for_label(label)
}

/// Installed (or requested) Argos route for a language pair.
pub fn route(source: &str, target: &str, pairs: &HashSet<(String, String)>) -> Option<Vec<(String, String)>> {
    translate::translation_route(source, target, pairs)
}

#[derive(Clone, Default)]
pub struct Readiness {
    pub ready: bool,
    pub voice: bool,
    pub missing: Vec<String>,
}

pub fn readiness(config: &Map<String, Value>, data_dir: &Path) -> (Readiness, Readiness) {
    let pairs = translate::installed_pairs(data_dir);
    let size = config.get("model").and_then(Value::as_str).unwrap_or("base");
    let device = config.get("device").and_then(Value::as_str).unwrap_or("cpu");
    let voice = whisper::model_installed_for(data_dir, size, device);
    let cuda_missing = device == "cuda" && !whisper::cuda_available();
    let build = |prefix: &str| -> Readiness {
        let source = code(config.get(&format!("{prefix}source")).and_then(Value::as_str).unwrap_or("Allemand"));
        let target = code(config.get(&format!("{prefix}target")).and_then(Value::as_str).unwrap_or("Français"));
        let sources: Vec<&str> = if source == "auto" { vec!["fr", "en", "de", "es"] } else { vec![source] };
        let mut missing = Vec::new();
        if cuda_missing {
            missing.push("Pack CUDA (NVIDIA)".to_string());
        }
        for item in &sources {
            if route(item, target, &pairs).is_none() {
                missing.push(format!("{item} → {target}"));
            }
        }
        Readiness { ready: voice && missing.is_empty(), voice, missing }
    };
    (build(""), build("mic_"))
}

pub fn readiness_value(config: &Map<String, Value>, data_dir: &Path) -> Value {
    let (discord, microphone) = readiness(config, data_dir);
    json!({
        "discord": {"ready": discord.ready, "voice": discord.voice, "missing": discord.missing},
        "microphone": {"ready": microphone.ready, "voice": microphone.voice, "missing": microphone.missing}
    })
}

pub fn catalog_languages(data_dir: &Path) -> Vec<Value> {
    let pairs = translate::installed_pairs(data_dir);
    let mut languages = Vec::new();
    for (label, code) in crate::LANGS {
        if *code == "auto" {
            continue;
        }
        if *code == "en" {
            languages.push(json!({"code": code, "label": label, "installed": true, "included": true, "partial": false}));
            continue;
        }
        let a = route(code, "en", &pairs);
        let b = route("en", code, &pairs);
        let installed = a.is_some() && b.is_some();
        languages.push(json!({
            "code": code, "label": label, "installed": installed,
            "included": false, "partial": !installed && (a.is_some() || b.is_some())
        }));
    }
    languages
}

pub fn validate_selection(voices: &[String], languages: &[String]) -> Result<(Vec<String>, Vec<String>), String> {
    let allowed_voices: Vec<&str> = whisper::MODEL_FILES.iter().map(|(id, _)| *id).collect();
    if voices.iter().any(|v| !allowed_voices.contains(&v.as_str())) {
        return Err("Sélection de modèles invalide.".into());
    }
    let allowed_languages: Vec<&str> = crate::LANGS.iter().map(|(_, c)| *c).filter(|c| *c != "auto").collect();
    if languages.iter().any(|c| !allowed_languages.contains(&c.as_str())) {
        return Err("Sélection de modèles invalide.".into());
    }
    if voices.is_empty() && languages.is_empty() {
        return Err("Cochez au moins un modèle ou une langue.".into());
    }
    let mut unique_voices = Vec::new();
    for voice in voices {
        if !unique_voices.contains(voice) {
            unique_voices.push(voice.clone());
        }
    }
    let mut unique_languages = Vec::new();
    for language in languages {
        if !unique_languages.contains(language) {
            unique_languages.push(language.clone());
        }
    }
    Ok((unique_voices, unique_languages))
}

#[derive(Clone)]
struct RunConfig {
    channel: String,
    source_code: String,
    target_code: String,
    model: String,
    device: String,
    device_id: String,
    device_name: String,
    interval: f32,
}

struct ChannelState {
    active: bool,
    status: String,
    level: Arc<AtomicU32>,
    threshold: Arc<AtomicU32>,
    stop: Option<Arc<AtomicBool>>,
    history: Vec<Value>,
    last: Option<Value>,
    last_at: Option<Instant>,
    preview: bool,
}

impl ChannelState {
    fn begin_listening(
        &mut self,
        status: &str,
        level: &Arc<AtomicU32>,
        threshold: &Arc<AtomicU32>,
        stop: &Arc<AtomicBool>,
    ) {
        self.active = true;
        self.status = status.to_string();
        self.level = level.clone();
        self.threshold = threshold.clone();
        self.stop = Some(stop.clone());
        self.preview = false;
    }

    fn end_listening(&mut self, status: &str) {
        self.active = false;
        self.stop = None;
        self.level = Arc::new(AtomicU32::new(0));
        self.status = status.to_string();
        self.preview = false;
    }

    /// Hide the current line after `duration` seconds without an update.
    /// A live preview stays on screen while the channel is listening.
    fn expire_last(&mut self, duration: f64) {
        if duration <= 0.0 || self.last.is_none() {
            return;
        }
        if self.preview && self.active {
            return;
        }
        let expired = self
            .last_at
            .map(|at| at.elapsed().as_secs_f64() > duration)
            .unwrap_or(false);
        if expired {
            self.last = None;
            self.last_at = None;
            self.preview = false;
        }
    }
}

struct TestState {
    running: bool,
    level: f32,
    peak: f32,
    noise: f32,
    heard: bool,
    phase: String,
    started_at: Option<Instant>,
    stop: Arc<AtomicBool>,
    generation: u64,
}

struct PrepState {
    running: bool,
    cancelling: bool,
    done: u64,
    total: u64,
    status: String,
    error: String,
}

type SpeechCallback = Arc<dyn Fn(&str, &str, &str) + Send + Sync>;

struct Inner {
    data_dir: PathBuf,
    whisper: WhisperEngine,
    argos: Mutex<ArgosClient>,
    channels: Mutex<HashMap<String, ChannelState>>,
    tests: Mutex<HashMap<String, TestState>>,
    alerts: Mutex<Vec<Value>>,
    prep: Mutex<PrepState>,
    prep_running: AtomicBool,
    cancel: AtomicBool,
    closed: AtomicBool,
    speech_callback: Mutex<Option<SpeechCallback>>,
    tts_gate: Mutex<Option<Arc<AtomicBool>>>,
}

impl Inner {
    fn push_alert(&self, alert: Value) {
        self.alerts.lock().unwrap().push(alert);
    }

    fn error_alert(&self, message: &str) {
        crate::journal::error(&self.data_dir, message);
        self.push_alert(json!({"title": "Erreur", "text": message}));
    }

    fn set_channel_status(&self, channel: &str, status: &str) {
        if let Some(state) = self.channels.lock().unwrap().get_mut(channel) {
            state.status = status.to_string();
        }
    }

    fn set_threshold(&self, channel: &str, value: f32) {
        if let Some(state) = self.channels.lock().unwrap().get(channel) {
            state.threshold.store(value.to_bits(), Ordering::Relaxed);
        }
    }

    fn emit(&self, channel: &str, item: Value, commit: bool) {
        {
            let mut channels = self.channels.lock().unwrap();
            let Some(state) = channels.get_mut(channel) else { return };
            if commit {
                let mut committed = item.clone();
                let seq = state.history.len() + 1;
                if let Some(object) = committed.as_object_mut() {
                    object.insert("seq".into(), json!(seq));
                    object.insert("at".into(), json!(now_seconds()));
                }
                state.last = Some(committed.clone());
                state.last_at = Some(Instant::now());
                state.preview = false;
                state.history.push(committed);
            } else {
                state.last = Some(item.clone());
                state.last_at = Some(Instant::now());
                state.preview = true;
            }
        }
        if commit && channel == "discord" {
            let callback = self.speech_callback.lock().unwrap().clone();
            if let Some(callback) = callback {
                let translation = item.get("translation").and_then(Value::as_str).unwrap_or("");
                let target = item.get("target").and_then(Value::as_str).unwrap_or("");
                if !translation.is_empty() {
                    callback(channel, translation, target);
                }
            }
        }
    }

    fn set_prep(&self, update: impl FnOnce(&mut PrepState)) {
        let mut prep = self.prep.lock().unwrap();
        update(&mut prep);
    }

    fn fail_test(&self, channel: &str, generation: u64, phase: &str, alert: Option<String>) {
        if let Some(message) = alert {
            self.error_alert(&message);
        }
        let mut tests = self.tests.lock().unwrap();
        if let Some(state) = tests.get_mut(channel) {
            if state.generation == generation {
                state.phase = phase.to_string();
                state.running = false;
                state.level = 0.0;
            }
        }
    }
}

pub struct Engine {
    inner: Arc<Inner>,
}

impl Engine {
    pub fn new(data_dir: PathBuf) -> Self {
        let whisper = WhisperEngine::new(data_dir.clone());
        let argos = ArgosClient::new(data_dir.clone());
        let mut channels = HashMap::new();
        for (name, status) in [("discord", "Capture arrêtée."), ("microphone", "Microphone arrêté.")] {
            channels.insert(
                name.to_string(),
                ChannelState {
                    active: false,
                    status: status.to_string(),
                    level: Arc::new(AtomicU32::new(0)),
                    threshold: Arc::new(AtomicU32::new(0.004f32.to_bits())),
                    stop: None,
                    history: Vec::new(),
                    last: None,
                    last_at: None,
                    preview: false,
                },
            );
        }
        let mut tests = HashMap::new();
        for name in ["discord", "microphone"] {
            tests.insert(
                name.to_string(),
                TestState {
                    running: false,
                    level: 0.0,
                    peak: 0.0,
                    noise: 0.0,
                    heard: false,
                    phase: String::new(),
                    started_at: None,
                    stop: Arc::new(AtomicBool::new(false)),
                    generation: 0,
                },
            );
        }
        Self {
            inner: Arc::new(Inner {
                data_dir,
                whisper,
                argos: Mutex::new(argos),
                channels: Mutex::new(channels),
                tests: Mutex::new(tests),
                alerts: Mutex::new(Vec::new()),
                prep: Mutex::new(PrepState {
                    running: false,
                    cancelling: false,
                    done: 0,
                    total: 0,
                    status: String::new(),
                    error: String::new(),
                }),
                prep_running: AtomicBool::new(false),
                cancel: AtomicBool::new(false),
                closed: AtomicBool::new(false),
                speech_callback: Mutex::new(None),
                tts_gate: Mutex::new(None),
            }),
        }
    }

    pub fn set_speech_callback(&self, callback: SpeechCallback) {
        *self.inner.speech_callback.lock().unwrap() = Some(callback);
    }

    pub fn set_tts_gate(&self, gate: Arc<AtomicBool>) {
        *self.inner.tts_gate.lock().unwrap() = Some(gate);
    }

    pub fn push_alert_details(&self, title: &str, text: &str, details: &str) {
        let mut alert = json!({"title": title, "text": text});
        if !details.is_empty() {
            alert["details"] = json!(details);
        }
        self.inner.push_alert(alert);
    }

    pub fn history(&self, channel: &str) -> Vec<Value> {
        self.inner
            .channels
            .lock()
            .unwrap()
            .get(channel)
            .map(|state| state.history.clone())
            .unwrap_or_default()
    }

    pub fn all_history(&self) -> Vec<Value> {
        let channels = self.inner.channels.lock().unwrap();
        let mut records = Vec::new();
        for channel in ["discord", "microphone"] {
            if let Some(state) = channels.get(channel) {
                records.extend(state.history.iter().cloned());
            }
        }
        records.sort_by(|a, b| {
            let key = |item: &Value| {
                (
                    item.get("time").and_then(Value::as_str).unwrap_or("").to_string(),
                    item.get("channel").and_then(Value::as_str).unwrap_or("").to_string(),
                )
            };
            key(a).cmp(&key(b))
        });
        records
    }

    /// Subtitles shown by a floating window, plus active state and status.
    pub fn overlay_data(&self, channel: &str, config: &Map<String, Value>) -> (Vec<Value>, bool, String, Option<String>) {
        let mut channels = self.inner.channels.lock().unwrap();
        let Some(state) = channels.get_mut(channel) else {
            return (Vec::new(), false, String::new(), None);
        };
        let prefix = if channel == "microphone" { "mic_" } else { "" };
        let duration = config.get(&format!("{prefix}display_duration")).and_then(Value::as_f64).unwrap_or(0.0);
        state.expire_last(duration);
        let now = now_seconds();
        let mut items: Vec<Value> = state
            .history
            .iter()
            .filter(|item| {
                duration <= 0.0
                    || now - item.get("at").and_then(Value::as_f64).unwrap_or(now) <= duration
            })
            .cloned()
            .collect();
        if let Some(last) = &state.last {
            if !items.iter().any(|item| item == last) {
                items.push(last.clone());
            }
        }
        let lines = config
            .get(&format!("{prefix}lines"))
            .and_then(Value::as_u64)
            .unwrap_or(4)
            .clamp(1, 8) as usize;
        if items.len() > lines {
            let keep_from = items.len() - lines;
            items.drain(0..keep_from);
        }
        let source = state
            .last
            .as_ref()
            .and_then(|item| item.get("source").and_then(Value::as_str))
            .map(str::to_string);
        (items, state.active, state.status.clone(), source)
    }

    pub fn busy(&self) -> bool {
        self.inner.prep_running.load(Ordering::SeqCst)
    }

    pub fn is_active(&self, channel: &str) -> bool {
        self.inner.channels.lock().unwrap().get(channel).map(|state| state.active).unwrap_or(false)
    }

    pub fn any_active(&self) -> bool {
        self.inner.channels.lock().unwrap().values().any(|state| state.active)
    }

    pub fn any_stopping(&self) -> bool {
        self.inner.channels.lock().unwrap().values().any(|state| state.active && state.stop.as_ref().map(|flag| flag.load(Ordering::SeqCst)).unwrap_or(false))
    }

    pub fn any_test_running(&self) -> bool {
        self.inner.tests.lock().unwrap().values().any(|state| state.running)
    }

    fn loaded_model(&self) -> Option<String> {
        self.inner.whisper.loaded_size()
    }

    pub fn model_pending(&self, config: &Map<String, Value>) -> bool {
        let wanted = config.get("model").and_then(Value::as_str).unwrap_or("base");
        self.any_active() && self.loaded_model().map(|size| size != wanted).unwrap_or(false)
    }

    fn can_change_device(&self) -> Result<(), String> {
        if self.any_active() {
            return Err("Arrêtez la capture avant de changer de périphérique.".into());
        }
        Ok(())
    }

    pub fn start(&self, channel: &str, config: &Map<String, Value>, device_name: &str) -> Result<bool, String> {
        if channel != "discord" && channel != "microphone" {
            return Ok(false);
        }
        if self.busy() {
            return Ok(false);
        }
        if self.is_active(channel) {
            return Ok(false);
        }
        if self.inner.tests.lock().unwrap().get(channel).map(|state| state.running).unwrap_or(false) {
            return Err("Attendez la fin du test audio.".into());
        }
        let device = config.get("device").and_then(Value::as_str).unwrap_or("cpu").to_string();
        if device == "cuda" && !whisper::cuda_available() {
            return Err(GPU_UNAVAILABLE_ERROR.into());
        }
        let (discord_ready, microphone_ready) = readiness(config, &self.inner.data_dir);
        let ready = if channel == "microphone" { microphone_ready } else { discord_ready };
        if !ready.ready {
            let mut lines = Vec::new();
            if !ready.voice {
                lines.push(format!("Whisper {}", config.get("model").and_then(Value::as_str).unwrap_or("base")));
            }
            lines.extend(ready.missing.iter().cloned());
            crate::journal::add(
                &self.inner.data_dir,
                &format!("Écoute impossible · modèles manquants : {}", lines.join(", ")),
                "AVERTISSEMENT",
            );
            self.inner.push_alert(json!({
                "title": "Modèles manquants",
                "text": "Des modèles manquent. Ouvrez l’assistant pour les télécharger.",
                "details": lines.join("\n")
            }));
            return Ok(false);
        }
        let resolved = audio::resolve_device(channel, device_name);
        let Some(resolved) = resolved else {
            return Err(if channel == "microphone" { "Aucun microphone disponible." } else { "Aucun périphérique audio disponible." }.into());
        };
        let prefix = if channel == "microphone" { "mic_" } else { "" };
        let source_label = config.get(&format!("{prefix}source")).and_then(Value::as_str).unwrap_or("Allemand");
        let target_label = config.get(&format!("{prefix}target")).and_then(Value::as_str).unwrap_or("Français");
        let threshold_key = if channel == "microphone" { "mic_threshold" } else { "threshold" };
        let threshold = config.get(threshold_key).and_then(Value::as_f64).unwrap_or(0.004) as f32;
        let interval = config.get("seconds").and_then(Value::as_f64).unwrap_or(1.2) as f32;
        let model = config.get("model").and_then(Value::as_str).unwrap_or("base").to_string();
        let run = RunConfig {
            channel: channel.to_string(),
            source_code: code(source_label).to_string(),
            target_code: code(target_label).to_string(),
            model,
            device,
            device_id: resolved.id.clone(),
            device_name: resolved.name.clone(),
            interval,
        };
        let stop = Arc::new(AtomicBool::new(false));
        let level = Arc::new(AtomicU32::new(0));
        let threshold_holder = Arc::new(AtomicU32::new(threshold.to_bits()));
        {
            let mut channels = self.inner.channels.lock().unwrap();
            let state = channels.get_mut(channel).unwrap();
            state.begin_listening("Chargement du modèle local…", &level, &threshold_holder, &stop);
        }
        crate::journal::add(
            &self.inner.data_dir,
            if channel == "microphone" { "Écoute microphone démarrée" } else { "Écoute Discord démarrée" },
            "INFO",
        );
        let inner = self.inner.clone();
        std::thread::spawn(move || run_channel(inner, run, level, threshold_holder, stop));
        Ok(true)
    }

    pub fn stop(&self, channel: &str) -> bool {
        if channel != "discord" && channel != "microphone" {
            return false;
        }
        let mut channels = self.inner.channels.lock().unwrap();
        if let Some(state) = channels.get_mut(channel) {
            if state.active {
                if let Some(stop) = &state.stop {
                    stop.store(true, Ordering::SeqCst);
                }
                state.status = if channel == "microphone" { "Arrêt du microphone…" } else { "Arrêt de l’écoute…" }.into();
                crate::journal::add(
                    &self.inner.data_dir,
                    if channel == "microphone" { "Arrêt du microphone demandé" } else { "Arrêt de l’écoute demandé" },
                    "INFO",
                );
            }
        }
        true
    }

    pub fn toggle(&self, channel: &str, config: &Map<String, Value>, device_name: &str) -> Result<bool, String> {
        if self.is_active(channel) {
            return Ok(self.stop(channel));
        }
        self.start(channel, config, device_name)
    }

    pub fn set_threshold(&self, channel: &str, value: f32) {
        self.inner.set_threshold(channel, value);
    }

    pub fn check_device_change(&self) -> Result<(), String> {
        self.can_change_device()
    }

    // ---------- snapshot / tests ----------

    pub fn snapshot(&self, cursors: &Map<String, Value>, display: &Map<String, Value>, translate_status: &dyn Fn(&str) -> String) -> Value {
        let mut channels = self.inner.channels.lock().unwrap();
        let mut states = Map::new();
        for channel in ["discord", "microphone"] {
            let Some(state) = channels.get_mut(channel) else { continue };
            let duration_key = if channel == "microphone" { "mic_display_duration" } else { "display_duration" };
            let duration = display.get(duration_key).and_then(Value::as_f64).unwrap_or(0.0);
            state.expire_last(duration);
            let cursor = cursors.get(channel).and_then(Value::as_u64).unwrap_or(0) as usize;
            let history: Vec<Value> = state.history.iter().skip(cursor).cloned().collect();
            let level = if state.active { f32::from_bits(state.level.load(Ordering::Relaxed)) } else { 0.0 };
            states.insert(
                channel.to_string(),
                json!({
                    "active": state.active,
                    "status": translate_status(&state.status),
                    "level": level,
                    "last": state.last.clone().unwrap_or(Value::Null),
                    "history": history,
                    "count": state.history.len()
                }),
            );
        }
        let alerts = std::mem::take(&mut *self.inner.alerts.lock().unwrap());
        let busy = self.inner.prep_running.load(Ordering::SeqCst);
        let prep = self.inner.prep.lock().unwrap();
        let download = json!({
            "running": prep.running, "cancelling": prep.cancelling, "done": prep.done, "total": prep.total,
            "status": translate_status(&prep.status), "error": prep.error
        });
        json!({"states": states, "alerts": alerts, "busy": busy, "download": download})
    }

    pub fn download_snapshot(&self, translate_status: &dyn Fn(&str) -> String) -> Value {
        let prep = self.inner.prep.lock().unwrap();
        json!({
            "running": prep.running, "cancelling": prep.cancelling, "done": prep.done, "total": prep.total,
            "status": translate_status(&prep.status), "error": prep.error
        })
    }

    fn test_value(state: &TestState) -> Value {
        json!({
            "running": state.running, "level": state.level, "peak": state.peak, "noise": state.noise,
            "heard": state.heard, "phase": state.phase
        })
    }

    pub fn tests_value(&self) -> Value {
        let tests = self.inner.tests.lock().unwrap();
        let mut map = Map::new();
        for channel in ["discord", "microphone"] {
            if let Some(state) = tests.get(channel) {
                map.insert(channel.to_string(), Self::test_value(state));
            }
        }
        Value::Object(map)
    }

    pub fn audio_levels(&self) -> Value {
        let channels = self.inner.channels.lock().unwrap();
        let mut levels = Map::new();
        for channel in ["discord", "microphone"] {
            let value = channels
                .get(channel)
                .map(|state| if state.active { f32::from_bits(state.level.load(Ordering::Relaxed)) } else { 0.0 })
                .unwrap_or(0.0);
            levels.insert(channel.to_string(), json!(value));
        }
        drop(channels);
        json!({"levels": levels, "tests": self.tests_value()})
    }

    pub fn test_audio(&self, channel: &str, config: &Map<String, Value>) -> Result<bool, String> {
        if channel != "discord" && channel != "microphone" {
            return Ok(false);
        }
        if self.busy() {
            return Err("Attendez la fin du téléchargement des modèles.".into());
        }
        if self.any_active() {
            return Err("Arrêtez les deux écoutes avant de tester le son.".into());
        }
        let reuse = {
            let mut tests = self.inner.tests.lock().unwrap();
            let state = tests.get_mut(channel).unwrap();
            if state.running && state.started_at.map(|at| at.elapsed().as_secs_f64() < 9.0).unwrap_or(false) {
                return Ok(false);
            }
            state.stop.store(true, Ordering::SeqCst);
            state.generation += 1;
            let generation = state.generation;
            state.running = true;
            state.level = 0.0;
            state.peak = 0.0;
            state.noise = 0.0;
            state.heard = false;
            state.phase = "Silence puis parole".into();
            state.started_at = Some(Instant::now());
            state.stop = Arc::new(AtomicBool::new(false));
            (generation, state.stop.clone())
        };
        let key = if channel == "microphone" { "mic_device_name" } else { "device_name" };
        let wanted = config.get(key).and_then(Value::as_str).unwrap_or("");
        let Some(device) = audio::resolve_device(channel, wanted) else {
            let mut tests = self.inner.tests.lock().unwrap();
            if let Some(state) = tests.get_mut(channel) {
                state.running = false;
            }
            let _ = reuse;
            return Err(if channel == "microphone" { "Aucun microphone disponible." } else { "Aucun périphérique audio disponible." }.into());
        };
        let (generation, stop) = reuse;
        let inner = self.inner.clone();
        let channel_name = channel.to_string();
        std::thread::spawn(move || run_test(inner, channel_name, device.id.clone(), generation, stop));
        Ok(true)
    }

    /// Adjust thresholds from measured noise floors when audio tests heard something.
    pub fn apply_test_thresholds(&self, config: &mut Map<String, Value>) {
        let tests = self.inner.tests.lock().unwrap();
        for (channel, test) in tests.iter() {
            if !test.heard {
                continue;
            }
            let noise = test.noise as f64;
            if channel == "microphone" {
                let value = (noise * 1.5).clamp(0.001, 0.008);
                config.insert("mic_threshold".into(), json!((value * 1000.0).round() / 1000.0));
            } else {
                let value = (noise * 3.0).clamp(0.002, 0.02);
                config.insert("threshold".into(), json!((value * 1000.0).round() / 1000.0));
            }
        }
    }

    pub fn complete_setup(&self, config: &Map<String, Value>) -> Result<bool, String> {
        let (discord, microphone) = readiness(config, &self.inner.data_dir);
        if !discord.ready || !microphone.ready {
            return Err("Des modèles manquent. Ouvrez l’assistant pour les télécharger.".into());
        }
        let heard = {
            let tests = self.inner.tests.lock().unwrap();
            tests.values().all(|state| state.heard)
        };
        if !heard {
            return Err("Testez le microphone et le son de Discord avant de terminer.".into());
        }
        Ok(true)
    }

    // ---------- model preparation ----------

    pub fn prepare(&self, config: Map<String, Value>, selection: Option<(Vec<String>, Vec<String>)>) -> Result<bool, String> {
        if self.inner.prep_running.load(Ordering::SeqCst) {
            return Ok(true);
        }
        if self.any_active() {
            if self.any_stopping() {
                return Err("Arrêt des écoutes en cours. Patientez quelques instants.".into());
            }
            return Err("Arrêtez les deux écoutes avant de préparer les modèles.".into());
        }
        if self.any_test_running() {
            return Err("Un test audio est en cours. Attendez sa fin avant de préparer les modèles.".into());
        }
        self.inner.cancel.store(false, Ordering::SeqCst);
        self.inner.prep_running.store(true, Ordering::SeqCst);
        self.inner.set_prep(|prep| {
            *prep = PrepState {
                running: true,
                cancelling: false,
                done: 0,
                total: 0,
                status: "Vérification des modèles déjà installés…".into(),
                error: String::new(),
            };
        });
        crate::journal::add(
            &self.inner.data_dir,
            if selection.is_some() { "Préparation des modèles · sélection" } else { "Préparation des modèles" },
            "INFO",
        );
        let inner = self.inner.clone();
        std::thread::spawn(move || prepare_worker(inner, config, selection));
        Ok(true)
    }

    pub fn cancel_prepare(&self) -> bool {
        if !self.inner.prep_running.load(Ordering::SeqCst) {
            return false;
        }
        self.inner.cancel.store(true, Ordering::SeqCst);
        self.inner.set_prep(|prep| {
            if prep.running {
                prep.cancelling = true;
                prep.status = "Mise en pause du téléchargement…".into();
            }
        });
        translate::cancel();
        true
    }

    /// Development selftest hooks (debug builds only, never in release binaries).
    #[cfg(debug_assertions)]
    pub fn debug_translate(&self, text: &str, source: &str, target: &str) -> Result<String, String> {
        self.inner.argos.lock().unwrap().translate(text, source, target)
    }

    #[cfg(debug_assertions)]
    pub fn debug_transcribe(&self, model: &str, device: &str, audio16: &[f32], language: Option<&str>) -> Result<Value, String> {
        let transcript = self.inner.whisper.transcribe(model, device, audio16, language)?;
        Ok(json!({"text": transcript.text, "language": transcript.language, "probability": transcript.language_probability}))
    }

    /// Free the CUDA model (VRAM) when the user switches back to the CPU.
    pub fn release_gpu(&self) {
        self.inner.whisper.release_gpu();
    }

    pub fn shutdown(&self) {
        self.inner.closed.store(true, Ordering::SeqCst);
        self.inner.cancel.store(true, Ordering::SeqCst);
        {
            let channels = self.inner.channels.lock().unwrap();
            for state in channels.values() {
                if let Some(stop) = &state.stop {
                    stop.store(true, Ordering::SeqCst);
                }
            }
        }
        {
            let tests = self.inner.tests.lock().unwrap();
            for state in tests.values() {
                state.stop.store(true, Ordering::SeqCst);
            }
        }
        translate::cancel();
        if let Ok(mut argos) = self.inner.argos.try_lock() {
            argos.shutdown();
        }
        self.inner.whisper.shutdown();
    }
}

fn run_channel(inner: Arc<Inner>, run: RunConfig, level: Arc<AtomicU32>, threshold: Arc<AtomicU32>, stop: Arc<AtomicBool>) {
    let channel = run.channel.clone();
    let result: Result<(), String> = (|| {
        let gpu = run.device == "cuda";
        inner.set_channel_status(&channel, if gpu { "Chargement du modèle CUDA…" } else { "Chargement du modèle local…" });
        if gpu {
            inner.whisper.ensure_gpu_loaded(&run.model)?;
        } else {
            inner.whisper.ensure_loaded(&run.model)?;
        }
        if stop.load(Ordering::SeqCst) {
            return Ok(());
        }
        inner.set_channel_status(&channel, "Préparation de la traduction locale…");
        let sources: Vec<String> = if run.source_code == "auto" {
            vec!["fr", "en", "de", "es"].iter().map(|s| s.to_string()).collect()
        } else {
            vec![run.source_code.clone()]
        };
        {
            let mut argos = inner.argos.lock().unwrap();
            argos.warm(&sources, &run.target_code, run.source_code != "auto")?;
        }
        if stop.load(Ordering::SeqCst) {
            return Ok(());
        }
        let (tx, rx) = std::sync::mpsc::sync_channel::<SpeechChunk>(4);
        let capture_error: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
        let capture_rate = Arc::new(AtomicU32::new(0));
        let cap_stop = stop.clone();
        let cap_level = level.clone();
        let cap_error = capture_error.clone();
        let cap_rate = capture_rate.clone();
        let cap_interval = run.interval;
        let cap_device_id = run.device_id.clone();
        let cap_device_name = run.device_name.clone();
        let cap_channel = channel.clone();
        let cap_inner = inner.clone();
        let loopback = channel == "discord";
        // Only the Discord loopback pauses while the local voice speaks; the microphone keeps listening.
        let cap_gate = if channel == "discord" { inner.tts_gate.lock().unwrap().clone() } else { None };
        let mut cap_handle = Some(std::thread::spawn(move || {
            let stream = match CaptureStream::open(Some(&cap_device_id), loopback) {
                Ok(stream) => stream,
                Err(error) => {
                    if let Ok(mut slot) = cap_error.lock() {
                        *slot = Some(error);
                    }
                    return;
                }
            };
            let rate = stream.rate;
            cap_rate.store(rate, Ordering::SeqCst);
            let mut buffer = SpeechBuffer::new(rate, cap_interval, threshold, 0.3, 8.0);
            cap_inner.set_channel_status(&cap_channel, &format!("Écoute active • {cap_device_name}"));
            while !cap_stop.load(Ordering::SeqCst) {
                match stream.read_available() {
                    Ok(data) if data.is_empty() => {
                        std::thread::sleep(Duration::from_millis(10));
                    }
                    Ok(data) => {
                        for block in data.chunks(1024) {
                            if cap_gate.as_ref().map(|gate| gate.load(Ordering::SeqCst)).unwrap_or(false) {
                                buffer.flush();
                                cap_level.store(0f32.to_bits(), Ordering::Relaxed);
                                continue;
                            }
                            let now = now_seconds();
                            cap_level.store(audio::rms(block).to_bits(), Ordering::Relaxed);
                            if let Some(chunk) = buffer.feed(block.to_vec(), now) {
                                match tx.try_send(chunk) {
                                    Ok(()) => {}
                                    Err(TrySendError::Full(_)) => {}
                                    Err(TrySendError::Disconnected(_)) => return,
                                }
                            }
                            if cap_stop.load(Ordering::SeqCst) {
                                return;
                            }
                        }
                    }
                    Err(error) => {
                        if let Ok(mut slot) = cap_error.lock() {
                            *slot = Some(format!("Capture : {error}"));
                        }
                        return;
                    }
                }
            }
        }));
        let pairs_installed = translate::installed_pairs(&inner.data_dir);
        let mut allowed: HashSet<String> = HashSet::new();
        allowed.insert(run.target_code.clone());
        for (label, lang) in crate::LANGS {
            let _ = label;
            if route(lang, &run.target_code, &pairs_installed).is_some() {
                allowed.insert((*lang).to_string());
            }
        }
        let language = if run.source_code == "auto" { None } else { Some(run.source_code.as_str()) };
        let _ = language;
        let mut utterance = 0u64;
        let mut detected: Option<String> = None;
        let mut previous_text = String::new();
        let mut last_result: Option<Value> = None;
        let mut last_final = 0u64;
        let mut displayed: Option<Value> = None;
        loop {
            if stop.load(Ordering::SeqCst) {
                break;
            }
            let chunk = match rx.recv_timeout(Duration::from_millis(100)) {
                Ok(chunk) => chunk,
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                    if let Some(error) = capture_error.lock().unwrap().take() {
                        stop.store(true, Ordering::SeqCst);
                        if let Some(handle) = cap_handle.take() {
                            let _ = handle.join();
                        }
                        return Err(error);
                    }
                    continue;
                }
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                    stop.store(true, Ordering::SeqCst);
                    if let Some(handle) = cap_handle.take() {
                        let _ = handle.join();
                    }
                    if let Some(error) = capture_error.lock().unwrap().take() {
                        return Err(error);
                    }
                    break;
                }
            };
            if chunk.utterance != utterance {
                if let Some(result) = last_result.clone() {
                    if last_final != utterance {
                        inner.emit(&channel, result, true);
                    }
                }
                utterance = chunk.utterance;
                detected = None;
                previous_text.clear();
                last_result = None;
            }
            let rate = capture_rate.load(Ordering::SeqCst).max(1);
            let audio16 = audio::resample(&chunk.audio, rate, 16000);
            if audio16.len() < 1600 {
                if chunk.final_chunk {
                    if let Some(result) = last_result.clone() {
                        if last_final != utterance {
                            inner.emit(&channel, result, true);
                            last_final = utterance;
                        }
                    }
                }
                continue;
            }
            let started = Instant::now();
            let capture_ms = (chunk.audio.len() as f64 / rate as f64 * 1000.0) as i64;
            let stt_started = Instant::now();
            let language_arg = if run.source_code == "auto" { detected.as_deref() } else { Some(run.source_code.as_str()) };
            let transcript = match inner.whisper.transcribe(&run.model, &run.device, &audio16, language_arg) {
                Ok(transcript) => transcript,
                Err(error) => {
                    stop.store(true, Ordering::SeqCst);
                    if let Some(handle) = cap_handle.take() {
                        let _ = handle.join();
                    }
                    return Err(error);
                }
            };
            let stt_ms = stt_started.elapsed().as_millis() as i64;
            let original = transcript.text.trim().to_string();
            if original.is_empty() {
                if chunk.final_chunk {
                    if let Some(result) = last_result.clone() {
                        if last_final != utterance {
                            inner.emit(&channel, result, true);
                            last_final = utterance;
                        }
                    }
                }
                continue;
            }
            let language = if run.source_code == "auto" { transcript.language.clone() } else { run.source_code.clone() };
            if run.source_code == "auto" {
                if !allowed.contains(&language) || transcript.language_probability < 0.45 {
                    inner.set_channel_status(&channel, "Langue incertaine : passage ignoré, écoute maintenue.");
                    continue;
                }
                if transcript.language_probability >= 0.6 {
                    detected = Some(language.clone());
                }
            }
            let result: Value = if original == previous_text && last_result.is_some() {
                last_result.clone().unwrap()
            } else {
                let mt_started = Instant::now();
                let translated = match inner.argos.lock().unwrap().translate(&original, &language, &run.target_code) {
                    Ok(text) => text,
                    Err(_) => {
                        inner.set_channel_status(&channel, "Traduction momentanément indisponible. Écoute maintenue.");
                        continue;
                    }
                };
                let translated = whisper::clean_text(&translated);
                if translated.is_empty() {
                    continue;
                }
                let mt_ms = mt_started.elapsed().as_millis() as i64;
                let elapsed = (started.elapsed().as_secs_f64() * 100.0).round() / 100.0;
                let metrics = json!({"vad": capture_ms, "stt": stt_ms, "mt": mt_ms, "total": capture_ms + stt_ms + mt_ms});
                let item = json!({
                    "channel": channel, "time": timestamp(), "source": language,
                    "target": run.target_code, "original": original, "translation": translated,
                    "elapsed": elapsed, "metrics": metrics, "at": now_seconds()
                });
                previous_text = original.clone();
                last_result = Some(item.clone());
                item
            };
            if stop.load(Ordering::SeqCst) {
                break;
            }
            if !chunk.final_chunk {
                if displayed.as_ref() == Some(&result) {
                    continue;
                }
                displayed = Some(result.clone());
                inner.emit(&channel, result, false);
            } else {
                displayed = Some(result.clone());
                inner.emit(&channel, result, true);
                last_final = utterance;
            }
        }
        stop.store(true, Ordering::SeqCst);
        if let Some(handle) = cap_handle.take() {
            let _ = handle.join();
        }
        Ok(())
    })();
    if let Err(error) = result {
        inner.error_alert(&error);
    }
    crate::journal::add(
        &inner.data_dir,
        if channel == "microphone" { "Microphone arrêté" } else { "Écoute Discord arrêtée" },
        "INFO",
    );
    {
        let mut channels = inner.channels.lock().unwrap();
        if let Some(state) = channels.get_mut(&channel) {
            state.end_listening(if channel == "microphone" { "Microphone arrêté." } else { "Capture arrêtée." });
        }
    }
}

fn run_test(inner: Arc<Inner>, channel: String, device_id: String, generation: u64, stop: Arc<AtomicBool>) {
    let stream = match CaptureStream::open(Some(&device_id), channel == "discord") {
        Ok(stream) => stream,
        Err(error) => {
            inner.fail_test(&channel, generation, "Test audio indisponible. Vérifiez le périphérique.", Some(error));
            return;
        }
    };
    let started = Instant::now();
    let mut noise: Vec<f32> = Vec::new();
    let mut heard = false;
    let mut failure: Option<(String, String)> = None;
    while !inner.closed.load(Ordering::SeqCst) && !stop.load(Ordering::SeqCst) && started.elapsed().as_secs_f64() < 7.0 {
        let elapsed = started.elapsed().as_secs_f64();
        let phase = if elapsed < 1.5 { "Restez silencieux…" } else { "Parlez ou jouez du son dans Discord…" };
        let data = match stream.read_available() {
            Ok(data) => data,
            Err(error) => {
                failure = Some(("Test audio indisponible. Vérifiez le périphérique.".into(), error));
                break;
            }
        };
        if data.is_empty() {
            std::thread::sleep(Duration::from_millis(50));
        } else {
            let value = audio::rms(&data);
            if elapsed < 1.5 {
                noise.push(value);
                let mut sorted = noise.clone();
                sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
                let median = sorted.get(sorted.len() / 2).copied().unwrap_or(0.0);
                let mut tests = inner.tests.lock().unwrap();
                if let Some(state) = tests.get_mut(&channel) {
                    if state.generation == generation {
                        state.phase = phase.into();
                        state.level = value;
                        state.peak = state.peak.max(value);
                        state.noise = median;
                    }
                }
            } else {
                let mut tests = inner.tests.lock().unwrap();
                if let Some(state) = tests.get_mut(&channel) {
                    if state.generation == generation {
                        state.phase = phase.into();
                        state.level = value;
                        state.peak = state.peak.max(value);
                        if value > (0.002f32).max(state.noise * 2.0) {
                            state.heard = true;
                            heard = true;
                        }
                    }
                }
            }
        }
        let mut tests = inner.tests.lock().unwrap();
        if let Some(state) = tests.get_mut(&channel) {
            if state.generation == generation && !state.heard {
                state.phase = phase.into();
            }
        }
    }
    if let Some((phase, error)) = failure {
        inner.fail_test(&channel, generation, &phase, Some(error));
        return;
    }
    let mut tests = inner.tests.lock().unwrap();
    if let Some(state) = tests.get_mut(&channel) {
        if state.generation == generation {
            let got = state.heard || heard;
            state.running = false;
            state.level = 0.0;
            state.phase = if got { "Son détecté." } else { "Aucun son détecté. Vérifiez le périphérique et recommencez." }.into();
        }
    }
}

enum PrepOutcome {
    Done(String),
    Paused,
    Failed(String),
}

fn download_file(inner: &Inner, url: &str, target: &Path) -> Result<u64, String> {
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let partial = target.with_file_name(format!("{}.part", target.file_name().and_then(|n| n.to_str()).unwrap_or("model")));
    // Connection and per-read timeouts: a global request timeout would abort large models
    // (small, medium, large-v3, turbo) after 30 seconds even on a healthy connection.
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(20))
        .timeout_read(Duration::from_secs(60))
        .timeout_write(Duration::from_secs(30))
        .build();
    // Keep the partial file between runs so a paused or interrupted download resumes.
    let offset = std::fs::metadata(&partial).map(|meta| meta.len()).unwrap_or(0);
    let request = agent.get(url).set("Accept-Encoding", "identity");
    let request = if offset > 0 {
        request.set("Range", &format!("bytes={offset}-"))
    } else {
        request
    };
    let response = match request.call() {
        Ok(response) => response,
        Err(ureq::Error::Status(416, _)) => {
            let _ = std::fs::remove_file(&partial);
            return Err("Téléchargement incohérent. Relancez pour reprendre.".into());
        }
        Err(error) => return Err(format!("Téléchargement impossible : {error}")),
    };
    let status = response.status();
    let (start, total): (u64, u64) = if status == 206 {
        let range = response.header("Content-Range").unwrap_or("").to_string();
        let total = range.rsplit('/').next().and_then(|value| value.parse::<u64>().ok()).unwrap_or(0);
        let start = range
            .strip_prefix("bytes ")
            .and_then(|rest| rest.split('-').next())
            .and_then(|value| value.parse::<u64>().ok());
        match start {
            Some(start) if start == offset && total > 0 => (start, total),
            _ => return Err("Téléchargement invalide (plage HTTP inattendue).".into()),
        }
    } else if status == 200 {
        (0, response.header("Content-Length").and_then(|value| value.parse().ok()).unwrap_or(0))
    } else {
        return Err(format!("Téléchargement impossible : HTTP {status}"));
    };
    inner.set_prep(|prep| {
        prep.done = start;
        prep.total = total;
    });
    let mut reader = response.into_reader();
    let mut file = if start > 0 {
        std::fs::OpenOptions::new().append(true).open(&partial).map_err(|error| error.to_string())?
    } else {
        std::fs::File::create(&partial).map_err(|error| error.to_string())?
    };
    let mut buffer = vec![0u8; 256 * 1024];
    let mut done = start;
    let result: Result<(), String> = (|| {
        loop {
            if inner.cancel.load(Ordering::SeqCst) {
                return Err("cancel".into());
            }
            let read = reader.read(&mut buffer).map_err(|error| format!("Téléchargement interrompu : {error}"))?;
            if read == 0 {
                break;
            }
            file.write_all(&buffer[..read]).map_err(|error| error.to_string())?;
            done += read as u64;
            inner.set_prep(|prep| {
                prep.done = done;
                if total == 0 {
                    prep.total = done;
                }
            });
        }
        Ok(())
    })();
    drop(file);
    // Pause or network error: keep the partial file so the next attempt resumes.
    if let Err(error) = result {
        return Err(error);
    }
    if total > 0 && done != total {
        return Err("Téléchargement incomplet. Relancez pour reprendre.".into());
    }
    let _ = std::fs::remove_file(target);
    std::fs::rename(&partial, target).map_err(|error| error.to_string())?;
    Ok(done)
}

fn prepare_worker(inner: Arc<Inner>, config: Map<String, Value>, selection: Option<(Vec<String>, Vec<String>)>) {
    let outcome = (|| -> PrepOutcome {
        let voices: Vec<String> = match &selection {
            Some((voices, _)) => voices.clone(),
            None => vec![config.get("model").and_then(Value::as_str).unwrap_or("base").to_string()],
        };
        let gpu = config.get("device").and_then(Value::as_str) == Some("cuda");
        if gpu && !whisper::gpu_hardware_present() {
            return PrepOutcome::Failed(GPU_UNAVAILABLE_ERROR.into());
        }
        if gpu && !whisper::cuda_pack_installed(&inner.data_dir) {
            if inner.cancel.load(Ordering::SeqCst) {
                return PrepOutcome::Paused;
            }
            let target = inner.data_dir.join("downloads").join(whisper::cuda_pack_name());
            inner.set_prep(|prep| {
                prep.status = "Téléchargement du pack CUDA (NVIDIA)…".into();
                prep.done = 0;
                prep.total = 0;
                prep.error.clear();
            });
            match download_file(&inner, &whisper::cuda_pack_url(), &target) {
                Ok(_) => {}
                Err(error) if error == "cancel" => return PrepOutcome::Paused,
                Err(error) => return PrepOutcome::Failed(format!("Téléchargement interrompu. Relancez pour reprendre.\n{error}")),
            }
            if inner.cancel.load(Ordering::SeqCst) {
                let _ = std::fs::remove_file(&target);
                return PrepOutcome::Paused;
            }
            inner.set_prep(|prep| {
                prep.status = "Installation du pack CUDA…".into();
                prep.done = 0;
                prep.total = 0;
                prep.error.clear();
            });
            let result = whisper::install_cuda_pack(&target, &inner.data_dir);
            let _ = std::fs::remove_file(&target);
            if let Err(error) = result {
                return PrepOutcome::Failed(format!("Installation du pack CUDA impossible.\n{error}"));
            }
        }
        for size in voices {
            if inner.cancel.load(Ordering::SeqCst) {
                return PrepOutcome::Paused;
            }
            if whisper::model_installed(&inner.data_dir, &size) {
                continue;
            }
            let Some(url) = whisper::model_url(&size) else {
                return PrepOutcome::Failed(format!("Modèle Whisper inconnu : {size}"));
            };
            let Some(target) = whisper::model_path(&inner.data_dir, &size) else {
                return PrepOutcome::Failed(format!("Modèle Whisper inconnu : {size}"));
            };
            inner.set_prep(|prep| {
                prep.status = "Téléchargement du modèle vocal…".into();
                prep.done = 0;
                prep.total = 0;
                prep.error.clear();
            });
            match download_file(&inner, &url, &target) {
                Ok(_) => {}
                Err(error) if error == "cancel" => return PrepOutcome::Paused,
                Err(error) => return PrepOutcome::Failed(format!("Téléchargement interrompu. Relancez pour reprendre.\n{error}")),
            }
        }
        if inner.cancel.load(Ordering::SeqCst) {
            return PrepOutcome::Paused;
        }
        let mut requested: HashSet<(String, String)> = HashSet::new();
        if let Some((_, languages)) = &selection {
            for lang in languages {
                if lang != "en" {
                    requested.insert((lang.clone(), "en".to_string()));
                    requested.insert(("en".to_string(), lang.clone()));
                }
            }
        } else {
            for prefix in ["", "mic_"] {
                let source = code(config.get(&format!("{prefix}source")).and_then(Value::as_str).unwrap_or("Allemand"));
                let target = code(config.get(&format!("{prefix}target")).and_then(Value::as_str).unwrap_or("Français"));
                let sources: Vec<&str> = if source == "auto" { vec!["fr", "en", "de", "es"] } else { vec![source] };
                for item in sources {
                    requested.insert((item.to_string(), target.to_string()));
                }
            }
        }
        let mut pairs: Vec<(String, String)> = requested.iter().cloned().collect();
        pairs.sort();
        inner.set_prep(|prep| {
            prep.status = "Vérification des modèles déjà installés…".into();
            prep.done = 0;
            prep.total = 0;
            prep.error.clear();
        });
        if !pairs.is_empty() {
            let result = {
                let mut argos = inner.argos.lock().unwrap();
                let cancel = &inner.cancel;
                argos.install(pairs.clone(), &mut |event| {
                    if cancel.load(Ordering::SeqCst) {
                        translate::cancel();
                        return;
                    }
                    match event {
                        ArgosEvent::Status(status) => inner.set_prep(|prep| prep.status = status),
                        ArgosEvent::Bytes(done, total) => inner.set_prep(|prep| {
                            prep.done = done;
                            prep.total = total;
                        }),
                    }
                })
            };
            if let Err(error) = result {
                if inner.cancel.load(Ordering::SeqCst) {
                    return PrepOutcome::Paused;
                }
                if error.contains("Aucun modèle de traduction disponible :") || error.starts_with("Modèle ") {
                    return PrepOutcome::Failed(error);
                }
                return PrepOutcome::Failed(format!("Téléchargement interrompu. Relancez pour reprendre.\n{error}"));
            }
        }
        if selection.is_some() {
            PrepOutcome::Done("Sélection installée. Les modèles déjà présents ont été conservés.".into())
        } else {
            PrepOutcome::Done("Modèles prêts pour une utilisation hors ligne.".into())
        }
    })();
    match outcome {
        PrepOutcome::Done(status) => {
            crate::journal::add(&inner.data_dir, "Modèles prêts pour une utilisation hors ligne.", "INFO");
            inner.set_prep(|prep| {
                prep.status = status;
                prep.done = 0;
                prep.total = 0;
                prep.error.clear();
            });
        }
        PrepOutcome::Paused => {
            crate::journal::add(&inner.data_dir, "Préparation mise en pause", "AVERTISSEMENT");
            inner.set_prep(|prep| {
                prep.status = "Téléchargement en pause. Relancez pour reprendre.".into();
                prep.done = 0;
                prep.total = 0;
                prep.error.clear();
            });
        }
        PrepOutcome::Failed(error) => {
            crate::journal::error(&inner.data_dir, &format!("Préparation des modèles · {error}"));
            let (status, detail) = match error.split_once('\n') {
                Some((status, detail)) => (status.to_string(), detail.to_string()),
                None => (error.clone(), error.clone()),
            };
            inner.set_prep(|prep| {
                prep.status = status;
                prep.done = 0;
                prep.total = 0;
                prep.error = detail;
            });
        }
    }
    inner.set_prep(|prep| {
        prep.running = false;
        prep.cancelling = false;
    });
    inner.prep_running.store(false, Ordering::SeqCst);
    inner.cancel.store(false, Ordering::SeqCst);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn engine() -> Engine {
        let dir = std::env::temp_dir().join(format!("voxora-engine-test-{}", std::process::id()));
        Engine::new(dir)
    }

    fn item(translation: &str) -> Value {
        json!({
            "channel": "microphone",
            "time": "12:00:00",
            "source": "fr",
            "target": "en",
            "original": "Bonjour",
            "translation": translation,
            "elapsed": 0.5,
            "metrics": {"vad": 100, "stt": 200, "mt": 100, "total": 400},
            "at": now_seconds()
        })
    }

    fn set_active(engine: &Engine, active: bool) {
        let mut channels = engine.inner.channels.lock().unwrap();
        channels.get_mut("microphone").unwrap().active = active;
    }

    fn age_last(engine: &Engine, seconds: u64) {
        let mut channels = engine.inner.channels.lock().unwrap();
        channels.get_mut("microphone").unwrap().last_at = Some(Instant::now() - std::time::Duration::from_secs(seconds));
    }

    fn age_history(engine: &Engine, seconds: u64) {
        let at = now_seconds() - seconds as f64;
        let mut channels = engine.inner.channels.lock().unwrap();
        let state = channels.get_mut("microphone").unwrap();
        for item in state.history.iter_mut() {
            if let Some(object) = item.as_object_mut() {
                object.insert("at".into(), json!(at));
            }
        }
    }

    fn overlay_items(engine: &Engine, duration: f64) -> Vec<Value> {
        let config = json!({"mic_display_duration": duration, "mic_lines": 4});
        engine.overlay_data("microphone", config.as_object().unwrap()).0
    }

    fn snapshot_last(engine: &Engine, duration: f64) -> Value {
        let display = json!({"display_duration": duration, "mic_display_duration": duration});
        let snapshot = engine.snapshot(&Map::new(), display.as_object().unwrap(), &|text| text.to_string());
        snapshot["states"]["microphone"]["last"].clone()
    }

    #[test]
    fn preview_replaces_an_expired_line_and_stays_visible() {
        let engine = engine();
        set_active(&engine, true);
        engine.inner.emit("microphone", item("Hello"), true);
        age_last(&engine, 30);
        engine.inner.emit("microphone", item("Hello there"), false);
        assert_eq!(snapshot_last(&engine, 15.0)["translation"], json!("Hello there"));
        // The preview text can stay the same for a long time while the user speaks.
        age_last(&engine, 30);
        assert_eq!(snapshot_last(&engine, 15.0)["translation"], json!("Hello there"));
        let items = overlay_items(&engine, 15.0);
        assert_eq!(items.last().unwrap()["translation"], json!("Hello there"));
    }

    #[test]
    fn committed_line_expires_after_display_duration() {
        let engine = engine();
        set_active(&engine, true);
        engine.inner.emit("microphone", item("Hello"), true);
        age_last(&engine, 30);
        age_history(&engine, 30);
        assert!(snapshot_last(&engine, 15.0).is_null());
        assert!(overlay_items(&engine, 15.0).is_empty());
    }

    #[test]
    fn preview_expires_after_listening_stops() {
        let engine = engine();
        set_active(&engine, true);
        engine.inner.emit("microphone", item("Hello"), false);
        age_last(&engine, 30);
        assert_eq!(snapshot_last(&engine, 15.0)["translation"], json!("Hello"));
        set_active(&engine, false);
        assert!(snapshot_last(&engine, 15.0).is_null());
    }

    #[test]
    fn preview_does_not_stay_pinned_after_stop_and_restart() {
        let engine = engine();
        set_active(&engine, true);
        engine.inner.emit("microphone", item("Hello"), false);
        {
            let mut channels = engine.inner.channels.lock().unwrap();
            channels.get_mut("microphone").unwrap().end_listening("Microphone arrêté.");
        }
        age_last(&engine, 30);
        let level = Arc::new(AtomicU32::new(0));
        let threshold = Arc::new(AtomicU32::new(0));
        let stop = Arc::new(AtomicBool::new(false));
        {
            let mut channels = engine.inner.channels.lock().unwrap();
            channels
                .get_mut("microphone")
                .unwrap()
                .begin_listening("Chargement du modèle local…", &level, &threshold, &stop);
        }
        assert!(snapshot_last(&engine, 15.0).is_null());
    }

    #[test]
    fn commit_refreshes_timers_and_history_time() {
        let engine = engine();
        set_active(&engine, true);
        let mut preview = item("Hello");
        preview["at"] = json!(now_seconds() - 30.0);
        engine.inner.emit("microphone", preview, false);
        age_last(&engine, 30);
        let before = now_seconds();
        engine.inner.emit("microphone", item("Hello"), true);
        assert_eq!(snapshot_last(&engine, 15.0)["translation"], json!("Hello"));
        let items = overlay_items(&engine, 15.0);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0]["translation"], json!("Hello"));
        let history = engine.history("microphone");
        assert_eq!(history.len(), 1);
        assert!(history[0]["at"].as_f64().unwrap() >= before);
        assert_eq!(history[0]["seq"], json!(1));
    }
}

