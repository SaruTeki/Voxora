# Third-party components

Voxora uses third-party software, libraries, data and models. This document identifies major components; it does not replace their own license texts or grant rights to them. Where included, vendored sources under `rust/vendor/` and the Piper metadata under `vendor/piper_tts-1.9.2.dist-info/` keep their own license and notice files; see the upstream links for the other components. Review the applicable terms before redistributing modified packages.

| Component | Purpose | Upstream |
| --- | --- | --- |
| whisper.cpp | Speech recognition inference loaded from `whisper.dll` or the CUDA pack | https://github.com/ggml-org/whisper.cpp |
| Whisper GGML models | Speech recognition weights, downloaded on demand | https://huggingface.co/ggerganov/whisper.cpp and https://github.com/openai/whisper |
| CTranslate2 (via ct2rs) | Translation inference | https://github.com/OpenNMT/CTranslate2 and https://github.com/fayland/ct2rs |
| Argos Translate and language packages | Offline translation packages, downloaded on demand | https://github.com/argosopentech/argos-translate |
| SentencePiece | Tokenization for translation models | https://github.com/google/sentencepiece |
| Piper TTS (piper-rs / piper1-gpl) | Offline voice synthesis for downloadable voices | https://github.com/OHF-Voice/piper1-gpl |
| eSpeak NG | Phonemization for Piper voices | https://github.com/espeak-ng/espeak-ng |
| Piper voices (rhasspy/piper-voices) | Voice models downloaded on demand from Hugging Face | https://huggingface.co/rhasspy/piper-voices |
| ONNX Runtime | Neural network runtime for Piper (`onnxruntime.dll`) | https://github.com/microsoft/onnxruntime |
| Tauri and WebView2Loader | Native window and local interface host | https://github.com/tauri-apps/tauri and https://developer.microsoft.com/microsoft-edge/webview2/ |
| Microsoft Edge WebView2 Runtime | System rendering runtime (prerequisite, not bundled) | https://developer.microsoft.com/microsoft-edge/webview2/ |
| NVIDIA CUDA/cuBLAS/cuDNN runtime DLLs | Optional GPU execution in the separate CUDA pack | https://developer.nvidia.com/ |
| Rust crates | Application dependencies listed in `rust/Cargo.lock` | https://crates.io/ |
| Visual C++ runtime DLLs | Runtime libraries shipped with the app | https://learn.microsoft.com/cpp/windows/latest-supported-vc-redist |
| flag-icons | Flag illustrations under `assets/flags/` (MIT) | https://github.com/lipis/flag-icons |

The Rust crate versions are pinned in `rust/Cargo.lock`. Third-party libraries remain under their own licenses (including MIT, Apache-2.0, BSD and GPL-3.0-or-later where applicable); their license files are kept in the vendored sources and package metadata.

Piper TTS is distributed under GPL-3.0-or-later; its license text and notices are kept in `vendor/piper_tts-1.9.2.dist-info/` (including the g2pW Apache-2.0 license). eSpeak NG data is kept in `vendor/piper_tts/espeak-ng-data/`, and the eSpeak NG source used by the Rust build is in `rust/vendor/espeak-rs-sys/`; its upstream GPL-3.0-or-later terms apply. CTranslate2 source and its license are kept in `rust/vendor/ct2rs-sys/CTranslate2/` (see `LICENSE`). The Whisper DLLs in `rust/vendor/whisper-cpu/` and the optional CUDA pack, `onnxruntime.dll` in `rust/vendor/ort/`, and the Visual C++ runtime DLLs in `rust/vendor/vcredist/` remain under their upstream licenses and terms (see the links above). Piper voices are not included in Voxora: the user downloads them from Hugging Face, and each voice keeps its own model card and license shown on its Hugging Face page. Whisper and Argos models are downloaded on demand and keep their own metadata and licenses. NVIDIA and Microsoft components have their own terms.

Flag illustrations: flag-icons by Panayiotis Lipiridis, MIT license. Included locally under `assets/flags/`; see `LICENSE.txt` and `SOURCE.txt` there. Language symbols are representative and do not restrict the regional varieties supported by a model.

The [Voxora Free-Use License](LICENSE) applies only to Voxora-specific material within its scope. It does not replace or restrict third-party licenses.
