# Changelog

## 1.6.1

- Added a clean uninstaller: Help & diagnostics > Uninstall Voxora closes Voxora, removes the application files, shortcuts and Windows entry, and asks whether to keep or delete settings and models. It waits for Voxora to release its files so Windows no longer blocks the folder. / Ajout d’un désinstalleur propre : Aide et diagnostic > Désinstaller Voxora ferme Voxora, supprime les fichiers de l’application, les raccourcis et l’entrée Windows, et demande s’il faut garder ou supprimer les réglages et modèles. Il attend que Voxora libère ses fichiers pour que Windows ne bloque plus le dossier.
- Voxora is listed in Windows Settings > Apps > Installed apps, with an Uninstall Voxora Start menu shortcut and Uninstall.exe in the application folder. In-app updates include the uninstaller; protected folders such as the user profile are never deleted. / Voxora apparaît dans Paramètres Windows > Applications > Applications installées, avec un raccourci Désinstaller Voxora dans le menu Démarrer et Uninstall.exe dans le dossier de l’application. Les mises à jour intégrées incluent le désinstalleur ; les dossiers protégés comme le profil utilisateur ne sont jamais supprimés.

## 1.6.0

- Added downloadable Piper voices in Audio: 131 free voices for 25 languages, with a language filter, download progress, pause and resume, size and MD5 checks, offline playback, and delete. / Ajout des voix Piper téléchargeables dans Audio : 131 voix gratuites pour 25 langues, avec filtre par langue, progression du téléchargement, pause et reprise, vérification de la taille et du MD5, lecture hors ligne et suppression.
- The voice selector lists downloaded voices first, then Windows voices; Automatic mode prefers a downloaded voice for the target language, then a matching Windows voice, then the default voice. / Le sélecteur de voix liste d’abord les voix téléchargées, puis les voix Windows ; le mode Automatique préfère une voix téléchargée pour la langue cible, puis une voix Windows correspondante, puis la voix par défaut.
- Included the Piper voice engine in the app, played through PyAudio with the same speed and volume controls; Stop voice stops playback at once. Windows voices remain as a fallback. / Le moteur de voix Piper est inclus dans l’application et lit via PyAudio avec les mêmes réglages de vitesse et de volume ; Arrêter la voix coupe la lecture aussitôt. Les voix Windows restent en repli.

## 1.5.4

- Fixed the Stop button: its icon no longer gets rebuilt on every refresh, the click calls a backend toggle, and stopping shows immediate feedback and leaves the model wait at once. / Correction du bouton d’arrêt : son icône n’est plus reconstruite à chaque rafraîchissement, le clic appelle une bascule backend, et l’arrêt affiche un retour immédiat et quitte l’attente du modèle aussitôt.
- Improved speech detection with Silero VAD on previews and finals, a first preview after 0.8 s of speech and a 6 s segment limit; improved automatic language confidence and translation routing with beam size 3 for finals. / Détection de parole améliorée avec le VAD Silero sur les aperçus et les finals, premier aperçu après 0,8 s de parole et segment limité à 6 s ; confiance de la langue automatique et routage de traduction améliorés, avec beam 3 pour les finals.
- Subtitles skip stale previews, fall back to the last preview when a final is empty, and retry without VAD only when the VAD finds no speech. / Les sous-titres ignorent les aperçus obsolètes, reprennent le dernier aperçu si le final est vide, et ne relancent sans VAD que si le VAD ne trouve aucune parole.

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
