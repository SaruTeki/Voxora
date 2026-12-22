# Voxora

![Version](https://img.shields.io/badge/version-1.6.1-c4a7ff?style=flat-square)
![Platform](https://img.shields.io/badge/platform-Windows%2010%2F11%20x64-9d78ec?style=flat-square)
![Offline](https://img.shields.io/badge/offline%20after%20model%20setup-93e0be?style=flat-square)

[English](README.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Español](README.es.md)

Free, local voice transcription and translation for Windows and Discord, with live subtitles in a single window.

**[Download Voxora-1.6.1-Setup.exe](https://github.com/SaruTeki/Voxora/releases/download/v1.6.1/Voxora-1.6.1-Setup.exe)** — the complete offline setup (about 1.73 GB). No Patch ZIP is needed. See the [1.6.1 release notes](https://github.com/SaruTeki/Voxora/releases/tag/v1.6.1) or [all releases](https://github.com/SaruTeki/Voxora/releases).

## What's new in 1.6.1

- **Uninstall from Voxora:** **Help & diagnostics > Uninstall Voxora** closes Voxora, removes its application files, its shortcuts and its Windows entry, then asks whether to keep your settings and models.
- **Keep or delete your data:** keep settings, models, profiles and downloaded voices for a future installation, or delete everything. The uninstaller waits for Voxora to release its files, so Windows no longer blocks the folder.
- **Windows Settings:** Voxora appears in **Windows Settings > Apps > Installed apps**, and a Start menu shortcut opens the same uninstaller.

## A fresh interface, one window for everything

Voxora 1.5 brings a new single-window interface with a navigation rail:

- **Conversation** — two live session cards for **What I hear** (Discord/desktop output) and **My voice** (microphone), each with its own language pair, level meter and start/stop button, two live panels with the current line and previous lines, and an **Appearance** drawer to adjust subtitles without leaving the conversation.
- **Audio** — choose the Discord output and microphone, test both with live meters, set a separate activation threshold per channel and adjust subtitle responsiveness.
- **Appearance** — independent styles for both floating subtitle windows (font, size, opacity, colors with a color picker, alignment, borderless mode, original text, display duration) with live previews and reset.
- **Profiles** — save and reload language pairs, audio capture and style combinations.
- **Models** — choose Whisper models and translation languages, see what is installed and download only missing models, with pause and resume.
- **History** — merged or per-channel view, search, and TXT/JSON export. History stays in memory until you export it.
- **Help & diagnostics** — version, Windows, GPU and model summary; installation health; local technical journal; copy or save a diagnostic report; and in-app updates from GitHub with SHA-256 verification and automatic restart.
- **Setup assistant** — guided choice of languages, audio tests, recommended settings (NVIDIA + Small or CPU + Base) and download of only missing models.

## Screenshots

Voxora, English interface.

![Voxora — Conversation with live subtitles and the Appearance drawer](docs/screenshots/conversation.png)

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
- **Downloadable voices:** 131 free Piper voices cover 25 languages; download them in the app and play translations offline. Windows voices stay available.
- **Local recognition and translation:** faster-whisper with Silero VAD and Argos Translate. Recognition and translation work offline once models are prepared. NVIDIA GPU acceleration or CPU mode.
- **Languages:** 25 languages for voices, recognition and translation (automatic detection plus 24 languages), and an interface in French, English, German and Spanish. Translation models are prepared on demand; English serves as the pivot when needed.
- **History and profiles:** keep lines in memory while listening, view them merged or per channel, search and export TXT/JSON; save complete setups as profiles.
- **Guided setup, updates and clean uninstall:** a standalone setup, quick in-place updates, in-app GitHub updates, a clean uninstall that can keep settings and models, a local technical journal and a one-click diagnostic report that contains no audio or subtitle text.

Voxora captures the selected Windows audio output, including other applications using that output. It does not isolate Discord users or identify individual speakers. Microphone and desktop subtitles run independently. To show your translated speech to a friend, share the **Voxora — My voice** window in Discord or OBS yourself.

## Download and install (Windows)

Download **[Voxora-1.6.1-Setup.exe](https://github.com/SaruTeki/Voxora/releases/download/v1.6.1/Voxora-1.6.1-Setup.exe)** from [Releases](https://github.com/SaruTeki/Voxora/releases).

1. Close Voxora, then run the setup program. It installs the application and its Python runtime for your Windows account, without administrator rights. It verifies its payload, then installs Microsoft's WebView2 Runtime if needed, after verifying the Microsoft signature.
2. Open Voxora. The setup assistant helps you choose the two directions, test both audio devices, apply the suggested settings and download only the missing models.
3. In **Audio**, test both devices: stay silent for the first two seconds, then speak or play Discord audio. Tests do not save audio.
4. Apply the suggested settings (NVIDIA + Small, or CPU + Base), then download only the missing models for your selected directions.
5. Finish the assistant when both models and audio tests are ready. You can reopen it from the sidebar as **Setup**, or choose Later and continue manually.

If Voxora is already installed, the setup detects it and offers **Update Voxora**. This quick update replaces only the application files and removes the old `__pycache__` folder; the Python runtime, settings and models stay in place.

Voxora can also update itself in **Help & diagnostics > Update Voxora**: **Check for updates** finds the latest GitHub release and **Update now** downloads the update package, verifies its SHA-256, installs it and restarts Voxora. If the release has no update package, the card opens the Releases page.

To uninstall Voxora, use **Help & diagnostics > Uninstall Voxora**, **Windows Settings > Apps > Installed apps**, the Start menu shortcut **Uninstall Voxora**, or `Uninstall.exe` in the application folder. Voxora closes first, then removes its files; you choose whether to keep or delete your settings and models.

You can choose the installation drive/folder with Browse. For a custom location, model data and download files are kept on that same drive under the chosen Voxora folder. The default installation retains settings/models in LocalAppData/Voxora. Setup remembers the selected folder for later runs. Pause stops the installation and removes the partial copy.

The setup program is standalone: it does not download the application. Translation model downloads support pause/resume; Whisper downloads use Hugging Face's resumable cache. Retry a failed download to resume. Automatic source language prepares French, English, German and Spanish; a specific source downloads only the translation directions needed. Some translations use English as an intermediate language.

The setup file is approximately **1.73 GB (1.61 GiB)**. Internet is needed for models, and for Microsoft WebView2 if it is missing. Recognition and translation work offline once models are prepared. Windows SmartScreen may warn because the setup is not code-signed.

Disk space: approximately **3.4 GB** for the application, **0.3–1.3 GB** for typical Base/Small models, and a **1.73 GB** setup file. Setup requires **7 GB free**. Larger models can need more space.

### Manual / portable installation

The 1.6.1 setup is the supported installation. It installs the application and its Python runtime together and does not download the application. No separate portable ZIP is published for this version.

The installed version keeps settings and models in `%LOCALAPPDATA%/Voxora`; a custom installation keeps them in its `Data` folder. Do not copy a `data-location.txt` file from an installed version into a portable folder.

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

The interface uses a local WebView2 page. Microsoft Windows, WebView2 and third-party libraries have their own behavior and terms. Preparing additional models contacts their download services. Downloading a voice contacts Hugging Face; the voice files stay in the Voxora data folder until you delete them in the app.

## Run from source

Use Windows 64-bit and a Python version compatible with the pinned dependencies (the portable build uses Python 3.11). Create a virtual environment and install `requirements-lock.txt`, then run:

```powershell
python -m venv .venv
.venv\Scripts\python.exe -m pip install -r requirements-lock.txt
.venv\Scripts\python.exe desktop.py
```

For this source layout, select CPU initially, or place the included portable `python/` runtime alongside the sources and use its Python for GPU support: `runtime.py` locates NVIDIA DLLs in that directory. Models belong under `models/`; the models Release archive can be extracted beside the sources. The application defaults to NVIDIA mode, so switch to CPU before starting on computers without a compatible GPU.

The C# launcher starts the adjacent portable Python runtime; the EXE alone is not a standalone distribution. `BUILD.md` describes the launcher build. Downloadable voices use the Piper engine bundled in `vendor/`.

## Components and licensing

See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). Third-party software and model licenses remain applicable. Voxora is free to use under the [Voxora Free-Use License](LICENSE). Modifying Voxora-specific code or redistributing it requires written permission from SaruTeki, subject to statutory rights and GitHub terms. Built-in settings and appearance customization remain permitted. Third-party components retain their own licenses. This is not an open-source license.

## Feedback

Please use [Issues](https://github.com/SaruTeki/Voxora/issues) for bugs. Include your Windows version, GPU/CPU mode and reproduction steps; remove private conversation text from screenshots and logs before posting.

Click **Copy diagnostics** at the bottom of the sidebar to copy the app version, Windows build, GPU, model and last error. The local `journal.log` file named in that text contains technical events only: no audio and no subtitle text.
