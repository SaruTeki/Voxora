//! Installer-based update checks and downloads against GitHub releases
//! (SaruTeki/Voxora).
//!
//! A Rust release publishes `Voxora-<version>-Rust-Setup.exe` and a small
//! `Voxora-<version>-Rust-Update.json` manifest (`version`, `asset`, `sha256`).
//! The app checks the latest release, downloads the setup executable, verifies
//! its SHA-256 and then lets the setup replace the installed files after the app
//! exits. Older Python release archives are never downloaded.

use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::journal;

pub const RELEASES_URL: &str = "https://github.com/SaruTeki/Voxora/releases";
const API_LATEST: &str = "https://api.github.com/repos/SaruTeki/Voxora/releases/latest";

fn parse_version(value: &str) -> Option<(u64, u64, u64)> {
    let text = value.trim().trim_start_matches(['v', 'V']);
    let core = text.split(['-', '+']).next()?;
    let mut parts = core.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    let patch = parts.next()?.parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((major, minor, patch))
}

fn api_url() -> String {
    #[cfg(debug_assertions)]
    if let Ok(url) = std::env::var("VOXORA_UPDATE_API_URL") {
        if !url.trim().is_empty() {
            return url;
        }
    }
    API_LATEST.to_string()
}

fn trusted_asset_url(url: &str) -> bool {
    let github = url.starts_with("https://github.com/SaruTeki/Voxora/releases/download/")
        || url.starts_with("https://objects.githubusercontent.com/")
        || url.starts_with("https://release-assets.githubusercontent.com/");
    if github {
        return true;
    }
    #[cfg(debug_assertions)]
    {
        if url.starts_with("http://127.0.0.1:") || url.starts_with("http://localhost:") {
            return true;
        }
    }
    false
}

fn valid_sha256(value: &str) -> bool {
    value.len() == 64 && value.chars().all(|c| c.is_ascii_hexdigit())
}

fn asset_entries(data: &Value) -> Vec<(String, String, u64, String)> {
    data.get("assets")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| {
                    let name = item.get("name").and_then(Value::as_str)?.to_string();
                    let url = item.get("browser_download_url").and_then(Value::as_str)?.to_string();
                    let size = item.get("size").and_then(Value::as_u64).unwrap_or(0);
                    let digest = item
                        .get("digest")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .trim_start_matches("sha256:")
                        .to_ascii_lowercase();
                    Some((name, url, size, digest))
                })
                .collect()
        })
        .unwrap_or_default()
}

fn find_installer_asset(
    data: &Value,
    version: &str,
    expected: (u64, u64, u64),
) -> Option<(String, String, u64, String)> {
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(8))
        .timeout_read(Duration::from_secs(20))
        .build();
    let assets = asset_entries(data);
    for (name, url, _, _) in &assets {
        if !name.to_ascii_lowercase().ends_with("-rust-update.json") || !trusted_asset_url(url) {
            continue;
        }
        let body = match agent
            .get(url)
            .set("User-Agent", &format!("Voxora/{version}"))
            .call()
            .and_then(|response| response.into_string().map_err(ureq::Error::from))
        {
            Ok(body) => body,
            Err(_) => continue,
        };
        let manifest: Value = match serde_json::from_str(&body) {
            Ok(value) => value,
            Err(_) => continue,
        };
        let manifest_version = manifest.get("version").and_then(Value::as_str).unwrap_or("");
        if parse_version(manifest_version) != Some(expected) {
            continue;
        }
        let asset_name = manifest.get("asset").and_then(Value::as_str).unwrap_or("").to_string();
        let sha = manifest
            .get("sha256")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();
        if asset_name.is_empty() || !valid_sha256(&sha) {
            continue;
        }
        if let Some((_, asset_url, size, _)) = assets.iter().find(|(candidate, _, _, _)| candidate == &asset_name) {
            if trusted_asset_url(asset_url) {
                return Some((asset_name, asset_url.clone(), *size, sha));
            }
        }
    }
    // Fallback: installer asset with a GitHub API SHA-256 digest, when present.
    for (name, url, size, digest) in assets {
        if name.to_ascii_lowercase().ends_with("-rust-setup.exe") && valid_sha256(&digest) && trusted_asset_url(&url) {
            return Some((name, url, size, digest));
        }
    }
    None
}

