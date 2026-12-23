#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![recursion_limit = "512"]

//! Voxora desktop app: the existing HTML/CSS/JS interface runs in Tauri.
//! Audio capture (WASAPI), speech recognition (whisper.cpp on CPU or CUDA with the
//! optional CUDA pack) and translation (Argos with CTranslate2) are wired.

mod audio;
mod engine;
mod journal;
mod overlay;
mod translate;
mod tts;
mod update;
mod voices;
mod whisper;

use base64::Engine as _;
use serde_json::{json, Map, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use tauri::{Manager, State};

pub(crate) const VERSION: &str = "1.7.0-rs";
const LANGS: &[(&str, &str)] = &[
    ("Automatique", "auto"),
    ("Allemand", "de"),
    ("Français", "fr"),
    ("Anglais", "en"),
    ("Espagnol", "es"),
    ("Italien", "it"),
    ("Portugais", "pt"),
    ("Néerlandais", "nl"),
    ("Polonais", "pl"),
    ("Russe", "ru"),
    ("Ukrainien", "uk"),
    ("Arabe", "ar"),
    ("Chinois", "zh"),
    ("Japonais", "ja"),
    ("Coréen", "ko"),
    ("Turc", "tr"),
    ("Hindi", "hi"),
    ("Tchèque", "cs"),
    ("Suédois", "sv"),
    ("Finnois", "fi"),
    ("Danois", "da"),
    ("Grec", "el"),
    ("Roumain", "ro"),
    ("Hongrois", "hu"),
    ("Indonésien", "id"),
    ("Vietnamien", "vi"),
];
const INTERFACES: &[(&str, &str)] = &[("Français", "fr"), ("English", "en"), ("Deutsch", "de"), ("Español", "es")];
const MODELS: &[&str] = &["tiny", "base", "small", "medium", "large-v3", "turbo"];
pub(crate) const STYLE_KEYS: &[&str] = &[
    "font_family", "font", "bold", "color", "background", "opacity", "align", "borderless",
    "display_duration", "original", "original_size", "original_color", "lines", "padding",
    "show_header", "show_status", "show_tags", "show_latency", "click_through",
];
const STYLE_BOOL_KEYS: &[&str] = &[
    "bold", "borderless", "original", "show_header", "show_status", "show_tags", "show_latency",
    "click_through",
];
const GLOBAL_BOOL_KEYS: &[&str] = &[
    "game_overlay_auto", "game_layout", "tts_enabled", "setup_completed", "setup_dismissed",
];
const STYLE_RANGES: &[(&str, f64, f64)] = &[
    ("font", 12.0, 60.0),
    ("original_size", 10.0, 36.0),
    ("opacity", 0.2, 1.0),
    ("display_duration", 0.0, 60.0),
    ("lines", 1.0, 8.0),
    ("padding", 6.0, 36.0),
];

struct AppState {
    app_root: PathBuf,
    data_dir: PathBuf,
    config: Arc<Mutex<Map<String, Value>>>,
    revision: AtomicU64,
    i18n: Value,
    engine: engine::Engine,
    devices: Mutex<audio::Devices>,
    speaker: Arc<tts::Speaker>,
    windows_voices: Vec<tts::VoiceEntry>,
    voice_job: voices::VoiceManager,
    updates: update::UpdateManager,
    last_voice_seq: AtomicU64,
    last_speech_error: Mutex<Option<String>>,
    overlay_edit_until: Mutex<Option<std::time::Instant>>,
    overlay_timer: AtomicU64,
    closed: AtomicBool,
}

fn default_config() -> Map<String, Value> {
    let mut config = json!({
        "source": "Allemand",
        "target": "Français",
        "model": "base",
        "device": "cpu",
        "seconds": 1.2,
        "threshold": 0.004,
        "font": 25,
        "opacity": 0.9,
        "original": true,
        "color": "#ffffff",
        "device_name": "",
        "overlay_geometry": "1000x190+150+650",
        "interface_language": "Français",
        "font_family": "Segoe UI",
        "bold": true,
        "background": "#151821",
        "original_color": "#b4b9c9",
        "original_size": 17,
        "align": "center",
        "borderless": false,
        "display_duration": 15,
        "lines": 4,
        "padding": 16,
        "show_header": true,
        "show_status": true,
        "show_tags": true,
        "show_latency": true,
        "click_through": true,
        "game_layout": false,
        "game_overlay_auto": true,
        "mic_source": "Français",
        "mic_target": "Anglais",
        "mic_device_name": "",
        "mic_geometry": "1000x190+430+550",
        "mic_threshold": 0.004,
        "setup_completed": false,
        "setup_dismissed": false,
        "tts_enabled": true,
        "tts_voice": "",
        "tts_rate": 0,
        "tts_volume": 100,
        "performance_version": 2
    })
    .as_object()
    .cloned()
    .unwrap_or_default();
    for key in STYLE_KEYS {
        let value = if *key == "original" {
            json!(false)
        } else {
            config.get(*key).cloned().unwrap_or(Value::Null)
        };
        config.insert(format!("mic_{key}"), value);
    }
    config
}

fn load_config(data_dir: &Path) -> Map<String, Value> {
    let mut config = default_config();
    let text = match fs::read_to_string(data_dir.join("settings.json")) {
        Ok(text) => text,
        Err(_) => return config,
    };
    let saved: Value = match serde_json::from_str(&text) {
        Ok(value) => value,
        Err(_) => return config,
    };
    let saved = match saved.as_object() {
        Some(object) => object,
        None => return config,
    };
    for (key, value) in saved {
        if config.contains_key(key) {
            config.insert(key.clone(), value.clone());
        }
    }
    // migrate_styles: copy the main subtitle style to the microphone style when absent.
    for key in STYLE_KEYS {
        let mic = format!("mic_{key}");
        if !saved.contains_key(&mic) {
            if let Some(value) = saved.get(*key).cloned() {
                config.insert(mic, value);
            }
        }
    }
    // migrate_thresholds: reuse the legacy shared threshold when the microphone one is absent.
    if !saved.contains_key("mic_threshold") {
        let legacy = saved
            .get("threshold")
            .and_then(Value::as_f64)
            .or_else(|| saved.get("mic_threshold").and_then(Value::as_f64))
            .or_else(|| saved.get("threshold").and_then(Value::as_str).and_then(|v| v.parse().ok()))
            .unwrap_or(0.004)
            .clamp(0.0001, 0.1);
        config.insert("mic_threshold".into(), json!(legacy));
    }
    if !saved.contains_key("performance_version") {
        config.insert("seconds".into(), json!(1.2));
        config.insert("performance_version".into(), json!(2));
    }
    config
}

fn interface_code(config: &Map<String, Value>) -> &'static str {
    let language = config.get("interface_language").and_then(Value::as_str).unwrap_or("Français");
    INTERFACES.iter().find(|(name, _)| *name == language).map(|(_, code)| *code).unwrap_or("fr")
}

fn lang_labels() -> Vec<&'static str> {
    LANGS.iter().map(|(label, _)| *label).collect()
}

fn lang_codes_value() -> Value {
    let mut map = Map::new();
    for (label, code) in LANGS {
        map.insert((*label).to_string(), json!(code));
    }
    Value::Object(map)
}

fn is_hex_color(value: &str) -> bool {
    value.len() == 7 && value.starts_with('#') && value[1..].chars().all(|c| c.is_ascii_hexdigit())
}

fn style_range(key: &str) -> Option<(f64, f64)> {
    STYLE_RANGES.iter().find(|(name, _, _)| *name == key).map(|(_, low, high)| (*low, *high))
}

