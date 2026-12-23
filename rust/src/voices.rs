//! Downloadable Piper voices: bundled catalogue, local installation checks,
//! background download with pause and removal.

use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use md5::{Digest, Md5};
use serde_json::{json, Value};

use crate::journal;
use crate::tts::VoiceEntry;

const DEFAULT_BASE_URL: &str = "https://huggingface.co/rhasspy/piper-voices/resolve/main/";

fn catalog_value(app_root: &Path) -> Value {
    let raw = fs::read_to_string(app_root.join("assets").join("piper_voices.json")).unwrap_or_default();
    serde_json::from_str(&raw).unwrap_or_else(|_| json!({"voices": []}))
}

pub fn base_url(app_root: &Path) -> String {
    catalog_value(app_root)
        .get("base_url")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .unwrap_or(DEFAULT_BASE_URL)
        .to_string()
}

pub fn entries(app_root: &Path) -> Vec<Value> {
    catalog_value(app_root)
        .get("voices")
        .and_then(Value::as_array)
        .map(|items| items.iter().filter(|item| item.get("id").and_then(Value::as_str).is_some()).cloned().collect())
        .unwrap_or_default()
}

pub fn find_entry(app_root: &Path, voice_id: &str) -> Option<Value> {
    entries(app_root).into_iter().find(|entry| entry.get("id").and_then(Value::as_str) == Some(voice_id))
}

pub fn storage_root(data_dir: &Path) -> PathBuf {
    data_dir.join("voices").join("piper")
}

fn voice_dir(data_dir: &Path, voice_id: &str) -> PathBuf {
    if voice_id.is_empty() || voice_id.contains('/') || voice_id.contains('\\') || voice_id.contains("..") {
        return storage_root(data_dir).join("_invalid");
    }
    storage_root(data_dir).join(voice_id)
}

fn file_path(data_dir: &Path, entry: &Value, file: &Value) -> Option<PathBuf> {
    let name = file.get("name").and_then(Value::as_str)?;
    if name.is_empty() || name.contains('/') || name.contains('\\') || name.contains("..") {
        return None;
    }
    let id = entry.get("id").and_then(Value::as_str)?;
    Some(voice_dir(data_dir, id).join(name))
}

fn entry_files(entry: &Value) -> &[Value] {
    entry.get("files").and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[])
}

fn md5_file(path: &Path) -> Result<String, String> {
    let mut file = fs::File::open(path).map_err(|error| error.to_string())?;
    let mut digest = Md5::new();
    let mut buffer = vec![0u8; 1024 * 1024];
    loop {
        let read = file.read(&mut buffer).map_err(|error| error.to_string())?;
        if read == 0 {
            break;
        }
        digest.update(&buffer[..read]);
    }
    let result = digest.finalize();
    Ok(result.iter().map(|byte| format!("{byte:02x}")).collect())
}

fn entry_installed(data_dir: &Path, entry: &Value) -> bool {
    let files = entry_files(entry);
    if files.is_empty() {
        return false;
    }
    for file in files {
        let Some(path) = file_path(data_dir, entry, file) else { return false };
        let expected = file.get("size").and_then(Value::as_u64).unwrap_or(0);
        let Ok(meta) = fs::metadata(&path) else { return false };
        if !meta.is_file() || meta.len() != expected {
            return false;
        }
    }
    true
}

// The catalogue lives in the application folder, not in the data folder. To keep
// TTS auto-selection and the voice page self-contained, the caller registers the
// application root once at startup.
static APP_ROOT: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

pub fn register_app_root(app_root: &Path) {
    let _ = APP_ROOT.set(app_root.to_path_buf());
}

fn app_root() -> PathBuf {
    APP_ROOT.get().cloned().unwrap_or_else(|| PathBuf::from("."))
}

