# Voxora

![Version](https://img.shields.io/badge/version-1.5.4-c4a7ff?style=flat-square)
![Plateforme](https://img.shields.io/badge/plateforme-Windows%2010%2F11%20x64-9d78ec?style=flat-square)
![Hors ligne](https://img.shields.io/badge/hors%20ligne%20apr%C3%A8s%20les%20mod%C3%A8les-93e0be?style=flat-square)

[English](README.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Español](README.es.md)

Sous-titrage et traduction vocale gratuits et locaux pour Windows et Discord, dans une seule fenêtre.

**[Télécharger Voxora-1.5.4-Setup.exe](https://github.com/SaruTeki/Voxora/releases/download/v1.5.4/Voxora-1.5.4-Setup.exe)** — l’installateur autonome complet (environ 1,77 Go). Aucun ZIP de correctif n’est nécessaire. Voir les [notes de version 1.5.4](https://github.com/SaruTeki/Voxora/releases/tag/v1.5.4) ou [toutes les versions](https://github.com/SaruTeki/Voxora/releases).

## Nouveautés de la 1.5.4

- **Bouton d’arrêt :** le clic sur Arrêter fonctionne immédiatement, affiche un retour tout de suite et libère l’attente du modèle.
- **Détection de parole :** le VAD Silero s’applique aux aperçus et aux segments finaux avec des réglages adaptés aux paroles courtes ; un segment dure au maximum 6 secondes.
- **Traduction et sous-titres :** détection de langue et traduction plus fiables, les aperçus obsolètes sont ignorés et un final vide reprend le dernier aperçu.
- **Mise à jour :** la mise à jour sur place par l’installateur supprime aussi l’ancien dossier `__pycache__`, comme la mise à jour intégrée, pour que la nouvelle version soit chargée aussitôt.

## Une nouvelle interface, une seule fenêtre pour tout

Voxora 1.5 propose une nouvelle interface à fenêtre unique avec un rail de navigation :

- **Conversation** — deux cartes de session en direct pour **Ce que j’entends** (sortie Discord/PC) et **Ma voix** (microphone), chacune avec sa paire de langues, son vumètre et son bouton démarrer/arrêter ; deux panneaux avec la ligne en cours et les lignes précédentes ; et un tiroir **Apparence** à droite pour régler les sous-titres sans quitter la conversation.
- **Audio** — choisissez la sortie Discord et le microphone, testez-les avec des vumètres en direct, réglez un seuil d’activation séparé par canal et ajustez la réactivité des sous-titres.
- **Apparence** — styles indépendants pour les deux fenêtres de sous-titres flottantes (police, taille, opacité, couleurs avec sélecteur, alignement, mode sans bordure, texte original, durée d’affichage), avec aperçu en direct et réinitialisation.
- **Profils** — enregistrez et rechargez des combinaisons de langues, de capture audio et de style.
- **Modèles** — choisissez les modèles Whisper et les langues de traduction, voyez ce qui est installé et téléchargez seulement ce qui manque, avec pause et reprise.
- **Historique** — vue fusionnée ou par canal, recherche et export TXT/JSON. L’historique reste en mémoire jusqu’à l’export.
- **Aide et diagnostic** — résumé version, Windows, GPU et modèle ; état de l’installation ; journal technique local ; copie ou enregistrement d’un rapport de diagnostic ; et mise à jour intégrée depuis GitHub avec vérification SHA-256 et redémarrage automatique.
- **Assistant** — choix guidé des langues, tests audio, réglage conseillé (NVIDIA + Small ou processeur + Base) et téléchargement des seuls modèles manquants.

## Captures d’écran

Voxora 1.5.4, interface anglaise.

![Voxora — Conversation avec sous-titres en direct et tiroir Apparence](docs/screenshots/conversation.png)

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
- **Reconnaissance et traduction locales :** faster-whisper avec VAD Silero et Argos Translate. Utilisation hors ligne une fois les modèles préparés. Accélération NVIDIA ou mode processeur.
- **Langues :** interface et modèles de traduction pour le français, l’anglais, l’allemand et l’espagnol. Le mode Automatique prépare les quatre ; une source précise ne télécharge que les directions nécessaires. Les autres langues demandent des modèles compatibles.
- **Historique et profils :** les lignes restent en mémoire pendant l’écoute, en vue fusionnée ou par canal, avec recherche et export TXT/JSON ; enregistrez une configuration complète comme profil.
- **Assistant et mises à jour simples :** installateur autonome, mise à jour rapide sur place, mises à jour intégrées depuis GitHub, journal technique local et rapport de diagnostic en un clic, sans son ni sous-titre.

Voxora capture toute la sortie audio Windows sélectionnée, y compris les autres applications qui l’utilisent. L’application n’isole pas les utilisateurs de Discord et n’identifie pas chaque personne qui parle. Les sous-titres du microphone et du PC fonctionnent indépendamment. Pour montrer la traduction de votre voix à un ami, partagez vous-même la fenêtre **Voxora — Ma voix** dans Discord ou OBS.

## Téléchargement et installation (Windows)

Téléchargez **[Voxora-1.5.4-Setup.exe](https://github.com/SaruTeki/Voxora/releases/download/v1.5.4/Voxora-1.5.4-Setup.exe)** depuis [Releases](https://github.com/SaruTeki/Voxora/releases).

1. Fermez Voxora, puis lancez l’installateur. Il installe l’application et son moteur Python pour votre compte Windows, sans droits administrateur. Il vérifie son contenu, puis installe le composant Microsoft WebView2 s’il manque, après vérification de la signature Microsoft.
2. Ouvrez Voxora. L’assistant vous guide pour choisir les deux directions, tester les deux périphériques audio, appliquer le réglage conseillé et télécharger uniquement les modèles manquants.
3. Dans **Audio**, testez les deux périphériques : restez silencieux les deux premières secondes, puis parlez ou jouez du son Discord. Aucun son n’est sauvegardé.
4. Appliquez le réglage conseillé (NVIDIA + Small, ou processeur + Base), puis téléchargez seulement les modèles manquants pour vos choix.
5. Terminez l’assistant quand les modèles et les tests audio sont prêts. Vous pouvez le rouvrir depuis le rail avec **Assistant**, ou choisir Plus tard pour continuer manuellement.

Si Voxora est déjà installé, l’installateur le détecte et propose **Mettre à jour Voxora**. Cette mise à jour rapide remplace uniquement les fichiers de l’application et supprime l’ancien dossier `__pycache__` ; le moteur Python, les réglages et les modèles sont conservés.

Voxora peut aussi se mettre à jour dans **Aide et diagnostic > Mise à jour de Voxora** : **Rechercher une mise à jour** trouve la dernière version GitHub et **Mettre à jour maintenant** télécharge le paquet, vérifie son SHA-256, l’installe puis redémarre Voxora. Si la version n’a pas de paquet de mise à jour, la carte ouvre la page Releases.

Le bouton Parcourir permet de choisir le disque et le dossier d’installation. Avec un emplacement personnalisé, les modèles et les téléchargements restent sur ce même disque, dans le dossier Voxora choisi. L’installation par défaut conserve les données dans LocalAppData/Voxora. L’emplacement choisi est mémorisé. Pause arrête l’installation et supprime la copie partielle.

L’installateur est autonome : il ne télécharge pas l’application. Les modèles de traduction prennent en charge pause/reprise ; les modèles vocaux utilisent le cache avec reprise de Hugging Face. Relancez un téléchargement interrompu pour le reprendre. Le mode Automatique prépare français, anglais, allemand et espagnol ; une langue source précise limite les téléchargements aux directions nécessaires. Certaines traductions passent par l’anglais.

Le fichier d’installation fait environ **1,77 Go (1,65 Gio)**. Internet est nécessaire pour les modèles, et pour Microsoft WebView2 s’il manque. La reconnaissance et la traduction fonctionnent hors ligne une fois les modèles préparés. Windows SmartScreen peut afficher un avertissement, car l’installateur n’est pas signé.

Stockage : environ **3,3 Go** pour l’application, **0,3 à 1,3 Go** pour les modèles usuels Base/Small et un fichier d’installation de **1,77 Go**. L’installateur exige **7 Go libres**. Les grands modèles peuvent demander plus d’espace.

### Version manuelle / portable

L’installateur 1.5.4 est l’installation prise en charge. Il installe l’application et son moteur Python ensemble et ne télécharge pas l’application. Aucun ZIP portable séparé n’est publié pour cette version.

La version installée conserve réglages et modèles dans `%LOCALAPPDATA%/Voxora` ; une installation personnalisée les garde dans son dossier `Data`. Ne copiez pas `data-location.txt` depuis une version installée vers un dossier portable.

Prérequis : Windows 10/11 64 bits, Microsoft Edge WebView2 et assez d’espace disque. Une carte NVIDIA et un pilote compatibles sont facultatifs ; le mode processeur est disponible. La vitesse et la qualité dépendent du PC, du modèle et du son.

## Première utilisation

1. Ouvrez **Audio**, choisissez la même sortie audio que Discord et sélectionnez votre microphone. Testez les deux et ajustez les seuils si le bruit de fond déclenche des lignes.
2. Ouvrez **Conversation** et choisissez la langue parlée et la langue à lire dans chaque panneau.
3. Démarrez l’écoute de **Ce que j’entends** et/ou de **Ma voix** avec les boutons des cartes de session.
4. Ouvrez une fenêtre de sous-titres flottante et réglez chaque style séparément dans **Apparence** (ou le tiroir latéral).
5. Parcourez et recherchez les lignes dans **Historique**, puis exportez la vue active en TXT ou JSON. Enregistrez votre configuration favorite dans **Profils**.

Les modèles préparés permettent l’utilisation hors ligne. « Préparer les modèles » nécessite internet pour télécharger les modèles manquants. La détection automatique peut se tromper sur des phrases courtes ou dans le bruit : choisir une langue source précise améliore la prévisibilité. La reconnaissance et la traduction peuvent contenir des erreurs ; le traitement introduit un délai.

## Confidentialité

La reconnaissance et la traduction s’effectuent sur le PC. L’application ne sauvegarde pas le son. L’historique reste en mémoire sauf export volontaire ; les réglages et profils sont sauvegardés localement. Le journal de support ne contient que des événements techniques, jamais de son ni de sous-titre. Couper votre micro dans Discord ne coupe pas sa capture dans Voxora : utilisez « Arrêter » dans le canal microphone de Voxora.

L’interface charge une page locale dans WebView2. Windows, WebView2 et les bibliothèques tierces ont leurs propres comportements et conditions. Le téléchargement de modèles contacte leurs services d’hébergement.

## Sources et composants

Les instructions de lancement depuis les sources sont dans le [guide anglais](README.md#run-from-source) et celles du lanceur dans [BUILD.md](BUILD.md). L’EXE seul ne suffit pas : il démarre le Python portable situé à côté. Voir [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) pour les composants et les conditions applicables. Voxora est utilisable gratuitement selon la [licence Voxora Free-Use](LICENSE). La modification du code propre à Voxora et sa redistribution nécessitent l’accord écrit de SaruTeki, sous réserve des droits prévus par la loi et des conditions de GitHub. Les réglages et la personnalisation proposés dans l’application restent autorisés. Les composants tiers conservent leurs propres licences. Ce n’est pas une licence open source.

## Signaler un problème

Utilisez [Issues](https://github.com/SaruTeki/Voxora/issues), avec votre version de Windows, le mode GPU/processeur et les étapes pour reproduire le problème. Retirez les conversations privées des captures et journaux avant publication.

Cliquez sur **Copier le diagnostic** en bas du rail latéral pour copier la version de Voxora, la version de Windows, le GPU, le modèle et la dernière erreur. Le fichier local `journal.log` indiqué dans ce texte ne contient que des événements techniques : aucun son ni sous-titre.