pub struct UpdateManager {
    state: Arc<Mutex<Value>>,
    info: Arc<Mutex<Option<Value>>>,
    setup_path: Arc<Mutex<Option<PathBuf>>>,
    cancel: Arc<AtomicBool>,
    worker: Mutex<Option<std::thread::JoinHandle<()>>>,
    data_dir: PathBuf,
    app_root: PathBuf,
    version: String,
}

impl UpdateManager {
    pub fn new(data_dir: PathBuf, app_root: PathBuf, version: &str) -> Self {
        // A previous installer has already been applied (or failed); stale setups
        // in <data>/updates are never needed after a fresh start.
        let _ = fs::remove_dir_all(data_dir.join("updates"));
        Self {
            state: Arc::new(Mutex::new(Self::default_state(version))),
            info: Arc::new(Mutex::new(None)),
            setup_path: Arc::new(Mutex::new(None)),
            cancel: Arc::new(AtomicBool::new(false)),
            worker: Mutex::new(None),
            data_dir,
            app_root,
            version: version.to_string(),
        }
    }

    fn default_state(version: &str) -> Value {
        json!({
            "running": false, "phase": "idle", "status": "", "error": "", "error_code": "",
            "current": version, "latest": "", "available": false, "can_update": false,
            "requires_full_setup": false, "no_release": false, "checked": false, "notes": "",
            "release_url": RELEASES_URL, "done": 0, "total": 0
        })
    }

    pub fn snapshot(&self) -> Value {
        self.state.lock().unwrap().clone()
    }

    pub fn open_release_page(&self) -> Result<bool, String> {
        let url = {
            let state = self.state.lock().unwrap();
            state.get("release_url").and_then(Value::as_str).unwrap_or(RELEASES_URL).to_string()
        };
        let url = if url == RELEASES_URL || url.starts_with(&format!("{RELEASES_URL}/")) {
            url
        } else {
            RELEASES_URL.to_string()
        };
        journal::add(&self.data_dir, "Page des versions ouverte", "INFO");
        journal::open_url(&url)?;
        Ok(true)
    }

    fn check_result(version: &str) -> Value {
        let mut result = json!({
            "ok": false, "current": version, "latest": "", "available": false, "can_update": false,
            "requires_full_setup": false, "no_release": false, "notes": "", "release_url": RELEASES_URL,
            "error_code": "", "error": "", "asset_url": "", "asset_name": "", "asset_sha256": "",
            "asset_size": 0
        });
        let agent = ureq::AgentBuilder::new()
            .timeout_connect(Duration::from_secs(8))
            .timeout_read(Duration::from_secs(15))
            .build();
        let response = match agent
            .get(&api_url())
            .set("User-Agent", &format!("Voxora/{version}"))
            .set("Accept", "application/vnd.github+json")
            .call()
        {
            Ok(response) => response,
            Err(ureq::Error::Status(404, _)) => {
                result["ok"] = json!(true);
                result["latest"] = json!(version);
                result["no_release"] = json!(true);
                return result;
            }
            Err(ureq::Error::Status(code, response)) => {
                let code = if matches!(code, 403 | 429)
                    && response.header("X-RateLimit-Remaining") == Some("0")
                {
                    "rate_limit"
                } else {
                    "http"
                };
                result["error_code"] = json!(code);
                result["error"] = json!(format!("HTTP {code}"));
                return result;
            }
            Err(error) => {
                result["error_code"] = json!("network");
                result["error"] = json!(error.to_string());
                return result;
            }
        };
        let body = match response.into_string() {
            Ok(body) => body,
            Err(error) => {
                result["error_code"] = json!("invalid");
                result["error"] = json!(error.to_string());
                return result;
            }
        };
        let data: Value = match serde_json::from_str(&body) {
            Ok(value) => value,
            Err(_) => {
                result["error_code"] = json!("invalid");
                result["error"] = json!("Invalid GitHub response");
                return result;
            }
        };
        let Some(tag) = data.get("tag_name").and_then(Value::as_str) else {
            result["error_code"] = json!("invalid");
            result["error"] = json!("Invalid release version");
            return result;
        };
        let Some(latest_parts) = parse_version(tag) else {
            result["error_code"] = json!("invalid");
            result["error"] = json!("Invalid release version");
            return result;
        };
        let current_parts = parse_version(version).unwrap_or((0, 0, 0));
        let latest = format!("{}.{}.{}", latest_parts.0, latest_parts.1, latest_parts.2);
        let release_url = data
            .get("html_url")
            .and_then(Value::as_str)
            .filter(|url| *url == RELEASES_URL || url.starts_with(&format!("{RELEASES_URL}/")))
            .unwrap_or(RELEASES_URL);
        let notes: String = data
            .get("body")
            .and_then(Value::as_str)
            .unwrap_or("")
            .chars()
            .take(6000)
            .collect();
        result["ok"] = json!(true);
        result["latest"] = json!(latest);
        result["release_url"] = json!(release_url);
        result["notes"] = json!(notes);
        if latest_parts > current_parts {
            result["available"] = json!(true);
            result["requires_full_setup"] = json!(true);
            if let Some((name, url, size, sha)) = find_installer_asset(&data, version, latest_parts) {
                result["can_update"] = json!(true);
                result["requires_full_setup"] = json!(false);
                result["asset_name"] = json!(name);
                result["asset_url"] = json!(url);
                result["asset_sha256"] = json!(sha);
                result["asset_size"] = json!(size);
            }
        }
        result
    }

