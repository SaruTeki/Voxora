# Voxora — application Rust/Tauri

Ce dossier contient l’application Voxora en Rust avec Tauri. L’interface HTML/CSS/JS
partagée à la racine (`dashboard.*`, `setup.js`, `models.js`) est assemblée par
`build.rs` dans `rust/web/index.html` ; `tauri_shim.js` recrée `window.pywebview.api`
et Tauri l’affiche dans une fenêtre sans cadre. Les sous-titres flottants utilisent
`rust/overlay.html`.

L’application ne dépend d’aucun Python : tous les moteurs sont en Rust ou dans des
bibliothèques natives chargées à l’exécution.

## Fonctions portées en Rust

- **Interface et réglages** : navigation, 4 langues d’interface, 486 traductions,
  réglages validés et enregistrés dans `settings.json`, styles des deux canaux,
  profils (`profiles.json`), catalogues des modèles et des voix, aide et diagnostic.
- **Fenêtre** : réduire, agrandir, fermer, déplacer par la barre du haut.
- **Capture audio Windows (WASAPI)** : sortie audio de Discord en boucle
  (`[Loopback]`) et microphone, niveau en temps réel, détection des silences et
  découpage en phrases (`src/audio.rs`).
- **Reconnaissance vocale Whisper** : bibliothèques officielles whisper.cpp 1.8.3
  chargées dynamiquement (`src/whisper.rs`), avec les modèles GGML quantifiés
  (`tiny`, `base`, `small`, `medium`, `large-v3`, `turbo`). Sur processeur, les
  DLL sont dans `whisper/` à côté de l’application. Sur GPU NVIDIA (CUDA), le
  pack CUDA optionnel est installé dans `<données>/cuda/` et téléchargé à la
  demande par l’assistant. Détection automatique de la langue et filtres
  anti-hallucination.
- **Traduction Argos en Rust** : CTranslate2 via `ct2rs` avec SentencePiece
  (`src/translate.rs`). Les paquets Argos sont téléchargés depuis l’index Argos et
  extraits dans `<données>/models/argos`. Les textes restent hors ligne.
- **Assistant et modèles** : état des modèles prêts ou manquants, test audio de
  chaque canal (7 secondes, aucun son enregistré), téléchargement du pack CUDA et
  des modèles Whisper et Argos manquants (avec pause), installation d’une
  sélection, réglage conseillé.
- **Écoute** : les deux canaux (Discord et microphone) peuvent écouter en même
  temps. Chaque phrase reconnue est traduite, affichée dans l’historique et le
  dernier sous-titre reste visible selon la durée réglée.
- **Lecture vocale (TTS)** : voix Windows SAPI desktop et OneCore lues via COM
  (`src/tts.rs`), voix Piper téléchargeables (`src/voices.rs`) et synthétisées en
  Rust avec `piper-rs`, eSpeak NG et ONNX Runtime (`onnxruntime.dll`). Le son est
  synthétisé en WAV puis lu par WASAPI (`src/audio.rs`) ; la capture Discord est
  mise en pause pendant la voix. Les traductions Discord sont lues automatiquement
  si l’option est active.
- **Sous-titres flottants** : deux fenêtres Tauri séparées (Discord et microphone),
  toujours au-dessus, opacité native, clic à travers, mode édition avec
  déplacement/redimensionnement, placement automatique sur les côtés et
  sauvegarde des positions (`src/overlay.rs`, `overlay.html`).
- **Voix Piper** : catalogue de 131 voix (`assets/piper_voices.json`), vérification
  MD5/taille, téléchargement avec pause et reprise (`.part`), installation,
  sélection et suppression dans `<données>/voices/piper/<id>`.
- **Journal et diagnostic** : `journal.log` daté, rotation `journal.1.log` au-delà
  de 400 Ko, erreurs dédupliquées 10 s, page d’aide (Windows, GPU, dernière erreur,
  24 dernières lignes), copie du diagnostic et des lignes dans le presse-papiers
  Windows (`src/journal.rs`).
- **Export** : session complète, Discord ou microphone en TXT ou JSON avec une
  boîte de dialogue Windows native.
- **Mise à jour automatique** : vérification de la dernière version GitHub
  (`SaruTeki/Voxora`). Si la version publie un manifeste
  `Voxora-<version>-Rust-Update.json` et l’installateur
  `Voxora-<version>-Rust-Setup.exe`, l’application télécharge l’installateur avec
  une barre de progression, vérifie son SHA-256, quitte puis laisse
  l’installateur remplacer les fichiers et relancer Voxora. Sans paquet Rust
  publié, le bouton ouvre la page Releases (aucune archive ZIP Python n’est
  appliquée).
