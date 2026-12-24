# Voxora

![Version](https://img.shields.io/badge/version-1.7.1-c4a7ff?style=flat-square)
![Plateforme](https://img.shields.io/badge/plateforme-Windows%2010%2F11%20x64-9d78ec?style=flat-square)
![Hors ligne](https://img.shields.io/badge/hors%20ligne%20apr%C3%A8s%20les%20mod%C3%A8les-93e0be?style=flat-square)
![Moteur](https://img.shields.io/badge/moteur-Rust%20%2B%20Tauri-c4a7ff?style=flat-square)

[English](README.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Español](README.es.md)

Sous-titrage et traduction vocale gratuits et locaux pour Windows et Discord, dans une seule fenêtre.

**[Télécharger Voxora-1.7.1-Rust-Setup.exe](https://github.com/SaruTeki/Voxora/releases/download/v1.7.1/Voxora-1.7.1-Rust-Setup.exe)** — l’installateur hors ligne (environ **31 Mo**). Les utilisateurs NVIDIA peuvent aussi télécharger le [pack CUDA](https://github.com/SaruTeki/Voxora/releases/download/v1.7.1/Voxora-1.7.1-CUDA-Pack.zip) facultatif (environ 419 Mo) ; l’assistant le télécharge automatiquement si NVIDIA est choisi. Voir les [notes de version 1.7.1](https://github.com/SaruTeki/Voxora/releases/tag/v1.7.1) ou [toutes les versions](https://github.com/SaruTeki/Voxora/releases).

## Nouveautés de la 1.7.1

- **Clignotement des sous-titres corrigé.** Chaque aperçu garde désormais la traduction visible jusqu’à la mise à jour suivante : la ligne ne disparaît plus et ne revient plus pendant la parole après une pause plus longue que la durée d’affichage. La carte de session de la page Conversation affiche aussi **EN DIRECT** pendant l’écoute, même avant la première ligne ou après l’expiration de la ligne précédente.
- **Réécrite en Rust avec Tauri.** L’application n’embarque plus de moteur Python et n’en a plus besoin. L’interface reste la même fenêtre unique, pilotée par des moteurs natifs Rust.
- **Installateur de 31 Mo au lieu de 1,73 Go.** L’installateur contient l’application et ses moteurs ; les modèles Whisper, les paquets de langue Argos et les voix Piper sont téléchargés à la demande. Le pack CUDA NVIDIA (419 Mo) est un téléchargement facultatif séparé.
- **Démarrage plus rapide et mémoire plus faible.** Mesuré sur notre PC d’essai (Intel i5-10400, NVIDIA RTX 3060) : la fenêtre apparaît en 0,25 s environ au lieu de 3 à 4 s ; le processus Voxora utilise environ 31 à 44 Mo au lieu d’environ 245 Mo ; l’ensemble des processus avec WebView2 utilise environ 457 Mo au lieu d’environ 660 Mo.
- **Reconnaissance et traduction en Rust.** Whisper fonctionne avec whisper.cpp et des modèles GGML (`tiny`, `base`, `small`, `medium`, `large-v3`, `turbo`) sur le processeur ou sur un GPU NVIDIA avec le pack CUDA. La traduction utilise les paquets Argos avec CTranslate2 et SentencePiece en Rust. Tout fonctionne hors ligne une fois les modèles préparés.
- **Même interface et mêmes fonctions.** Deux canaux audio (sortie Discord/PC et microphone), fenêtres de sous-titres flottantes, profils, historique et export TXT/JSON, voix Piper téléchargeables, voix Windows, assistant, journal technique, rapport de diagnostic, mises à jour intégrées et désinstallation propre.
- **S’installe à côté de la 1.6.1.** Voxora 1.7.1 utilise `%LOCALAPPDATA%\Programs\VoxoraRust` et range ses données dans `%LOCALAPPDATA%\Voxora-rs`. Son raccourci et son entrée Windows s’appellent **Voxora (Rust)**. L’installation 1.6.1 et ses données dans `%LOCALAPPDATA%\Voxora` ne sont pas modifiées. Les réglages, modèles et voix ne sont pas encore repris automatiquement.
- **Performances.** Dans nos essais, la transcription CUDA est légèrement plus rapide qu’en 1.6.1 (environ 0,31 s au lieu de 0,38 s par phrase d’essai), avec environ 0,8 Go de VRAM pour les deux versions. La transcription sur processeur (environ 6,8 s au lieu de 2,5 s) et la traduction Argos (environ 0,57 s au lieu de 0,05 s par phrase courte) sont plus lentes qu’en 1.6.1.

## Une nouvelle interface, une seule fenêtre pour tout

- **Conversation** — deux cartes de session en direct pour **Ce que j’entends** (sortie Discord/PC) et **Ma voix** (microphone), chacune avec sa paire de langues, son vumètre et son bouton démarrer/arrêter ; deux panneaux avec la ligne en cours et les lignes précédentes ; et un tiroir **Apparence** à droite pour régler les sous-titres sans quitter la conversation.
- **Audio** — choisissez la sortie Discord et le microphone, testez-les avec des vumètres en direct, réglez un seuil d’activation séparé par canal, choisissez une voix de lecture et ajustez la réactivité des sous-titres.
- **Apparence** — styles indépendants pour les deux fenêtres de sous-titres flottantes (police, taille, opacité, couleurs avec sélecteur, alignement, mode sans bordure, texte original, durée d’affichage), avec aperçu en direct et réinitialisation.
- **Profils** — enregistrez et rechargez des combinaisons de langues, de capture audio et de style.
- **Modèles** — choisissez les modèles Whisper, le calcul (processeur ou NVIDIA) et les langues de traduction, voyez ce qui est installé et téléchargez seulement ce qui manque, avec pause et reprise.
- **Historique** — vue fusionnée ou par canal, recherche et export TXT/JSON. L’historique reste en mémoire jusqu’à l’export.
- **Aide et diagnostic** — résumé version, Windows, GPU et modèle ; état de l’installation ; journal technique local ; copie ou enregistrement d’un rapport de diagnostic ; mises à jour intégrées depuis GitHub avec vérification SHA-256 ; et désinstallation.
- **Assistant** — choix guidé des langues, tests audio, réglage conseillé (NVIDIA + Small ou processeur + Base) et téléchargement des seuls éléments manquants.

## Captures d’écran

Voxora 1.7.1, interface anglaise. Ces captures utilisent des données de démonstration.

![Voxora — Conversation avec sous-titres en direct et le panneau Apparence](docs/screenshots/conversation.png)

| | |
|:---:|:---:|
| **Apparence** — styles séparés pour les deux fenêtres de sous-titres<br>![Voxora — Apparence](docs/screenshots/appearance.png) | **Audio** — périphériques, tests et seuils d’activation<br>![Voxora — Audio](docs/screenshots/audio.png) |
| **Historique** — vue fusionnée, recherche et export<br>![Voxora — Historique](docs/screenshots/history.png) | **Aide et diagnostic** — journal, rapport et mises à jour<br>![Voxora — Aide et diagnostic](docs/screenshots/help.png) |
| **Modèles** — Whisper et langues de traduction<br>![Voxora — Modèles](docs/screenshots/models.png) | **Profils** — ensembles langues, audio et style enregistrés<br>![Voxora — Profils](docs/screenshots/profiles.png) |

<details>
<summary>Assistant de démarrage</summary>

![Voxora — Assistant](docs/screenshots/assistant.png)

</details>

## Fonctionnalités

- **Deux canaux audio indépendants :** la sortie Discord/PC (**Ce que j’entends**) et votre microphone (**Ma voix**), chacun avec sa paire de langues, son seuil d’activation et ses sous-titres.
- **Deux fenêtres de sous-titres flottantes :** chacune a ses propres police, couleurs, opacité, alignement, mode sans bordure et affichage du texte original.
- **Voix téléchargeables :** 131 voix Piper gratuites couvrent 25 langues ; téléchargez-les dans l’application et lisez les traductions hors ligne avec le moteur Piper intégré (ONNX Runtime et eSpeak NG). Les voix Windows restent disponibles.
- **Reconnaissance et traduction locales :** whisper.cpp avec modèles GGML Whisper et Argos Translate avec CTranslate2. Fonctionnent hors ligne une fois les modèles préparés. Accélération NVIDIA avec le pack CUDA facultatif, ou mode processeur.
- **Langues :** 25 langues pour les voix, la reconnaissance et la traduction (détection automatique et 24 langues), avec une interface en français, anglais, allemand et espagnol. Les modèles Whisper se téléchargent à la demande ; les paquets Argos se préparent pour les directions choisies, avec l’anglais comme pivot au besoin.
- **Historique et profils :** les lignes restent en mémoire pendant l’écoute, en vue fusionnée ou par canal, avec recherche et export TXT/JSON ; enregistrez une configuration complète comme profil.
- **Assistant, mises à jour et désinstallation propre :** petit installateur autonome, mises à jour intégrées depuis GitHub, désinstallation propre qui peut garder les réglages et modèles, journal technique local et rapport de diagnostic en un clic, sans son ni sous-titre.

Voxora capture toute la sortie audio Windows sélectionnée, y compris les autres applications qui l’utilisent. L’application n’isole pas les utilisateurs de Discord et n’identifie pas chaque personne qui parle. Les sous-titres du microphone et du PC fonctionnent indépendamment. Pour montrer la traduction de votre voix à un ami, partagez vous-même la fenêtre **Voxora — Ma voix** dans Discord ou OBS.

## Téléchargement et installation (Windows)

Téléchargez **[Voxora-1.7.1-Rust-Setup.exe](https://github.com/SaruTeki/Voxora/releases/download/v1.7.1/Voxora-1.7.1-Rust-Setup.exe)** depuis [Releases](https://github.com/SaruTeki/Voxora/releases).

1. Fermez Voxora, puis lancez l’installateur. Il installe l’application pour votre compte Windows, sans droits administrateur, dans `%LOCALAPPDATA%\Programs\VoxoraRust`. Il vérifie son contenu intégré par SHA-256 avant de l’extraire. Aucun moteur Python n’est installé. Pour une installation silencieuse, lancez `Voxora-1.7.1-Rust-Setup.exe --silent --no-launch`.
2. Ouvrez Voxora. L’assistant vous guide pour choisir les deux directions, tester les deux périphériques audio, appliquer le réglage conseillé et télécharger uniquement ce qui manque. Si NVIDIA est choisi, l’assistant télécharge le pack CUDA facultatif (environ 419 Mo) et l’installe dans le dossier de données de Voxora.
3. Dans **Audio**, testez les deux périphériques : restez silencieux les deux premières secondes, puis parlez ou jouez du son Discord. Aucun son n’est sauvegardé.
4. Appliquez le réglage conseillé (NVIDIA + Small, ou processeur + Base), puis téléchargez seulement les modèles Whisper et les paquets Argos manquants pour vos choix.
5. Terminez l’assistant quand les modèles et les tests audio sont prêts. Vous pouvez le rouvrir depuis le rail avec **Assistant**, ou choisir Plus tard pour continuer manuellement.

Voxora installe un raccourci **Voxora (Rust)** sur le Bureau et dans le menu Démarrer, et enregistre **Voxora (Rust)** dans **Paramètres Windows > Applications > Applications installées**. Les données (réglages, profils, modèles, pack CUDA et voix) sont rangées dans `%LOCALAPPDATA%\Voxora-rs`. La variable `VOXORA_DATA_DIR` permet de choisir un autre dossier.

Voxora peut se mettre à jour dans **Aide et diagnostic > Mise à jour de Voxora** : **Rechercher une mise à jour** trouve la dernière version GitHub et **Mettre à jour maintenant** télécharge le nouvel installateur, vérifie son SHA-256, ferme Voxora, installe la mise à jour puis redémarre l’application. Les mises à jour conservent vos données. Si la version n’a pas de manifeste de mise à jour Rust, la carte ouvre la page Releases.

Pour désinstaller Voxora, utilisez **Aide et diagnostic > Uninstall Voxora**, **Paramètres Windows > Applications > Applications installées > Voxora (Rust) > Désinstaller**, ou `Uninstall.exe` dans le dossier de l’application. Voxora se ferme d’abord, puis supprime ses fichiers, ses raccourcis et son entrée Windows ; vous choisissez de garder ou de supprimer vos réglages, modèles et voix dans `%LOCALAPPDATA%\Voxora-rs`.

Le fichier d’installation fait environ **31 Mo (30,8 Mio)**. Prérequis : Windows 10/11 64 bits et Microsoft Edge WebView2 Runtime (inclus avec Windows 11 et les Windows 10 récents ; installez-le depuis Microsoft s’il manque). L’installateur n’installe pas WebView2. Une carte NVIDIA et un pilote récent sont facultatifs ; le pack CUDA ajoute environ 0,6 Go une fois extrait. Internet est nécessaire pour les modèles, le pack CUDA et les voix. La reconnaissance et la traduction fonctionnent hors ligne une fois les modèles préparés. Windows SmartScreen peut afficher un avertissement, car l’installateur n’est pas signé.

Stockage : environ **85 Mo** pour l’application installée, **0,3 à 1,3 Go** pour les modèles usuels Base/Small, et **0,6 Go** de plus si vous installez le pack CUDA. Les grands modèles Whisper peuvent demander plusieurs Go.

### À côté de Voxora 1.6.1

Voxora 1.7.1 est une application Rust séparée. Elle s’installe dans `%LOCALAPPDATA%\Programs\VoxoraRust` et utilise `%LOCALAPPDATA%\Voxora-rs` : Voxora 1.6.1 et ses données dans `%LOCALAPPDATA%\Voxora` restent intacts. Vous pouvez garder les deux versions. Les réglages, profils, voix téléchargées et modèles ne sont pas repris automatiquement : choisissez vos langues et téléchargez les modèles nécessaires dans la 1.7.1.

Prérequis : Windows 10/11 64 bits, Microsoft Edge WebView2 Runtime et assez d’espace disque. Une carte NVIDIA et un pilote compatibles sont facultatifs ; le mode processeur est disponible. La vitesse et la qualité dépendent du PC, du modèle et du son.

## Première utilisation

1. Ouvrez **Audio**, choisissez la même sortie audio que Discord et sélectionnez votre microphone. Testez les deux et ajustez les seuils si le bruit de fond déclenche des lignes. Pour lire les traductions à voix haute, téléchargez une voix dans **Voix téléchargeables** et choisissez-la dans **Voix de lecture**.
2. Ouvrez **Conversation** et choisissez la langue parlée et la langue à lire dans chaque panneau.
3. Démarrez l’écoute de **Ce que j’entends** et/ou de **Ma voix** avec les boutons des cartes de session.
4. Ouvrez une fenêtre de sous-titres flottante et réglez chaque style séparément dans **Apparence** (ou le tiroir latéral).
5. Parcourez et recherchez les lignes dans **Historique**, puis exportez la vue active en TXT ou JSON. Enregistrez votre configuration favorite dans **Profils**.

Les modèles préparés permettent l’utilisation hors ligne. « Préparer les modèles » nécessite internet pour télécharger les modèles manquants. La détection automatique peut se tromper sur des phrases courtes ou dans le bruit : choisir une langue source précise améliore la prévisibilité. La reconnaissance et la traduction peuvent contenir des erreurs ; le traitement introduit un délai.

## Confidentialité

La reconnaissance et la traduction s’effectuent sur le PC. L’application ne sauvegarde pas le son. L’historique reste en mémoire sauf export volontaire ; les réglages et profils sont sauvegardés localement. Le journal de support ne contient que des événements techniques, jamais de son ni de sous-titre. Couper votre micro dans Discord ne coupe pas sa capture dans Voxora : utilisez « Arrêter » dans le canal microphone de Voxora.

L’interface charge une page locale dans WebView2. Windows, WebView2 et les bibliothèques tierces ont leurs propres comportements et conditions. Le téléchargement de modèles contacte leurs services d’hébergement (Hugging Face et l’index des paquets Argos). Le téléchargement du pack CUDA et des voix contacte GitHub et Hugging Face ; les fichiers restent dans le dossier de données de Voxora jusqu’à leur suppression.

## Sources et composants

L’application est écrite en Rust avec Tauri. Prérequis : Windows 64 bits, Rust stable avec la chaîne GNU `x86_64-pc-windows-gnu` et `w64devkit` dans `%LOCALAPPDATA%\Programs\w64devkit\w64devkit`. Depuis PowerShell :

```powershell
.\rust\build.ps1
.\rust\target\debug\voxora-desktop.exe
```

Le script prépare les outils GNU locaux et Ninja puis lance Cargo. Pour appeler directement `cargo`, réglez le même `PATH` et `CMAKE_GENERATOR=Ninja` que dans [rust/README.md](rust/README.md). Le build debug contient la sonde d’interface et les fonctions d’auto-test des moteurs.

Le script `rust/package.py` utilise Python 3 uniquement sur la machine de build pour assembler l’installateur et le pack CUDA ; l’application installée n’utilise pas Python. Lancez `python .\rust\package.py` après la compilation, ou `python .\rust\package.py --skip-build` pour réutiliser les binaires release existants. Les sorties vont dans `rust/dist/`. Voir [rust/README.md](rust/README.md) et [BUILD.md](BUILD.md) pour les moteurs natifs, le contenu de l’installateur, les options de ligne de commande et les essais.

Voir [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) pour les composants et les conditions applicables. Voxora 1.7.1 utilise whisper.cpp, CTranslate2, les paquets Argos Translate, SentencePiece, Piper, eSpeak NG, ONNX Runtime, Tauri, WebView2 et d’autres composants tiers ; leurs licences restent applicables. Voxora est utilisable gratuitement selon la [licence Voxora Free-Use](LICENSE). La modification du code propre à Voxora et sa redistribution nécessitent l’accord écrit de SaruTeki, sous réserve des droits prévus par la loi et des conditions de GitHub. Les réglages et la personnalisation proposés dans l’application restent autorisés. Les composants tiers conservent leurs propres licences. Ce n’est pas une licence open source.

## Signaler un problème

Utilisez [Issues](https://github.com/SaruTeki/Voxora/issues), avec votre version de Windows, le mode GPU/processeur et les étapes pour reproduire le problème. Retirez les conversations privées des captures et journaux avant publication.

Cliquez sur **Copier le diagnostic** en bas du rail latéral pour copier la version de Voxora, la version de Windows, le GPU, le modèle et la dernière erreur. Le fichier local `journal.log` indiqué dans ce texte ne contient que des événements techniques : aucun son ni sous-titre.
