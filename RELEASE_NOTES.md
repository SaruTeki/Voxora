# Voxora 1.5.3 — New interface and built-in diagnostics

Download **Voxora-1.5.3-Setup.exe only**. This setup contains the application and its Python runtime, so it does not download the application. It checks the SHA-256 of its own payload before installing. No patch ZIP is needed. Includes all 1.5.2 fixes. For future in-app updates, attach `Voxora-1.5.3-Update.zip` and `Voxora-1.5.3-Update.json` to the release.

## New interface

- A single window with a navigation rail: Conversation, Audio, Appearance, Models, History, Profiles, Help & diagnostics.
- Conversation shows one session card per channel (Discord output and microphone), with Start/Stop, timer, level, latency and the live transcript.
- Appearance opens as a side drawer on wide windows and as an overlay on narrow windows. Changes apply at once to the preview and to both floating windows.
- History has a merged view, per-channel tabs and search. Export the active view to TXT or JSON. Nothing is saved without an export.
- Profiles store the current settings, then restore them later.
- Help & diagnostics shows the version, Windows build, GPU, model, installation status, last error and the local journal. Copy or save a diagnostic report, open the journal folder, or clear the journal.
- Interface languages: French, English, German, Spanish.

## Reliability

- Voxora opens even when an optional package is missing. The setup assistant lists the missing packages, and model download stays disabled until they are installed.
- Audio tests no longer freeze on a silent loopback device, such as wireless headphones. After about 7 seconds, the test reports that no sound was detected and enables the button again.
- Audio capture no longer blocks on silence. Level meters fall to zero and Stop reacts immediately.
- The microphone test button is now "Test microphone". Duplicate help text was removed.
- Discord and microphone now have separate activation thresholds with a slider in each audio card. The Discord threshold is reset from old shared settings, and the recommended values use each channel's own noise.
- Subtitles show a first preview from 0.6 s and finalize about 0.3 s after Discord sound stops. A preview never blocks the final result.
- A local technical journal helps support. It contains no audio and no subtitle text.

## Installer

- One setup file, about 1.77 GB (1.65 GiB). It installs Voxora 1.5.3 and its Python runtime without downloading the application.
- Run the setup on an existing installation to update in place: only the application files are replaced. The Python runtime, settings and models stay in place. If the Python runtime differs, the setup falls back to a full install and keeps settings and models.
- Help & diagnostics has a new **Update Voxora** card. **Check for updates** reads the latest GitHub release. When an update package is available, **Update now** downloads `Voxora-<version>-Update.zip`, verifies its SHA-256 with the manifest, replaces only application files with backup and rollback, then restarts Voxora automatically. The Python runtime, settings and models are never touched. If a release has no update package, the card opens the Releases page.
- The setup uses the Voxora icon in Explorer, the title bar, the taskbar and the file properties. Voxora.exe carries the same product information: Voxora, SaruTeki, version 1.5.3.0.
- Internet is required for models, and for Microsoft WebView2 if it is missing.
- Settings and models stay in `%LOCALAPPDATA%\Voxora`, or in the `Data` folder of a custom installation. The application files go to a `1.5.3` folder.
- Pause stops the installation and removes the partial copy.
- The setup is not code-signed. Windows SmartScreen may show a warning.

## Before you install

Close Voxora before installing or updating. On an existing installation, the setup detects Voxora and offers "Update Voxora". The update keeps the Python runtime, settings and models.

## Requirements

Windows 10 or 11, 64-bit, with Microsoft Edge WebView2. The setup installs WebView2 if needed. Free disk space: 7 GB for the application and typical models. Larger models need more space.

## Français

**Téléchargez uniquement `Voxora-1.5.3-Setup.exe`.** Cet installateur contient l’application et son moteur Python : il ne télécharge pas l’application. Il vérifie l’empreinte SHA-256 de son contenu avant l’installation. Aucun ZIP de correctif n’est nécessaire. Il reprend tous les correctifs 1.5.2. Pour les futures mises à jour dans l’application, joignez `Voxora-1.5.3-Update.zip` et `Voxora-1.5.3-Update.json` à la release.

### Nouvelle interface