    pub fn check(&self) -> Result<bool, String> {
        {
            let mut state = self.state.lock().unwrap();
            if state.get("running").and_then(Value::as_bool) == Some(true) {
                return Ok(true);
            }
            state["running"] = json!(true);
            state["phase"] = json!("checking");
            state["status"] = json!("Recherche d’une mise à jour…");
            state["error"] = json!("");
            state["error_code"] = json!("");
            state["done"] = json!(0);
            state["total"] = json!(0);
            state["checked"] = json!(false);
            state["available"] = json!(false);
            state["can_update"] = json!(false);
            state["requires_full_setup"] = json!(false);
            state["no_release"] = json!(false);
        }
        let manager_state = self.state.clone();
        let data_dir = self.data_dir.clone();
        let version = self.version.clone();
        let info_holder = self.info.clone();
        let setup_holder = self.setup_path.clone();
        let handle = std::thread::spawn(move || {
            let result = Self::check_result(&version);
            let mut state = manager_state.lock().unwrap();
            let ok = result.get("ok").and_then(Value::as_bool).unwrap_or(false);
            let available = result.get("available").and_then(Value::as_bool).unwrap_or(false);
            state["running"] = json!(false);
            state["checked"] = json!(true);
            state["done"] = json!(0);
            state["total"] = json!(0);
            state["current"] = result.get("current").cloned().unwrap_or(json!(version));
            state["latest"] = result.get("latest").cloned().unwrap_or(json!(""));
            state["available"] = json!(available);
            state["can_update"] = result.get("can_update").cloned().unwrap_or(json!(false));
            state["requires_full_setup"] = result.get("requires_full_setup").cloned().unwrap_or(json!(false));
            state["no_release"] = result.get("no_release").cloned().unwrap_or(json!(false));
            state["notes"] = result.get("notes").cloned().unwrap_or(json!(""));
            state["release_url"] = result.get("release_url").cloned().unwrap_or(json!(RELEASES_URL));
            state["error"] = json!("");
            state["error_code"] = json!("");
            state["status"] = json!("");
            if !ok {
                let code = result.get("error_code").and_then(Value::as_str).unwrap_or("network").to_string();
                let error = result.get("error").and_then(Value::as_str).unwrap_or("").to_string();
                state["phase"] = json!("error");
                state["error_code"] = json!(code);
                state["error"] = json!(error);
                let detail = if error.is_empty() { code } else { error };
                journal::add(&data_dir, &format!("Recherche de mise à jour impossible · {detail}"), "INFO");
            } else if available {
                state["phase"] = json!("available");
                let latest = result.get("latest").and_then(Value::as_str).unwrap_or("");
                journal::add(&data_dir, &format!("Mise à jour disponible · Voxora {latest}"), "INFO");
            } else {
                state["phase"] = json!("idle");
                journal::add(&data_dir, &format!("Aucune mise à jour disponible · Voxora {version}"), "INFO");
            }
            *setup_holder.lock().unwrap() = None;
            // Publish the check result before releasing the state lock so update_install
            // never sees `available` before the matching `info` is stored.
            *info_holder.lock().unwrap() = Some(result);
            drop(state);
        });
        *self.worker.lock().unwrap() = Some(handle);
        Ok(true)
    }