- **Installateur et désinstallation** : `rust/package.py` produit un installateur
  Windows hors ligne `Voxora-<version>-Rust-Setup.exe` (raccourcis Bureau et menu
  Démarrer, entrée « Applications installées », dossier par défaut
  `%LOCALAPPDATA%\Programs\VoxoraRust`). Le même exécutable, copié en
  `Uninstall.exe`, désinstalle l’application (conserver ou supprimer les données),
  y compris depuis la page d’accueil de l’application.
- **Données isolées** : `rust/.dev-data` en mode dépôt (`rust/Cargo.toml` présent
  à la racine), sinon le dossier `data_dir` enregistré par l’installateur dans
  `INSTALLATION-INFO.txt` (par défaut `%LOCALAPPDATA%\Voxora-rs`). `VOXORA_DATA_DIR`
  force un autre dossier. L’application ne lit ni n’écrit jamais les données de
  Voxora 1.6.1 (`%LOCALAPPDATA%\Voxora`).

## Moteurs natifs et CUDA

- **Whisper** : `src/whisper.rs` charge `whisper.dll` par `LoadLibraryExW`. En
  développement, il utilise `rust/vendor/whisper-cpu` (CPU) ; une fois installé,
  il utilise `whisper/` à côté de `voxora-desktop.exe`. Le pack CUDA contient les
  8 DLL officielles whisper.cpp 1.8.3 (vendored dans `rust/vendor/whisper-cuda`,
  ignoré par git) : `whisper.dll`, `ggml.dll`, `ggml-base.dll`, `ggml-cpu.dll`,
  `ggml-cuda.dll`, `cublas64_12.dll`, `cublasLt64_12.dll`, `cudart64_12.dll`.
  `VOXORA_CUDA_DIR` force le dossier du pack (essais) et `VOXORA_CUDA_PACK_URL`
  force son URL.
- **CUDA** : `cuda_available()` exige un GPU/pilote NVIDIA et le pack CUDA
  installé dans `<données>/cuda`. « Préparer les modèles » télécharge le pack
  (`Voxora-<version>-CUDA-Pack.zip`) et l’installe, puis télécharge les modèles
  GGML communs au CPU et au GPU. Si le pack manque, choisir NVIDIA puis Démarrer
  affiche une erreur claire qui demande « Processeur » ou « Préparer les modèles ».
- **Argos** : CTranslate2 est compilé depuis `rust/vendor/ct2rs-sys` (patché pour
  MinGW), SentencePiece est lié statiquement. Aucun runtime Python n’est
  nécessaire.
- **Piper** : `rust/vendor/piper-rs` utilise `ort` en chargement dynamique
  (`onnxruntime.dll`, API 24) et `rust/vendor/espeak-rs-sys` (eSpeak NG compilé,
  données dans `espeak-ng-data`). En développement,
  `PIPER_ESPEAKNG_DATA_DIRECTORY` pointe vers `vendor/piper_tts`.
- **Réseau** : le premier téléchargement des modèles Whisper (GGML), Argos, du
  pack CUDA, des voix Piper et la vérification de mise à jour demandent Internet.

## Limites connues

- **CUDA** : nécessite un GPU NVIDIA, des pilotes récents (CUDA 12) et le pack
  CUDA téléchargé par l’assistant. Les modèles GGML sont les mêmes pour le CPU et
  le GPU.
- **Piper** : aucune voix n’est fournie au départ ; il faut en télécharger une
  dans l’onglet Voix. La qualité et la langue dépendent des fichiers Hugging Face.
- **Mise à jour** : l’application n’applique une mise à jour que si la release
  GitHub contient `Voxora-<version>-Rust-Update.json` et l’installateur associé.

## Construire et lancer

Prérequis : Rust stable (toolchain GNU `x86_64-pc-windows-gnu`) et `w64devkit`
dans `%LOCALAPPDATA%\Programs\w64devkit\w64devkit`. `build.ps1` prépare un dossier
local `%LOCALAPPDATA%\Programs\rust-gnu-tools\bin` avec les outils manquants
(`dlltool`, `windres`, `as`, `ar`, `ninja`, `ccache`) et de petits lanceurs Rust
pour `gcc`, `g++` (retire l’option MSVC `/utf-8`) et `cmake` (Ninja).

```powershell
.\rust\build.ps1          # prépare les outils locaux puis lance cargo build
.\rust\target\debug\voxora-desktop.exe
```

Ou avec cargo directement (Git Bash) :

```bash
export PATH="$USERPROFILE/.cargo/bin:$LOCALAPPDATA/Programs/rust-gnu-tools/bin:$PATH"
export CMAKE_GENERATOR=Ninja
cd rust && cargo build
```

