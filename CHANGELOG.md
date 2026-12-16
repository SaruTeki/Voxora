# Changelog

## 1.5.3

- New single-window interface: navigation rail, session cards, appearance drawer, merged history, profiles and Help & diagnostics. / Nouvelle interface à fenêtre unique : rail de navigation, cartes de session, tiroir Apparence, historique fusionné, profils et page Aide et diagnostic.
- Added a local technical journal and a diagnostic report that contains no audio or subtitle text. / Ajout d’un journal technique local et d’un rapport de diagnostic sans son ni sous-titre.
- Voxora now opens when an optional package is missing; the setup assistant lists the missing packages and disables model download. / Voxora s’ouvre désormais si un paquet optionnel manque ; l’assistant liste les paquets manquants et désactive le téléchargement.
- Fixed audio tests freezing on silent loopback devices and capture blocking during silence. / Correction du blocage des tests audio sur un périphérique loopback silencieux et de la capture pendant le silence.
- The installer is now a standalone offline setup with SHA-256 payload verification; the patch ZIP is no longer used. The setup now uses the Voxora icon and product information. / L’installateur est désormais autonome et hors ligne, avec vérification SHA-256 ; le ZIP de correctif n’est plus utilisé. L’installateur utilise désormais l’icône et les informations produit Voxora.
- Discord and microphone now have separate activation thresholds, with one slider per audio card, and subtitles appear earlier and finalize faster. / Seuils d’activation séparés pour Discord et le microphone, avec une barre sur chaque carte audio ; les sous-titres s’affichent plus tôt et se finalisent plus vite.
- Voxora.exe now shows the same product information as the setup: Voxora, SaruTeki, version 1.5.3.0. / Voxora.exe affiche désormais les mêmes informations produit que l’installateur : Voxora, SaruTeki, version 1.5.3.0.
- Running the setup on an existing installation offers a quick in-place update: only application files are replaced, while the Python runtime, settings and models are kept. The Models page now shows English with an "Included" badge. / Relancer l’installateur sur une installation existante propose une mise à jour rapide sur place : seuls les fichiers de l’application sont remplacés, le moteur Python, les réglages et les modèles sont conservés. La page Modèles affiche désormais l’anglais avec le badge « Inclus ».
- Added in-app updates in Help & diagnostics: check the latest GitHub release, download the update package with SHA-256 verification, install it in place and restart Voxora automatically. The Python runtime, settings and models are kept; releases without an update package open the Releases page. / Ajout des mises à jour dans l’application, page Aide et diagnostic : rechercher la dernière version GitHub, télécharger le paquet avec vérification SHA-256, l’installer sur place et redémarrer Voxora automatiquement. Le moteur Python, les réglages et les modèles sont conservés ; une version sans paquet de mise à jour renvoie vers la page Releases.

## 1.5.2

- Fixed choppy microphone/Discord audio-test bars and conversation waveforms with lightweight sampling and frame-based smoothing.
- Correction des barres de niveau audio saccadées : mesures indépendantes des modèles et animation lissée.

- Voxora now opens centered on the screen using native Windows positioning. / Voxora s’ouvre désormais au centre de l’écran.
