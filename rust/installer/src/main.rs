#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Voxora setup / uninstaller.
//!
//! Setup executable: the release payload is a ZIP archive appended to this
//! executable with a `VOXORAR1` footer (u64 offset, u64 length, SHA-256).
//! Uninstaller: the same executable copied as `Uninstall.exe` in the install
//! folder. It accepts `--app-root`, `--install-root`, `--data-dir`, `--mode
//! keep|purge`, `--wait-pid`, `--silent`, `--language` and `--uninstall`.

use std::fs;
use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::{json, Value};
use sha2::{Digest, Sha256};

const MAGIC: &[u8; 8] = b"VOXORAR1";
const FOOTER_LEN: usize = 8 + 8 + 8 + 32;
const UNSET_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\VoxoraRust";
const SHORTCUT_NAME: &str = "Voxora (Rust).lnk";
const APP_EXE: &str = "voxora-desktop.exe";

#[derive(Clone)]
struct Options {
    app_root: Option<PathBuf>,
    install_root: Option<PathBuf>,
    data_dir: Option<PathBuf>,
    mode: Option<String>,
    language: String,
    wait_pid: Option<u32>,
    silent: bool,
    update: bool,
    no_launch: bool,
    uninstall: bool,
    no_shortcuts: bool,
    no_registry: bool,
    /// Test overrides: shortcut folder and HKCU uninstall subkey.
    shortcut_dir: Option<PathBuf>,
    registry_key: Option<String>,
    /// Shortcut paths read from INSTALLATION-INFO.txt before relocation.
    extra_shortcuts: Vec<String>,
    result: Option<PathBuf>,
    relocated: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            app_root: None,
            install_root: None,
            data_dir: None,
            mode: None,
            language: "en".into(),
            wait_pid: None,
            silent: false,
            update: false,
            no_launch: false,
            uninstall: false,
            no_shortcuts: false,
            no_registry: false,
            shortcut_dir: None,
            registry_key: None,
            extra_shortcuts: Vec::new(),
            result: None,
            relocated: false,
        }
    }
}

fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

fn message_box(text: &str, title: &str, flags: u32) -> i32 {
    use windows::Win32::UI::WindowsAndMessaging::{MessageBoxW, MESSAGEBOX_STYLE};
    let text = wide(text);
    let title = wide(title);
    unsafe {
        MessageBoxW(
            None,
            windows::core::PCWSTR(text.as_ptr()),
            windows::core::PCWSTR(title.as_ptr()),
            MESSAGEBOX_STYLE(flags),
        )
        .0
    }
}

fn msg(lang: &str, fr: &str, en: &str, de: &str, es: &str) -> String {
    match lang {
        "fr" => fr.to_string(),
        "de" => de.to_string(),
        "es" => es.to_string(),
        _ => en.to_string(),
    }
}

fn wait_for_pid(pid: u32) {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{OpenProcess, WaitForSingleObject};
    if pid == 0 {
        return;
    }
    const SYNCHRONIZE: u32 = 0x0010_0000;
    unsafe {
        if let Ok(handle) = OpenProcess(
            windows::Win32::System::Threading::PROCESS_ACCESS_RIGHTS(SYNCHRONIZE),
            false,
            pid,
        ) {
            for _ in 0..180 {
                if WaitForSingleObject(handle, 1000).0 == 0 {
                    break;
                }
            }
            let _ = CloseHandle(handle);
        }
    }
}

fn parse_args() -> Result<Options, String> {
    let mut options = Options::default();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut index = 0usize;
    while index < args.len() {
        let flag = args[index].as_str();
        let mut value = || -> Result<String, String> {
            index += 1;
            args.get(index).cloned().ok_or_else(|| format!("Missing value for {flag}"))
        };
        match flag {
            "--app-root" | "--install-dir" => options.app_root = Some(PathBuf::from(value()?)),
            "--install-root" => options.install_root = Some(PathBuf::from(value()?)),
            "--data-dir" => options.data_dir = Some(PathBuf::from(value()?)),
            "--mode" => options.mode = Some(value()?),
            "--language" => options.language = value()?,
            "--wait-pid" => {
                options.wait_pid = Some(value()?.parse::<u32>().map_err(|_| "Invalid PID.".to_string())?)
            }
            "--result" => options.result = Some(PathBuf::from(value()?)),
            "--silent" => options.silent = true,
            "--update" => options.update = true,
            "--no-launch" => options.no_launch = true,
            "--uninstall" => options.uninstall = true,
            "--no-shortcuts" => options.no_shortcuts = true,
            "--no-registry" => options.no_registry = true,
            "--shortcut-dir" => options.shortcut_dir = Some(PathBuf::from(value()?)),
            "--registry-key" => options.registry_key = Some(value()?),
            "--shortcut" => options.extra_shortcuts.push(value()?),
            "--relocated" => options.relocated = true,
            _ => {}
        }
        index += 1;
    }
    Ok(options)
}