/// Installed Piper voice IDs, in catalogue order.
pub fn installed_ids(data_dir: &Path) -> Vec<String> {
    let root = storage_root(data_dir);
    let Ok(read_dir) = fs::read_dir(&root) else { return Vec::new() };
    let folders: std::collections::HashSet<String> = read_dir
        .flatten()
        .filter(|item| item.path().is_dir())
        .filter_map(|item| item.file_name().to_str().map(str::to_string))
        .collect();
    if folders.is_empty() {
        return Vec::new();
    }
    entries(&app_root())
        .into_iter()
        .filter(|entry| {
            let id = entry.get("id").and_then(Value::as_str).unwrap_or("");
            folders.contains(id) && entry_installed(data_dir, entry)
        })
        .filter_map(|entry| entry.get("id").and_then(Value::as_str).map(str::to_string))
        .collect()
}

pub fn installed_entries(data_dir: &Path) -> Vec<Value> {
    let installed = installed_ids(data_dir);
    entries(&app_root())
        .into_iter()
        .filter(|entry| entry.get("id").and_then(Value::as_str).map(|id| installed.iter().any(|v| v == id)).unwrap_or(false))
        .collect()
}

fn voice_label(entry: &Value) -> String {
    let id = entry.get("id").and_then(Value::as_str).unwrap_or("");
    let raw_name = entry.get("name").and_then(Value::as_str).filter(|v| !v.is_empty()).unwrap_or(id);
    let name = raw_name.replace('_', " ");
    let name = name.trim();
    let name = if let Some(first) = name.chars().next() {
        format!("{}{}", first.to_uppercase(), &name[first.len_utf8()..])
    } else {
        String::new()
    };
    let language = entry
        .get("language_name")
        .and_then(Value::as_str)
        .filter(|v| !v.is_empty())
        .or_else(|| entry.get("language").and_then(Value::as_str))
        .unwrap_or("")
        .trim();
    let region = entry.get("region").and_then(Value::as_str).unwrap_or("").trim();
    let place = if !language.is_empty() && !region.is_empty() {
        format!("{language} ({region})")
    } else {
        language.to_string()
    };
    let quality = entry.get("quality").and_then(Value::as_str).unwrap_or("").replace("x_low", "x-low");
    [name, place, quality]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" · ")
}

pub fn installed_choices(data_dir: &Path) -> Vec<VoiceEntry> {
    installed_entries(data_dir)
        .into_iter()
        .map(|entry| {
            let id = entry.get("id").and_then(Value::as_str).unwrap_or("");
            VoiceEntry {
                name: format!("piper:{id}"),
                label: voice_label(&entry),
                culture: entry.get("locale").and_then(Value::as_str).unwrap_or("").replace('_', "-"),
                engine: "piper".into(),
                kind: "piper".into(),
                language: entry.get("language").and_then(Value::as_str).unwrap_or("").to_string(),
                quality: entry.get("quality").and_then(Value::as_str).unwrap_or("").to_string(),
            }
        })
        .collect()
}

fn quality_rank(quality: &str) -> u8 {
    match quality {
        "medium" => 0,
        "high" => 1,
        "low" => 2,
        "x_low" => 3,
        _ => 9,
    }
}

pub fn preferred_piper_for_language(language: &str) -> Option<String> {
    let language = language.to_lowercase();
    let language = language.split('-').next().unwrap_or("");
    if language.is_empty() || language == "auto" {
        return None;
    }
    let data_dir = current_data_dir()?;
    let mut candidates: Vec<Value> = installed_entries(&data_dir)
        .into_iter()
        .filter(|entry| entry.get("language").and_then(Value::as_str) == Some(language))
        .collect();
    candidates.sort_by_key(|entry| {
        (
            quality_rank(entry.get("quality").and_then(Value::as_str).unwrap_or("")),
            entry.get("name").and_then(Value::as_str).unwrap_or("").to_string(),
        )
    });
    candidates.first().and_then(|entry| entry.get("id").and_then(Value::as_str).map(str::to_string))
}

// Data directory registered at startup for auto-selection helpers that only get a language.
static DATA_DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

pub fn register_data_dir(data_dir: &Path) {
    let _ = DATA_DIR.set(data_dir.to_path_buf());
}

fn current_data_dir() -> Option<PathBuf> {
    DATA_DIR.get().cloned()
}

