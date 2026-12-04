# Voxora

[English](README.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Español](README.es.md)

Free, offline voice transcription and translation for Windows and Discord, with customizable live subtitles.

**1.5.2:** Fixed choppy audio-test meters. Audio levels are sampled independently of model checks, with smoother animation for both channels. Voxora now opens centered on the screen.

**1.5.1 hotfix:** repeated model-download clicks no longer report an active listening channel. The setup assistant is shown automatically once and stays accessible from the sidebar. Color-picker handles keep a crisp circular shape at any panel width. Setup can reuse an existing 1.5.0 runtime in the same installation folder; otherwise it downloads the verified 1.5.0 runtime and applies the small 1.5.2 patch.

**Recommended download: only `Voxora-1.5.2-Setup.exe`.** Setup downloads the required runtime/update files automatically. You do not need to download the Patch ZIP yourself.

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
- Side-by-side conversation histories and separate TXT/JSON exports.
- Local speech recognition with faster-whisper and local translation with Argos Translate.
- French, English, German and Spanish interface languages.
- Translation models for French, English, German and Spanish can be prepared on demand. Additional languages require compatible models.
- NVIDIA GPU acceleration, with a CPU option.

Voxora captures the selected Windows audio output, including other applications using that output. It does not isolate Discord users or identify individual speakers. Microphone and desktop subtitles can run independently. To show your translated speech to a friend, share the **Voxora — My voice** window in Discord or OBS yourself.

## Download and install (Windows)

You can choose the installation drive/folder with Browse. For a custom location, model data and download files are kept on that same drive under the chosen Voxora folder. The default installation retains settings/models in LocalAppData/Voxora. Setup remembers the selected folder for later runs. Connection failures time out, pause responds immediately, and unavailable Release files are reported clearly.

### Recommended: one setup program

Download **[Voxora-1.5.2-Setup.exe](https://github.com/SaruTeki/Voxora/releases/download/v1.5.2/Voxora-1.5.2-Setup.exe)** from [Releases](https://github.com/SaruTeki/Voxora/releases).

1. Run the setup program. It downloads the Windows application and installs it for your Windows account, without requiring administrator rights. It installs Microsoft's WebView2 Runtime if needed, after verifying the Microsoft signature.
2. Open Voxora. Choose the languages for desktop audio and your microphone in the setup assistant.
3. Test both audio devices: stay silent for the first two seconds, then speak or play Discord audio. Tests do not save audio.
4. Apply the suggested settings (NVIDIA + Small, or CPU + Base), then download only the missing models for your selected directions.
5. Finish the assistant when both models and audio tests are ready. You can reopen it from the sidebar, or choose Later and continue setting up manually.

The setup program resumes its application download after interruption. Translation model downloads also support pause/resume; Whisper downloads use Hugging Face's resumable cache. Retry a failed download to resume. Automatic source language prepares French, English, German and Spanish; a specific source downloads only the translation directions needed. Some translations use English as an intermediate language.

The setup EXE is small, but the application runtime download is approximately **1.75 GB**, followed by the chosen models. Allow several GB of disk space. Downloading additional models needs internet; recognition and translation work offline once prepared.

Disk space: approximately **3.3 GB** for the application, **0.3–1.3 GB** for typical Base/Small models, and a **1.75 GB** temporary application download. Setup requires **7 GB free** and removes its downloaded ZIP after successful installation. Larger models can need more space.

### Manual / portable installation

For version 1.5.2, extract the 1.5.0 application ZIP first, then extract [Voxora-1.5.2-Patch.zip](https://github.com/SaruTeki/Voxora/releases/download/v1.5.2/Voxora-1.5.2-Patch.zip) into the same destination, merging the Voxora folders and replacing application files. The Setup EXE handles these steps automatically.

Download `Voxora-1.5.0-App-Windows.zip`, extract it completely, and run `Voxora.exe`. Use the assistant to prepare models. Existing compatible `models/` folders can be reused beside the portable application. The optional [1.4.0 model archive](https://github.com/SaruTeki/Voxora/releases/download/v1.4.0/Voxora-1.4.0-Models.zip) remains compatible: extract its `Voxora/models/` into the portable folder for the four prepackaged languages.

The installed version keeps settings and models in `%LOCALAPPDATA%/Voxora`; the manual portable version keeps them beside the application. Keep all portable files together. Do not copy a `data-location.txt` file from an installed version into a portable folder.

Requirements: Windows 10/11 64-bit, Microsoft Edge WebView2 Runtime, and enough free disk space. A compatible NVIDIA GPU and driver are optional; CPU mode is available. Latency and recognition quality depend on your computer, selected model and audio.

## First use

1. In Audio, select the same playback output as Discord and select your microphone.
2. Choose the spoken language and the language you want to read in each column.
3. Start desktop listening and/or microphone listening.
4. Open either subtitle window. Customize each one independently in Appearance.
5. Export each history using its own Export button.

Prepared models allow offline use. **Prepare models** requires internet when downloading missing models. Automatic language detection can make mistakes on short or noisy speech; select a specific source language for more predictable results. Recognition and translation can contain errors, and subtitles have processing latency.

## Privacy

Speech recognition and translation run locally. Audio is not saved by the application. Transcript history stays in memory unless you explicitly export it. Settings and profiles are saved locally. Muting Discord does not stop Voxora's microphone capture: use Voxora's microphone Stop button.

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
