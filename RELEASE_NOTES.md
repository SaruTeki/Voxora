# Voxora 1.7.1 — Live subtitle flicker fix

Download **Voxora-1.7.1-Rust-Setup.exe** (about 31 MB). NVIDIA users can also download the optional **Voxora-1.7.1-CUDA-Pack.zip** (about 419 MB); the setup assistant downloads it automatically when NVIDIA is selected. Keep `Voxora-1.7.1-Rust-Update.json` with the release for in-app updates. The app shows version `1.7.1-rs`.

## What's fixed

- **Live subtitles no longer flicker:** each preview now refreshes the display timer, so the translation no longer disappears and comes back during speech after a pause longer than the display duration (15 s by default). A preview also stays visible while the channel is listening, and a committed line still expires after the display duration.
- **Live session card:** the current-line card in **Conversation** now shows **LIVE** while the channel is listening, even before the first line or after the previous line has expired. It showed **Stopped** with an inactive background when no line was shown.
- **Windows version after update:** the setup now refreshes the **Voxora (Rust)** entry in Windows Settings during updates, so the installed version shown there follows the update (1.7.1).
- **Tests:** added five Rust unit tests for preview display, expiry after the display duration, expiry after Stop, stop and restart, and committed-line timers.

## Updating

- In-app update: open **Help & diagnostics > Update Voxora**, click **Check for updates**, then **Update now**. Voxora 1.7.0 offers 1.7.1 directly; settings, models, voices and profiles are kept.
- Manual update: run `Voxora-1.7.1-Rust-Setup.exe` on your existing installation; it updates in place and keeps your data.

## Installer and requirements

- Run `Voxora-1.7.1-Rust-Setup.exe` for your Windows account; no administrator rights are needed. The installer verifies its embedded payload with SHA-256 before extracting in place.
- Silent install: `Voxora-1.7.1-Rust-Setup.exe --silent --no-launch`.
- Uninstall from **Help & diagnostics > Uninstall Voxora** or **Windows Settings > Apps > Installed apps > Voxora (Rust) > Uninstall**. You choose whether to keep or delete data in `%LOCALAPPDATA%\Voxora-rs`.
- Requirements: Windows 10/11 64-bit and Microsoft Edge WebView2 Runtime (included with Windows 11 and recent Windows 10; the setup does not install WebView2). An NVIDIA GPU and recent driver are optional for CUDA.
- Windows SmartScreen may warn because the setup is not code-signed.
- Disk space: about 85 MB for the installed application, 0.3–1.3 GB for typical Base/Small models, and about 0.6 GB more with the CUDA pack.
- In-app updates require `Voxora-1.7.1-Rust-Update.json` and `Voxora-1.7.1-Rust-Setup.exe` on the release.

## Français

Téléchargez **Voxora-1.7.1-Rust-Setup.exe** (environ 31 Mo). Les utilisateurs NVIDIA peuvent aussi télécharger le **Voxora-1.7.1-CUDA-Pack.zip** facultatif (environ 419 Mo) ; l’assistant le télécharge automatiquement si NVIDIA est choisi. Gardez `Voxora-1.7.1-Rust-Update.json` avec la release pour les mises à jour intégrées. L’application affiche la version `1.7.1-rs`.

### Corrections

- **Les sous-titres en direct ne clignotent plus :** chaque aperçu rafraîchit désormais le minuteur d’affichage, donc la traduction ne disparaît plus et ne revient plus pendant la parole après une pause plus longue que la durée d’affichage (15 s par défaut). Un aperçu reste aussi visible tant que le canal écoute, et une ligne validée expire toujours après la durée d’affichage.
- **Carte de session en direct :** la carte de la ligne en cours dans **Conversation** affiche désormais **EN DIRECT** pendant l’écoute, même avant la première ligne ou après l’expiration de la ligne précédente. Elle affichait **Arrêté** avec un fond inactif quand aucune ligne n’était affichée.
- **Version Windows après mise à jour :** l’installateur rafraîchit désormais l’entrée **Voxora (Rust)** dans Paramètres Windows pendant les mises à jour, donc la version affichée suit la mise à jour (1.7.1).
- **Tests :** cinq tests unitaires Rust ajoutés pour l’affichage des aperçus, l’expiration après la durée d’affichage, l’expiration après Arrêter, l’arrêt puis redémarrage, et les minuteurs des lignes validées.

### Mise à jour

- Mise à jour intégrée : ouvrez **Aide et diagnostic > Mettre à jour Voxora**, cliquez sur **Rechercher une mise à jour**, puis sur **Mettre à jour maintenant**. Voxora 1.7.0 propose directement la 1.7.1 ; les réglages, modèles, voix et profils sont conservés.
- Mise à jour manuelle : lancez `Voxora-1.7.1-Rust-Setup.exe` sur votre installation ; elle se met à jour sur place et conserve vos données.

### Installateur et prérequis

- Lancez `Voxora-1.7.1-Rust-Setup.exe` pour votre compte Windows ; aucun droit administrateur n’est nécessaire. L’installateur vérifie son contenu intégré par SHA-256 avant de l’extraire sur place.
- Installation silencieuse : `Voxora-1.7.1-Rust-Setup.exe --silent --no-launch`.
- Désinstallation depuis **Aide et diagnostic > Désinstaller Voxora** ou **Paramètres Windows > Applications > Applications installées > Voxora (Rust) > Désinstaller**. Vous choisissez de garder ou supprimer les données dans `%LOCALAPPDATA%\Voxora-rs`.
- Prérequis : Windows 10/11 64 bits et Microsoft Edge WebView2 Runtime (inclus avec Windows 11 et les Windows 10 récents ; l’installateur n’installe pas WebView2). Une carte NVIDIA et un pilote récent sont facultatifs pour CUDA.
- Windows SmartScreen peut afficher un avertissement, car l’installateur n’est pas signé.
- Stockage : environ 85 Mo pour l’application installée, 0,3 à 1,3 Go pour les modèles usuels Base/Small, et environ 0,6 Go de plus avec le pack CUDA.
- Les mises à jour intégrées nécessitent `Voxora-1.7.1-Rust-Update.json` et `Voxora-1.7.1-Rust-Setup.exe` dans la release.
