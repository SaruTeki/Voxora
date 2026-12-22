# Voxora 1.6.0 — Downloadable voices in the app

Download **Voxora-1.6.0-Setup.exe only**. It contains the application, its Python runtime and the voice engine. Keep `Voxora-1.6.0-Update.zip` and `Voxora-1.6.0-Update.json` with the release for in-app updates.

## Downloadable voices

- **Voice library in Audio:** 131 free Piper voices cover the 25 languages of Voxora. Filter by language, choose a voice and download it with progress, pause and resume.
- **Offline playback:** each voice is checked after download (size and MD5) and stored in the Voxora data folder (`voices/piper`). It then reads translations offline. Delete a voice at any time to free disk space.
- **Voice selector:** downloaded voices appear first, then Windows voices. In Automatic mode, Voxora uses a downloaded voice for the target language if one is installed, then a Windows voice for that language, then its default voice.
- **Playback:** Piper voices play on the default Windows audio output with the same speed and volume controls as Windows voices. Stop voice stops Piper playback at once.
- **Voice engine included:** the setup and the in-app update contain the Piper engine. Windows voices stay available as a fallback. Voice downloads need internet once; the rest of the app does not change.

## Installer

- Run `Voxora-1.6.0-Setup.exe` on an existing installation to update in place. Only application files are replaced; the Python runtime, settings and models stay in place. A fresh install uses a `1.6.0` folder; an in-place update keeps the existing folder.
- In-app updates work after the 1.6.0 release is published on GitHub. Before that, use the setup file.
- Windows SmartScreen may warn because the setup is not code-signed.

## Français

**Téléchargez uniquement `Voxora-1.6.0-Setup.exe`.** Il contient l’application, son moteur Python et le moteur de voix. Joignez `Voxora-1.6.0-Update.zip` et `Voxora-1.6.0-Update.json` à la release pour les mises à jour dans l’application.

### Voix téléchargeables

- **Bibliothèque de voix dans Audio :** 131 voix Piper gratuites couvrent les 25 langues de Voxora. Filtrez par langue, choisissez une voix et téléchargez-la avec progression, pause et reprise.
- **Lecture hors ligne :** chaque voix est vérifiée après le téléchargement (taille et MD5) et rangée dans le dossier de données de Voxora (`voices/piper`). Elle lit ensuite les traductions hors ligne. Supprimez une voix à tout moment pour libérer de l’espace disque.
- **Sélecteur de voix :** les voix téléchargées apparaissent en premier, puis les voix Windows. En mode Automatique, Voxora utilise une voix téléchargée pour la langue cible si elle est installée, sinon une voix Windows de cette langue, sinon sa voix par défaut.
- **Lecture :** les voix Piper passent par la sortie audio par défaut de Windows, avec les mêmes réglages de vitesse et de volume que les voix Windows. Arrêter la voix coupe aussitôt la lecture Piper.
- **Moteur de voix inclus :** l’installateur et la mise à jour intégrée contiennent le moteur Piper. Les voix Windows restent disponibles en repli. Le téléchargement d’une voix demande internet une fois ; le reste de l’application ne change pas.

### Installateur

- Lancez `Voxora-1.6.0-Setup.exe` sur une installation existante pour la mettre à jour sur place. Seuls les fichiers de l’application sont remplacés ; le moteur Python, les réglages et les modèles sont conservés. Une installation neuve utilise un dossier `1.6.0` ; une mise à jour sur place garde le dossier existant.
- Les mises à jour dans l’application fonctionnent après la publication de la release 1.6.0 sur GitHub. Avant cela, utilisez le fichier setup.
- Windows SmartScreen peut afficher un avertissement, car l’installateur n’est pas signé.