pub fn catalog_state(data_dir: &Path) -> Vec<Value> {
    let installed: std::collections::HashSet<String> = installed_ids(data_dir).into_iter().collect();
    entries(&app_root())
        .into_iter()
        .map(|entry| {
            let id = entry.get("id").and_then(Value::as_str).unwrap_or("").to_string();
            let size: u64 = entry_files(&entry)
                .iter()
                .filter_map(|file| file.get("size").and_then(Value::as_u64))
                .sum();
            json!({
                "id": id,
                "name": entry.get("name").and_then(Value::as_str).unwrap_or(""),
                "label": voice_label(&entry),
                "language": entry.get("language").and_then(Value::as_str).unwrap_or(""),
                "locale": entry.get("locale").and_then(Value::as_str).unwrap_or(""),
                "region": entry.get("region").and_then(Value::as_str).unwrap_or(""),
                "language_name": entry.get("language_name").and_then(Value::as_str).unwrap_or(""),
                "quality": entry.get("quality").and_then(Value::as_str).unwrap_or(""),
                "speakers": entry.get("speakers").and_then(Value::as_u64).unwrap_or(1),
                "size": size,
                "installed": installed.contains(&id)
            })
        })
        .collect()
}

pub fn is_installed(data_dir: &Path, voice_id: &str) -> bool {
    find_entry(&app_root(), voice_id).map(|entry| entry_installed(data_dir, &entry)).unwrap_or(false)
}

pub fn remove(data_dir: &Path, voice_id: &str) -> Result<(), String> {
    if find_entry(&app_root(), voice_id).is_none() {
        return Err("Voix inconnue.".into());
    }
    let folder = voice_dir(data_dir, voice_id);
    if folder.exists() {
        fs::remove_dir_all(&folder).map_err(|error| error.to_string())?;
    }
    Ok(())
}

fn download_voice_files(app_root: &Path, data_dir: &Path, voice_id: &str, cancel: &AtomicBool, progress: &dyn Fn(u64, u64)) -> Result<(), String> {
    let entry = find_entry(app_root, voice_id).ok_or_else(|| "Voix inconnue.".to_string())?;
    if entry_installed(data_dir, &entry) {
        return Ok(());
    }
    let folder = voice_dir(data_dir, voice_id);
    fs::create_dir_all(&folder).map_err(|error| error.to_string())?;
    let files = entry_files(&entry).to_vec();
    if files.is_empty() {
        return Err("Voix sans fichier à télécharger.".into());
    }
    let total: u64 = files.iter().filter_map(|file| file.get("size").and_then(Value::as_u64)).sum();
    let base = base_url(app_root);
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(20))
        .timeout_read(Duration::from_secs(60))
        .timeout_write(Duration::from_secs(30))
        .build();
    let mut base_done = 0u64;
    for file in &files {
        if cancel.load(Ordering::SeqCst) {
            return Err("cancel".into());
        }
        let target = file_path(data_dir, &entry, file).ok_or_else(|| "Nom de fichier de voix invalide.".to_string())?;
        let expected_size = file.get("size").and_then(Value::as_u64).unwrap_or(0);
        let expected_md5 = file.get("md5").and_then(Value::as_str).unwrap_or("").to_lowercase();
        if target.is_file() {
            let size_ok = fs::metadata(&target).map(|meta| meta.len() == expected_size).unwrap_or(false);
            if size_ok && (expected_md5.is_empty() || md5_file(&target).ok().as_deref() == Some(expected_md5.as_str())) {
                base_done += expected_size;
                progress(base_done.min(total), total);
                continue;
            }
            let _ = fs::remove_file(&target);
        }
        let relative = file.get("path").and_then(Value::as_str).unwrap_or("");
        let url = format!("{base}{relative}");
        let part = target.with_file_name(format!(
            "{}.part",
            target.file_name().and_then(|name| name.to_str()).unwrap_or("voice")
        ));
        let mut resume_from = fs::metadata(&part).map(|meta| meta.len()).unwrap_or(0);
        let mut request = agent.get(&url).set("User-Agent", "Voxora-Rust-Prototype");
        if resume_from > 0 {
            request = request.set("Range", &format!("bytes={resume_from}-"));
        }
        let response = request.call().map_err(|error| format!("Téléchargement impossible : {error}"))?;
        let status = response.status();
        if status != 200 && status != 206 {
            return Err(format!("Téléchargement impossible : HTTP {status}"));
        }
        if status == 200 {
            resume_from = 0;
        }
        let file_total = response
            .header("Content-Length")
            .and_then(|value| value.parse::<u64>().ok())
            .map(|length| length + resume_from)
            .unwrap_or(expected_size);
        let mut reader = response.into_reader();
        let mut output = if resume_from > 0 {
            fs::OpenOptions::new().append(true).open(&part).map_err(|error| error.to_string())?
        } else {
            fs::File::create(&part).map_err(|error| error.to_string())?
        };
        let mut buffer = vec![0u8; 256 * 1024];
        let mut done = resume_from;
        loop {
            if cancel.load(Ordering::SeqCst) {
                drop(output);
                return Err("cancel".into());
            }
            let read = match reader.read(&mut buffer) {
                Ok(read) => read,
                Err(error) => {
                    drop(output);
                    return Err(format!("Téléchargement interrompu : {error}"));
                }
            };
            if read == 0 {
                break;
            }
            output.write_all(&buffer[..read]).map_err(|error| error.to_string())?;
            done += read as u64;
            progress((base_done + done).min(total), total);
        }
        drop(output);
        let part_size = fs::metadata(&part).map(|meta| meta.len()).unwrap_or(0);
        if expected_size > 0 && part_size != expected_size && file_total != part_size {
            return Err("Téléchargement incomplet.".into());
        }
        fs::rename(&part, &target).map_err(|error| error.to_string())?;
        if !expected_md5.is_empty() && md5_file(&target).ok().as_deref() != Some(expected_md5.as_str()) {
            let _ = fs::remove_file(&target);
            return Err("Téléchargement de la voix altéré. Recommencez.".into());
        }
        base_done += expected_size;
        progress(base_done.min(total), total);
    }
    if !entry_installed(data_dir, &entry) {
        return Err("Fichiers de voix incomplets.".into());
    }
    Ok(())
}