Trois crates sont vendored et patchés dans `rust/Cargo.toml` :
`vendor/espeak-rs-sys` (liaisons pré-générées, sans `libclang`), `vendor/piper-rs`
(ONNX Runtime chargé dynamiquement) et `vendor/ct2rs-sys` (construction MinGW).
Sur Windows, les chemins longs peuvent dépasser 260 caractères : créer un lecteur
court (`subst V: <dossier>`) et lancer les builds depuis `V:/rust`.

## Construire l’installateur

```powershell
python .\rust\package.py              # build release + installateur + pack CUDA
python .\rust\package.py --skip-build # réassemble avec les binaires déjà compilés
```

Le script construit l’application release, le crate `rust/installer` (installateur
`voxora-installer.exe`, compilé avec `cargo +stable-x86_64-pc-windows-gnu`), prépare
le payload `Voxora/` (application, `WebView2Loader.dll`, `Uninstall.exe`,
`assets/`, `whisper/` avec les DLL whisper.cpp CPU, `onnxruntime.dll`, DLL Visual
C++, `espeak-ng-data/`), le compresse en ZIP, puis l’ajoute à la fin de
l’installateur avec une signature `VOXORAR1` (décalage, longueur, SHA-256). Il
crée aussi le pack CUDA à partir de `rust/vendor/whisper-cuda`.

Sorties dans `rust/dist/` :

- `Voxora-1.7.0-Rust-Setup.exe` : installateur hors ligne (environ 31 Mo).
- `Voxora-1.7.0-Rust-Update.json` : `{"version", "asset", "sha256"}` à joindre à la
  release GitHub avec l’installateur pour activer la mise à jour automatique.
- `Voxora-1.7.0-Rust-SHA256.txt` : empreinte de l’installateur.
- `Voxora-1.7.0-CUDA-Pack.zip` : DLL CUDA pour Whisper sur GPU NVIDIA, à joindre à
  la release GitHub (`https://github.com/SaruTeki/Voxora/releases/download/v1.7.0/Voxora-1.7.0-CUDA-Pack.zip`).

Options de l’installateur : `--silent`, `--no-launch`, `--app-root <dossier>`,
`--data-dir <dossier>`, `--language fr|en|de|es` (anglais par défaut),
`--no-shortcuts`, `--no-registry` (les deux dernières servent aux essais isolés).
Le désinstalleur accepte `--uninstall`, `--mode keep|purge`, `--wait-pid <pid>`,
`--silent`, `--language fr|en|de|es` (anglais par défaut), `--result <json>`.
Les textes de l’installateur et du désinstalleur sont en anglais par défaut.
L’écran de désinstallation dans l’application est toujours en anglais, et Voxora
lance toujours le désinstalleur en anglais.

## Tester

- **Sonde d’interface** : `VOXORA_RS_PROBE=<fichier.json>` (build debug seulement)
  lance un contrôle automatique au démarrage (interface, réglages, profils,
  catalogues, voix TTS, presse-papiers, aide, mise à jour, sous-titres, test audio,
  détection CUDA et démarrage du canal Discord sur CUDA) puis ferme la fenêtre.
  `VOXORA_RS_PROBE_SCRIPT=<fichier.js>` remplace le script de sonde en debug.
  La méthode de pont `selftest` (debug seulement) teste directement Piper →
  Whisper, la traduction Argos et la transcription d’un WAV.
- **Mise à jour en essai** : en build debug, `VOXORA_UPDATE_API_URL` pointe vers
  une réponse JSON de release locale (même format que GitHub) et les URL d’assets
  `http://127.0.0.1` sont acceptées. En release, seules les URL GitHub officielles
  sont acceptées.
- **Installateur en essai** : `Voxora-…-Rust-Setup.exe --silent --no-launch
  --no-shortcuts --no-registry --app-root <dossier temporaire> --data-dir <dossier>
  --result <resultat.json>`, puis `Uninstall.exe --uninstall --mode purge --silent`
  pour vérifier la désinstallation sans toucher au Bureau ni au registre.
- **Essai réel** : dans l’assistant, télécharger les modèles (ou « Préparer les
  modèles »), tester le son de Discord, puis écouter le canal Discord en jouant
  une voix. Une phrase anglaise « Hello everyone » doit produire par exemple
  « Bonjour à tous. » dans l’historique. La détection de voix du microphone
  dépend du matériel : un son joué dans les haut-parleurs n’est pas toujours
  repris par le micro.
- Les modèles sont stockés dans `<données>/models/whisper` (GGML) et
  `<données>/models/argos` (paquets Argos) ; le pack CUDA dans `<données>/cuda`
  et les voix Piper dans `<données>/voices/piper`.
