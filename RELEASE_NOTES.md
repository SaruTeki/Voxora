# Voxora 1.7.0 — Rust rewrite, 31 MB installer

Download **Voxora-1.7.0-Rust-Setup.exe** (about 31 MB). NVIDIA users can also download the optional **Voxora-1.7.0-CUDA-Pack.zip** (about 419 MB); the setup assistant downloads it automatically when NVIDIA is selected. Keep `Voxora-1.7.0-Rust-Update.json` with the release for in-app updates. The app shows version `1.7.0-rs`.

## What's new

- **Rust and Tauri:** the application is rewritten in Rust with Tauri. It no longer ships or needs a Python runtime. The interface is the same single window, now driven by native Rust engines.
- **31 MB installer instead of 1.73 GB:** the setup contains the application and its engines. Whisper GGML models, Argos language packages and Piper voices are downloaded on demand. The NVIDIA CUDA pack is a separate optional download.
- **Faster start and lower memory:** on our test PC (Intel i5-10400, NVIDIA RTX 3060), the window appears in about 0.25 s instead of 3–4 s. The Voxora process uses about 31–44 MB instead of about 245 MB; the full process tree with WebView2 uses about 457 MB instead of about 660 MB.
- **Recognition and translation:** whisper.cpp with GGML models (`tiny`, `base`, `small`, `medium`, `large-v3`, `turbo`) on the processor or on an NVIDIA GPU with the optional CUDA pack. Argos Translate packages run through CTranslate2 and SentencePiece in Rust. Everything works offline once the models are prepared.
- **Same interface and features:** two independent audio channels (Discord/desktop output and microphone), two floating subtitle windows, profiles, history and TXT/JSON export, 131 downloadable Piper voices, Windows voices, setup assistant, technical journal, diagnostic report, in-app updates and a clean uninstaller.
- **Installs alongside 1.6.1:** default folder `%LOCALAPPDATA%\Programs\VoxoraRust`, data folder `%LOCALAPPDATA%\Voxora-rs`, shortcut and Windows entry **Voxora (Rust)**. The 1.6.1 installation and its data in `%LOCALAPPDATA%\Voxora` stay untouched. Settings, models and voices are not migrated automatically yet.
- **Performance notes:** CUDA transcription is slightly faster than 1.6.1 in our tests (about 0.31 s instead of 0.38 s per test phrase), with about 0.8 GB of VRAM in both versions. CPU transcription (about 6.8 s instead of 2.5 s) and Argos translation (about 0.57 s instead of 0.05 s per short sentence) are slower than 1.6.1.

## Installer and requirements

- Run `Voxora-1.7.0-Rust-Setup.exe` for your Windows account; no administrator rights are needed. The installer verifies its embedded payload with SHA-256 before extracting in place.
- Silent install: `Voxora-1.7.0-Rust-Setup.exe --silent --no-launch`.
- Uninstall from **Help & diagnostics > Uninstall Voxora** or **Windows Settings > Apps > Installed apps > Voxora (Rust) > Uninstall**. You choose whether to keep or delete data in `%LOCALAPPDATA%\Voxora-rs`.
- Requirements: Windows 10/11 64-bit and Microsoft Edge WebView2 Runtime (included with Windows 11 and recent Windows 10; the setup does not install WebView2). An NVIDIA GPU and recent driver are optional for CUDA.
- Windows SmartScreen may warn because the setup is not code-signed.
- Disk space: about 85 MB for the installed application, 0.3–1.3 GB for typical Base/Small models, and about 0.6 GB more with the CUDA pack.
- In-app updates require `Voxora-1.7.0-Rust-Update.json` and `Voxora-1.7.0-Rust-Setup.exe` on the release.

## Français

Téléchargez **Voxora-1.7.0-Rust-Setup.exe** (environ 31 Mo). Les utilisateurs NVIDIA peuvent aussi télécharger le **Voxora-1.7.0-CUDA-Pack.zip** facultatif (environ 419 Mo) ; l’assistant le télécharge automatiquement si NVIDIA est choisi. Gardez `Voxora-1.7.0-Rust-Update.json` avec la release pour les mises à jour intégrées. L’application affiche la version `1.7.0-rs`.

