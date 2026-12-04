# Voxora 1.5.0 for Windows

## Recommended download

Download **Voxora-1.5.0-Setup.exe** and run it. Setup downloads the application runtime, installs WebView2 if missing (verified Microsoft signature), and creates shortcuts for your Windows account. Open Voxora to choose languages, test microphone/desktop audio, apply recommended GPU/CPU settings and download only the missing models. Download interruptions can be resumed.

The Setup EXE is small, but the runtime download is approximately 1.75 GB, followed by selected models. An internet connection and several GB of free disk space are required initially. Recognition and translation work offline after model preparation. Windows 10/11 64-bit required; NVIDIA GPU optional.

The setup window includes the Voxora logo, a four-language interface and disk space information. Plan for about 3.3 GB for the application plus 0.3–1.3 GB for typical models; 7 GB free is required during setup. The temporary runtime ZIP is removed after successful installation. Larger models can need more space.

Portable helper files use English names: Launch.cmd, Launch.vbs and README-Windows.txt.

The installation drive/folder can be selected with Browse. Custom locations keep models and download cache on that same drive. Pause/resume also cancels a pending connection promptly, with a connection timeout and a clear message if a Release file is not available yet.

## Improvements

- Filters low-confidence silence/noise results and decoder repetition loops, while preserving ordinary intentional repetition.
- Finalizes the previous valid preview when the final recognition result is empty.
- A translation failure no longer stops both listening channels.
- Checks missing speech and translation models before listening; clear messages lead to the setup assistant.
- Four-step first-launch assistant, also available from the sidebar, in French, English, German and Spanish.
- Audio tests use levels only and do not save audio. CPU recommendation uses Base; compatible NVIDIA GPUs use Small.
- Resumable translation downloads, pause/retry controls, validated archives, and persistent user data outside installed version folders.

## Manual installation

Advanced users can extract **Voxora-1.5.0-App-Windows.zip** and prepare models in the assistant. Existing compatible models can be reused. The optional [1.4.0 model pack](https://github.com/SaruTeki/Voxora/releases/download/v1.4.0/Voxora-1.4.0-Models.zip) is still compatible with the portable application.

Source code archives alone do not include Python or models. Speech recognition and translation can still contain errors; performance depends on your hardware and audio.

## License

Free use under the [Voxora Free-Use License](https://github.com/SaruTeki/Voxora/blob/main/LICENSE). Modification of Voxora-specific code and redistribution require written permission from SaruTeki, subject to applicable law and GitHub terms. Built-in customization remains permitted. Third-party components retain their own licenses. See LICENSE.txt.
