//! Local technical journal, diagnostic text, clipboard and Windows helpers.
//!
//! The journal stores technical events only: no audio, no subtitle text and no
//! conversation history. It stays on this PC, next to the settings.

#![cfg(target_os = "windows")]

use std::collections::HashMap;
use std::ffi::c_void;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use serde_json::{json, Map, Value};

const MAX_BYTES: u64 = 400_000;

fn recent_errors() -> &'static Mutex<HashMap<String, Instant>> {
    static ERRORS: OnceLock<Mutex<HashMap<String, Instant>>> = OnceLock::new();
    ERRORS.get_or_init(|| Mutex::new(HashMap::new()))
}

pub fn log_path(data_dir: &Path) -> PathBuf {
    data_dir.join("journal.log")
}

pub fn backup_path(data_dir: &Path) -> PathBuf {
    data_dir.join("journal.1.log")
}

fn clean(message: &str) -> String {
    let text = message.replace('\r', " ").replace('\n', " ");
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if text.is_empty() {
        "(sans message)".into()
    } else {
        text.chars().take(600).collect()
    }
}

pub fn add(data_dir: &Path, message: &str, level: &str) {
    let now = chrono::Local::now();
    let line = format!("{} {:<7} {}\n", now.format("%Y-%m-%d %H:%M:%S"), level, clean(message));
    let path = log_path(data_dir);
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(meta) = fs::metadata(&path) {
        if meta.len() > MAX_BYTES {
            let backup = backup_path(data_dir);
            let _ = fs::remove_file(&backup);
            let _ = fs::rename(&path, &backup);
        }
    }
    if let Ok(mut file) = fs::OpenOptions::new().create(true).append(true).open(&path) {
        let _ = file.write_all(line.as_bytes());
        let _ = file.flush();
    }
}

pub fn error(data_dir: &Path, message: &str) {
    let text = clean(message);
    let now = Instant::now();
    {
        let mut recent = recent_errors().lock().unwrap();
        if let Some(at) = recent.get(&text) {
            if now.duration_since(*at) < Duration::from_secs(10) {
                return;
            }
        }
        if recent.len() > 64 {
            recent.clear();
        }
        recent.insert(text.clone(), now);
    }
    add(data_dir, &text, "ERREUR");
}

pub fn last_error(data_dir: &Path) -> Option<String> {
    for path in [log_path(data_dir), backup_path(data_dir)] {
        let Ok(text) = fs::read_to_string(path) else { continue };
        for line in text.lines().rev() {
            let mut parts = line.splitn(3, ' ');
            let (Some(date), Some(time), Some(rest)) = (parts.next(), parts.next(), parts.next()) else { continue };
            if let Some(message) = rest.strip_prefix("ERREUR") {
                return Some(format!("{date} {time} · {}", message.trim()));
            }
        }
    }
    None
}

pub fn log_size(data_dir: &Path) -> u64 {
    [log_path(data_dir), backup_path(data_dir)]
        .iter()
        .filter_map(|path| fs::metadata(path).ok())
        .map(|meta| meta.len())
        .sum()
}

fn parse_entries(data_dir: &Path) -> Vec<Value> {
    let mut entries = Vec::new();
    for path in [backup_path(data_dir), log_path(data_dir)] {
        let Ok(text) = fs::read_to_string(path) else { continue };
        for line in text.lines() {
            let mut parts = line.splitn(3, ' ');
            let (Some(date), Some(time), Some(rest)) = (parts.next(), parts.next(), parts.next()) else { continue };
            let (level, message) = match rest.split_once(' ') {
                Some((level, message)) => (level, message.trim()),
                None => (rest, ""),
            };
            entries.push(json!({"date": date, "time": time, "level": level, "message": message}));
        }
    }
    entries
}

pub fn recent(data_dir: &Path, limit: usize) -> Vec<Value> {
    let mut entries = parse_entries(data_dir);
    let keep = limit.max(1);
    if entries.len() > keep {
        entries.drain(0..entries.len() - keep);
    }
    entries
}

pub fn clear(data_dir: &Path) -> bool {
    for path in [log_path(data_dir), backup_path(data_dir)] {
        if path.exists() {
            if fs::remove_file(&path).is_err() {
                return false;
            }
        }
    }
    add(data_dir, "Journal effacé · réglages et modèles conservés", "INFO");
    true
}

fn registry_string(name: &str) -> Option<String> {
    use windows::core::{HSTRING, PCWSTR};
    use windows::Win32::System::Registry::{RegGetValueW, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ};
    let subkey = HSTRING::from(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion");
    let value = HSTRING::from(name);
    let mut buffer = [0u16; 512];
    let mut size = (buffer.len() * 2) as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            PCWSTR(subkey.as_ptr()),
            PCWSTR(value.as_ptr()),
            RRF_RT_REG_SZ,
            None,
            Some(buffer.as_mut_ptr() as *mut std::ffi::c_void),
            Some(&mut size),
        )
    };
    if status.is_ok() {
        let len = (size as usize / 2).min(buffer.len());
        let text = String::from_utf16_lossy(&buffer[..len]);
        let text = text.trim_end_matches('\0').trim().to_string();
        if !text.is_empty() {
            return Some(text);
        }
    }
    None
}

pub fn windows_label() -> String {
    // GetVersion lies without a Windows 10/11 manifest, so read the real build from the registry.
    let build = registry_string("CurrentBuildNumber").and_then(|value| value.parse::<u32>().ok());
    let (major, minor, build) = match build {
        Some(build) => (10u32, 0u32, build),
        None => unsafe {
            let version = windows::Win32::System::SystemInformation::GetVersion();
            (version & 0xFF, (version >> 8) & 0xFF, (version >> 16) & 0xFFFF)
        },
    };
    let name = if build >= 22000 && major == 10 {
        "Windows 11".to_string()
    } else if major == 10 {
        "Windows 10".to_string()
    } else {
        format!("Windows {major}.{minor}")
    };
    format!("{name} · {major}.{minor}.{build} ({})", std::env::consts::ARCH)
}