fn bool_key(key: &str) -> bool {
    if GLOBAL_BOOL_KEYS.contains(&key) {
        return true;
    }
    let base = key.strip_prefix("mic_").unwrap_or(key);
    STYLE_KEYS.contains(&base) && STYLE_BOOL_KEYS.contains(&base)
}

fn normalize_key(config: &Map<String, Value>, key: &str) -> Result<Value, String> {
    let value = config.get(key).cloned().unwrap_or(Value::Null);
    if bool_key(key) {
        return Ok(json!(value.as_bool().unwrap_or(false)));
    }
    let base = key.strip_prefix("mic_").unwrap_or(key);
    match key {
        "seconds" | "threshold" | "mic_threshold" => {
            let number = value.as_f64().or_else(|| value.as_str().and_then(|v| v.parse().ok())).ok_or("Réglages hors limites.")?;
            let (low, high) = if key == "seconds" { (0.6, 4.0) } else { (0.0001, 0.1) };
            if !(low..=high).contains(&number) {
                return Err("Réglages hors limites.".into());
            }
            return Ok(json!(number));
        }
        "tts_rate" | "tts_volume" => {
            let number = value.as_f64().or_else(|| value.as_str().and_then(|v| v.parse().ok())).ok_or("Réglages hors limites.")?;
            let (low, high) = if key == "tts_rate" { (-4.0, 4.0) } else { (0.0, 100.0) };
            if !(low..=high).contains(&number) {
                return Err("Réglages hors limites.".into());
            }
            return Ok(json!(number.round() as i64));
        }
        "font" | "original_size" | "opacity" | "display_duration" | "lines" | "padding" => {
            let number = value.as_f64().or_else(|| value.as_str().and_then(|v| v.parse().ok())).ok_or("Réglages de sous-titres hors limites.")?;
            let (low, high) = style_range(base).unwrap_or((0.0, f64::MAX));
            if !(low..=high).contains(&number) {
                return Err("Réglages de sous-titres hors limites.".into());
            }
            return Ok(if base == "opacity" { json!(number) } else { json!(number.round() as i64) });
        }
        "color" | "background" | "original_color" => {
            let text = value.as_str().unwrap_or("");
            if !is_hex_color(text) {
                return Err("Couleur HEX invalide.".into());
            }
            return Ok(json!(text));
        }
        "align" => {
            let text = value.as_str().unwrap_or("");
            if !["center", "left", "right"].contains(&text) {
                return Err("Réglages de sous-titres hors limites.".into());
            }
            return Ok(json!(text));
        }
        "source" | "target" | "mic_source" | "mic_target" => {
            let text = value.as_str().unwrap_or("");
            if !lang_labels().contains(&text) {
                return Err("Réglages hors limites.".into());
            }
            return Ok(json!(text));
        }
        "interface_language" => {
            let text = value.as_str().unwrap_or("");
            if !INTERFACES.iter().any(|(name, _)| *name == text) {
                return Err("Réglages hors limites.".into());
            }
            return Ok(json!(text));
        }
        "model" => {
            let text = value.as_str().unwrap_or("");
            if !MODELS.contains(&text) {
                return Err("Réglages hors limites.".into());
            }
            return Ok(json!(text));
        }
        "device" => {
            let text = value.as_str().unwrap_or("");
            if !["cpu", "cuda"].contains(&text) {
                return Err("Réglages hors limites.".into());
            }
            return Ok(json!(text));
        }
        "tts_voice" => {
            let text = value.as_str().unwrap_or("");
            if text.chars().any(char::is_control) || text.chars().count() > 200 {
                return Err("Réglages hors limites.".into());
            }
            return Ok(json!(text));
        }
        _ => {}
    }
    if key.ends_with("_geometry") || key == "font_family" || key.ends_with("_name") {
        return Ok(json!(value.as_str().map(str::to_string).unwrap_or_default()));
    }
    Ok(value)
}

/// Write a JSON file through a temporary file and an atomic rename, so a crash or a
/// power loss never leaves a truncated settings.json / profiles.json.
fn write_atomic(path: &Path, text: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("data");
    let tmp = path.with_file_name(format!("{name}.tmp"));
    fs::write(&tmp, text).map_err(|error| error.to_string())?;
    if let Err(error) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(error.to_string());
    }
    Ok(())
}

fn save_config(data_dir: &Path, config: &Map<String, Value>) -> Result<(), String> {
    fs::create_dir_all(data_dir).map_err(|error| error.to_string())?;
    let text = serde_json::to_string_pretty(config).map_err(|error| error.to_string())?;
    write_atomic(&data_dir.join("settings.json"), &text)
}

impl AppState {
    fn new(app_root: PathBuf, data_dir: PathBuf) -> Self {
        audio::init_com_ui();
        let mut config = load_config(&data_dir);
        let devices = audio::list_devices();
        let changed = apply_default_devices(&mut config, &devices);
        let i18n: Value = serde_json::from_str(include_str!("../resources/i18n.json")).unwrap_or_else(|_| json!({}));
        let _ = fs::create_dir_all(&data_dir);
        whisper::register_paths(&app_root, &data_dir);
        voices::register_app_root(&app_root);
        voices::register_data_dir(&data_dir);
        let windows_voices = tts::list_windows_voices();
        let speaker = Arc::new(tts::Speaker::new(data_dir.clone(), app_root.clone(), windows_voices.clone()));
        let engine = engine::Engine::new(data_dir.clone());
        engine.set_tts_gate(speaker.busy_flag());
        let config = Arc::new(Mutex::new(config.clone()));
        let speak_config = config.clone();
        let speak_voice = speaker.clone();
        engine.set_speech_callback(Arc::new(move |_channel, text, language| {
            let (enabled, voice, rate, volume) = {
                let cfg = speak_config.lock().unwrap();
                (
                    cfg.get("tts_enabled").and_then(Value::as_bool).unwrap_or(true),
                    cfg.get("tts_voice").and_then(Value::as_str).unwrap_or("").to_string(),
                    cfg.get("tts_rate").and_then(Value::as_f64).unwrap_or(0.0),
                    cfg.get("tts_volume").and_then(Value::as_f64).unwrap_or(100.0),
                )
            };
            if enabled {
                speak_voice.speak(text, &voice, language, rate, volume);
            }
        }));
        let voice_job = voices::VoiceManager::new(data_dir.clone(), app_root.clone());
        let updates = update::UpdateManager::new(data_dir.clone(), app_root.clone(), VERSION);
        let state = Self {
            app_root,
            data_dir,
            config,
            revision: AtomicU64::new(1),
            i18n,
            engine,
            devices: Mutex::new(devices),
            speaker,
            windows_voices,
            voice_job,
            updates,
            last_voice_seq: AtomicU64::new(0),
            last_speech_error: Mutex::new(None),
            overlay_edit_until: Mutex::new(None),
            overlay_timer: AtomicU64::new(0),
            closed: AtomicBool::new(false),
        };
        let snapshot = state.config.lock().unwrap().clone();
        if changed {
            let _ = save_config(&state.data_dir, &snapshot);
        }
        journal::add(
            &state.data_dir,
            &format!("Démarrage · Voxora {VERSION} (interface Rust, Whisper local, Argos local)"),
            "INFO",
        );
        state
    }

    fn shutdown(&self) {
        if self.closed.swap(true, Ordering::SeqCst) {
            return;
        }
        journal::add(&self.data_dir, "Fermeture de Voxora", "INFO");
        self.speaker.shutdown();
        self.engine.shutdown();
        self.voice_job.shutdown();
        self.updates.shutdown();
    }

    fn entries_value(entries: &[tts::VoiceEntry]) -> Vec<Value> {
        entries.iter().map(|voice| voice.to_value(voice.name.starts_with("piper:"))).collect()
    }

