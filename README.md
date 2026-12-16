# Voxora

[English](README.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Español](README.es.md)

Free, offline voice transcription and translation for Windows and Discord, with customizable live subtitles.

**1.5.3:** New single-window interface with a navigation rail, session cards, appearance drawer, merged history, profiles, and Help & diagnostics. Added a local technical journal and a diagnostic report. Fixed blank startup when an optional package is missing and audio tests freezing on silent loopback devices. The installer is now a standalone offline setup that verifies its payload.

**Recommended download: only `Voxora-1.5.3-Setup.exe`.** It contains the application and its Python runtime. No Patch ZIP is needed.

## Screenshots

Conversation and independent subtitle styles (English interface, capture stopped).

![Voxora — Conversation](docs/screenshots/conversation.png)

<details>
<summary>Independent appearance settings for both subtitle windows.</summary>

![Voxora — Appearance](docs/screenshots/appearance.png)

</details>

## Features

- Two independent audio channels: desktop/Discord output and your microphone.
- Two subtitle windows, with separate fonts, colors, opacity, alignment and original-text settings.
- Merged and per-channel history views, with TXT/JSON export.
- Local speech recognition with faster-whisper and local translation with Argos Translate.
- French, English, German and Spanish interface languages.
- Translation models for French, English, German and Spanish can be prepared on demand. Additional languages require compatible models.
- NVIDIA GPU acceleration, with a CPU option.

Voxora captures the selected Windows audio output, including other applications using that output. It does not isolate Discord users or identify individual speakers. Microphone and desktop subtitles can run independently. To show your translated speech to a friend, share the **Voxora — My voice** window in Discord or OBS yourself.

## Download and install (Windows)

You can choose the installation drive/folder with Browse. For a custom location, model data and download files are kept on that same drive under the chosen Voxora folder. The default installation retains settings/models in LocalAppData/Voxora. Setup remembers the selected folder for later runs. Pause stops the installation and removes the partial copy.

### Recommended: one setup program

Download **[Voxora-1.5.3-Setup.exe](https://github.com/SaruTeki/Voxora/releases/download/v1.5.3/Voxora-1.5.3-Setup.exe)** from [Releases](https://github.com/SaruTeki/Voxora/releases).

1. Close Voxora, then run the setup program. It installs the application and its Python runtime for your Windows account, without requiring administrator rights. It verifies its payload, then installs Microsoft's WebView2 Runtime if needed, after verifying the Microsoft signature.
2. Open Voxora. Choose the languages for desktop audio and your microphone in the setup assistant.
3. Test both audio devices: stay silent for the first two seconds, then speak or play Discord audio. Tests do not save audio.
4. Apply the suggested settings (NVIDIA + Small, or CPU + Base), then download only the missing models for your selected directions.
5. Finish the assistant when both models and audio tests are ready. You can reopen it from the sidebar, or choose Later and continue setting up manually.

If Voxora is already installed, the setup detects it and offers **Update Voxora**. This quick update replaces only the application files; the Python runtime, settings and models stay in place. Voxora can also check for updates in **Help & diagnostics > Update Voxora**: **Check for updates** finds the latest GitHub release and **Update now** downloads the update package, verifies its SHA-256, installs it and restarts Voxora. If the release has no update package, the card opens the Releases page. The setup program is standalone: it does not download the application. Translation model downloads support pause/resume; Whisper downloads use Hugging Face's resumable cache. Retry a failed download to resume. Automatic source language prepares French, English, German and Spanish; a specific source downloads only the translation directions needed. Some translations use English as an intermediate language.

The setup file is approximately **1.77 GB (1.65 GiB)**. It installs without downloading the application. Internet is needed for models, and for Microsoft WebView2 if it is missing. Recognition and translation work offline once models are prepared.

Disk space: approximately **3.3 GB** for the application, **0.3–1.3 GB** for typical Base/Small models, and a **1.77 GB** setup file. Setup requires **7 GB free**. Larger models can need more space.

### Manual / portable installation

The 1.5.3 setup is the supported installation. It installs the application and its Python runtime together and does not download the application. No separate portable ZIP is published for this version.

The installed version keeps settings and models in `%LOCALAPPDATA%/Voxora`; a custom installation keeps them in its `Data` folder. Do not copy a `data-location.txt` file from an installed version into a portable folder.

Requirements: Windows 10/11 64-bit, Microsoft Edge WebView2 Runtime, and enough free disk space. A compatible NVIDIA GPU and driver are optional; CPU mode is available. Latency and recognition quality depend on your computer, selected model and audio.

## First use

1. In Audio, select the same playback output as Discord and select your microphone.
2. Choose the spoken language and the language you want to read in each column.
3. Start desktop listening and/or microphone listening.
4. Open either subtitle window. Customize each one independently in Appearance.
5. Export the active history view (merged or per channel) in TXT or JSON.

Prepared models allow offline use. **Prepare models** requires internet when downloading missing models. Automatic language detection can make mistakes on short or noisy speech; select a specific source language for more predictable results. Recognition and translation can contain errors, and subtitles have processing latency.

## Privacy

Speech recognition and translation run locally. Audio is not saved by the application. Transcript history stays in memory unless you explicitly export it. Settings and profiles are saved locally. The support journal stores technical events only; it never contains audio or subtitle text. Muting Discord does not stop Voxora's microphone capture: use Voxora's microphone Stop button.

The interface uses a local WebView2 page. Microsoft Windows, WebView2 and third-party libraries have their own behavior and terms. Preparing additional models contacts their download services.

## Run from source

Use Windows 64-bit and a Python version compatible with the pinned dependencies (the portable build uses Python 3.11). Create a virtual environment and install `requirements-lock.txt`, then run:

```powershell
python -m venv .venv
.venv\Scripts\python.exe -m pip install -r requirements-lock.txt
.venv\Scripts\python.exe desktop.py
```

For this source layout, select CPU initially, or place the included portable `python/` runtime alongside the sources and use its Python for GPU support: `runtime.py` locates NVIDIA DLLs in that directory. Models belong under `models/`; the models Release archive can be extracted beside the sources. The application defaults to NVIDIA mode, so switch to CPU before starting on computers without a compatible GPU.

The C# launcher starts the adjacent portable Python runtime; the EXE alone is not a standalone distribution. `BUILD.md` describes the launcher build.

## Components and licensing

See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). Third-party software and model licenses remain applicable. Voxora is free to use under the [Voxora Free-Use License](LICENSE). Modifying Voxora-specific code or redistributing it requires written permission from SaruTeki, subject to statutory rights and GitHub terms. Built-in settings and appearance customization remain permitted. Third-party components retain their own licenses. This is not an open-source license.

## Feedback

Please use [Issues](https://github.com/SaruTeki/Voxora/issues) for bugs. Include your Windows version, GPU/CPU mode and reproduction steps; remove private conversation text from screenshots and logs before posting.

Click **Copy diagnostics** at the bottom of the sidebar to copy the app version, Windows build, GPU, model and last error. The local `journal.log` file named in that text contains technical events only: no audio and no subtitle text.