- Une seule fenêtre, avec un rail de navigation : Conversation, Audio, Apparence, Modèles, Historique, Profils, Aide et diagnostic.
- La page Conversation affiche une carte par canal (sortie Discord et microphone), avec Démarrer/Arrêter, chronomètre, niveau, latence et transcription en direct.
- La page Apparence s’ouvre dans un panneau latéral sur une fenêtre large, et en surcouche sur une fenêtre étroite. Les changements s’appliquent aussitôt à l’aperçu et aux deux fenêtres flottantes.
- L’historique propose une vue fusionnée, des onglets par canal et une recherche. Exportez la vue active en TXT ou JSON. Rien n’est enregistré sans export.
- Les profils enregistrent les réglages actuels, puis les restaurent plus tard.
- Aide et diagnostic affiche la version, Windows, le GPU, le modèle, l’état de l’installation, la dernière erreur et le journal local. Copiez ou enregistrez un rapport de diagnostic, ouvrez le dossier du journal ou effacez le journal.
- Langues de l’interface : français, anglais, allemand, espagnol.

### Fiabilité

- Voxora s’ouvre même si un paquet optionnel manque. L’assistant de démarrage indique les paquets manquants et le téléchargement des modèles reste désactivé jusqu’à leur installation.
- Les tests audio ne bloquent plus sur un périphérique loopback silencieux, comme un casque sans fil. Après environ 7 secondes, le test indique qu’aucun son n’a été détecté et réactive le bouton.
- La capture audio ne bloque plus pendant le silence. Les niveaux retombent à zéro et Arrêter réagit immédiatement.
- Le bouton du test micro s’appelle maintenant « Tester le micro ». Le texte d’aide en double a été supprimé.
- Discord et le microphone ont maintenant des seuils d’activation séparés, avec une barre dans chaque carte audio. Le seuil Discord est réinitialisé depuis les anciens réglages communs, et les valeurs conseillées utilisent le bruit propre à chaque canal.
- Les sous-titres affichent un premier aperçu dès 0,6 s et se finalisent environ 0,3 s après l’arrêt du son Discord. Un aperçu ne bloque jamais le résultat final.
- Un journal technique local aide le support. Il ne contient ni son ni sous-titre.

### Installateur

- Un seul fichier, environ 1,77 Go (1,65 Gio). Il installe Voxora 1.5.3 et son moteur Python sans télécharger l’application.
- Relancez l’installateur sur une installation existante pour la mettre à jour sur place : seuls les fichiers de l’application sont remplacés. Le moteur Python, les réglages et les modèles sont conservés. Si le moteur Python diffère, l’installateur revient à une installation complète et conserve les réglages et les modèles.
- La page Aide et diagnostic contient une nouvelle carte **Mise à jour de Voxora**. **Rechercher une mise à jour** lit la dernière version publiée sur GitHub. Si un paquet de mise à jour existe, **Mettre à jour maintenant** télécharge `Voxora-<version>-Update.zip`, vérifie son SHA-256 avec le manifeste, remplace uniquement les fichiers de l’application avec sauvegarde et restauration, puis redémarre Voxora automatiquement. Le moteur Python, les réglages et les modèles ne sont jamais modifiés. Si une version n’a pas de paquet de mise à jour, la carte ouvre la page Releases.
- L’installateur affiche l’icône Voxora dans l’Explorateur, la barre de titre, la barre des tâches et les propriétés du fichier. Voxora.exe porte les mêmes informations produit : Voxora, SaruTeki, version 1.5.3.0.
- Internet est nécessaire pour les modèles, et pour Microsoft WebView2 s’il manque.
- Les réglages et les modèles restent dans `%LOCALAPPDATA%\Voxora`, ou dans le dossier `Data` d’une installation personnalisée. Les fichiers de l’application vont dans un dossier `1.5.3`.
- Pause arrête l’installation et supprime la copie partielle.
- L’installateur n’est pas signé. Windows SmartScreen peut afficher un avertissement.

### Avant d’installer

Fermez Voxora avant d’installer ou de mettre à jour. Sur une installation existante, l’installateur détecte Voxora et propose « Mettre à jour Voxora ». La mise à jour conserve le moteur Python, les réglages et les modèles.

### Configuration requise

Windows 10 ou 11, 64 bits, avec Microsoft Edge WebView2. L’installateur installe WebView2 si besoin. Espace libre : 7 Go pour l’application et les modèles usuels. Les grands modèles demandent plus d’espace.