    /// Clear a selected voice that is no longer installed or available.
    fn sync_tts_voices(&self) -> Vec<tts::VoiceEntry> {
        let entries = tts::tts_voice_entries(&self.windows_voices, &self.data_dir);
        let names: Vec<&str> = entries.iter().map(|voice| voice.name.as_str()).collect();
        let mut changed: Option<Map<String, Value>> = None;
        {
            let mut config = self.config.lock().unwrap();
            if let Some(current) = config.get("tts_voice").and_then(Value::as_str) {
                if !current.is_empty() && !names.contains(&current) {
                    config.insert("tts_voice".into(), json!(""));
                    changed = Some(config.clone());
                }
            }
        }
        if let Some(snapshot) = changed {
            let _ = save_config(&self.data_dir, &snapshot);
            self.revision.fetch_add(1, Ordering::SeqCst);
        }
        entries
    }

    /// Select a newly installed Piper voice after the worker reports success.
    fn sync_voice_job(&self) {
        let job = self.voice_job.job();
        if !(job.finished && job.installed && !job.voice.is_empty()) {
            return;
        }
        if self.last_voice_seq.load(Ordering::SeqCst) == job.seq {
            return;
        }
        self.last_voice_seq.store(job.seq, Ordering::SeqCst);
        let value = format!("piper:{}", job.voice);
        let changed = {
            let mut config = self.config.lock().unwrap();
            if config.get("tts_voice").and_then(Value::as_str) != Some(value.as_str()) {
                config.insert("tts_voice".into(), json!(value));
                Some(config.clone())
            } else {
                None
            }
        };
        if let Some(snapshot) = changed {
            let _ = save_config(&self.data_dir, &snapshot);
            self.revision.fetch_add(1, Ordering::SeqCst);
            journal::add(&self.data_dir, &format!("Voix sélectionnée · {value}"), "INFO");
        }
    }

    fn voice_download_payload(&self, config: &Map<String, Value>) -> Value {
        let mut job = self.voice_job.snapshot();
        if let Some(status) = job.get("status").and_then(Value::as_str).map(str::to_string) {
            if !status.is_empty() {
                job["status"] = json!(self.tr(config, &status));
            }
        }
        job
    }

    fn voice_payload(&self) -> Value {
        self.sync_voice_job();
        let entries = self.sync_tts_voices();
        let config = self.config.lock().unwrap().clone();
        json!({
            "voices": voices::catalog_state(&self.data_dir),
            "tts_voices": Self::entries_value(&entries),
            "tts_voice": config.get("tts_voice").and_then(Value::as_str).unwrap_or(""),
            "voice_download": self.voice_download_payload(&config)
        })
    }

    fn set_tts_voice(&self, value: &str) -> Result<(), String> {
        let snapshot = {
            let mut config = self.config.lock().unwrap();
            config.insert("tts_voice".into(), json!(value));
            config.clone()
        };
        save_config(&self.data_dir, &snapshot)?;
        self.revision.fetch_add(1, Ordering::SeqCst);
        journal::add(&self.data_dir, &format!("Voix sélectionnée · {value}"), "INFO");
        Ok(())
    }

    fn check_speech_error(&self) {
        let error = self.speaker.error();
        let mut last = self.last_speech_error.lock().unwrap();
        match error {
            Some(error) => {
                if last.as_deref() != Some(error.as_str()) {
                    *last = Some(error.clone());
                    drop(last);
                    journal::error(&self.data_dir, &format!("Lecture vocale · {error}"));
                    self.engine.push_alert_details(
                        "Lecture vocale",
                        "La voix n’a pas pu lire la traduction. Vérifiez la voix choisie et la sortie audio.",
                        &error,
                    );
                }
            }
            None => {
                *last = None;
            }
        }
    }

    fn has_key(&self, key: &str) -> bool {
        self.i18n.get("fr").and_then(Value::as_object).map(|keys| keys.contains_key(key)).unwrap_or(false)
    }

    fn tr(&self, config: &Map<String, Value>, key: &str) -> String {
        let code = interface_code(config);
        let lookup = |name: &str| -> Option<&str> {
            self.i18n.get(code).and_then(|map| map.get(name)).and_then(Value::as_str)
        };
        if let Some(text) = lookup(key) {
            return text.to_string();
        }
        if let Some(rest) = key.strip_prefix("Écoute active • ") {
            if let Some(prefix) = lookup("Écoute active • ") {
                return format!("{prefix}{rest}");
            }
        }
        key.to_string()
    }

    fn translate_alert(&self, config: &Map<String, Value>, alert: &Value) -> Value {
        let title = alert.get("title").and_then(Value::as_str).unwrap_or("Erreur");
        let raw = alert.get("text").and_then(Value::as_str).unwrap_or("");
        let mut object = Map::new();
        object.insert("title".into(), json!(self.tr(config, title)));
        if let Some(details) = alert.get("details").and_then(Value::as_str) {
            if !details.is_empty() {
                object.insert("details".into(), json!(details));
            }
        }
        // In French the engine messages are already readable; in other interface
        // languages translate known keys and use the generic text for technical details.
        if interface_code(config) == "fr" {
            object.insert("text".into(), json!(raw));
            return Value::Object(object);
        }
        let translated = self.tr(config, raw);
        let known = translated != raw || self.has_key(raw);
        if known {
            object.insert("text".into(), json!(translated));
        } else {
            object.insert("text".into(), json!(self.tr(config, "Une erreur technique est survenue. Consultez les détails ci-dessous.")));
            if !raw.is_empty() {
                object.insert("details".into(), json!(raw));
            }
        }
        Value::Object(object)
    }

    fn bootstrap(&self) -> Value {
        self.sync_voice_job();
        let entries = self.sync_tts_voices();
        let config = self.config.lock().unwrap().clone();
        let mut translations = Map::new();
        if let Some(keys) = self.i18n.get("fr").and_then(Value::as_object) {
            for key in keys.keys() {
                translations.insert(key.clone(), Value::String(self.tr(&config, key)));
            }
        }
        let devices_value = self.devices.lock().unwrap();
        let mut devices = Map::new();
        devices.insert("discord".into(), json!(devices_value.discord.iter().map(|d| d.name.clone()).collect::<Vec<_>>()));
        devices.insert("microphone".into(), json!(devices_value.microphone.iter().map(|d| d.name.clone()).collect::<Vec<_>>()));
        drop(devices_value);
        json!({
            "config": config,
            "languages": lang_labels(),
            "language_codes": lang_codes_value(),
            "interfaces": INTERFACES.iter().map(|(name, _)| *name).collect::<Vec<_>>(),
            "devices": devices,
            "translations": translations,
            "version": VERSION,
            "revision": self.revision.load(Ordering::SeqCst),
            "recommendation": hardware_recommendation(),
            "models": engine::readiness_value(&config, &self.data_dir),
            "tts_voices": Self::entries_value(&entries)
        })
    }

    fn profiles(&self) -> Map<String, Value> {
        fs::read_to_string(self.data_dir.join("profiles.json"))
            .ok()
            .and_then(|text| serde_json::from_str::<Value>(&text).ok())
            .and_then(|value| value.as_object().cloned())
            .unwrap_or_default()
    }

    fn uninstall_info(&self) -> Value {
        let helper = self.app_root.join("Uninstall.exe");
        let info = self.app_root.join("INSTALLATION-INFO.txt");
        let available = os_is_windows() && helper.is_file() && info.is_file();
        let install_root = self.app_root.parent().map(|p| p.to_path_buf()).unwrap_or_else(|| self.app_root.clone());
        json!({
            "available": available,
            "app_root": self.app_root.to_string_lossy(),
            "install_root": install_root.to_string_lossy(),
            "data_dir": self.data_dir.to_string_lossy()
        })
    }