fn local_app_data() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir())
}

fn default_install_dir() -> PathBuf {
    local_app_data().join("Programs").join("VoxoraRust")
}

fn default_data_dir() -> PathBuf {
    local_app_data().join("Voxora-rs")
}

fn write_result(options: &Options, ok: bool, error: &str, app_root: &Path) {
    if let Some(path) = &options.result {
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let payload = json!({
            "ok": ok,
            "error": error,
            "app_root": app_root.to_string_lossy(),
            "data_dir": options.data_dir.as_ref().map(|p| p.to_string_lossy().to_string()).unwrap_or_default()
        });
        let _ = fs::write(path, payload.to_string());
    }
}

fn shortcut_dirs(options: &Options) -> Vec<PathBuf> {
    if let Some(dir) = &options.shortcut_dir {
        return vec![dir.clone()];
    }
    use windows::Win32::System::Com::CoTaskMemFree;
    use windows::Win32::UI::Shell::{SHGetKnownFolderPath, FOLDERID_Desktop, FOLDERID_Programs, KF_FLAG_DEFAULT};
    let mut dirs = Vec::new();
    for id in [&FOLDERID_Desktop, &FOLDERID_Programs] {
        unsafe {
            if let Ok(path) = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None) {
                let text = path.to_string().unwrap_or_default();
                CoTaskMemFree(Some(path.0 as *const core::ffi::c_void));
                if !text.trim().is_empty() {
                    dirs.push(PathBuf::from(text));
                }
            }
        }
    }
    dirs
}

/// Create the Start Menu and desktop shortcuts with the Windows shell COM API.
fn create_shortcuts(options: &Options, target: &Path, exe: &Path) -> Vec<String> {
    if options.no_shortcuts {
        return Vec::new();
    }
    use windows::core::{Interface, HSTRING};
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoUninitialize, IPersistFile, CLSCTX_INPROC_SERVER,
        COINIT_APARTMENTTHREADED,
    };
    use windows::Win32::UI::Shell::{IShellLinkW, ShellLink};
    let mut created = Vec::new();
    let exe_text = exe.to_string_lossy().to_string();
    let work_text = target.to_string_lossy().to_string();
    unsafe {
        let initialized = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
        for dir in shortcut_dirs(options) {
            let _ = fs::create_dir_all(&dir);
            let path = dir.join(SHORTCUT_NAME);
            let Ok(link): Result<IShellLinkW, _> = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER) else {
                continue;
            };
            let saved = (|| -> windows::core::Result<()> {
                link.SetPath(&HSTRING::from(exe_text.as_str()))?;
                link.SetWorkingDirectory(&HSTRING::from(work_text.as_str()))?;
                link.SetIconLocation(&HSTRING::from(exe_text.as_str()), 0)?;
                link.SetDescription(&HSTRING::from("Voxora"))?;
                let persist: IPersistFile = link.cast()?;
                persist.Save(&HSTRING::from(path.to_string_lossy().as_ref()), true)?;
                Ok(())
            })();
            if saved.is_ok() && path.is_file() {
                created.push(path.to_string_lossy().to_string());
            }
        }
        if initialized {
            CoUninitialize();
        }
    }
    created
}

fn remove_shortcuts(paths: &[String]) {
    for path in paths {
        let _ = fs::remove_file(path);
    }
}

fn registry_subkey(options: &Options, previous: Option<&Value>) -> String {
    if let Some(key) = &options.registry_key {
        return key.clone();
    }
    if let Some(info) = previous {
        if let Some(key) = info.get("registry_key").and_then(Value::as_str) {
            return key.to_string();
        }
    }
    UNSET_KEY.to_string()
}

fn reg_set_string(hkey: windows::Win32::System::Registry::HKEY, name: &str, value: &str) {
    use windows::Win32::System::Registry::{RegSetValueExW, REG_SZ};
    let name_w = wide(name);
    let data = wide(value);
    let bytes = unsafe { std::slice::from_raw_parts(data.as_ptr() as *const u8, data.len() * 2) };
    unsafe {
        let _ = RegSetValueExW(hkey, windows::core::PCWSTR(name_w.as_ptr()), None, REG_SZ, Some(bytes));
    }
}

