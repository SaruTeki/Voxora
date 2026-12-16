# Voxora 1.5.4 — Reliable stop, speech detection and subtitles

Download **Voxora-1.5.4-Setup.exe only**. It contains the application and its Python runtime. Keep `Voxora-1.5.4-Update.zip` and `Voxora-1.5.4-Update.json` with the release for in-app updates.

## Fixes

- **Stop button:** the icon is no longer rebuilt every 100 ms, so clicks reach the button. Stopping calls the backend directly, shows "Stopping listening…" at once, and leaves the shared model wait without delay. A transcription already running finishes before the thread exits.
- **Speech detection:** Silero VAD now runs on previews and finals with explicit short-speech settings. The first preview waits for 0.8 s of real speech after the pre-roll, and a segment lasts at most 6 s.
- **Language and translation:** automatic language detection requires higher confidence for previews. When a fixed source is selected, translation uses that source; in automatic mode it uses the detected language. Routes through English and beam size 3 for final segments are supported.
- **Subtitles:** stale previews are skipped before translation. A final rejected by the VAD falls back to the last preview. The no-VAD retry now runs only when the VAD finds no speech at all, never for a segment rejected as hallucinated.

## Installer

- Run `Voxora-1.5.4-Setup.exe` on an existing installation to update in place. Only application files are replaced; the Python runtime, settings and models stay in place. A fresh install uses a `1.5.4` folder; an in-place update keeps the existing folder.
- In-app updates work after the 1.5.4 release is published on GitHub. Before that, use the setup file.
- Windows SmartScreen may warn because the setup is not code-signed.

## Français

**Téléchargez uniquement `Voxora-1.5.4-Setup.exe`.** Il contient l’application et son moteur Python. Joignez `Voxora-1.5.4-Update.zip` et `Voxora-1.5.4-Update.json` à la release pour les mises à jour dans l’application.

### Correctifs

- **Bouton d’arrêt :** l’icône n’est plus reconstruite toutes les 100 ms, le clic atteint donc le bouton. L’arrêt passe directement par le backend, affiche aussitôt « Arrêt de l’écoute… » et ne reste plus bloqué sur le verrou du modèle. Une transcription déjà en cours se termine avant la fin du thread.
- **Détection de parole :** le VAD Silero s’applique désormais aux aperçus et aux segments finaux avec des réglages adaptés aux paroles courtes. Le premier aperçu attend 0,8 s de parole réelle après le préroll, et un segment dure au maximum 6 s.
- **Langue et traduction :** la détection automatique exige plus de confiance pour les aperçus. Lorsqu’une source fixe est choisie, la traduction utilise cette source ; en mode automatique, elle utilise la langue détectée. Les routes par l’anglais et beam 3 pour les segments finaux sont pris en charge.
- **Sous-titres :** les aperçus obsolètes sont ignorés avant la traduction. Un final rejeté par le VAD reprend le dernier aperçu. Le repli sans VAD ne s’exécute que si le VAD ne trouve aucune parole, jamais pour un segment rejeté comme hallucination.

### Installateur

- Lancez `Voxora-1.5.4-Setup.exe` sur une installation existante pour la mettre à jour sur place. Seuls les fichiers de l’application sont remplacés ; le moteur Python, les réglages et les modèles sont conservés. Une installation neuve utilise un dossier `1.5.4` ; une mise à jour sur place garde le dossier existant.
- Les mises à jour dans l’application fonctionnent après la publication de la release 1.5.4 sur GitHub. Avant cela, utilisez le fichier setup.
- Windows SmartScreen peut afficher un avertissement, car l’installateur n’est pas signé.