    fn diagnostic(&self, config: &Map<String, Value>) -> String {
        journal::diagnostic(config, &self.data_dir, VERSION)
    }

    fn help_info(&self) -> Value {
        let config = self.config.lock().unwrap().clone();
        let log_path = journal::log_path(&self.data_dir);
        json!({
            "version": VERSION,
            "windows": journal::windows_label(),
            "gpu": journal::gpu_info(),
            "model": config.get("model").and_then(Value::as_str).unwrap_or("base"),
            "device": config.get("device").and_then(Value::as_str).unwrap_or("cpu"),
            "last_error": journal::last_error(&self.data_dir),
            "log_path": log_path.to_string_lossy(),
            "log_size": journal::log_size(&self.data_dir),
            "log_entries": journal::recent(&self.data_dir, 24),
            "diagnostic": self.diagnostic(&config),
            "models": engine::readiness_value(&config, &self.data_dir),
            "uninstall": self.uninstall_info()
        })
    }

    fn model_catalog(&self) -> Value {
        let device = self.config.lock().unwrap().get("device").and_then(Value::as_str).unwrap_or("cpu").to_string();
        let voices: Vec<Value> = MODELS
            .iter()
            .map(|size| json!({"id": size, "installed": whisper::model_installed_for(&self.data_dir, size, &device)}))
            .collect();
        let languages = engine::catalog_languages(&self.data_dir);
        let mut flags = Map::new();
        if let Ok(entries) = fs::read_dir(self.app_root.join("assets").join("flags")) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().and_then(|e| e.to_str()) == Some("svg") {
                    if let (Some(stem), Ok(bytes)) = (path.file_stem().and_then(|s| s.to_str()), fs::read(&path)) {
                        let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
                        flags.insert(stem.to_string(), Value::String(format!("data:image/svg+xml;base64,{encoded}")));
                    }
                }
            }
        }
        json!({"voices": voices, "languages": languages, "flags": flags})
    }

    fn voice_catalog(&self) -> Value {
        self.voice_payload()
    }

}

fn apply_default_devices(config: &mut Map<String, Value>, devices: &audio::Devices) -> bool {
    let mut changed = false;
    for (key, list, default_id) in [
        ("device_name", &devices.discord, &devices.default_discord),
        ("mic_device_name", &devices.microphone, &devices.default_microphone),
    ] {
        let current = config.get(key).and_then(Value::as_str).unwrap_or("").to_string();
        let names: Vec<&str> = list.iter().map(|device| device.name.as_str()).collect();
        if names.contains(&current.as_str()) {
            continue;
        }
        let fallback = list
            .iter()
            .find(|device| !default_id.is_empty() && &device.id == default_id)
            .or_else(|| list.first())
            .map(|device| device.name.clone())
            .unwrap_or_default();
        if current != fallback {
            config.insert(key.to_string(), json!(fallback));
            changed = true;
        }
    }
    changed
}

pub(crate) fn code_for_label(label: &str) -> &'static str {
    LANGS.iter().find(|(name, _)| *name == label).map(|(_, code)| *code).unwrap_or("auto")
}

fn os_is_windows() -> bool {
    std::env::consts::OS == "windows"
}

/// Development checkout uses dashboard.html; the installed app ships assets/ and
/// the engine DLLs next to voxora-desktop.exe (the interface itself is embedded).
fn is_app_root(dir: &Path) -> bool {
    dir.join("dashboard.html").is_file() || dir.join("assets").join("piper_voices.json").is_file()
}