fn reg_set_dword(hkey: windows::Win32::System::Registry::HKEY, name: &str, value: u32) {
    use windows::Win32::System::Registry::{RegSetValueExW, REG_DWORD};
    let name_w = wide(name);
    let bytes = value.to_le_bytes();
    unsafe {
        let _ = RegSetValueExW(hkey, windows::core::PCWSTR(name_w.as_ptr()), None, REG_DWORD, Some(&bytes));
    }
}

/// Write the Windows "Apps and features" uninstall entry under HKCU.
fn register_uninstall(options: &Options, target: &Path, exe: &Path, uninstaller: &Path, subkey: &str) {
    if options.no_registry || subkey.is_empty() {
        return;
    }
    use windows::Win32::System::Registry::{
        RegCloseKey, RegCreateKeyExW, HKEY, HKEY_CURRENT_USER, KEY_WRITE, REG_OPTION_NON_VOLATILE,
    };
    let subkey_w = wide(subkey);
    let mut hkey = HKEY::default();
    let status = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            windows::core::PCWSTR(subkey_w.as_ptr()),
            None,
            None,
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            None,
            &mut hkey,
            None,
        )
    };
    if status.0 != 0 {
        return;
    }
    reg_set_string(hkey, "DisplayName", "Voxora (Rust)");
    reg_set_string(hkey, "DisplayVersion", env!("CARGO_PKG_VERSION"));
    reg_set_string(hkey, "Publisher", "SaruTeki");
    reg_set_string(hkey, "InstallLocation", &target.to_string_lossy());
    reg_set_string(hkey, "DisplayIcon", &format!("{},0", exe.to_string_lossy()));
    reg_set_string(hkey, "UninstallString", &format!("\"{}\"", uninstaller.to_string_lossy()));
    reg_set_string(hkey, "QuietUninstallString", &format!("\"{}\" --silent", uninstaller.to_string_lossy()));
    reg_set_dword(hkey, "NoModify", 1);
    reg_set_dword(hkey, "NoRepair", 1);
    unsafe {
        let _ = RegCloseKey(hkey);
    }
}

fn remove_registry(options: &Options, subkey: &str) {
    if options.no_registry {
        return;
    }
    use windows::Win32::System::Registry::{RegDeleteTreeW, HKEY_CURRENT_USER};
    let subkey_w = wide(subkey);
    unsafe {
        let _ = RegDeleteTreeW(HKEY_CURRENT_USER, windows::core::PCWSTR(subkey_w.as_ptr()));
    }
}

fn copy_tree(from: &Path, to: &Path, lang: &str) -> Result<(), String> {
    fs::create_dir_all(to).map_err(|error| {
        msg(
            lang,
            &format!("Création du dossier impossible : {error}"),
            &format!("Cannot create folder: {error}"),
            &format!("Ordner kann nicht erstellt werden: {error}"),
            &format!("No se puede crear la carpeta: {error}"),
        )
    })?;
    for entry in fs::read_dir(from).map_err(|error| {
        msg(
            lang,
            &format!("Lecture du dossier impossible : {error}"),
            &format!("Cannot read folder: {error}"),
            &format!("Ordner kann nicht gelesen werden: {error}"),
            &format!("No se puede leer la carpeta: {error}"),
        )
    })? {
        let entry = entry.map_err(|error| error.to_string())?;
        let source = entry.path();
        let target = to.join(entry.file_name());
        let kind = entry.file_type().map_err(|error| error.to_string())?;
        if kind.is_dir() {
            copy_tree(&source, &target, lang)?;
        } else {
            let source_text = source.display().to_string();
            fs::copy(&source, &target).map_err(|error| {
                msg(
                    lang,
                    &format!("Copie impossible ({source_text}): {error}"),
                    &format!("Cannot copy ({source_text}): {error}"),
                    &format!("Kopieren nicht möglich ({source_text}): {error}"),
                    &format!("No se puede copiar ({source_text}): {error}"),
                )
            })?;
        }
    }
    Ok(())
}

fn remove_tree(path: &Path) {
    for attempt in 0..8 {
        if !path.exists() {
            return;
        }
        if fs::remove_dir_all(path).is_ok() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(150 + attempt * 100));
    }
    let _ = fs::remove_dir_all(path);
}

