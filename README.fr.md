# Voxora

[English](README.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Español](README.es.md)

Sous-titrage et traduction vocale gratuits pour Windows et Discord, utilisables hors ligne une fois les modèles installés.

**1.5.2 :** Correction des barres de niveau audio saccadées. Les mesures sont indépendantes des vérifications des modèles, avec une animation plus fluide pour les deux canaux. Voxora s’ouvre désormais au centre de l’écran.

**Correctif 1.5.1 :** les clics répétés sur le téléchargement des modèles ne signalent plus une écoute active. L’assistant s’affiche automatiquement une seule fois et reste accessible dans le menu. Le repère du sélecteur de couleur reste rond quelle que soit sa largeur. Le setup peut réutiliser le moteur 1.5.0 déjà installé au même endroit ; sinon il télécharge ce moteur vérifié et applique le petit correctif 1.5.2.

**Téléchargement conseillé : uniquement `Voxora-1.5.2-Setup.exe`.** L’installateur récupère automatiquement le moteur et le correctif nécessaires. Vous n’avez pas besoin de télécharger le ZIP du correctif vous-même.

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

Le bouton Parcourir permet de choisir le disque et le dossier d’installation. Avec un emplacement personnalisé, les modèles et les téléchargements restent sur ce même disque, dans le dossier Voxora choisi. L’installation par défaut conserve les données dans LocalAppData/Voxora. L’emplacement choisi est mémorisé. Les connexions bloquées expirent, la pause répond immédiatement et un fichier GitHub indisponible est signalé clairement.

### Installation conseillée : un seul programme

Téléchargez **[Voxora-1.5.2-Setup.exe](https://github.com/SaruTeki/Voxora/releases/download/v1.5.2/Voxora-1.5.2-Setup.exe)** depuis [Releases](https://github.com/SaruTeki/Voxora/releases).

1. Lancez l’installateur : il télécharge l’application et l’installe pour votre compte Windows, sans droits administrateur. Si WebView2 manque, il installe le composant officiel après vérification de la signature Microsoft.
2. Ouvrez Voxora et choisissez les deux directions de traduction dans l’assistant.
3. Testez le micro et le son de Discord : restez silencieux les deux premières secondes, puis parlez ou jouez du son. Aucun son n’est sauvegardé.
4. Appliquez le réglage conseillé (NVIDIA + Small, ou processeur + Base), puis téléchargez uniquement les modèles manquants pour vos choix.
5. Terminez après validation des modèles et des deux tests audio. L’assistant reste accessible dans le menu ; « Plus tard » permet de poursuivre manuellement.

L’installateur reprend le téléchargement de l’application après une coupure. Les modèles de traduction prennent aussi en charge pause/reprise ; les modèles vocaux utilisent le cache avec reprise de Hugging Face. Relancez un téléchargement interrompu pour le reprendre. Le mode Automatique prépare français, anglais, allemand et espagnol ; une langue source précise limite les téléchargements aux directions nécessaires. Certaines traductions passent par l’anglais.

L’EXE d’installation est léger, mais il télécharge environ **1,75 Go** pour l’application, puis les modèles choisis. Prévoyez plusieurs Go libres. Internet est nécessaire pour télécharger ; la reconnaissance et la traduction fonctionnent ensuite hors ligne.

Stockage : environ **3,3 Go** pour l’application, **0,3 à 1,3 Go** pour les modèles usuels Base/Small et **1,75 Go** de téléchargement temporaire. L’installateur exige **7 Go libres** et supprime son ZIP téléchargé après une installation réussie. Les grands modèles peuvent demander plus d’espace.

### Version manuelle / portable

Pour obtenir la version 1.5.2 manuellement, extrayez d’abord le ZIP de l’application 1.5.0, puis [Voxora-1.5.2-Patch.zip](https://github.com/SaruTeki/Voxora/releases/download/v1.5.2/Voxora-1.5.2-Patch.zip) au même endroit, en fusionnant les dossiers Voxora et en remplaçant les fichiers. Le Setup EXE le fait automatiquement.

Téléchargez `Voxora-1.5.0-App-Windows.zip`, extrayez-le entièrement puis lancez `Voxora.exe`. Préparez les modèles dans l’assistant ou réutilisez un dossier `models/` compatible. Le [pack de modèles 1.4.0](https://github.com/SaruTeki/Voxora/releases/download/v1.4.0/Voxora-1.4.0-Models.zip) reste compatible : extrayez son dossier `Voxora/models/` dans la version portable pour disposer des quatre langues préparées.

La version installée conserve réglages et modèles dans `%LOCALAPPDATA%/Voxora` ; la version portable les conserve à côté de l’application. Gardez tous ses fichiers ensemble et ne copiez pas `data-location.txt` depuis une version installée vers la version portable.

Prérequis : Windows 10/11 64 bits, Microsoft Edge WebView2 et assez d’espace disque. Une carte NVIDIA et un pilote compatibles sont facultatifs ; le mode processeur est disponible. La vitesse et la qualité dépendent du PC, du modèle et du son.

## Utilisation

1. Dans Audio, choisissez la même sortie audio que Discord et sélectionnez votre microphone.
2. Choisissez les langues source et cible dans chaque colonne.
3. Démarrez l'écoute de la sortie audio et/ou du microphone.
4. Ouvrez les fenêtres de sous-titres et réglez leur style séparément dans Apparence.
5. Exportez chaque historique avec son propre bouton Exporter.

Les modèles préparés permettent l'utilisation hors ligne. « Préparer les modèles » nécessite internet pour télécharger les modèles manquants. Les autres langues proposées nécessitent des modèles compatibles. La détection automatique peut se tromper sur des phrases courtes ou dans le bruit : choisir une langue source précise améliore la prévisibilité. La reconnaissance et la traduction peuvent contenir des erreurs ; le traitement introduit un délai.

## Confidentialité

La reconnaissance et la traduction s'effectuent sur le PC. L'application ne sauvegarde pas le son. L'historique reste en mémoire sauf export volontaire ; les réglages et profils sont sauvegardés localement. Couper votre micro dans Discord ne coupe pas sa capture dans Voxora : utilisez « Arrêter » dans le canal microphone de Voxora.

L'interface charge une page locale dans WebView2. Windows, WebView2 et les bibliothèques tierces ont leurs propres comportements et conditions. Le téléchargement de modèles contacte leurs services d'hébergement.

## Sources et composants

Les instructions de lancement depuis les sources sont dans le [guide anglais](README.md#run-from-source) et celles du lanceur dans [BUILD.md](BUILD.md). L'EXE seul ne suffit pas : il démarre le Python portable situé à côté. Voir [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) pour les composants et les conditions applicables. Voxora est utilisable gratuitement selon la [licence Voxora Free-Use](LICENSE). La modification du code propre à Voxora et sa redistribution nécessitent l’accord écrit de SaruTeki, sous réserve des droits prévus par la loi et des conditions de GitHub. Les réglages et la personnalisation proposés dans l’application restent autorisés. Les composants tiers conservent leurs propres licences. Ce n’est pas une licence open source.

## Signaler un problème

Utilisez [Issues](https://github.com/SaruTeki/Voxora/issues), avec votre version de Windows, le mode GPU/processeur et les étapes pour reproduire le problème. Retirez les conversations privées des captures et journaux avant publication.