fn find_app_root() -> PathBuf {
    if let Ok(value) = std::env::var("VOXORA_APP_DIR") {
        let path = PathBuf::from(value);
        if is_app_root(&path) {
            return path;
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        let mut current = exe.parent().map(|p| p.to_path_buf());
        while let Some(dir) = current {
            if is_app_root(&dir) {
                return dir;
            }
            current = dir.parent().map(|p| p.to_path_buf());
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        let mut current = Some(cwd);
        while let Some(dir) = current {
            if is_app_root(&dir) {
                return dir;
            }
            current = dir.parent().map(|p| p.to_path_buf());
        }
    }
    PathBuf::from(".")
}

fn hardware_recommendation() -> Value {
    let gpu = whisper::gpu_hardware_present();
    let cuda = whisper::cuda_available();
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(2);
    json!({
        "gpu": gpu,
        "cuda": cuda,
        "names": journal::gpu_names(),
        "threads": threads,
        "device": if gpu { "cuda" } else { "cpu" },
        "model": if gpu { "small" } else { "base" }
    })
}

fn resolve_data_dir(app_root: &Path) -> PathBuf {
    if let Ok(value) = std::env::var("VOXORA_DATA_DIR") {
        if !value.trim().is_empty() {
            return PathBuf::from(value);
        }
    }
    // Installed app: use the data folder recorded by the installer (--data-dir).
    if app_root.join("INSTALLATION-INFO.txt").is_file() {
        if let Some(dir) = std::fs::read_to_string(app_root.join("INSTALLATION-INFO.txt"))
            .ok()
            .and_then(|text| serde_json::from_str::<Value>(&text).ok())
            .and_then(|info| {
                info.get("data_dir")
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
                    .map(PathBuf::from)
            })
        {
            return dir;
        }
    }
    // Development checkout: keep the prototype settings separate from the real app data.
    if app_root.join("rust").join("Cargo.toml").is_file() && app_root.join("dashboard.html").is_file() {
        return app_root.join("rust").join(".dev-data");
    }
    // Installed prototype: dedicated folder. Never read or write the Voxora 1.6.1 data folder.
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        return PathBuf::from(local).join("Voxora-rs");
    }
    app_root.join("Voxora-rs-data")
}

fn arg_str(args: &[Value], index: usize) -> String {
    args.get(index).map(value_to_string).unwrap_or_default()
}

fn value_to_string(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

fn setting(state: &AppState, window: &tauri::WebviewWindow, args: &[Value]) -> Result<Value, String> {
    let key = arg_str(args, 0);
    let raw_value = args.get(1).cloned().unwrap_or(Value::Null);
    if (key == "device_name" || key == "mic_device_name") && state.engine.any_test_running() {
        return Err("Attendez la fin du test audio.".into());
    }
    let mut threshold_update: Option<(String, f32)> = None;
    let normalized_value: Value;
    {
        let mut config = state.config.lock().unwrap();
        if !config.contains_key(&key) {
            return Err("Réglages hors limites.".into());
        }
        let previous = config.get(&key).cloned().unwrap_or(Value::Null);
        config.insert(key.clone(), raw_value);
        match normalize_key(&config, &key) {
            Ok(normalized) => {
                if key == "tts_voice" {
                    let text = normalized.as_str().unwrap_or("");
                    if !text.is_empty() {
                        let entries = tts::tts_voice_entries(&state.windows_voices, &state.data_dir);
                        if !entries.iter().any(|voice| voice.name == text) {
                            config.insert(key.clone(), previous.clone());
                            return Err("Réglages hors limites.".into());
                        }
                    }
                }
                normalized_value = normalized.clone();
                config.insert(key.clone(), normalized);
            }
            Err(error) => {
                config.insert(key, previous.clone());
                return Err(error);
            }
        }
        let snapshot = config.clone();
        if key == "threshold" || key == "mic_threshold" {
            let channel = if key == "mic_threshold" { "microphone" } else { "discord" };
            threshold_update = Some((channel.to_string(), snapshot.get(&key).and_then(Value::as_f64).unwrap_or(0.004) as f32));
        }
        drop(config);
        if let Err(error) = save_config(&state.data_dir, &snapshot) {
            let mut config = state.config.lock().unwrap();
            config.insert(key, previous);
            return Err(error);
        }
    }
    if let Some((channel, value)) = threshold_update {
        state.engine.set_threshold(&channel, value);
    }
    if key == "tts_enabled" && normalized_value.as_bool() == Some(false) {
        state.speaker.stop();
    }
    if key == "device" && normalized_value.as_str() != Some("cuda") {
        state.engine.release_gpu();
    }
    if key == "game_overlay_auto" && normalized_value.as_bool() == Some(true) {
        overlay::ensure_layout(state, false);
        if state.engine.any_active() {
            if let Err(error) = overlay::open_game_overlays(window.app_handle(), state) {
                journal::error(&state.data_dir, &format!("Ouverture des panneaux · {error}"));
            }
        }
    }
    overlay::on_setting_changed(window.app_handle(), state, &key);
    state.revision.fetch_add(1, Ordering::SeqCst);
    Ok(state.bootstrap())
}

fn save_profile(state: &AppState, args: &[Value]) -> Result<Value, String> {
    let name: String = arg_str(args, 0).trim().chars().take(100).collect();
    if name.is_empty() {
        return Ok(Value::Bool(false));
    }
    let mut profiles = state.profiles();
    let config = state.config.lock().unwrap().clone();
    profiles.insert(name, Value::Object(config));
    let text = serde_json::to_string_pretty(&Value::Object(profiles.clone())).map_err(|error| error.to_string())?;
    write_atomic(&state.data_dir.join("profiles.json"), &text)?;
    Ok(Value::Array(profiles.keys().map(|key| json!(key)).collect()))
}

fn load_profile(state: &AppState, args: &[Value]) -> Result<Value, String> {
    if state.engine.any_active() {
        return Err("Arrêtez les deux écoutes avant de changer de modèle.".into());
    }
    let name = arg_str(args, 0);
    let profiles = state.profiles();
    let profile = match profiles.get(&name).and_then(Value::as_object) {
        Some(profile) => profile.clone(),
        None => return Ok(Value::Bool(false)),
    };
    {
        let mut config = state.config.lock().unwrap();
        let candidate = config.clone();
        for (key, value) in &profile {
            if config.contains_key(key) {
                config.insert(key.clone(), value.clone());
            }
        }
        for key in config.keys().cloned().collect::<Vec<_>>() {
            match normalize_key(&config, &key) {
                Ok(normalized) => {
                    config.insert(key, normalized);
                }
                Err(_) => {
                    if let Some(previous) = candidate.get(&key).cloned() {
                        config.insert(key, previous);
                    }
                }
            }
        }
        let snapshot = config.clone();
        drop(config);
        save_config(&state.data_dir, &snapshot)?;
        if snapshot.get("device").and_then(Value::as_str) != Some("cuda") {
            state.engine.release_gpu();
        }
    }
    state.revision.fetch_add(1, Ordering::SeqCst);
    Ok(state.bootstrap())
}

fn reset_style(state: &AppState, window: &tauri::WebviewWindow, args: &[Value]) -> Result<Value, String> {
    let channel = arg_str(args, 0);
    if channel != "discord" && channel != "microphone" {
        return Ok(Value::Bool(false));
    }
    let defaults = default_config();
    {
        let mut config = state.config.lock().unwrap();
        let prefix = if channel == "microphone" { "mic_" } else { "" };
        for key in STYLE_KEYS {
            let target = format!("{prefix}{key}");
            if let Some(value) = defaults.get(&target).cloned() {
                config.insert(target, value);
            }
        }
        let snapshot = config.clone();
        drop(config);
        save_config(&state.data_dir, &snapshot)?;
    }
    for key in STYLE_KEYS {
        overlay::on_setting_changed(window.app_handle(), state, key);
        overlay::on_setting_changed(window.app_handle(), state, &format!("mic_{key}"));
    }
    state.revision.fetch_add(1, Ordering::SeqCst);
    Ok(state.bootstrap())
}

fn recommend(state: &AppState) -> Result<Value, String> {
    if state.engine.busy() {
        return Err("Attendez la fin du téléchargement des modèles.".into());
    }
    if state.engine.any_active() {
        return Err("Arrêtez les deux écoutes avant de changer de modèle.".into());
    }
    {
        let recommendation = hardware_recommendation();
        let device = recommendation.get("device").and_then(Value::as_str).unwrap_or("cpu").to_string();
        let model = recommendation.get("model").and_then(Value::as_str).unwrap_or("base").to_string();
        let mut config = state.config.lock().unwrap();
        config.insert("device".into(), json!(device));
        config.insert("model".into(), json!(model));
        config.insert("seconds".into(), json!(1.2));
        state.engine.apply_test_thresholds(&mut config);
        let snapshot = config.clone();
        drop(config);
        save_config(&state.data_dir, &snapshot)?;
        if snapshot.get("device").and_then(Value::as_str) != Some("cuda") {
            state.engine.release_gpu();
        }
    }
    state.revision.fetch_add(1, Ordering::SeqCst);
    Ok(state.bootstrap())
}

fn rescan_devices(state: &AppState) -> Result<Value, String> {
    state.engine.check_device_change()?;
    let devices = audio::list_devices();
    let changed = {
        let mut config = state.config.lock().unwrap();
        let changed = apply_default_devices(&mut config, &devices);
        if changed {
            let snapshot = config.clone();
            drop(config);
            save_config(&state.data_dir, &snapshot)?;
        }
        changed
    };
    *state.devices.lock().unwrap() = devices;
    if changed {
        state.revision.fetch_add(1, Ordering::SeqCst);
    }
    Ok(state.bootstrap())
}

fn flag_setup(state: &AppState, key: &str) -> Result<Value, String> {
    {
        let mut config = state.config.lock().unwrap();
        config.insert(key.into(), json!(true));
        let snapshot = config.clone();
        drop(config);
        save_config(&state.data_dir, &snapshot)?;
    }
    state.revision.fetch_add(1, Ordering::SeqCst);
    Ok(state.bootstrap())
}

fn snapshot_payload(state: &AppState, args: &[Value]) -> Value {
    state.sync_voice_job();
    let config = state.config.lock().unwrap().clone();
    state.check_speech_error();
    let cursors: Map<String, Value> = args.first().and_then(Value::as_object).cloned().unwrap_or_default();
    let translate = |text: &str| state.tr(&config, text);
    let mut payload = state.engine.snapshot(&cursors, &config, &translate);
    if let Some(alerts) = payload.get_mut("alerts").and_then(Value::as_array_mut) {
        for alert in alerts.iter_mut() {
            *alert = state.translate_alert(&config, alert);
        }
    }
    payload["revision"] = json!(state.revision.load(Ordering::SeqCst));
    payload["model_pending"] = json!(state.engine.model_pending(&config));
    payload["voice_download"] = state.voice_download_payload(&config);
    payload
}

fn setup_payload(state: &AppState) -> Value {
    let config = state.config.lock().unwrap().clone();
    let translate = |text: &str| state.tr(&config, text);
    json!({
        "tests": state.engine.tests_value(),
        "download": state.engine.download_snapshot(&translate),
        "models": engine::readiness_value(&config, &state.data_dir),
        "packages": []
    })
}

#[tauri::command]
async fn bridge(
    method: String,
    args: Vec<Value>,
    state: State<'_, AppState>,
    window: tauri::WebviewWindow,
) -> Result<Value, String> {
    match method.as_str() {
        "bootstrap" => Ok(state.bootstrap()),
        "setting" => setting(&state, &window, &args),
        "snapshot" => Ok(snapshot_payload(&state, &args)),
        "profiles" => Ok(Value::Object(state.profiles())),
        "save_profile" => save_profile(&state, &args),
        "load_profile" => load_profile(&state, &args),
        "refresh_devices" => rescan_devices(&state),
        "reset_style" => reset_style(&state, &window, &args),
        "recommend" => recommend(&state),
        "dismiss_setup" => flag_setup(&state, "setup_dismissed"),
        "complete_setup" => {
            let config = state.config.lock().unwrap().clone();
            state.engine.complete_setup(&config)?;
            {
                let mut config = state.config.lock().unwrap();
                config.insert("setup_completed".into(), json!(true));
                let snapshot = config.clone();
                drop(config);
                save_config(&state.data_dir, &snapshot)?;
            }
            state.revision.fetch_add(1, Ordering::SeqCst);
            Ok(state.bootstrap())
        }
        "help_info" => Ok(state.help_info()),
        "model_catalog" => Ok(state.model_catalog()),
        "voice_catalog" => Ok(state.voice_catalog()),
        "update_state" => {
            let config = state.config.lock().unwrap().clone();
            let mut value = state.updates.snapshot();
            if let Some(status) = value.get("status").and_then(Value::as_str).map(str::to_string) {
                if !status.is_empty() {
                    value["status"] = json!(state.tr(&config, &status));
                }
            }
            Ok(value)
        }
        "update_check" => Ok(Value::Bool(state.updates.check()?)),
        "update_install" => Ok(Value::Bool(state.updates.install()?)),
        "update_restart" => update_restart(&state, &window),
        "open_release_page" => Ok(Value::Bool(state.updates.open_release_page()?)),
        "uninstall_info" => Ok(state.uninstall_info()),
        "uninstall_start" => uninstall_start(&state, &window, &args),
        "copy_text" => copy_text(&state, &args),
        "copy_diagnostic" => copy_diagnostic(&state),
        "error_message" => {
            let message = arg_str(&args, 0);
            let config = state.config.lock().unwrap().clone();
            Ok(state.translate_alert(&config, &json!({"title": "Erreur", "text": message})))
        }
        "window_action" => {
            let action = arg_str(&args, 0);
            match action.as_str() {
                "minimize" => {
                    let _ = window.minimize();
                }
                "maximize" => {
                    if window.is_maximized().unwrap_or(false) {
                        let _ = window.unmaximize();
                    } else {
                        let _ = window.maximize();
                    }
                }
                "close" => {
                    let _ = window.close();
                }
                _ => {}
            }
            Ok(Value::Bool(true))
        }
        "drag_window" => {
            let _ = window.start_dragging();
            Ok(Value::Bool(true))
        }
        "audio_levels" => Ok(state.engine.audio_levels()),
        "test_audio" => {
            let channel = arg_str(&args, 0);
            let config = state.config.lock().unwrap().clone();
            Ok(json!(state.engine.test_audio(&channel, &config)?))
        }
        "test_tts" => test_tts(&state),
        #[cfg(debug_assertions)]
        "selftest" => selftest(&state, &args),
        "stop_tts" => {
            state.speaker.stop();
            Ok(Value::Bool(true))
        }
        "setup_state" => Ok(setup_payload(&state)),
        "open_journal" => {
            journal::add(&state.data_dir, "Dossier du journal ouvert", "INFO");
            journal::open_in_explorer(&state.data_dir)?;
            Ok(json!(journal::log_path(&state.data_dir).to_string_lossy()))
        }
        "clear_journal" => Ok(Value::Bool(journal::clear(&state.data_dir))),
        "save_diagnostic" => save_diagnostic(&state, &window),
        "export" => export_history(&state, &window, &args),
        "start" => {
            let channel = arg_str(&args, 0);
            let config = state.config.lock().unwrap().clone();
            let key = if channel == "microphone" { "mic_device_name" } else { "device_name" };
            let name = config.get(key).and_then(Value::as_str).unwrap_or("");
            let started = state.engine.start(&channel, &config, name)?;
            if started {
                open_overlays_after_start(&state, &window, &config)?;
            }
            Ok(json!(started))
        }
        "stop" => {
            let channel = arg_str(&args, 0);
            if channel == "discord" {
                state.speaker.stop();
            }
            Ok(json!(state.engine.stop(&channel)))
        }
        "toggle" => {
            let channel = arg_str(&args, 0);
            let config = state.config.lock().unwrap().clone();
            let key = if channel == "microphone" { "mic_device_name" } else { "device_name" };
            let name = config.get(key).and_then(Value::as_str).unwrap_or("");
            let was_active = state.engine.is_active(&channel);
            let result = state.engine.toggle(&channel, &config, name)?;
            if !was_active && result && state.engine.is_active(&channel) {
                open_overlays_after_start(&state, &window, &config)?;
            }
            Ok(json!(result))
        }
        "prepare" => {
            let config = state.config.lock().unwrap().clone();
            state.engine.prepare(config, None)?;
            Ok(Value::Bool(true))
        }
        "prepare_selected" => {
            let raw_voices = args.first().cloned().unwrap_or(Value::Null);
            let raw_languages = args.get(1).cloned().unwrap_or(Value::Null);
            let (Some(voice_items), Some(language_items)) = (raw_voices.as_array(), raw_languages.as_array()) else {
                return Err("Sélection de modèles invalide.".into());
            };
            if voice_items.iter().any(|v| !v.is_string()) || language_items.iter().any(|v| !v.is_string()) {
                return Err("Sélection de modèles invalide.".into());
            }
            let voices: Vec<String> = voice_items.iter().filter_map(|v| v.as_str().map(str::to_string)).collect();
            let languages: Vec<String> = language_items.iter().filter_map(|v| v.as_str().map(str::to_string)).collect();
            let (voices, languages) = engine::validate_selection(&voices, &languages)?;
            let config = state.config.lock().unwrap().clone();
            state.engine.prepare(config, Some((voices, languages)))?;
            Ok(Value::Bool(true))
        }
        "cancel_prepare" => Ok(Value::Bool(state.engine.cancel_prepare())),
        "voice_cancel" => Ok(Value::Bool(state.voice_job.cancel())),
        "show_overlay" => Ok(Value::Bool(overlay::handle_show(window.app_handle(), &state, &args)?)),
        "game_mode" => overlay::handle_game_mode(window.app_handle(), &state),
        "position_overlays" => overlay::handle_position(window.app_handle(), &state, &args),
        "reset_game_layout" => overlay::handle_reset_game_layout(window.app_handle(), &state),
        "save_overlay_positions" => overlay::handle_save_positions(window.app_handle(), &state),
        "close_overlays" => overlay::handle_close_overlays(window.app_handle(), &state),
        "finish_position" => overlay::handle_finish_position(window.app_handle(), &state),
        "overlay_state" => overlay::handle_state(&state, &args),
        "drag_overlay" => overlay::handle_drag(&window).map(Value::Bool),
        "voice_download" => {
            let id = arg_str(&args, 0);
            if id.trim().is_empty() || voices::find_entry(&state.app_root, id.trim()).is_none() {
                return Err("Voix inconnue.".into());
            }
            let id = id.trim();
            if voices::is_installed(&state.data_dir, id) {
                state.set_tts_voice(&format!("piper:{id}"))?;
                return Ok(Value::Bool(true));
            }
            Ok(Value::Bool(state.voice_job.start(id)?))
        }
        "voice_remove" => {
            let id = arg_str(&args, 0);
            let id = id.trim();
            if voices::find_entry(&state.app_root, id).is_none() {
                return Err("Voix inconnue.".into());
            }
            state.voice_job.remove(id)?;
            let selected = state.config.lock().unwrap().get("tts_voice").and_then(Value::as_str) == Some(&format!("piper:{id}"));
            if selected {
                state.speaker.stop();
                let snapshot = {
                    let mut config = state.config.lock().unwrap();
                    config.insert("tts_voice".into(), json!(""));
                    config.clone()
                };
                save_config(&state.data_dir, &snapshot)?;
                state.revision.fetch_add(1, Ordering::SeqCst);
            }
            Ok(state.voice_payload())
        }
        "probe_report" => {
            if cfg!(debug_assertions) {
                if let Ok(path) = std::env::var("VOXORA_RS_PROBE") {
                    let _ = fs::write(path, arg_str(&args, 0));
                }
                let _ = window.close();
            }
            Ok(Value::Bool(true))
        }
        _ => Ok(Value::Null),
    }
}

/// Development probe: only compiled in debug builds, never embedded in a release binary.
#[cfg(debug_assertions)]
fn maybe_probe(app: &tauri::App) {
    if std::env::var("VOXORA_RS_PROBE").is_err() {
        return;
    }
    let handle = app.handle().clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(2500));
        if let Some(window) = handle.get_webview_window("main") {
            let custom = std::env::var("VOXORA_RS_PROBE_SCRIPT")
                .ok()
                .and_then(|path| std::fs::read_to_string(path).ok());
            let script = match custom {
                Some(script) => script,
                None => include_str!("probe.js").to_string(),
            };
            let _ = window.eval(&script);
        }
    });
}