fn extract_payload(executable: &[u8], staging: &Path, lang: &str) -> Result<PathBuf, String> {
    if executable.len() < FOOTER_LEN {
        return Err(msg(
            lang,
            "Installateur incomplet : chargez la dernière version complète.",
            "Incomplete installer: download the latest full version.",
            "Unvollständiges Installationsprogramm: Laden Sie die neueste vollständige Version herunter.",
            "Instalador incompleto: descarga la última versión completa.",
        ));
    }
    let footer = &executable[executable.len() - FOOTER_LEN..];
    if &footer[..8] != MAGIC {
        return Err(msg(
            lang,
            "Installateur incomplet : paquet intégré introuvable.",
            "Incomplete installer: built-in package not found.",
            "Unvollständiges Installationsprogramm: Integriertes Paket nicht gefunden.",
            "Instalador incompleto: no se encuentra el paquete integrado.",
        ));
    }
    let offset = u64::from_le_bytes(footer[8..16].try_into().unwrap()) as usize;
    let length = u64::from_le_bytes(footer[16..24].try_into().unwrap()) as usize;
    let expected = &footer[24..56];
    if offset.checked_add(length).map(|end| end + FOOTER_LEN != executable.len()).unwrap_or(true) {
        return Err(msg(
            lang,
            "Installateur incomplet : paquet intégré invalide.",
            "Incomplete installer: invalid built-in package.",
            "Unvollständiges Installationsprogramm: Ungültiges integriertes Paket.",
            "Instalador incompleto: paquete integrado no válido.",
        ));
    }
    let payload = &executable[offset..offset + length];
    let digest = Sha256::digest(payload);
    if digest.as_slice() != expected {
        return Err(msg(
            lang,
            "Installateur endommagé : la somme de contrôle du paquet est différente.",
            "Damaged installer: the package checksum does not match.",
            "Beschädigtes Installationsprogramm: Die Prüfsumme des Pakets stimmt nicht überein.",
            "Instalador dañado: la suma de verificación del paquete no coincide.",
        ));
    }
    fs::create_dir_all(staging).map_err(|error| error.to_string())?;
    let mut archive = zip::ZipArchive::new(Cursor::new(payload)).map_err(|error| {
        msg(
            lang,
            &format!("Paquet intégré illisible : {error}"),
            &format!("Cannot read built-in package: {error}"),
            &format!("Integriertes Paket nicht lesbar: {error}"),
            &format!("No se puede leer el paquete integrado: {error}"),
        )
    })?;
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index).map_err(|error| error.to_string())?;
        let Some(name) = entry.enclosed_name().map(|path| path.to_path_buf()) else {
            return Err(msg(
                lang,
                "Paquet intégré invalide (chemin interdit).",
                "Invalid built-in package (forbidden path).",
                "Ungültiges integriertes Paket (unzulässiger Pfad).",
                "Paquete integrado no válido (ruta prohibida).",
            ));
        };
        if name.as_os_str().is_empty() {
            continue;
        }
        let target = staging.join(&name);
        if entry.is_dir() {
            fs::create_dir_all(&target).map_err(|error| error.to_string())?;
            continue;
        }
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }
        let mut file = fs::File::create(&target).map_err(|error| error.to_string())?;
        std::io::copy(&mut entry, &mut file).map_err(|error| {
            msg(
                lang,
                &format!("Extraction impossible : {error}"),
                &format!("Extraction failed: {error}"),
                &format!("Extrahieren fehlgeschlagen: {error}"),
                &format!("Error de extracción: {error}"),
            )
        })?;
    }
    let root = staging.join("Voxora");
    if !root.join(APP_EXE).is_file() {
        return Err(msg(
            lang,
            "Paquet intégré incomplet : voxora-desktop.exe absent.",
            "Incomplete built-in package: voxora-desktop.exe is missing.",
            "Unvollständiges integriertes Paket: voxora-desktop.exe fehlt.",
            "Paquete integrado incompleto: falta voxora-desktop.exe.",
        ));
    }
    Ok(root)
}

