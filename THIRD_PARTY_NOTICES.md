# Third-party components

Voxora uses third-party software and models. This document identifies major components; it does not replace their own license texts or grant rights to them. The portable runtime retains installed package metadata/license files, and the model archive retains model metadata. Review the applicable terms before redistributing modified packages.

| Component | Purpose | Upstream |
| --- | --- | --- |
| CPython | Python runtime | https://www.python.org/ |
| faster-whisper / CTranslate2 | Speech recognition inference | https://github.com/SYSTRAN/faster-whisper and https://github.com/OpenNMT/CTranslate2 |
| Whisper / converted models | Speech recognition weights | https://github.com/openai/whisper and https://huggingface.co/Systran |
| Argos Translate and language packages | Offline translation | https://github.com/argosopentech/argos-translate |
| Piper TTS (piper1-gpl) | Offline voice synthesis for downloadable voices | https://github.com/OHF-Voice/piper1-gpl |
| Piper voices (rhasspy/piper-voices) | Voice models downloaded on demand from Hugging Face | https://huggingface.co/rhasspy/piper-voices |
| PyAudioWPatch / PortAudio | Windows audio capture and playback | https://github.com/s0d3s/PyAudioWPatch |
| pywebview / pythonnet | Local Windows interface | https://github.com/r0x0r/pywebview and https://github.com/pythonnet/pythonnet |
| NumPy / SciPy | Audio processing | https://numpy.org/ and https://scipy.org/ |
| PyTorch and related NLP packages | Translation dependencies | https://pytorch.org/ |
| NVIDIA CUDA/cuBLAS/cuDNN runtime packages | Optional GPU execution | https://developer.nvidia.com/ |
| Microsoft Edge WebView2 | Installed system rendering runtime | https://developer.microsoft.com/microsoft-edge/webview2/ |

See `requirements-lock.txt` for exact installed Python package versions. NVIDIA and Microsoft components have their own terms. Individual translation model packages may have distinct licenses and attribution requirements; inspect their retained metadata before reuse. No single Voxora license overrides upstream terms.

Piper TTS is bundled in `vendor/` under GPL-3.0-or-later; its license text and notices are kept in `vendor/piper_tts-1.9.2.dist-info/` and `vendor/piper_tts/` (including the g2pW Apache-2.0 license, espeak-ng data and other component notices). Piper voices are not included in Voxora: the user downloads them from Hugging Face, and each voice keeps its own model card and license shown on its Hugging Face page.

The [Voxora Free-Use License](LICENSE) applies only to Voxora-specific material within its scope. It does not replace or restrict third-party licenses.

Flag illustrations: flag-icons by Panayiotis Lipiridis, MIT license. Included locally under assets/flags/; see LICENSE.txt and SOURCE.txt there. Language symbols are representative and do not restrict the regional varieties supported by a model.
