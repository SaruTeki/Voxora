# Voxora

[English](README.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Español](README.es.md)

Free, offline voice transcription and translation for Windows and Discord, with customizable live subtitles.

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
- Prepared translation models for French, English, German and Spanish. Additional language choices require compatible models.
- NVIDIA GPU acceleration, with a CPU option.

Voxora captures the selected Windows audio output, including other applications using that output. It does not isolate Discord users or identify individual speakers. Microphone and desktop subtitles can run independently. To show your translated speech to a friend, share the **Voxora — My voice** window in Discord or OBS yourself.

## Download and install (Windows)

Open [Releases](https://github.com/SaruTeki/Voxora/releases) and download both files for the same version:

1. `Voxora-1.4.0-App-Windows.zip`
2. `Voxora-1.4.0-Models.zip`

Extract **both ZIPs into the same destination folder**, merging their `Voxora` folders. The result must contain:

```text
Voxora/
  Voxora.exe
  desktop.py
  python/
  models/
```

Run `Voxora.exe`. Keep all files together. The ZIPs are independent archives, not numbered parts; extract each normally. They are separate to stay within GitHub's per-file Release limit.

Requirements: Windows 10/11 64-bit, Microsoft Edge WebView2 Runtime, enough disk space for the extracted runtime and models. For GPU mode, a compatible NVIDIA card and driver are required. Select CPU processing if GPU mode is unavailable. CPU speed and latency depend on your computer.

## First use

1. In Audio, select the same playback output as Discord and select your microphone.
2. Choose the spoken language and the language you want to read in each column.
3. Start desktop listening and/or microphone listening.
4. Open either subtitle window. Customize each one independently in Appearance.
5. Export each history using its own Export button.

The included models allow offline use. **Prepare models** requires internet when downloading missing models. Automatic language detection can make mistakes on short or noisy speech; select a specific source language for more predictable results. Recognition and translation can contain errors, and subtitles have processing latency.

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