fn install(options: &Options) -> Result<PathBuf, String> {
    let target = options.app_root.clone().unwrap_or_else(default_install_dir);
    let data_dir = options
        .data_dir
        .clone()
        .or_else(|| locate_info(&target).and_then(|info| path_from_info(&info, "data_dir")))
        .unwrap_or_else(default_data_dir);
    let install_root = options
        .install_root
        .clone()
        .or_else(|| target.parent().map(|p| p.to_path_buf()))
        .unwrap_or_else(|| target.clone());
    if let Some(pid) = options.wait_pid {
        wait_for_pid(pid);
    }
    let exe_path = std::env::current_exe().map_err(|error| error.to_string())?;
    let executable = fs::read(&exe_path).map_err(|error| {
        msg(
            &options.language,
            &format!("Lecture de l’installateur impossible : {error}"),
            &format!("Cannot read the installer: {error}"),
            &format!("Das Installationsprogramm kann nicht gelesen werden: {error}"),
            &format!("No se puede leer el instalador: {error}"),
        )
    })?;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let staging = std::env::temp_dir().join(format!("voxora-rs-install-{}-{stamp}", std::process::id()));
    let extraction = extract_payload(&executable, &staging, &options.language);
    let payload_root = match extraction {
        Ok(root) => root,
        Err(error) => {
            remove_tree(&staging);
            return Err(error);
        }
    };
    // Stop the previous version if its process is still closing (update).
    if let Some(pid) = options.wait_pid {
        wait_for_pid(pid);
    }
    // Updates keep the shortcuts created by the initial install; they are not
    // recreated on the desktop (the target path does not change).
    let previous_info = locate_info(&target);
    let previous_shortcuts = if options.update {
        previous_info.as_ref().map(info_shortcuts).unwrap_or_default()
    } else {
        Vec::new()
    };
    // Copy the new version next to the target first, so a failed copy (disk
    // full, network drive) leaves the current installation untouched.
    let target_name = target
        .file_name()
        .ok_or_else(|| {
            msg(
                &options.language,
                "Dossier d’installation invalide.",
                "Invalid installation folder.",
                "Ungültiger Installationsordner.",
                "Carpeta de instalación no válida.",
            )
        })?
        .to_string_lossy()
        .to_string();
    let new_dir = target.with_file_name(format!("{target_name}.new-{stamp}"));
    if new_dir.exists() {
        remove_tree(&new_dir);
    }
    if let Err(error) = copy_tree(&payload_root, &new_dir, &options.language) {
        remove_tree(&staging);
        remove_tree(&new_dir);
        return Err(error);
    }
    if target.exists() {
        remove_tree(&target);
    }
    if target.exists() {
        remove_tree(&staging);
        remove_tree(&new_dir);
        return Err(msg(
            &options.language,
            "Impossible de remplacer l’installation. Fermez Voxora puis réessayez.",
            "Cannot replace the installation. Close Voxora and try again.",
            "Die Installation kann nicht ersetzt werden. Schließen Sie Voxora und versuchen Sie es erneut.",
            "No se puede reemplazar la instalación. Cierra Voxora e inténtalo de nuevo.",
        ));
    }
    if let Err(error) = fs::rename(&new_dir, &target) {
        remove_tree(&staging);
        if target.exists() {
            remove_tree(&new_dir);
        } else {
            let _ = fs::rename(&new_dir, &target);
        }
        return Err(msg(
            &options.language,
            &format!("Impossible d’activer la nouvelle installation : {error}"),
            &format!("Cannot activate the new installation: {error}"),
            &format!("Die neue Installation kann nicht aktiviert werden: {error}"),
            &format!("No se puede activar la nueva instalación: {error}"),
        ));
    }
    let result = (|| -> Result<Vec<String>, String> {
        let app_exe = target.join(APP_EXE);
        let uninstaller = target.join("Uninstall.exe");
        if !uninstaller.is_file() {
            return Err(msg(
                &options.language,
                "Paquet incomplet : Uninstall.exe absent.",
                "Incomplete package: Uninstall.exe is missing.",
                "Unvollständiges Paket: Uninstall.exe fehlt.",
                "Paquete incompleto: falta Uninstall.exe.",
            ));
        }
        let shortcuts = if options.update {
            previous_shortcuts.clone()
        } else {
            create_shortcuts(options, &target, &app_exe)
        };
        // Refresh the Windows Apps entry on updates too, so DisplayVersion
        // follows the installed version.
        let registry_key = if options.no_registry { String::new() } else { registry_subkey(options, previous_info.as_ref()) };
        register_uninstall(options, &target, &app_exe, &uninstaller, &registry_key);
        let info = json!({
            "version": env!("CARGO_PKG_VERSION"),
            "app_root": target.to_string_lossy(),
            "install_root": install_root.to_string_lossy(),
            "data_dir": data_dir.to_string_lossy(),
            "shortcuts": shortcuts,
            "registry_key": registry_key
        });
        fs::write(target.join("INSTALLATION-INFO.txt"), info.to_string()).map_err(|error| {
            msg(
                &options.language,
                &format!("Écriture des informations d’installation impossible : {error}"),
                &format!("Cannot write installation information: {error}"),
                &format!("Installationsinformationen können nicht geschrieben werden: {error}"),
                &format!("No se puede escribir la información de instalación: {error}"),
            )
        })?;
        Ok(shortcuts)
    })();
    remove_tree(&staging);
    if let Err(error) = result {
        return Err(error);
    }
    // The setup launched by the in-app updater runs from <data>/updates: remove
    // that downloaded copy after exit so updates do not pile up on disk.
    if let Ok(exe) = std::env::current_exe() {
        if path_inside(&exe, &data_dir.join("updates")) {
            schedule_delete(&exe);
        }
    }
    if !options.no_launch {
        let app_exe = target.join(APP_EXE);
        let mut command = Command::new(&app_exe);
        command.current_dir(&target);
        command.env("VOXORA_DATA_DIR", &data_dir);
        let _ = command.spawn();
    }
    if !options.silent && !options.update {
        let text = msg(
            &options.language,
            "Voxora est installé.",
            "Voxora is installed.",
            "Voxora wurde installiert.",
            "Voxora se ha instalado.",
        );
        message_box(&text, "Voxora", 0x40);
    }
    Ok(target)
}