fn display_adapters() -> Vec<String> {
    use windows::Win32::Graphics::Gdi::{EnumDisplayDevicesW, DISPLAY_DEVICEW, DISPLAY_DEVICE_ACTIVE};
    let mut names: Vec<String> = Vec::new();
    unsafe {
        for index in 0..16u32 {
            let mut device: DISPLAY_DEVICEW = std::mem::zeroed();
            device.cb = std::mem::size_of::<DISPLAY_DEVICEW>() as u32;
            if !EnumDisplayDevicesW(windows::core::PCWSTR::null(), index, &mut device, 0).as_bool() {
                break;
            }
            if (device.StateFlags & DISPLAY_DEVICE_ACTIVE).0 != 0 {
                let end = device.DeviceString.iter().position(|c| *c == 0).unwrap_or(device.DeviceString.len());
                let name = String::from_utf16_lossy(&device.DeviceString[..end]).trim().to_string();
                if !name.is_empty() && !names.contains(&name) {
                    names.push(name);
                }
            }
        }
    }
    names
}

/// Names of the active display adapters (for example the NVIDIA GPU).
pub fn gpu_names() -> Vec<String> {
    display_adapters()
}

pub fn gpu_info() -> Value {
    let cuda = crate::whisper::cuda_available();
    json!({"names": display_adapters(), "cuda": cuda})
}

pub fn gpu_label() -> String {
    let info = gpu_info();
    let names: Vec<String> = info
        .get("names")
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(|v| v.as_str().map(str::to_string)).collect())
        .unwrap_or_default();
    let hardware = if names.is_empty() { "Aucun GPU détecté".to_string() } else { names.join(", ") };
    let cuda = info.get("cuda").and_then(Value::as_bool).unwrap_or(false);
    format!("{hardware} · {}", if cuda { "CUDA disponible" } else { "CUDA absent" })
}

pub fn diagnostic(config: &Map<String, Value>, data_dir: &Path, version: &str) -> String {
    let discord_source = config.get("source").and_then(Value::as_str).unwrap_or("?");
    let discord_target = config.get("target").and_then(Value::as_str).unwrap_or("?");
    let mic_source = config.get("mic_source").and_then(Value::as_str).unwrap_or("?");
    let mic_target = config.get("mic_target").and_then(Value::as_str).unwrap_or("?");
    let device = if config.get("device").and_then(Value::as_str) == Some("cuda") { "CUDA" } else { "Processeur" };
    let last = last_error(data_dir).unwrap_or_else(|| "Aucune erreur enregistrée.".into());
    format!(
        "Voxora {version}\nWindows : {}\nGPU : {}\nModèle : {} · {device}\nLangues : Discord {discord_source} → {discord_target} · Micro {mic_source} → {mic_target}\nDernière erreur : {last}\nJournal : {}",
        windows_label(),
        gpu_label(),
        config.get("model").and_then(Value::as_str).unwrap_or("?"),
        log_path(data_dir).display()
    )
}

/// Copy Unicode text to the Windows clipboard (CF_UNICODETEXT).
pub fn copy_text(text: &str) -> Result<(), String> {
    use windows::Win32::Foundation::{GlobalFree, HANDLE};
    use windows::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData};
    use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};

    let normalized = text.replace("\r\n", "\n").replace('\n', "\r\n");
    let wide: Vec<u16> = normalized.encode_utf16().chain(std::iter::once(0)).collect();
    let bytes = wide.len() * 2;
    unsafe {
        let mut opened = false;
        for _ in 0..5 {
            if OpenClipboard(None).is_ok() {
                opened = true;
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        if !opened {
            return Err("Presse-papiers indisponible.".into());
        }
        let result: Result<(), String> = (|| {
            EmptyClipboard().map_err(|_| "Presse-papiers indisponible.".to_string())?;
            let memory = GlobalAlloc(GMEM_MOVEABLE, bytes).map_err(|_| "Mémoire insuffisante pour le presse-papiers.".to_string())?;
            let pointer = GlobalLock(memory);
            if pointer.is_null() {
                let _ = GlobalFree(Some(memory));
                return Err("Mémoire insuffisante pour le presse-papiers.".into());
            }
            std::ptr::copy_nonoverlapping(wide.as_ptr() as *const c_void, pointer, bytes);
            let _ = GlobalUnlock(memory);
            if SetClipboardData(13, Some(HANDLE(memory.0))).is_err() {
                let _ = GlobalFree(Some(memory));
                return Err("Presse-papiers indisponible.".into());
            }
            Ok(())
        })();
        let _ = CloseClipboard();
        result
    }
}

/// Open a local folder or file path in Explorer.
pub fn open_in_explorer(path: &Path) -> Result<(), String> {
    std::process::Command::new("explorer.exe")
        .arg(path)
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("Ouverture du dossier impossible : {error}"))
}

/// Open an HTTPS URL in the default browser.
pub fn open_url(url: &str) -> Result<(), String> {
    use windows::core::HSTRING;
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    let operation = HSTRING::from("open");
    let target = HSTRING::from(url);
    let result = unsafe {
        ShellExecuteW(None, &operation, &target, None, None, SW_SHOWNORMAL)
    };
    if result.0 as isize > 32 {
        Ok(())
    } else {
        Err("Ouverture du navigateur impossible.".into())
    }
}
