# Voxora 1.6.1 — Clean uninstall from the app

Download **Voxora-1.6.1-Setup.exe only**. Keep `Voxora-1.6.1-Update.zip` and `Voxora-1.6.1-Update.json` with the release for in-app updates.

## Clean uninstall

- **Uninstall from Voxora:** **Help & diagnostics > Uninstall Voxora** closes Voxora, removes its application files, its shortcuts and its Windows entry, then asks whether to keep your settings and models.
- **Keep or delete your data:** *Keep settings and models* removes the application and keeps settings, models, profiles and downloaded voices for a future installation. *Delete everything* also removes the data folder. The choice is shown with the data folder path before anything is deleted.
- **No more Windows lock:** Voxora closes first and the uninstaller waits for its files to be released before deleting them. Windows Explorer no longer reports that the folder is in use.
- **Windows Settings:** Voxora now appears in **Windows Settings > Apps > Installed apps**. A Start menu shortcut **Uninstall Voxora** and `Uninstall.exe` in the application folder open the same uninstaller. It works in French, English, German and Spanish.
- **Safe paths:** the uninstaller only removes Voxora folders, shortcuts and registry entries. It refuses to delete protected folders such as the user profile.

## Installer

- Run `Voxora-1.6.1-Setup.exe` on an existing installation to update in place. Only application files are replaced; the Python runtime, settings and models stay in place.
- In-app updates from 1.6.0 include the uninstaller and register Voxora in Windows Settings on the next start.
- Windows SmartScreen may warn because the setup is not code-signed.

## Français

**Téléchargez uniquement `Voxora-1.6.1-Setup.exe`.** Joignez `Voxora-1.6.1-Update.zip` et `Voxora-1.6.1-Update.json` à la release pour les mises à jour dans l’application.

### Désinstallation propre

- **Désinstaller depuis Voxora :** **Aide et diagnostic > Désinstaller Voxora** ferme Voxora, supprime les fichiers de l’application, ses raccourcis et son entrée Windows, puis demande si vous gardez vos réglages et modèles.
- **Garder ou supprimer vos données :** *Garder les réglages et les modèles* retire l’application et conserve les réglages, modèles, profils et voix téléchargées pour une prochaine installation. *Tout supprimer* efface aussi le dossier de données. Le choix affiche le chemin du dossier de données avant toute suppression.
- **Plus de blocage Windows :** Voxora se ferme d’abord et le désinstalleur attend que ses fichiers soient libérés avant de les supprimer. L’Explorateur Windows ne dit plus que le dossier est utilisé.
- **Paramètres Windows :** Voxora apparaît désormais dans **Paramètres Windows > Applications > Applications installées**. Un raccourci **Désinstaller Voxora** du menu Démarrer et `Uninstall.exe` dans le dossier de l’application ouvrent le même désinstalleur. Il fonctionne en français, anglais, allemand et espagnol.
- **Chemins sûrs :** le désinstalleur ne supprime que les dossiers, raccourcis et entrées de registre de Voxora. Il refuse de supprimer des dossiers protégés comme le profil utilisateur.

### Installateur

- Lancez `Voxora-1.6.1-Setup.exe` sur une installation existante pour la mettre à jour sur place. Seuls les fichiers de l’application sont remplacés ; le moteur Python, les réglages et les modèles sont conservés.
- La mise à jour intégrée depuis la 1.6.0 installe le désinstalleur et enregistre Voxora dans les paramètres Windows au prochain démarrage.
- Windows SmartScreen peut afficher un avertissement, car l’installateur n’est pas signé.