fn locate_info(exe_dir: &Path) -> Option<Value> {
    let text = fs::read_to_string(exe_dir.join("INSTALLATION-INFO.txt")).ok()?;
    serde_json::from_str(&text).ok()
}

fn path_from_info(info: &Value, key: &str) -> Option<PathBuf> {
    info.get(key)
        .and_then(Value::as_str)
        .filter(|value| !value.trim().is_empty())
        .map(PathBuf::from)
}

fn info_shortcuts(info: &Value) -> Vec<String> {
    info.get("shortcuts")
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(|v| v.as_str().map(str::to_string)).collect())
        .unwrap_or_default()
}

fn spawn_relocated(options: &Options, target: &Path, data_dir: &Path, mode: &str, info: Option<&Value>) -> Result<(), String> {
    let source = std::env::current_exe().map_err(|error| error.to_string())?;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let temporary = std::env::temp_dir().join(format!("Voxora-uninstall-{}-{stamp}.exe", std::process::id()));
    fs::copy(&source, &temporary).map_err(|error| {
        msg(
            &options.language,
            &format!("Copie du désinstalleur impossible : {error}"),
            &format!("Cannot copy the uninstaller: {error}"),
            &format!("Das Deinstallationsprogramm kann nicht kopiert werden: {error}"),
            &format!("No se puede copiar el desinstalador: {error}"),
        )
    })?;
    let mut command = Command::new(&temporary);
    command
        .arg("--uninstall")
        .arg("--app-root")
        .arg(target)
        .arg("--data-dir")
        .arg(data_dir)
        .arg("--mode")
        .arg(mode)
        .arg("--language")
        .arg(&options.language)
        .arg("--relocated");
    if options.silent {
        command.arg("--silent");
    }
    if let Some(pid) = options.wait_pid {
        command.arg("--wait-pid").arg(pid.to_string());
    }
    if let Some(result) = &options.result {
        command.arg("--result").arg(result);
    }
    if options.no_shortcuts {
        command.arg("--no-shortcuts");
    }
    if options.no_registry {
        command.arg("--no-registry");
    }
    if let Some(dir) = &options.shortcut_dir {
        command.arg("--shortcut-dir").arg(dir);
    }
    if let Some(key) = &options.registry_key {
        command.arg("--registry-key").arg(key);
    } else if let Some(key) = info
        .and_then(|value| value.get("registry_key").and_then(Value::as_str))
        .filter(|value| !value.is_empty())
    {
        command.arg("--registry-key").arg(key);
    }
    if let Some(info) = info {
        for shortcut in info_shortcuts(info) {
            command.arg("--shortcut").arg(shortcut);
        }
    }
    command.current_dir(std::env::temp_dir());
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0000_0008 | 0x0000_0200);
    }
    command.spawn().map_err(|error| {
        msg(
            &options.language,
            &format!("Lancement du désinstalleur impossible : {error}"),
            &format!("Cannot start the uninstaller: {error}"),
            &format!("Das Deinstallationsprogramm kann nicht gestartet werden: {error}"),
            &format!("No se puede iniciar el desinstalador: {error}"),
        )
    })?;
    Ok(())
}