fn open_overlays_after_start(state: &AppState, window: &tauri::WebviewWindow, config: &Map<String, Value>) -> Result<(), String> {
    if config.get("game_overlay_auto").and_then(Value::as_bool).unwrap_or(false) && state.engine.any_active() {
        overlay::ensure_layout(state, false);
        if let Err(error) = overlay::open_game_overlays(window.app_handle(), state) {
            journal::error(&state.data_dir, &format!("Ouverture des panneaux · {error}"));
        }
    }
    Ok(())
}

/// Development engine selftests: only compiled in debug builds, never in release binaries.
#[cfg(debug_assertions)]
fn selftest(state: &AppState, args: &[Value]) -> Result<Value, String> {
    let op = arg_str(args, 0);
    let wav_samples = |bytes: &[u8]| -> Result<(Vec<f32>, u32, usize), String> {
        let parsed = audio::parse_wav(bytes)?;
        let channels = parsed.channels.max(1) as usize;
        let mut mono = Vec::with_capacity(parsed.data.len() / (2 * channels));
        for frame in parsed.data.chunks(2 * channels) {
            if frame.len() < 2 {
                break;
            }
            mono.push(i16::from_le_bytes([frame[0], frame[1]]) as f32 / 32768.0);
        }
        let audio16 = audio::resample(&mono, parsed.rate, 16000);
        Ok((audio16, parsed.rate, parsed.channels as usize))
    };
    match op.as_str() {
        "translate" => {
            let translated = state.engine.debug_translate(&arg_str(args, 1), &arg_str(args, 2), &arg_str(args, 3))?;
            Ok(json!({"translated": translated}))
        }
        "piper_whisper" => {
            let wav = state.speaker.debug_piper(&arg_str(args, 1), &arg_str(args, 2))?;
            let (samples, rate, channels) = wav_samples(&wav)?;
            let language = arg_str(args, 5);
            let language = if language.is_empty() { None } else { Some(language.as_str()) };
            let transcript = state.engine.debug_transcribe(&arg_str(args, 3), &arg_str(args, 4), &samples, language)?;
            Ok(json!({"wav_bytes": wav.len(), "rate": rate, "channels": channels, "samples": samples.len(), "transcript": transcript}))
        }
        "transcribe" => {
            let bytes = fs::read(arg_str(args, 1)).map_err(|error| format!("WAV illisible : {error}"))?;
            let (samples, rate, channels) = wav_samples(&bytes)?;
            let language = arg_str(args, 4);
            let language = if language.is_empty() { None } else { Some(language.as_str()) };
            let transcript = state.engine.debug_transcribe(&arg_str(args, 2), &arg_str(args, 3), &samples, language)?;
            Ok(json!({"rate": rate, "channels": channels, "samples": samples.len(), "transcript": transcript}))
        }
        _ => Err("Test inconnu.".into()),
    }
}

