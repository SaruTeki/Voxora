VOXORA 1.5.1 — LOCAL VOICE SUBTITLES

EASY INSTALLATION
Download Voxora-1.5.1-Setup.exe from the official release:
https://github.com/SaruTeki/Voxora/releases/tag/v1.5.1
Setup downloads the application and the first-launch assistant prepares only
the missing models needed for your chosen languages. Interrupted downloads
can be resumed. Microsoft WebView2 is installed if needed, after checking
Microsoft's digital signature.

DISK SPACE
Application files: approximately 3.3 GB.
Typical Base/Small speech and translation models: approximately 0.3–1.3 GB.
Temporary application download: approximately 1.75 GB, removed after a
successful installation. Setup requires 7 GB of free space. Larger models
chosen later can require more space.

FIRST LAUNCH
Choose both translation directions, test each audio device, apply the suggested
settings, then prepare the models. For each audio test, stay silent for the
first two seconds, then speak or play Discord audio. No audio is saved.
Installed settings and models are kept in %LOCALAPPDATA%/Voxora.

PORTABLE VERSION
Extract every file and run Voxora.exe. Launch.cmd and Launch.vbs are optional
shortcuts to the same executable. Keep python/ and models/ with the application.
The complete portable package includes Base, Small and prepared French,
English, German and Spanish translation models. The runtime-only ZIP downloads
missing models through the assistant. Portable settings stay in its folder.
Do not copy data-location.txt from an installed version into a portable folder.

PRIVACY AND LIMITATIONS
Desktop listening captures all sound from the selected output, not just Discord.
Microphone and desktop channels have separate Stop buttons, subtitle windows,
styles and history exports. Muting Discord does not stop Voxora's microphone.
History is only saved when you explicitly export it. Recognition and translation
run locally after model preparation. Errors and processing delays remain possible.

LICENSE
Free use. Changes to Voxora-specific code and redistribution require written
permission from SaruTeki, subject to applicable law and GitHub terms. Third-party
components retain their own licenses. See LICENSE and THIRD_PARTY_NOTICES.md.

Translated project guides: README.fr.md, README.de.md, README.es.md.

VERSION 1.5.1
Select models and languages using the Models page. Installed files are kept.
The setup assistant appears automatically once and remains available from Setup
in the sidebar. Setup downloads all required runtime and update files itself.
