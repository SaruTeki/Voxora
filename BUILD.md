# Building Voxora 1.7.1 (Rust/Tauri)

Voxora 1.7.1 is a Rust/Tauri desktop application. It does not use a Python runtime. Python 3 is used only on the build machine by `rust/package.py` to assemble the Windows setup and the optional CUDA pack. The detailed French development notes are in [rust/README.md](rust/README.md).

## Requirements

- Windows 10/11 64-bit. Microsoft Edge WebView2 Runtime is needed to run the app (included with Windows 11 and recent Windows 10).
- Rust stable with the GNU toolchain `x86_64-pc-windows-gnu`.
- `w64devkit` 2.x in `%LOCALAPPDATA%\Programs\w64devkit\w64devkit` (GCC, binutils, CMake and Ninja are used to build the native engines).
- Python 3 only for `rust/package.py`.
- Optional: the eight NVIDIA CUDA DLLs in `rust/vendor/whisper-cuda` to rebuild the CUDA pack. This folder is ignored by Git and is not needed for a normal build; the published `Voxora-1.7.1-CUDA-Pack.zip` contains them.

The patched crates `rust/vendor/espeak-rs-sys`, `rust/vendor/piper-rs` and `rust/vendor/ct2rs-sys` are part of the repository. The CPU Whisper DLLs (`rust/vendor/whisper-cpu`), ONNX Runtime (`rust/vendor/ort/onnxruntime.dll`), Visual C++ runtime DLLs (`rust/vendor/vcredist`) and eSpeak NG data (`vendor/piper_tts/espeak-ng-data`) are also included for packaging.

## Build the application

The build wrapper prepares the local GNU tools and then runs Cargo from `rust/`:

```powershell
.\rust\build.ps1                  # debug build
.\rust\build.ps1 build --release  # release build
.\rust\target\debug\voxora-desktop.exe
```

From Git Bash, with the same tools on `PATH` and `CMAKE_GENERATOR=Ninja`:

```bash
export PATH="$HOME/.cargo/bin:$LOCALAPPDATA/Programs/rust-gnu-tools/bin:$PATH"
export CMAKE_GENERATOR=Ninja
cd rust && cargo build
```

`build.rs` inlines the shared interface files (`dashboard.html`, `dashboard.css`, `dashboard.js`, `setup.js`, `models.js`, `tauri_shim.js`) into `rust/web/index.html` and copies `overlay.html`. On Windows the path can exceed 260 characters: use a short drive such as `subst V: <folder>` and build from `V:/rust`.

## Build the installer and CUDA pack

```powershell
python .\rust\package.py              # builds release app and installer, then packages
python .\rust\package.py --skip-build # reassembles with existing release binaries
```

`rust/package.py` builds the release application and the `rust/installer` crate, stages the `Voxora/` payload (application, `WebView2Loader.dll`, `Uninstall.exe`, `assets/`, `whisper/` CPU DLLs, `onnxruntime.dll`, Visual C++ DLLs, `espeak-ng-data/`), compresses it as a ZIP and appends it to the installer executable with a `VOXORAR1` footer (payload offset, payload length, raw SHA-256). The installer verifies this hash and extracts the payload in place. The same script builds the optional CUDA pack from `rust/vendor/whisper-cuda`.

Outputs in `rust/dist/`:

- `Voxora-1.7.1-Rust-Setup.exe` — offline installer (about 31 MB).
- `Voxora-1.7.1-Rust-Update.json` — `{"version", "asset", "sha256"}` manifest for the in-app updater.
- `Voxora-1.7.1-Rust-SHA256.txt` — installer fingerprint.
- `Voxora-1.7.1-CUDA-Pack.zip` — NVIDIA CUDA DLLs for Whisper on GPU, downloaded on demand from `https://github.com/SaruTeki/Voxora/releases/download/v1.7.1/Voxora-1.7.1-CUDA-Pack.zip`.

Publish all four files (and the release notes) on the GitHub release. The in-app updater looks for `Voxora-<version>-Rust-Update.json` and the matching `-Rust-Setup.exe` asset.

## Installer and uninstaller

- Per-user install, no administrator rights. Default application folder: `%LOCALAPPDATA%\Programs\VoxoraRust`; default data folder: `%LOCALAPPDATA%\Voxora-rs`.
- Shortcuts **Voxora (Rust)** on the Desktop and in the Start menu; uninstall entry under `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\VoxoraRust`.
- The installer copies the new version to a temporary folder first, replaces the application folder, refreshes the installed-apps entry, keeps `INSTALLATION-INFO.txt` and launches the app. Updates keep existing shortcuts and data.
- The same executable copied as `Uninstall.exe` removes the application, shortcuts and Windows entry, then keeps or deletes the data folder (`--mode keep|purge`). It refuses to remove unrelated folders.
- Setup and uninstaller text is in English by default; `--language fr|en|de|es` selects another language. The in-app uninstall screen is always English, and Voxora starts the uninstaller in English.
- Installer flags: `--silent`, `--no-launch`, `--update`, `--app-root <dir>`, `--data-dir <dir>`, `--language fr|en|de|es` (default `en`), `--no-shortcuts`, `--no-registry`, `--result <json>`. Test-only overrides add `--install-root`, `--shortcut-dir`, `--registry-key` and `--shortcut`.
- Uninstaller flags: `--uninstall`, `--mode keep|purge`, `--wait-pid <pid>`, `--silent`, `--language fr|en|de|es` (default `en`), `--result <json>`, plus the same path and test overrides.
- The installer does not install Microsoft Edge WebView2. It is a documented prerequisite.

## Test hooks

- Debug builds only: `VOXORA_RS_PROBE=<file.json>` runs an automatic interface check at startup; `VOXORA_RS_PROBE_SCRIPT=<file.js>` replaces the probe script. The bridge method `selftest` tests Piper → Whisper, Argos translation and WAV transcription directly.
- Update test (debug build): `VOXORA_UPDATE_API_URL` points to a local GitHub-like release JSON; `http://127.0.0.1` asset URLs are accepted in debug only.
- Isolated installer test: `Voxora-1.7.1-Rust-Setup.exe --silent --no-launch --no-shortcuts --no-registry --app-root <temp dir> --data-dir <data dir> --result <result.json>`, then `Uninstall.exe --uninstall --mode purge --silent --no-shortcuts --no-registry --app-root <temp dir> --data-dir <data dir>`.

The previous Python/C# application and its build scripts were removed in 1.7.0; they remain available in the `v1.6.1` tag and release.