#[derive(Clone, Debug, Default)]
pub struct VoiceJob {
    pub running: bool,
    pub cancelling: bool,
    pub voice: String,
    pub done: u64,
    pub total: u64,
    pub status: String,
    pub error: String,
    pub finished: bool,
    pub installed: bool,
    pub seq: u64,
}

impl VoiceJob {
    pub fn to_value(&self) -> Value {
        json!({
            "running": self.running, "cancelling": self.cancelling, "voice": self.voice,
            "done": self.done, "total": self.total, "status": self.status, "error": self.error,
            "finished": self.finished, "installed": self.installed, "seq": self.seq
        })
    }
}

pub struct VoiceManager {
    data_dir: PathBuf,
    app_root: PathBuf,
    job: Arc<Mutex<VoiceJob>>,
    cancel: Arc<AtomicBool>,
    worker: Mutex<Option<std::thread::JoinHandle<()>>>,
}

impl VoiceManager {
    pub fn new(data_dir: PathBuf, app_root: PathBuf) -> Self {
        register_app_root(&app_root);
        register_data_dir(&data_dir);
        Self {
            data_dir,
            app_root,
            job: Arc::new(Mutex::new(VoiceJob::default())),
            cancel: Arc::new(AtomicBool::new(false)),
            worker: Mutex::new(None),
        }
    }

    pub fn snapshot(&self) -> Value {
        self.job.lock().unwrap().to_value()
    }

    pub fn job(&self) -> VoiceJob {
        self.job.lock().unwrap().clone()
    }