fn path_inside(path: &Path, dir: &Path) -> bool {
    let clean = |value: &Path| {
        value
            .to_string_lossy()
            .trim_start_matches(r"\\?\")
            .replace('/', "\\")
            .to_ascii_lowercase()
    };
    let path = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let dir = fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
    clean(&path).starts_with(&format!("{}\\", clean(&dir)))
}

/// Delete `path` after the current process exits (retries while the file is locked).
fn schedule_delete(path: &Path) {
    let temp = std::env::temp_dir();
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let script_path = temp.join(format!("voxora-cleanup-{}-{stamp}.cmd", std::process::id()));
    let target = path.to_string_lossy().replace('"', "");
    let script = format!(
        "@echo off\r\nset /a tries=0\r\n:loop\r\nif not exist \"{target}\" goto done\r\ndel /F /Q \"{target}\" >NUL 2>NUL\r\nset /a tries+=1\r\nif %tries% lss 20 goto retry\r\ngoto done\r\n:retry\r\nping -n 2 127.0.0.1 >NUL\r\ngoto loop\r\n:done\r\ndel /F /Q \"%~f0\" >NUL 2>NUL\r\n"
    );
    if fs::write(&script_path, script).is_err() {
        return;
    }
    let mut command = Command::new("cmd.exe");
    command
        .args(["/C", &script_path.to_string_lossy()])
        .current_dir(&temp)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    if command.spawn().is_err() {
        let _ = fs::remove_file(&script_path);
    }
}

fn uninstall(options: &Options) -> Result<(), String> {
    let info = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.to_path_buf()))
        .and_then(|dir| locate_info(&dir));
    let target = options
        .app_root
        .clone()
        .or_else(|| info.as_ref().and_then(|value| path_from_info(value, "app_root")))
        .ok_or_else(|| {
            msg(
                &options.language,
                "Désinstallation impossible : dossier d’installation introuvable.",
                "Cannot uninstall: installation folder not found.",
                "Deinstallation nicht möglich: Installationsordner nicht gefunden.",
                "No se puede desinstalar: no se encuentra la carpeta de instalación.",
            )
        })?;
    let data_dir = options
        .data_dir
        .clone()
        .or_else(|| info.as_ref().and_then(|value| path_from_info(value, "data_dir")))
        .unwrap_or_else(default_data_dir);
    let mode = match options.mode.as_deref() {
        Some("purge") => "purge".to_string(),
        Some("keep") => "keep".to_string(),
        _ => {
            if options.silent {
                "keep".to_string()
            } else {
                let text = msg(
                    &options.language,
                    "Conserver vos réglages et modèles ?\n\nOui : conserver\nNon : tout supprimer\nAnnuler : arrêter",
                    "Keep your settings and models?\n\nYes: keep\nNo: delete everything\nCancel: stop",
                    "Einstellungen und Modelle behalten?\n\nJa: behalten\nNein: alles löschen\nAbbrechen: stoppen",
                    "¿Conservar ajustes y modelos?\n\nSí: conservar\nNo: borrar todo\nCancelar: detener",
                );
                let answer = message_box(&text, "Voxora", 0x03 | 0x40);
                if answer == 2 {
                    return Ok(());
                }
                if answer == 7 { "purge".to_string() } else { "keep".to_string() }
            }
        }
    };
    // When Windows starts Uninstall.exe from the install folder, relocate the
    // process to %TEMP% so the install folder can be deleted completely.
    let exe = std::env::current_exe().map_err(|error| error.to_string())?;
    let current = fs::canonicalize(&exe).unwrap_or(exe.clone());
    let target_canonical = fs::canonicalize(&target).unwrap_or(target.clone());
    let inside = current
        .to_string_lossy()
        .to_ascii_lowercase()
        .starts_with(&format!("{}\\", target_canonical.to_string_lossy().to_ascii_lowercase()));
    if inside && !options.relocated {
        return spawn_relocated(options, &target, &data_dir, &mode, info.as_ref());
    }
    if let Some(pid) = options.wait_pid {
        wait_for_pid(pid);
    }
    let mut shortcuts = info.as_ref().map(info_shortcuts).unwrap_or_default();
    shortcuts.extend(options.extra_shortcuts.iter().cloned());
    if shortcuts.is_empty() && !options.no_shortcuts {
        if let Some(dir) = &options.shortcut_dir {
            shortcuts.push(dir.join(SHORTCUT_NAME).to_string_lossy().to_string());
        } else {
            if let Ok(profile) = std::env::var("USERPROFILE") {
                shortcuts.push(PathBuf::from(&profile).join("Desktop").join(SHORTCUT_NAME).to_string_lossy().to_string());
            }
            if let Ok(appdata) = std::env::var("APPDATA") {
                shortcuts.push(
                    PathBuf::from(&appdata)
                        .join("Microsoft")
                        .join("Windows")
                        .join("Start Menu")
                        .join("Programs")
                        .join(SHORTCUT_NAME)
                        .to_string_lossy()
                        .to_string(),
                );
            }
        }
    }
    remove_shortcuts(&shortcuts);
    let registry_key = options
        .registry_key
        .clone()
        .or_else(|| {
            info.as_ref()
                .and_then(|value| value.get("registry_key").and_then(Value::as_str))
                .filter(|value| !value.is_empty())
                .map(str::to_string)
        })
        .unwrap_or_else(|| UNSET_KEY.to_string());
    remove_registry(options, &registry_key);
    remove_tree(&target);
    if target.exists() {
        return Err(msg(
            &options.language,
            "Impossible de supprimer complètement le dossier Voxora. Fermez Voxora puis réessayez.",
            "Cannot completely remove the Voxora folder. Close Voxora and try again.",
            "Der Ordner Voxora kann nicht vollständig entfernt werden. Schließen Sie Voxora und versuchen Sie es erneut.",
            "No se puede eliminar por completo la carpeta Voxora. Cierra Voxora e inténtalo de nuevo.",
        ));
    }
    if mode == "purge" {
        remove_tree(&data_dir);
    }
    if let Ok(exe) = std::env::current_exe() {
        if path_inside(&exe, &std::env::temp_dir()) {
            schedule_delete(&exe);
        }
    }
    if !options.silent && !options.relocated {
        let text = msg(
            &options.language,
            "Voxora est désinstallé.",
            "Voxora is uninstalled.",
            "Voxora wurde deinstalliert.",
            "Voxora se ha desinstalado.",
        );
        message_box(&text, "Voxora", 0x40);
    }
    Ok(())
}

