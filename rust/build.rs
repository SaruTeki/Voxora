use std::fs;
use std::path::PathBuf;

/// Inline the existing Voxora HTML/CSS/JS into rust/web/index.html so Tauri can
/// embed it, and add the small shim that maps window.pywebview.api to the Rust bridge.
fn main() {
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let repo = manifest.parent().expect("rust/ must be inside the Voxora repository").to_path_buf();
    for file in ["dashboard.html", "dashboard.css", "dashboard.js", "setup.js", "models.js"] {
        let path = repo.join(file);
        println!("cargo:rerun-if-changed={}", path.display());
    }
    println!("cargo:rerun-if-changed=tauri_shim.js");
    let read = |name: &str| -> String {
        let path = repo.join(name);
        fs::read_to_string(&path).unwrap_or_else(|error| {
            panic!("cannot read {}: {error}", path.display());
        })
    };
    let html = read("dashboard.html")
        .replace("/*INLINE_CSS*/", &read("dashboard.css"))
        .replace("/*INLINE_JS*/", &format!("{}\n{}", include_str!("tauri_shim.js"), read("dashboard.js")))
        .replace("/*SETUP_JS*/", &read("setup.js"))
        .replace("/*MODELS_JS*/", &read("models.js"));
    let web = manifest.join("web");
    fs::create_dir_all(&web).unwrap();
    let output = web.join("index.html");
    if fs::read_to_string(&output).ok().as_deref() != Some(html.as_str()) {
        fs::write(&output, html).unwrap();
    }
    println!("cargo:rerun-if-changed=overlay.html");
    let overlay = fs::read_to_string(manifest.join("overlay.html")).unwrap_or_else(|error| {
        panic!("cannot read overlay.html: {error}");
    });
    let overlay_output = web.join("overlay.html");
    if fs::read_to_string(&overlay_output).ok().as_deref() != Some(overlay.as_str()) {
        fs::write(&overlay_output, overlay).unwrap();
    }

    // GNU toolchain: the C++ runtime of whisper.cpp lives in the local w64devkit.
    if cfg!(target_env = "gnu") && cfg!(target_os = "windows") {
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            let devkit = PathBuf::from(local).join("Programs").join("w64devkit").join("w64devkit");
            let gcc_lib = devkit.join("lib").join("gcc").join("x86_64-w64-mingw32");
            if let Ok(entries) = fs::read_dir(&gcc_lib) {
                for entry in entries.flatten() {
                    if entry.path().is_dir() {
                        println!("cargo:rustc-link-search=native={}", entry.path().display());
                    }
                }
            }
            // Do not add w64devkit/lib to the search path: its libmsvcrt.a would shadow the Rust
            // toolchain import library, and its _onexit wrapper recurses with Rust's atexit.
            // Link the needed archives directly, after the Rust sysroot libraries.
            // w64devkit's CRT compatibility objects overlap a few UCRT wrappers from the Rust
            // sysroot; keep the first definition so C++ can use its own runtime safely.
            println!("cargo:rustc-link-arg=-Wl,--allow-multiple-definition");
            for name in ["libmsvcrt.a", "libmingwex.a", "libwinpthread.a", "libkernel32.a"] {
                let archive = devkit.join("lib").join(name);
                if archive.is_file() {
                    println!("cargo:rustc-link-arg={}", archive.display());
                }
            }
        }
    }
    tauri_build::build()
}
