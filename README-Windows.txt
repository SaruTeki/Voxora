VOXORA 1.6.0 — LOCAL VOICE SUBTITLES

EASY INSTALLATION AND UPDATE
Download Voxora-1.6.0-Setup.exe from the official release:
https://github.com/SaruTeki/Voxora/releases/tag/v1.6.0
Close Voxora before installing or updating. Setup contains the application and
its Python runtime, checks its payload, and installs for your Windows account
without administrator rights. Microsoft WebView2 is installed if needed, after
checking Microsoft's digital signature. The first-launch assistant prepares only
the missing models for your chosen languages. No Patch ZIP is needed.

If Voxora is already installed, Setup detects it and offers "Update Voxora".
The quick update replaces only the application files. The Python runtime, your
settings and your models stay in place; a full reinstallation is not needed.

Voxora can also check for updates in Help & diagnostics > Update Voxora.
"Check for updates" finds the latest GitHub release. "Update now" downloads
the update package, verifies its SHA-256, installs it and restarts Voxora.
Settings, models and the Python runtime stay in place.

DOWNLOADABLE VOICES
The Audio page includes a Downloadable voices card with 131 free Piper voices
for the 25 languages of Voxora. Filter by language and download a voice with
progress, pause and resume. Each voice is checked after download (size and MD5)
and stored in the Voxora data folder (voices/piper). It then reads translations
offline. Delete a voice in the card to free disk space. The Playback voice list
shows downloaded voices first, then Windows voices; Automatic mode prefers a
downloaded voice for the target language. Downloading a voice needs internet
once. Windows voices stay available as a fallback.

DISK SPACE
Application files: approximately 3.4 GB.
Typical Base/Small speech and translation models: approximately 0.3–1.3 GB.
Setup file: approximately 1.73 GB. Setup requires 7 GB of free space.
An update needs about 100 MB of free space. Voices take about 20–140 MB each.
Larger models can need more space.

FIRST LAUNCH
Choose both translation directions, test each audio device, apply the suggested
settings, then prepare the models. For each audio test, stay silent for the
first two seconds, then speak or play Discord audio. No audio is saved.
Installed settings and models are kept in %LOCALAPPDATA%/Voxora.

PORTABLE VERSION
No separate portable ZIP is published for 1.6.0. The setup installs the
application and its runtime together. Do not copy data-location.txt from an
installed version into a portable folder.

PRIVACY AND LIMITATIONS
Desktop listening captures all sound from the selected output, not just Discord.
Microphone and desktop channels have separate Stop buttons, subtitle windows,
styles and history exports. Muting Discord does not stop Voxora's microphone.
History is only saved when you explicitly export it. The local support journal
stores technical events only: no audio and no subtitle text. Recognition and
translation run locally after model preparation. Errors and processing delays
remain possible.

LICENSE
Free use. Changes to Voxora-specific code and redistribution require written
permission from SaruTeki, subject to applicable law and GitHub terms. Third-party
components retain their own licenses. See LICENSE and THIRD_PARTY_NOTICES.md.

Translated project guides: README.fr.md, README.de.md, README.es.md.

VERSION 1.6.0
Use the navigation rail for Conversation, Audio, Appearance, Models, History,
Profiles, Help & diagnostics. The setup assistant appears automatically once
and remains available from Setup in the sidebar.
