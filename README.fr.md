# Voxora

[English](README.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Español](README.es.md)

Sous-titrage et traduction vocale gratuits pour Windows et Discord, utilisables hors ligne une fois les modèles installés.

## Captures d’écran

Conversation et styles indépendants des sous-titres (interface anglaise, capture arrêtée).

![Voxora — Conversation](docs/screenshots/conversation.png)

<details>
<summary>Réglages d’apparence indépendants pour les deux fenêtres de sous-titres.</summary>

![Voxora — Appearance](docs/screenshots/appearance.png)

</details>

## Fonctionnalités

- Deux flux indépendants : le son de Discord/de la sortie audio et votre microphone.
- Deux fenêtres de sous-titres, chacune avec ses propres couleurs, police, taille, opacité, alignement et affichage du texte original.
- Historiques côte à côte et exports TXT/JSON séparés.
- Reconnaissance locale avec faster-whisper et traduction locale avec Argos Translate.
- Interface en français, anglais, allemand et espagnol ; modèles de traduction préparés pour ces quatre langues.
- Accélération NVIDIA compatible et option de calcul sur le processeur.

Voxora capture toute la sortie audio sélectionnée, y compris les autres applications qui l'utilisent. L'application n'isole pas les utilisateurs de Discord et n'identifie pas chaque personne qui parle. Pour montrer la traduction de votre voix à un ami, partagez vous-même la fenêtre « Voxora — Ma voix » dans Discord ou OBS.

## Téléchargement et installation

Dans [Releases](https://github.com/SaruTeki/Voxora/releases), téléchargez les deux fichiers de la même version :

1. `Voxora-1.4.0-App-Windows.zip`
2. `Voxora-1.4.0-Models.zip`

Extrayez les deux ZIP dans le même dossier de destination, en fusionnant leurs dossiers `Voxora`. Vous devez obtenir `Voxora.exe`, `desktop.py`, `python/` et `models/` ensemble dans le dossier `Voxora`. Lancez `Voxora.exe` et conservez tous les fichiers. Chaque ZIP s'extrait normalement : ce ne sont pas des parties numérotées d'une archive.

Prérequis : Windows 10/11 64 bits, Microsoft Edge WebView2 et assez d'espace disque pour les fichiers extraits. Le mode GPU nécessite une carte NVIDIA et un pilote compatibles. Choisissez le processeur si le GPU n'est pas disponible ; les performances dépendent du PC.

## Utilisation

1. Dans Audio, choisissez la même sortie audio que Discord et sélectionnez votre microphone.
2. Choisissez les langues source et cible dans chaque colonne.
3. Démarrez l'écoute de la sortie audio et/ou du microphone.
4. Ouvrez les fenêtres de sous-titres et réglez leur style séparément dans Apparence.
5. Exportez chaque historique avec son propre bouton Exporter.

Les modèles inclus permettent l'utilisation hors ligne. « Préparer les modèles » nécessite internet pour télécharger les modèles manquants. Les autres langues proposées nécessitent des modèles compatibles. La détection automatique peut se tromper sur des phrases courtes ou dans le bruit : choisir une langue source précise améliore la prévisibilité. La reconnaissance et la traduction peuvent contenir des erreurs ; le traitement introduit un délai.

## Confidentialité

La reconnaissance et la traduction s'effectuent sur le PC. L'application ne sauvegarde pas le son. L'historique reste en mémoire sauf export volontaire ; les réglages et profils sont sauvegardés localement. Couper votre micro dans Discord ne coupe pas sa capture dans Voxora : utilisez « Arrêter » dans le canal microphone de Voxora.

L'interface charge une page locale dans WebView2. Windows, WebView2 et les bibliothèques tierces ont leurs propres comportements et conditions. Le téléchargement de modèles contacte leurs services d'hébergement.

## Sources et composants

Les instructions de lancement depuis les sources sont dans le [guide anglais](README.md#run-from-source) et celles du lanceur dans [BUILD.md](BUILD.md). L'EXE seul ne suffit pas : il démarre le Python portable situé à côté. Voir [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) pour les composants et les conditions applicables. Voxora est utilisable gratuitement selon la [licence Voxora Free-Use](LICENSE). La modification du code propre à Voxora et sa redistribution nécessitent l’accord écrit de SaruTeki, sous réserve des droits prévus par la loi et des conditions de GitHub. Les réglages et la personnalisation proposés dans l’application restent autorisés. Les composants tiers conservent leurs propres licences. Ce n’est pas une licence open source.

## Signaler un problème

Utilisez [Issues](https://github.com/SaruTeki/Voxora/issues), avec votre version de Windows, le mode GPU/processeur et les étapes pour reproduire le problème. Retirez les conversations privées des captures et journaux avant publication.