### Nouveautés

- **Rust et Tauri :** l’application est réécrite en Rust avec Tauri. Elle n’embarque plus de moteur Python et n’en a plus besoin. L’interface reste la même fenêtre unique, pilotée par des moteurs natifs Rust.
- **Installateur de 31 Mo au lieu de 1,73 Go :** l’installateur contient l’application et ses moteurs. Les modèles GGML Whisper, les paquets Argos et les voix Piper sont téléchargés à la demande. Le pack CUDA NVIDIA est un téléchargement facultatif séparé.
- **Démarrage plus rapide et mémoire plus faible :** sur notre PC d’essai (Intel i5-10400, NVIDIA RTX 3060), la fenêtre apparaît en 0,25 s environ au lieu de 3 à 4 s. Le processus Voxora utilise environ 31 à 44 Mo au lieu d’environ 245 Mo ; l’ensemble des processus avec WebView2 utilise environ 457 Mo au lieu d’environ 660 Mo.
- **Reconnaissance et traduction :** whisper.cpp avec modèles GGML (`tiny`, `base`, `small`, `medium`, `large-v3`, `turbo`) sur le processeur ou sur un GPU NVIDIA avec le pack CUDA facultatif. Les paquets Argos Translate tournent avec CTranslate2 et SentencePiece en Rust. Tout fonctionne hors ligne une fois les modèles préparés.
- **Même interface et mêmes fonctions :** deux canaux audio indépendants (sortie Discord/PC et microphone), deux fenêtres de sous-titres flottantes, profils, historique et export TXT/JSON, 131 voix Piper téléchargeables, voix Windows, assistant, journal technique, rapport de diagnostic, mises à jour intégrées et désinstallation propre.
- **S’installe à côté de la 1.6.1 :** dossier par défaut `%LOCALAPPDATA%\Programs\VoxoraRust`, données dans `%LOCALAPPDATA%\Voxora-rs`, raccourci et entrée Windows **Voxora (Rust)**. L’installation 1.6.1 et ses données dans `%LOCALAPPDATA%\Voxora` restent intactes. Les réglages, modèles et voix ne sont pas encore repris automatiquement.
- **Performances :** la transcription CUDA est légèrement plus rapide qu’en 1.6.1 dans nos essais (environ 0,31 s au lieu de 0,38 s par phrase d’essai), avec environ 0,8 Go de VRAM dans les deux versions. La transcription sur processeur (environ 6,8 s au lieu de 2,5 s) et la traduction Argos (environ 0,57 s au lieu de 0,05 s par phrase courte) sont plus lentes qu’en 1.6.1.

### Installateur et prérequis

- Lancez `Voxora-1.7.0-Rust-Setup.exe` pour votre compte Windows ; aucun droit administrateur n’est nécessaire. L’installateur vérifie son contenu intégré par SHA-256 avant de l’extraire sur place.
- Installation silencieuse : `Voxora-1.7.0-Rust-Setup.exe --silent --no-launch`.
- Désinstallation depuis **Aide et diagnostic > Désinstaller Voxora** ou **Paramètres Windows > Applications > Applications installées > Voxora (Rust) > Désinstaller**. Vous choisissez de garder ou supprimer les données dans `%LOCALAPPDATA%\Voxora-rs`.
- Prérequis : Windows 10/11 64 bits et Microsoft Edge WebView2 Runtime (inclus avec Windows 11 et les Windows 10 récents ; l’installateur n’installe pas WebView2). Une carte NVIDIA et un pilote récent sont facultatifs pour CUDA.
- Windows SmartScreen peut afficher un avertissement, car l’installateur n’est pas signé.
- Stockage : environ 85 Mo pour l’application installée, 0,3 à 1,3 Go pour les modèles usuels Base/Small, et environ 0,6 Go de plus avec le pack CUDA.
- Les mises à jour intégrées nécessitent `Voxora-1.7.0-Rust-Update.json` et `Voxora-1.7.0-Rust-Setup.exe` dans la release.