fn run(mut options: Options) -> Result<(), String> {
    let exe_stem = std::env::current_exe()
        .ok()
        .and_then(|path| path.file_stem().and_then(|stem| stem.to_str()).map(|stem| stem.to_ascii_lowercase()))
        .unwrap_or_default();
    let uninstall_mode = options.uninstall || options.mode.is_some() || exe_stem == "uninstall";
    if uninstall_mode {
        if options.mode.is_none() && options.silent {
            options.mode = Some("keep".into());
        }
        if options.app_root.is_none() || options.data_dir.is_none() {
            let info = std::env::current_exe()
                .ok()
                .and_then(|exe| exe.parent().map(|dir| dir.to_path_buf()))
                .and_then(|dir| locate_info(&dir));
            if let Some(info) = &info {
                if options.app_root.is_none() {
                    options.app_root = path_from_info(info, "app_root");
                }
                if options.data_dir.is_none() {
                    options.data_dir = path_from_info(info, "data_dir");
                }
                if options.install_root.is_none() {
                    options.install_root = path_from_info(info, "install_root");
                }
            }
        }
        let target = options.app_root.clone().unwrap_or_else(default_install_dir);
        let result = uninstall(&options);
        match &result {
            Ok(()) => {
                write_result(&options, true, "", &target);
                Ok(())
            }
            Err(error) => {
                write_result(&options, false, error, &target);
                Err(error.clone())
            }
        }
    } else {
        let target = options.app_root.clone().unwrap_or_else(default_install_dir);
        let result = install(&options);
        match &result {
            Ok(target) => {
                write_result(&options, true, "", target);
                Ok(())
            }
            Err(error) => {
                write_result(&options, false, error, &target);
                Err(error.clone())
            }
        }
    }
}

fn main() {
    let options = parse_args().unwrap_or_default();
    let headless = options.silent || options.mode.is_some();
    let update_failure = options.update && !options.uninstall && !options.mode.is_some();
    match run(options.clone()) {
        Ok(()) => {}
        Err(error) => {
            if !headless || update_failure {
                let text = if update_failure {
                    msg(
                        &options.language,
                        &format!("Mise à jour impossible :\n{error}"),
                        &format!("Update failed:\n{error}"),
                        &format!("Aktualisierung fehlgeschlagen:\n{error}"),
                        &format!("Error de actualización:\n{error}"),
                    )
                } else {
                    msg(
                        &options.language,
                        &format!("Installation impossible :\n{error}"),
                        &format!("Installation failed:\n{error}"),
                        &format!("Installation fehlgeschlagen:\n{error}"),
                        &format!("Error de instalación:\n{error}"),
                    )
                };
                message_box(&text, "Voxora", 0x10);
            }
            let _ = std::io::stderr().write_all(error.as_bytes());
            std::process::exit(1);
        }
    }
}
