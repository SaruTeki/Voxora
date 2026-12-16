# Voxora

[English](README.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Español](README.es.md)

Sous-titrage et traduction vocale gratuits pour Windows et Discord, utilisables hors ligne une fois les modèles installés.

**1.5.3 :** Nouvelle interface à fenêtre unique avec rail de navigation, cartes de session, tiroir Apparence, historique fusionné, profils et page Aide et diagnostic. Ajout d’un journal technique local et d’un rapport de diagnostic. Correction de la fenêtre vide quand un paquet optionnel manque et du blocage des tests audio sur un périphérique loopback silencieux. L’installateur est désormais autonome et hors ligne, avec vérification de son contenu.

**Téléchargement conseillé : uniquement `Voxora-1.5.3-Setup.exe`.** Il contient l’application et son moteur Python. Aucun ZIP de correctif n’est nécessaire.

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
- Historique fusionné et par canal, avec export TXT/JSON.
- Reconnaissance locale avec faster-whisper et traduction locale avec Argos Translate.
- Interface en français, anglais, allemand et espagnol ; modèles de traduction préparés pour ces quatre langues.
- Accélération NVIDIA compatible et option de calcul sur le processeur.

Voxora capture toute la sortie audio sélectionnée, y compris les autres applications qui l'utilisent. L'application n'isole pas les utilisateurs de Discord et n'identifie pas chaque personne qui parle. Pour montrer la traduction de votre voix à un ami, partagez vous-même la fenêtre « Voxora — Ma voix » dans Discord ou OBS.

## Téléchargement et installation

Le bouton Parcourir permet de choisir le disque et le dossier d’installation. Avec un emplacement personnalisé, les modèles et les téléchargements restent sur ce même disque, dans le dossier Voxora choisi. L’installation par défaut conserve les données dans LocalAppData/Voxora. L’emplacement choisi est mémorisé. Pause arrête l’installation et supprime la copie partielle.

### Installation conseillée : un seul programme