fn test_tts(state: &AppState) -> Result<Value, String> {
    let config = state.config.lock().unwrap().clone();
    let entries = tts::tts_voice_entries(&state.windows_voices, &state.data_dir);
    if entries.is_empty() {
        return Ok(Value::Bool(false));
    }
    let voice = config.get("tts_voice").and_then(Value::as_str).unwrap_or("").to_string();
    let target = config.get("target").and_then(Value::as_str).unwrap_or("Français");
    let mut language = code_for_label(target);
    if language == "auto" {
        language = "fr";
    }
    let rate = config.get("tts_rate").and_then(Value::as_f64).unwrap_or(0.0);
    let volume = config.get("tts_volume").and_then(Value::as_f64).unwrap_or(100.0);
    *state.last_speech_error.lock().unwrap() = None;
    state.speaker.clear_error();
    state.speaker.stop();
    Ok(Value::Bool(state.speaker.speak(tts::test_sample(language), &voice, language, rate, volume)))
}

fn copy_text(state: &AppState, args: &[Value]) -> Result<Value, String> {
    let text: String = arg_str(args, 0).chars().take(4000).collect();
    if text.trim().is_empty() {
        return Ok(Value::Bool(false));
    }
    journal::copy_text(&text)?;
    journal::add(&state.data_dir, "Ligne copiée dans le presse-papiers", "INFO");
    Ok(Value::Bool(true))
}

fn copy_diagnostic(state: &AppState) -> Result<Value, String> {
    let config = state.config.lock().unwrap().clone();
    let text = state.diagnostic(&config);
    match journal::copy_text(&text) {
        Ok(()) => {
            journal::add(&state.data_dir, "Diagnostic copié dans le presse-papiers", "INFO");
            Ok(json!({"ok": true}))
        }
        Err(error) => {
            journal::error(&state.data_dir, &format!("Copie du diagnostic impossible · {error}"));
            Ok(json!({"ok": false, "text": text}))
        }
    }
}

/// Show a native Save dialog on the window main thread (COM STA).
fn pick_save_path(window: &tauri::WebviewWindow, default_name: &str, txt_only: bool) -> Result<Option<PathBuf>, String> {
    let (tx, rx) = std::sync::mpsc::channel();
    let file_name = default_name.to_string();
    window
        .run_on_main_thread(move || {
            let dialog = rfd::FileDialog::new().set_file_name(&file_name);
            let dialog = if txt_only {
                dialog.add_filter("Text", &["txt"])
            } else {
                dialog.add_filter("JSON", &["json"]).add_filter("Text", &["txt"])
            };
            let _ = tx.send(dialog.save_file());
        })
        .map_err(|error| format!("Boîte de dialogue indisponible : {error}"))?;
    rx.recv().map_err(|error| format!("Boîte de dialogue indisponible : {error}"))
}

fn save_diagnostic(state: &AppState, window: &tauri::WebviewWindow) -> Result<Value, String> {
    let config = state.config.lock().unwrap().clone();
    let text = state.diagnostic(&config);
    let default_name = format!("Voxora-diagnostic-{}.txt", chrono::Local::now().format("%Y-%m-%d"));
    let Some(path) = pick_save_path(window, &default_name, true)? else {
        return Ok(Value::Bool(false));
    };
    fs::write(&path, format!("{text}\n")).map_err(|error| format!("Enregistrement du rapport impossible : {error}"))?;
    journal::add(&state.data_dir, &format!("Rapport enregistré · {}", path.to_string_lossy()), "INFO");
    Ok(Value::Bool(true))
}