    pub fn install(&self) -> Result<bool, String> {
        let running = self.state.lock().unwrap().get("running").and_then(Value::as_bool).unwrap_or(false);
        if running {
            return Ok(true);
        }
        let info = self.info.lock().unwrap().clone();
        let Some(info) = info else {
            return Err("Recherche d’abord une mise à jour disponible.".into());
        };
        if info.get("available").and_then(Value::as_bool) != Some(true) {
            return Err("Recherche d’abord une mise à jour disponible.".into());
        }
        if info.get("can_update").and_then(Value::as_bool) != Some(true) {
            return Err("Cette version se met à jour avec l’installateur complet. Ouvrez la page de la version.".into());
        }
        let url = info.get("asset_url").and_then(Value::as_str).unwrap_or("").to_string();
        let name = info.get("asset_name").and_then(Value::as_str).unwrap_or("").to_string();
        let sha = info.get("asset_sha256").and_then(Value::as_str).unwrap_or("").to_ascii_lowercase();
        let size = info.get("asset_size").and_then(Value::as_u64).unwrap_or(0);
        if url.is_empty() || name.is_empty() || !valid_sha256(&sha) || !trusted_asset_url(&url) {
            return Err("Le paquet de mise à jour est invalide.".into());
        }
        {
            let mut state = self.state.lock().unwrap();
            if state.get("running").and_then(Value::as_bool) == Some(true) {
                return Ok(true);
            }
            state["running"] = json!(true);
            state["phase"] = json!("downloading");
            state["status"] = json!("Téléchargement de la mise à jour…");
            state["error"] = json!("");
            state["error_code"] = json!("");
            state["done"] = json!(0);
            state["total"] = json!(size);
            state["available"] = json!(true);
            state["can_update"] = json!(true);
            state["checked"] = json!(true);
        }
        self.cancel.store(false, Ordering::SeqCst);
        *self.setup_path.lock().unwrap() = None;
        let state = self.state.clone();
        let setup_path = self.setup_path.clone();
        let cancel = self.cancel.clone();
        let data_dir = self.data_dir.clone();
        let _ = &self.app_root;
        let handle = std::thread::spawn(move || {
            let outcome = download_installer(&data_dir, &url, &name, &sha, size, &state, &cancel);
            let mut guard = state.lock().unwrap();
            match outcome {
                Ok((path, done)) => {
                    guard["running"] = json!(false);
                    guard["phase"] = json!("restart");
                    guard["status"] = json!("Mise à jour téléchargée. Redémarrage de Voxora…");
                    guard["error"] = json!("");
                    guard["error_code"] = json!("");
                    guard["done"] = json!(done);
                    guard["total"] = json!(done);
                    guard["available"] = json!(false);
                    guard["can_update"] = json!(false);
                    guard["requires_full_setup"] = json!(false);
                    guard["no_release"] = json!(false);
                    *setup_path.lock().unwrap() = Some(path);
                    journal::add(&data_dir, "Mise à jour téléchargée et vérifiée", "INFO");
                }
                Err(DownloadError::Cancelled) => {
                    guard["running"] = json!(false);
                    guard["phase"] = json!("idle");
                    guard["done"] = json!(0);
                    guard["total"] = json!(0);
                    guard["status"] = json!("Téléchargement de la mise à jour annulé.");
                    guard["error"] = json!("");
                    guard["error_code"] = json!("");
                }
                Err(DownloadError::Failed(message)) => {
                    guard["running"] = json!(false);
                    guard["phase"] = json!("error");
                    guard["status"] = json!("");
                    guard["error"] = json!(message.clone());
                    guard["error_code"] = json!("install");
                    guard["done"] = json!(0);
                    guard["total"] = json!(0);
                    journal::error(&data_dir, &format!("Mise à jour impossible · {message}"));
                }
            }
        });
        *self.worker.lock().unwrap() = Some(handle);
        Ok(true)
    }

    /// Take the verified installer path when the download is complete.
    pub fn take_restart_installer(&self) -> Option<PathBuf> {
        let phase = self.state.lock().unwrap().get("phase").and_then(Value::as_str).unwrap_or("").to_string();
        if phase != "restart" {
            return None;
        }
        let path = self.setup_path.lock().unwrap().take()?;
        if path.is_file() {
            Some(path)
        } else {
            None
        }
    }

    pub fn shutdown(&self) {
        self.cancel.store(true, Ordering::SeqCst);
        // Leave a pending network check/download to finish on its own; the process is closing.
        let _ = self.worker.lock().unwrap().take();
    }
}

enum DownloadError {
    Cancelled,
    Failed(String),
}