Téléchargez **[Voxora-1.5.3-Setup.exe](https://github.com/SaruTeki/Voxora/releases/download/v1.5.3/Voxora-1.5.3-Setup.exe)** depuis [Releases](https://github.com/SaruTeki/Voxora/releases).

1. Fermez Voxora, puis lancez l’installateur. Il installe l’application et son moteur Python pour votre compte Windows, sans droits administrateur. Il vérifie son contenu, puis installe le composant Microsoft WebView2 s’il manque, après vérification de la signature Microsoft.
2. Ouvrez Voxora et choisissez les deux directions de traduction dans l’assistant.
3. Testez le micro et le son de Discord : restez silencieux les deux premières secondes, puis parlez ou jouez du son. Aucun son n’est sauvegardé.
4. Appliquez le réglage conseillé (NVIDIA + Small, ou processeur + Base), puis téléchargez uniquement les modèles manquants pour vos choix.
5. Terminez après validation des modèles et des deux tests audio. L’assistant reste accessible dans le menu ; « Plus tard » permet de poursuivre manuellement.

Si Voxora est déjà installé, l’installateur le détecte et propose **Mettre à jour Voxora**. Cette mise à jour rapide remplace uniquement les fichiers de l’application ; le moteur Python, les réglages et les modèles sont conservés. Voxora peut aussi rechercher les mises à jour dans **Aide et diagnostic > Mise à jour de Voxora** : **Rechercher une mise à jour** trouve la dernière version GitHub et **Mettre à jour maintenant** télécharge le paquet, vérifie son SHA-256, l’installe puis redémarre Voxora. Si la version n’a pas de paquet de mise à jour, la carte ouvre la page Releases. L’installateur est autonome : il ne télécharge pas l’application. Les modèles de traduction prennent en charge pause/reprise ; les modèles vocaux utilisent le cache avec reprise de Hugging Face. Relancez un téléchargement interrompu pour le reprendre. Le mode Automatique prépare français, anglais, allemand et espagnol ; une langue source précise limite les téléchargements aux directions nécessaires. Certaines traductions passent par l’anglais.

Le fichier d’installation fait environ **1,77 Go (1,65 Gio)**. Il installe l’application sans la télécharger. Internet est nécessaire pour les modèles, et pour Microsoft WebView2 s’il manque. La reconnaissance et la traduction fonctionnent hors ligne une fois les modèles préparés.

Stockage : environ **3,3 Go** pour l’application, **0,3 à 1,3 Go** pour les modèles usuels Base/Small et un fichier d’installation de **1,77 Go**. L’installateur exige **7 Go libres**. Les grands modèles peuvent demander plus d’espace.

### Version manuelle / portable

L’installateur 1.5.3 est l’installation prise en charge. Il installe l’application et son moteur Python ensemble et ne télécharge pas l’application. Aucun ZIP portable séparé n’est publié pour cette version.

La version installée conserve réglages et modèles dans `%LOCALAPPDATA%/Voxora` ; une installation personnalisée les garde dans son dossier `Data`. Ne copiez pas `data-location.txt` depuis une version installée vers un dossier portable.

Prérequis : Windows 10/11 64 bits, Microsoft Edge WebView2 et assez d’espace disque. Une carte NVIDIA et un pilote compatibles sont facultatifs ; le mode processeur est disponible. La vitesse et la qualité dépendent du PC, du modèle et du son.

## Utilisation

1. Dans Audio, choisissez la même sortie audio que Discord et sélectionnez votre microphone.
2. Choisissez les langues source et cible dans chaque colonne.
3. Démarrez l'écoute de la sortie audio et/ou du microphone.
4. Ouvrez les fenêtres de sous-titres et réglez leur style séparément dans Apparence.
5. Exportez la vue active de l’historique (fusionnée ou par canal) en TXT ou JSON.

Les modèles préparés permettent l'utilisation hors ligne. « Préparer les modèles » nécessite internet pour télécharger les modèles manquants. Les autres langues proposées nécessitent des modèles compatibles. La détection automatique peut se tromper sur des phrases courtes ou dans le bruit : choisir une langue source précise améliore la prévisibilité. La reconnaissance et la traduction peuvent contenir des erreurs ; le traitement introduit un délai.

## Confidentialité

La reconnaissance et la traduction s'effectuent sur le PC. L'application ne sauvegarde pas le son. L'historique reste en mémoire sauf export volontaire ; les réglages et profils sont sauvegardés localement. Le journal de support ne contient que des événements techniques, jamais de son ni de sous-titre. Couper votre micro dans Discord ne coupe pas sa capture dans Voxora : utilisez « Arrêter » dans le canal microphone de Voxora.

L'interface charge une page locale dans WebView2. Windows, WebView2 et les bibliothèques tierces ont leurs propres comportements et conditions. Le téléchargement de modèles contacte leurs services d'hébergement.

## Sources et composants

Les instructions de lancement depuis les sources sont dans le [guide anglais](README.md#run-from-source) et celles du lanceur dans [BUILD.md](BUILD.md). L'EXE seul ne suffit pas : il démarre le Python portable situé à côté. Voir [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) pour les composants et les conditions applicables. Voxora est utilisable gratuitement selon la [licence Voxora Free-Use](LICENSE). La modification du code propre à Voxora et sa redistribution nécessitent l’accord écrit de SaruTeki, sous réserve des droits prévus par la loi et des conditions de GitHub. Les réglages et la personnalisation proposés dans l’application restent autorisés. Les composants tiers conservent leurs propres licences. Ce n’est pas une licence open source.

## Signaler un problème

Utilisez [Issues](https://github.com/SaruTeki/Voxora/issues), avec votre version de Windows, le mode GPU/processeur et les étapes pour reproduire le problème. Retirez les conversations privées des captures et journaux avant publication.

Cliquez sur **Copier le diagnostic** en bas de la barre latérale pour copier la version de Voxora, la version de Windows, le GPU, le modèle et la dernière erreur. Le fichier local `journal.log` indiqué dans ce texte ne contient que des événements techniques : aucun son ni sous-titre.