fn export_history(state: &AppState, window: &tauri::WebviewWindow, args: &[Value]) -> Result<Value, String> {
    let channel = arg_str(args, 0);
    if !["discord", "microphone", "all"].contains(&channel.as_str()) {
        return Ok(Value::Bool(false));
    }
    let fmt = if arg_str(args, 1).eq_ignore_ascii_case("txt") { "txt" } else { "json" };
    let default_name = format!("Voxora-{}.{fmt}", if channel == "all" { "session" } else { channel.as_str() });
    let Some(path) = pick_save_path(window, &default_name, fmt == "txt")? else {
        return Ok(Value::Bool(false));
    };
    let records = if channel == "all" { state.engine.all_history() } else { state.engine.history(&channel) };
    let content = if fmt == "txt" {
        if channel == "all" {
            records
                .iter()
                .map(|row| {
                    let time = row.get("time").and_then(Value::as_str).unwrap_or("");
                    let label = if row.get("channel").and_then(Value::as_str).unwrap_or("discord") == "discord" { "Discord" } else { "Micro" };
                    let original = row.get("original").and_then(Value::as_str).unwrap_or("");
                    let translation = row.get("translation").and_then(Value::as_str).unwrap_or("");
                    format!("[{time}] {label}\n{original}\n→ {translation}")
                })
                .collect::<Vec<_>>()
                .join("\n\n")
        } else {
            records
                .iter()
                .map(|row| {
                    let time = row.get("time").and_then(Value::as_str).unwrap_or("");
                    let original = row.get("original").and_then(Value::as_str).unwrap_or("");
                    let translation = row.get("translation").and_then(Value::as_str).unwrap_or("");
                    format!("[{time}] {original}\n→ {translation}")
                })
                .collect::<Vec<_>>()
                .join("\n\n")
        }
    } else {
        serde_json::to_string_pretty(&Value::Array(records)).map_err(|error| error.to_string())?
    };
    fs::write(&path, content).map_err(|error| format!("Export impossible : {error}"))?;
    journal::add(&state.data_dir, &format!("Export · {channel} · {}", path.to_string_lossy()), "INFO");
    Ok(Value::Bool(true))
}

fn update_restart(state: &AppState, window: &tauri::WebviewWindow) -> Result<Value, String> {
    let Some(installer) = state.updates.take_restart_installer() else {
        return Ok(Value::Bool(false));
    };
    if !os_is_windows() {
        return Err("La mise à jour est disponible sous Windows uniquement.".into());
    }
    let config = state.config.lock().unwrap().clone();
    let language = interface_code(&config);
    let _ = save_config(&state.data_dir, &config);
    let install_root = state.app_root.parent().map(|p| p.to_path_buf()).unwrap_or_else(|| state.app_root.clone());
    journal::add(
        &state.data_dir,
        &format!("Mise à jour prête · lancement de l’installateur {}", installer.display()),
        "INFO",
    );
    let mut command = std::process::Command::new(&installer);
    command
        .arg("--update")
        .arg("--silent")
        .arg("--app-root")
        .arg(&state.app_root)
        .arg("--install-root")
        .arg(&install_root)
        .arg("--data-dir")
        .arg(&state.data_dir)
        .arg("--language")
        .arg(language)
        .arg("--wait-pid")
        .arg(std::process::id().to_string())
        .current_dir(std::env::temp_dir());
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x00000008 | 0x00000200);
    }
    if let Err(error) = command.spawn() {
        return Err(format!("Lancement de l’installateur impossible : {error}"));
    }
    overlay::close_all_windows(window.app_handle(), state);
    state.shutdown();
    let app_handle = window.app_handle().clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(260));
        app_handle.exit(0);
    });
    Ok(Value::Bool(true))
}

fn uninstall_start(state: &AppState, window: &tauri::WebviewWindow, args: &[Value]) -> Result<Value, String> {
    let keep_data = args.first().and_then(Value::as_bool).unwrap_or(true);
    if !os_is_windows() {
        return Err("La désinstallation est disponible sous Windows uniquement.".into());
    }
    let helper = state.app_root.join("Uninstall.exe");
    let info = state.uninstall_info();
    if info.get("available").and_then(Value::as_bool) != Some(true) || !helper.is_file() {
        return Err("Désinstalleur introuvable. Téléchargez l’installateur complet.".into());
    }
    if state.updates.snapshot().get("running").and_then(Value::as_bool) == Some(true) {
        return Err("Attendez la fin de la mise à jour avant de désinstaller Voxora.".into());
    }
    if state.engine.busy() {
        return Err("Attendez la fin du téléchargement des modèles avant de désinstaller Voxora.".into());
    }
    if state.voice_job.job().running {
        return Err("Attendez la fin du téléchargement de la voix avant de désinstaller Voxora.".into());
    }
    let temp_dir = std::env::temp_dir();
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let temporary = temp_dir.join(format!("Voxora-uninstall-{}-{stamp}.exe", std::process::id()));
    fs::copy(&helper, &temporary).map_err(|error| format!("Copie du désinstalleur impossible : {error}"))?;
    let config = state.config.lock().unwrap().clone();
    let language = interface_code(&config);
    let install_root = state.app_root.parent().map(|p| p.to_path_buf()).unwrap_or_else(|| state.app_root.clone());
    let _ = save_config(&state.data_dir, &config);
    journal::add(
        &state.data_dir,
        &format!("Désinstallation demandée · réglages et modèles {}", if keep_data { "conservés" } else { "supprimés" }),
        "INFO",
    );
    let mut command = std::process::Command::new(&temporary);
    command
        .arg("--app-root")
        .arg(&state.app_root)
        .arg("--install-root")
        .arg(&install_root)
        .arg("--data-dir")
        .arg(&state.data_dir)
        .arg("--mode")
        .arg(if keep_data { "keep" } else { "purge" })
        .arg("--language")
        .arg(language)
        .arg("--wait-pid")
        .arg(std::process::id().to_string())
        .current_dir(&temp_dir);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x00000008 | 0x00000200);
    }
    if let Err(error) = command.spawn() {
        let _ = fs::remove_file(&temporary);
        return Err(format!("Lancement du désinstalleur impossible : {error}"));
    }
    overlay::close_all_windows(window.app_handle(), state);
    state.shutdown();
    let app_handle = window.app_handle().clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(220));
        app_handle.exit(0);
    });
    Ok(Value::Bool(true))
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![bridge])
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { .. } = event {
                let label = window.label().to_string();
                if overlay::channel_from_label(&label).is_some() {
                    if let Some(state) = window.app_handle().try_state::<AppState>() {
                        overlay::remember_on_close(window.app_handle(), &state, &label);
                        state.revision.fetch_add(1, Ordering::SeqCst);
                    }
                } else if label == "main" {
                    if let Some(state) = window.app_handle().try_state::<AppState>() {
                        overlay::close_all_windows(window.app_handle(), &state);
                        state.shutdown();
                    }
                }
            }
        })
        .setup(|app| {
            let app_root = find_app_root();
            let data_dir = resolve_data_dir(&app_root);
            app.manage(AppState::new(app_root, data_dir));
            tauri::WebviewWindowBuilder::new(app, "main", tauri::WebviewUrl::App("index.html".into()))
                .title("Voxora")
                .inner_size(1400.0, 900.0)
                .min_inner_size(1100.0, 720.0)
                .decorations(false)
                .build()?;
            #[cfg(debug_assertions)]
            maybe_probe(app);
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Voxora");
}