fn safe_name(name: &str) -> String {
    let base = Path::new(name)
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("Voxora-Rust-Setup.exe");
    let cleaned: String = base
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        .collect();
    if cleaned.to_ascii_lowercase().ends_with(".exe") && cleaned.len() > 4 {
        cleaned
    } else {
        "Voxora-Rust-Setup.exe".to_string()
    }
}

fn download_installer(
    data_dir: &Path,
    url: &str,
    name: &str,
    expected_sha: &str,
    expected_size: u64,
    state: &Arc<Mutex<Value>>,
    cancel: &Arc<AtomicBool>,
) -> Result<(PathBuf, u64), DownloadError> {
    let dir = data_dir.join("updates");
    fs::create_dir_all(&dir).map_err(|error| DownloadError::Failed(format!("Dossier de mise à jour indisponible : {error}")))?;
    let target = dir.join(safe_name(name));
    let partial = dir.join(format!("{}.part", safe_name(name)));
    let _ = fs::remove_file(&partial);
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(10))
        .timeout_read(Duration::from_secs(120))
        .build();
    let response = match agent
        .get(url)
        .set("User-Agent", "Voxora-Updater")
        .set("Accept", "application/octet-stream")
        .call()
    {
        Ok(response) => response,
        Err(ureq::Error::Status(code, _)) => return Err(DownloadError::Failed(format!("Téléchargement refusé (HTTP {code})."))),
        Err(error) => return Err(DownloadError::Failed(format!("Téléchargement impossible : {error}"))),
    };
    let total = response
        .header("Content-Length")
        .and_then(|value| value.parse::<u64>().ok())
        .filter(|value| *value > 0)
        .unwrap_or(expected_size);
    {
        let mut guard = state.lock().unwrap();
        guard["total"] = json!(total);
    }
    let mut reader = response.into_reader();
    let mut file = match fs::File::create(&partial) {
        Ok(file) => file,
        Err(error) => return Err(DownloadError::Failed(format!("Écriture du fichier impossible : {error}"))),
    };
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; 128 * 1024];
    let mut done: u64 = 0;
    let mut last_report: u64 = 0;
    loop {
        if cancel.load(Ordering::SeqCst) {
            drop(file);
            let _ = fs::remove_file(&partial);
            return Err(DownloadError::Cancelled);
        }
        let read = match reader.read(&mut buffer) {
            Ok(0) => break,
            Ok(count) => count,
            Err(error) => {
                drop(file);
                let _ = fs::remove_file(&partial);
                return Err(DownloadError::Failed(format!("Téléchargement interrompu : {error}")));
            }
        };
        if let Err(error) = file.write_all(&buffer[..read]) {
            drop(file);
            let _ = fs::remove_file(&partial);
            return Err(DownloadError::Failed(format!("Écriture du fichier impossible : {error}")));
        }
        hasher.update(&buffer[..read]);
        done += read as u64;
        if done - last_report >= 256 * 1024 || done == total {
            last_report = done;
            let mut guard = state.lock().unwrap();
            guard["done"] = json!(done);
            if total > 0 {
                guard["total"] = json!(total);
            }
        }
    }
    if let Err(error) = file.flush() {
        drop(file);
        let _ = fs::remove_file(&partial);
        return Err(DownloadError::Failed(format!("Écriture du fichier impossible : {error}")));
    }
    drop(file);
    if total > 0 && done != total {
        let _ = fs::remove_file(&partial);
        return Err(DownloadError::Failed("Téléchargement incomplet. Réessayez.".into()));
    }
    let digest = hasher.finalize();
    let actual: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
    if !actual.eq_ignore_ascii_case(expected_sha) {
        let _ = fs::remove_file(&partial);
        return Err(DownloadError::Failed("Le fichier téléchargé est corrompu (empreinte différente).".into()));
    }
    let is_exe = fs::File::open(&partial)
        .and_then(|mut file| {
            let mut magic = [0u8; 2];
            file.read_exact(&mut magic)?;
            Ok(magic == *b"MZ")
        })
        .unwrap_or(false);
    if !is_exe {
        let _ = fs::remove_file(&partial);
        return Err(DownloadError::Failed("Le fichier téléchargé n’est pas un installateur Windows.".into()));
    }
    let _ = fs::remove_file(&target);
    fs::rename(&partial, &target).map_err(|error| DownloadError::Failed(format!("Installation du fichier impossible : {error}")))?;
    Ok((target, done))
}
