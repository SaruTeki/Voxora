# Voxora

![Version](https://img.shields.io/badge/version-1.7.1-c4a7ff?style=flat-square)
![Platform](https://img.shields.io/badge/platform-Windows%2010%2F11%20x64-9d78ec?style=flat-square)
![Offline](https://img.shields.io/badge/offline%20after%20model%20setup-93e0be?style=flat-square)
![Engine](https://img.shields.io/badge/engine-Rust%20%2B%20Tauri-c4a7ff?style=flat-square)

[English](README.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Español](README.es.md)

Free, local voice transcription and translation for Windows and Discord, with live subtitles in a single window.

**[Download Voxora-1.7.1-Rust-Setup.exe](https://github.com/SaruTeki/Voxora/releases/download/v1.7.1/Voxora-1.7.1-Rust-Setup.exe)** — the offline setup (about **31 MB**). NVIDIA users can also download the optional [CUDA pack](https://github.com/SaruTeki/Voxora/releases/download/v1.7.1/Voxora-1.7.1-CUDA-Pack.zip) (about 419 MB); the setup assistant downloads it automatically when NVIDIA is selected. See the [1.7.1 release notes](https://github.com/SaruTeki/Voxora/releases/tag/v1.7.1) or [all releases](https://github.com/SaruTeki/Voxora/releases).

## What's new in 1.7.1

- **Fixed live subtitle flicker.** Each preview now keeps the translation visible until the next update, so the line no longer disappears and comes back during speech after a pause longer than the display duration. The session card in Conversation also shows **LIVE** while a channel listens, even before the first line or after the previous line expires.
- **Rewritten in Rust with Tauri.** The application no longer ships or needs a Python runtime. The interface is the same single window, now driven by native Rust engines.
- **31 MB installer instead of 1.73 GB.** The setup contains the application and its engines; Whisper models, Argos language packages and Piper voices are downloaded on demand. The NVIDIA CUDA pack (419 MB) is a separate optional download.
- **Faster start and lower memory.** Measured on our test PC (Intel i5-10400, NVIDIA RTX 3060): the window appears in about 0.25 s instead of 3–4 s; the Voxora process uses about 31–44 MB instead of about 245 MB; the complete process tree including WebView2 uses about 457 MB instead of about 660 MB.
- **Recognition and translation in Rust.** Whisper runs through whisper.cpp with GGML models (`tiny`, `base`, `small`, `medium`, `large-v3`, `turbo`) on the processor or on an NVIDIA GPU with the CUDA pack. Translation uses Argos packages with CTranslate2 and SentencePiece in Rust. Everything works offline once the models are prepared.
- **Same interface and features.** Two audio channels (Discord/desktop output and microphone), floating subtitle windows, profiles, history and TXT/JSON export, downloadable Piper voices, Windows voices, setup assistant, technical journal, diagnostic report, in-app updates and a clean uninstaller.
- **Installs alongside 1.6.1.** Voxora 1.7.1 uses `%LOCALAPPDATA%\Programs\VoxoraRust` and stores data in `%LOCALAPPDATA%\Voxora-rs`. Its shortcut and Windows entry are named **Voxora (Rust)**. The 1.6.1 installation and its data in `%LOCALAPPDATA%\Voxora` are not modified. Settings, models and voices are not migrated automatically yet.
- **Performance notes.** In our tests, CUDA transcription is slightly faster than 1.6.1 (about 0.31 s instead of 0.38 s per test phrase) with about 0.8 GB of VRAM for both versions. CPU transcription (about 6.8 s instead of 2.5 s) and Argos translation (about 0.57 s instead of 0.05 s per short sentence) are slower than 1.6.1.

## A fresh interface, one window for everything

- **Conversation** — two live session cards for **What I hear** (Discord/desktop output) and **My voice** (microphone), each with its own language pair, level meter and start/stop button, two live panels with the current line and previous lines, and an **Appearance** drawer to adjust subtitles without leaving the conversation.
- **Audio** — choose the Discord output and microphone, test both with live meters, set a separate activation threshold per channel, choose a playback voice and adjust subtitle responsiveness.
- **Appearance** — independent styles for both floating subtitle windows (font, size, opacity, colors with a color picker, alignment, borderless mode, original text, display duration) with live previews and reset.
- **Profiles** — save and reload language pairs, audio capture and style combinations.
- **Models** — choose Whisper models, the computing device (CPU or NVIDIA) and translation languages, see what is installed and download only missing models, with pause and resume.
- **History** — merged or per-channel view, search, and TXT/JSON export. History stays in memory until you export it.
- **Help & diagnostics** — version, Windows, GPU and model summary; installation health; local technical journal; copy or save a diagnostic report; in-app updates from GitHub with SHA-256 verification; and uninstall.
- **Setup assistant** — guided choice of languages, audio tests, recommended settings (NVIDIA + Small or CPU + Base) and download of only the missing pieces.

## Screenshots

Voxora 1.7.1, English interface. These captures use demo data.

![Voxora — Conversation with live subtitles and the Appearance panel](docs/screenshots/conversation.png)

| | |
|:---:|:---:|
| **Appearance** — separate styles for both subtitle windows<br>![Voxora — Appearance](docs/screenshots/appearance.png) | **Audio** — devices, tests and activation thresholds<br>![Voxora — Audio](docs/screenshots/audio.png) |
| **History** — merged view, search and export<br>![Voxora — History](docs/screenshots/history.png) | **Help & diagnostics** — journal, report and updates<br>![Voxora — Help & diagnostics](docs/screenshots/help.png) |
| **Models** — Whisper and translation languages<br>![Voxora — Models](docs/screenshots/models.png) | **Profiles** — saved language, audio and style sets<br>![Voxora — Profiles](docs/screenshots/profiles.png) |

<details>
<summary>Setup assistant</summary>

![Voxora — Setup assistant](docs/screenshots/assistant.png)

</details>

## Features

- **Two independent audio channels:** Discord/desktop output (**What I hear**) and your microphone (**My voice**), each with its own language pair, activation threshold and subtitles.
- **Two floating subtitle windows:** each one has its own font, colors, opacity, alignment, borderless mode and original-text settings.
- **Downloadable voices:** 131 free Piper voices cover 25 languages; download them in the app and play translations offline with the bundled Piper engine (ONNX Runtime and eSpeak NG). Windows voices stay available.
- **Local recognition and translation:** whisper.cpp with GGML Whisper models and Argos Translate with CTranslate2. Recognition and translation work offline once models are prepared. NVIDIA GPU acceleration with the optional CUDA pack, or CPU mode.
- **Languages:** 25 languages for voices, recognition and translation (automatic detection plus 24 languages), and an interface in French, English, German and Spanish. Whisper models are downloaded on demand; Argos translation packages are prepared for the selected directions, with English as the pivot when needed.
- **History and profiles:** keep lines in memory while listening, view them merged or per channel, search and export TXT/JSON; save complete setups as profiles.
- **Guided setup, updates and clean uninstall:** a standalone small setup, in-app GitHub updates, a clean uninstall that can keep settings and models, a local technical journal and a one-click diagnostic report that contains no audio or subtitle text.

Voxora captures the selected Windows audio output, including other applications using that output. It does not isolate Discord users or identify individual speakers. Microphone and desktop subtitles run independently. To show your translated speech to a friend, share the **Voxora — My voice** window in Discord or OBS yourself.

## Download and install (Windows)

Download **[Voxora-1.7.1-Rust-Setup.exe](https://github.com/SaruTeki/Voxora/releases/download/v1.7.1/Voxora-1.7.1-Rust-Setup.exe)** from [Releases](https://github.com/SaruTeki/Voxora/releases).

1. Close Voxora, then run the setup program. It installs the application for your Windows account, without administrator rights, in `%LOCALAPPDATA%\Programs\VoxoraRust`. It verifies its embedded payload with SHA-256 before extracting it. No Python runtime is installed. For a silent install, run `Voxora-1.7.1-Rust-Setup.exe --silent --no-launch`.
2. Open Voxora. The setup assistant helps you choose the two directions, test both audio devices, apply the suggested settings and download only the missing pieces. When NVIDIA is selected, the assistant downloads the optional CUDA pack (about 419 MB) and installs it in the Voxora data folder.
3. In **Audio**, test both devices: stay silent for the first two seconds, then speak or play Discord audio. Tests do not save audio.
4. Apply the suggested settings (NVIDIA + Small, or CPU + Base), then download only the missing Whisper models and Argos packages for your selected directions.
5. Finish the assistant when the models and audio tests are ready. You can reopen it from the sidebar as **Setup**, or choose Later and continue manually.

Voxora installs a **Voxora (Rust)** shortcut on the Desktop and in the Start menu and registers **Voxora (Rust)** in **Windows Settings > Apps > Installed apps**. Data (settings, profiles, models, CUDA pack and voices) is stored in `%LOCALAPPDATA%\Voxora-rs`. Set `VOXORA_DATA_DIR` to use another folder.

Voxora can update itself in **Help & diagnostics > Update Voxora**: **Check for updates** finds the latest GitHub release and **Update now** downloads the new setup, verifies its SHA-256, closes Voxora, installs the update and restarts the app. Updates keep your data. If the release has no Rust update manifest, the card opens the Releases page.

To uninstall Voxora, use **Help & diagnostics > Uninstall Voxora**, **Windows Settings > Apps > Installed apps > Voxora (Rust) > Uninstall**, or `Uninstall.exe` in the application folder. Voxora closes first, then removes its files, shortcuts and Windows entry; you choose whether to keep or delete your settings, models and voices in `%LOCALAPPDATA%\Voxora-rs`.

The setup file is about **31 MB (30.8 MiB)**. Requirements: Windows 10/11 64-bit and Microsoft Edge WebView2 Runtime (included with Windows 11 and recent Windows 10; install it from Microsoft if missing). The setup does not install WebView2. A compatible NVIDIA GPU and recent driver are optional; the CUDA pack adds about 0.6 GB once extracted. Internet is needed for models, the CUDA pack and voices. Recognition and translation work offline once models are prepared. Windows SmartScreen may warn because the setup is not code-signed.

Disk space: about **85 MB** for the installed application, **0.3–1.3 GB** for typical Base/Small models, and **0.6 GB** more if you install the CUDA pack. Larger Whisper models can need several GB.

### Side-by-side with Voxora 1.6.1

Voxora 1.7.1 is a separate Rust application. It installs in `%LOCALAPPDATA%\Programs\VoxoraRust` and uses `%LOCALAPPDATA%\Voxora-rs`, so Voxora 1.6.1 and its data in `%LOCALAPPDATA%\Voxora` stay unchanged. You can keep both versions. Settings, profiles, downloaded voices and models are not migrated automatically: select your languages and download the needed models in 1.7.1.

Requirements: Windows 10/11 64-bit, Microsoft Edge WebView2 Runtime, and enough free disk space. A compatible NVIDIA GPU and driver are optional; CPU mode is available. Latency and recognition quality depend on your computer, selected model and audio.

## First use

1. Open **Audio**, select the same playback output as Discord and select your microphone. Test both and adjust thresholds if background noise triggers lines. To read translations aloud, download a voice in **Downloadable voices** and select it under **Playback voice**.
2. Open **Conversation** and choose the spoken language and the language you want to read in each panel.
3. Start **What I hear** and/or **My voice** listening with the buttons on the session cards.
4. Open either floating subtitle window and customize each one independently in **Appearance** (or the side drawer).
5. Browse and search lines in **History**, and export the active view in TXT or JSON. Save your favorite setup in **Profiles**.

Prepared models allow offline use. **Prepare models** requires internet when downloading missing models. Automatic language detection can make mistakes on short or noisy speech; select a specific source language for more predictable results. Recognition and translation can contain errors, and subtitles have processing latency.

## Privacy

Speech recognition and translation run locally. Audio is not saved by the application. Transcript history stays in memory unless you explicitly export it. Settings and profiles are saved locally. The support journal stores technical events only; it never contains audio or subtitle text. Muting Discord does not stop Voxora's microphone capture: use Voxora's microphone Stop button.

The interface uses a local WebView2 page. Microsoft Windows, WebView2 and third-party libraries have their own behavior and terms. Preparing additional models contacts their download services (Hugging Face and the Argos package index). Downloading the CUDA pack and voices contacts GitHub and Hugging Face; downloaded files stay in the Voxora data folder until you delete them.

## Run from source

The application is written in Rust with Tauri. Prerequisites: Windows 64-bit, Rust stable with the GNU toolchain `x86_64-pc-windows-gnu`, and `w64devkit` in `%LOCALAPPDATA%\Programs\w64devkit\w64devkit`. From PowerShell, run the build wrapper and then the debug executable:

```powershell
.\rust\build.ps1
.\rust\target\debug\voxora-desktop.exe
```

The wrapper prepares the local GNU tools and Ninja and then runs Cargo. For a direct `cargo` command, set the same `PATH` and `CMAKE_GENERATOR=Ninja` as described in [rust/README.md](rust/README.md). The debug build includes the interface probe and engine self-test hooks used for development.

The packaging script `rust/package.py` uses Python 3 only on the build machine to assemble the setup and the CUDA pack; the installed application does not use Python. Run `python .\rust\package.py` after building, or `python .\rust\package.py --skip-build` to reuse existing release binaries. Outputs go to `rust/dist/`. See [rust/README.md](rust/README.md) and [BUILD.md](BUILD.md) for the native engine notes, installer layout, command-line options and test hooks.

## Components and licensing

See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). Voxora 1.7.1 uses whisper.cpp, CTranslate2, Argos Translate language packages, SentencePiece, Piper, eSpeak NG, ONNX Runtime, Tauri, WebView2 and other third-party components; their licenses remain applicable. Voxora is free to use under the [Voxora Free-Use License](LICENSE). Modifying Voxora-specific code or redistributing it requires written permission from SaruTeki, subject to statutory rights and GitHub terms. Built-in settings and appearance customization remain permitted. Third-party components retain their own licenses. This is not an open-source license.

## Feedback

Please use [Issues](https://github.com/SaruTeki/Voxora/issues) for bugs. Include your Windows version, GPU/CPU mode and reproduction steps; remove private conversation text from screenshots and logs before posting.

Click **Copy diagnostics** at the bottom of the sidebar to copy the app version, Windows build, GPU, model and last error. The local `journal.log` file named in that text contains technical events only: no audio and no subtitle text.