    pub fn start(&self, voice_id: &str) -> Result<bool, String> {
        let voice_id = voice_id.trim().to_string();
        if find_entry(&self.app_root, &voice_id).is_none() {
            return Err("Voix inconnue.".into());
        }
        {
            let mut job = self.job.lock().unwrap();
            if job.running {
                if job.voice == voice_id {
                    return Ok(true);
                }
                return Err("Un téléchargement de voix est déjà en cours.".into());
            }
            let total: u64 = find_entry(&self.app_root, &voice_id)
                .map(|entry| entry_files(&entry).iter().filter_map(|file| file.get("size").and_then(Value::as_u64)).sum())
                .unwrap_or(0);
            self.cancel.store(false, Ordering::SeqCst);
            *job = VoiceJob {
                running: true,
                cancelling: false,
                voice: voice_id.clone(),
                done: 0,
                total,
                status: "Téléchargement de la voix…".into(),
                error: String::new(),
                finished: false,
                installed: false,
                seq: job.seq + 1,
            };
        }
        let data_dir = self.data_dir.clone();
        let app_root = self.app_root.clone();
        let cancel = self.cancel.clone();
        let job_ref = self.job.clone();
        let voice = voice_id.clone();
        let job_for_thread = job_ref.clone();
        let handle = std::thread::spawn(move || {
            let res = download_voice_files(&app_root, &data_dir, &voice, &cancel, &|done, total| {
                let mut job = job_for_thread.lock().unwrap();
                if job.voice == voice && job.running {
                    job.done = done;
                    if total > 0 {
                        job.total = total;
                    }
                }
            });
            let mut job = job_ref.lock().unwrap();
            match res {
                Ok(()) => {
                    let total_done = job.total.max(job.done);
                    job.running = false;
                    job.cancelling = false;
                    job.done = total_done;
                    job.total = total_done;
                    job.status = "Voix installée et sélectionnée.".into();
                    job.error.clear();
                    job.finished = true;
                    job.installed = true;
                    journal::add(&data_dir, &format!("Voix installée · {voice}"), "INFO");
                }
                Err(error) if error == "cancel" => {
                    job.running = false;
                    job.cancelling = false;
                    job.status = "Téléchargement de la voix en pause. Relancez pour reprendre.".into();
                    job.error.clear();
                    job.finished = false;
                    job.installed = false;
                    journal::add(&data_dir, &format!("Téléchargement de voix mis en pause · {voice}"), "AVERTISSEMENT");
                }
                Err(error) => {
                    journal::error(&data_dir, &format!("Voix · {voice} · {error}"));
                    job.running = false;
                    job.cancelling = false;
                    job.status = "Téléchargement de la voix impossible. Réessayez.".into();
                    job.error = error;
                    job.finished = false;
                    job.installed = false;
                }
            }
        });
        *self.worker.lock().unwrap() = Some(handle);
        journal::add(&self.data_dir, &format!("Voix · téléchargement {voice_id}"), "INFO");
        Ok(true)
    }

    pub fn cancel(&self) -> bool {
        let mut job = self.job.lock().unwrap();
        if job.running {
            job.cancelling = true;
            job.status = "Mise en pause du téléchargement de la voix…".into();
            self.cancel.store(true, Ordering::SeqCst);
            return true;
        }
        false
    }

    pub fn remove(&self, voice_id: &str) -> Result<(), String> {
        let voice_id = voice_id.trim();
        if find_entry(&self.app_root, voice_id).is_none() {
            return Err("Voix inconnue.".into());
        }
        {
            let job = self.job.lock().unwrap();
            if job.running && job.voice == voice_id {
                return Err("Attendez la fin ou mettez en pause le téléchargement.".into());
            }
        }
        remove(&self.data_dir, voice_id)?;
        let mut job = self.job.lock().unwrap();
        if job.voice == voice_id && !job.running {
            job.status.clear();
            job.error.clear();
            job.finished = false;
            job.installed = false;
            job.done = 0;
            job.total = 0;
        }
        journal::add(&self.data_dir, &format!("Voix supprimée · {voice_id}"), "INFO");
        Ok(())
    }

    pub fn shutdown(&self) {
        self.cancel.store(true, Ordering::SeqCst);
        // The download thread stops on its next read chunk. Do not block the window
        // close on a slow HTTP read; the process exit closes its .part file.
        let _ = self.worker.lock().unwrap().take();
    }
}

impl Drop for VoiceManager {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::SeqCst);
        let _ = self.worker.lock().unwrap().take();
    }
}
