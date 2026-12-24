# Voxora

![Version](https://img.shields.io/badge/version-1.7.1-c4a7ff?style=flat-square)
![Plattform](https://img.shields.io/badge/plattform-Windows%2010%2F11%20x64-9d78ec?style=flat-square)
![Offline](https://img.shields.io/badge/offline%20nach%20den%20Modellen-93e0be?style=flat-square)
![Engine](https://img.shields.io/badge/engine-Rust%20%2B%20Tauri-c4a7ff?style=flat-square)

[English](README.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Español](README.es.md)

Kostenlose lokale Spracherkennung und Übersetzung für Windows und Discord, mit Live-Untertiteln in einem einzigen Fenster.

**[Voxora-1.7.1-Rust-Setup.exe herunterladen](https://github.com/SaruTeki/Voxora/releases/download/v1.7.1/Voxora-1.7.1-Rust-Setup.exe)** — das Offline-Setup (etwa **31 MB**). NVIDIA-Nutzer können zusätzlich das optionale [CUDA-Paket](https://github.com/SaruTeki/Voxora/releases/download/v1.7.1/Voxora-1.7.1-CUDA-Pack.zip) (etwa 419 MB) herunterladen; der Einrichtungsassistent lädt es automatisch, wenn NVIDIA gewählt ist. Siehe die [Versionshinweise zu 1.7.1](https://github.com/SaruTeki/Voxora/releases/tag/v1.7.1) oder [alle Versionen](https://github.com/SaruTeki/Voxora/releases).

## Neu in 1.7.1

- **Flackern der Live-Untertitel behoben.** Jede Vorschau hält die Übersetzung nun sichtbar bis zur nächsten Aktualisierung, sodass die Zeile während des Sprechens nach einer Pause, die länger als die Anzeigedauer ist, nicht mehr verschwindet und wieder erscheint. Die Sitzungskarte zeigt außerdem **LIVE**, während ein Kanal zuhört, auch vor der ersten Zeile oder nachdem die vorherige Zeile abgelaufen ist.
- **In Rust mit Tauri neu geschrieben.** Die Anwendung enthält keine Python-Laufzeit mehr und braucht keine. Die Oberfläche bleibt das gleiche Ein-Fenster-Layout, angetrieben von nativen Rust-Motoren.
- **31-MB-Setup statt 1,73 GB.** Das Setup enthält die Anwendung und ihre Motoren; Whisper-Modelle, Argos-Sprachpakete und Piper-Stimmen werden bei Bedarf heruntergeladen. Das NVIDIA-CUDA-Paket (419 MB) ist ein separater optionaler Download.
- **Schnellerer Start und weniger Speicher.** Gemessen auf unserem Test-PC (Intel i5-10400, NVIDIA RTX 3060): Das Fenster erscheint in etwa 0,25 s statt in 3–4 s; der Voxora-Prozess nutzt etwa 31–44 MB statt etwa 245 MB; der gesamte Prozessbaum mit WebView2 nutzt etwa 457 MB statt etwa 660 MB.
- **Erkennung und Übersetzung in Rust.** Whisper läuft über whisper.cpp mit GGML-Modellen (`tiny`, `base`, `small`, `medium`, `large-v3`, `turbo`) auf dem Prozessor oder auf einer NVIDIA-GPU mit dem CUDA-Paket. Die Übersetzung nutzt Argos-Pakete mit CTranslate2 und SentencePiece in Rust. Alles funktioniert offline, sobald die Modelle vorbereitet sind.
- **Gleiche Oberfläche und Funktionen.** Zwei Audiokanäle (Discord-/Desktop-Ausgabe und Mikrofon), schwebende Untertitelfenster, Profile, Verlauf und TXT/JSON-Export, herunterladbare Piper-Stimmen, Windows-Stimmen, Einrichtungsassistent, technisches Protokoll, Diagnosebericht, In-App-Updates und saubere Deinstallation.
- **Läuft neben 1.6.1.** Voxora 1.7.1 nutzt `%LOCALAPPDATA%\Programs\VoxoraRust` und speichert Daten in `%LOCALAPPDATA%\Voxora-rs`. Verknüpfung und Windows-Eintrag heißen **Voxora (Rust)**. Die Installation 1.6.1 und ihre Daten in `%LOCALAPPDATA%\Voxora` bleiben unverändert. Einstellungen, Modelle und Stimmen werden noch nicht automatisch übernommen.
- **Leistung.** In unseren Tests ist die CUDA-Erkennung etwas schneller als in 1.6.1 (etwa 0,31 s statt 0,38 s pro Testsatz), mit etwa 0,8 GB VRAM in beiden Versionen. CPU-Erkennung (etwa 6,8 s statt 2,5 s) und Argos-Übersetzung (etwa 0,57 s statt 0,05 s pro kurzem Satz) sind langsamer als in 1.6.1.

## Eine neue Oberfläche, ein Fenster für alles

- **Gespräch** — zwei Live-Sitzungskarten für **Was ich höre** (Discord/Desktop-Ausgabe) und **Meine Stimme** (Mikrofon), jeweils mit eigenem Sprachpaar, Pegelanzeige und Start/Stopp-Schaltfläche; zwei Bereiche mit der aktuellen Zeile und früheren Zeilen; und eine seitliche **Darstellung**-Schublade, um Untertitel ohne Verlassen des Gesprächs anzupassen.
- **Audio** — Discord-Ausgabe und Mikrofon wählen, beide mit Live-Pegelanzeigen testen, pro Kanal einen eigenen Schwellenwert setzen, eine Wiedergabestimme wählen und die Reaktionszeit der Untertitel anpassen.
- **Darstellung** — getrennte Stile für beide schwebenden Untertitelfenster (Schrift, Größe, Deckkraft, Farben mit Farbwähler, Ausrichtung, rahmenloser Modus, Originaltext, Anzeigedauer) mit Live-Vorschau und Zurücksetzen.
- **Profile** — Kombinationen aus Sprachen, Audioerfassung und Stil speichern und wieder laden.
- **Modelle** — Whisper-Modelle, Rechengerät (CPU oder NVIDIA) und Übersetzungssprachen wählen, Installiertes sehen und nur fehlende Modelle mit Pause und Fortsetzen herunterladen.
- **Verlauf** — zusammengeführte oder kanalgetrennte Ansicht, Suche und TXT/JSON-Export. Der Verlauf bleibt bis zum Export im Arbeitsspeicher.
- **Hilfe & Diagnose** — Übersicht zu Version, Windows, GPU und Modell; Zustand der Installation; lokales technisches Protokoll; Diagnosebericht kopieren oder speichern; In-App-Updates von GitHub mit SHA-256-Prüfung; und Deinstallation.
- **Einrichtungsassistent** — geführte Sprachwahl, Audiotests, empfohlene Einstellungen (NVIDIA + Small oder CPU + Base) und Download nur der fehlenden Teile.

## Screenshots

Voxora 1.7.1, englische Oberfläche. Diese Aufnahmen verwenden Demodaten.

![Voxora — Gespräch mit Live-Untertiteln und dem Darstellungsbereich](docs/screenshots/conversation.png)

| | |
|:---:|:---:|
| **Darstellung** — getrennte Stile für beide Untertitelfenster<br>![Voxora — Darstellung](docs/screenshots/appearance.png) | **Audio** — Geräte, Tests und Schwellenwerte<br>![Voxora — Audio](docs/screenshots/audio.png) |
| **Verlauf** — zusammengeführte Ansicht, Suche und Export<br>![Voxora — Verlauf](docs/screenshots/history.png) | **Hilfe & Diagnose** — Protokoll, Bericht und Updates<br>![Voxora — Hilfe & Diagnose](docs/screenshots/help.png) |
| **Modelle** — Whisper und Übersetzungssprachen<br>![Voxora — Modelle](docs/screenshots/models.png) | **Profile** — gespeicherte Sprach-, Audio- und Stileinstellungen<br>![Voxora — Profile](docs/screenshots/profiles.png) |

<details>
<summary>Einrichtungsassistent</summary>

![Voxora — Einrichtungsassistent](docs/screenshots/assistant.png)

</details>

## Funktionen

- **Zwei unabhängige Audiokanäle:** Discord/Desktop-Ausgabe (**Was ich höre**) und Mikrofon (**Meine Stimme**), jeweils mit eigenem Sprachpaar, Schwellenwert und Untertiteln.
- **Zwei schwebende Untertitelfenster:** jedes mit eigener Schrift, Größe, Farben, Deckkraft, Ausrichtung, rahmenlosem Modus und Originaltext.
- **Herunterladbare Stimmen:** 131 kostenlose Piper-Stimmen für 25 Sprachen; lade sie in der App herunter und spiele Übersetzungen offline mit der integrierten Piper-Engine (ONNX Runtime und eSpeak NG) ab. Windows-Stimmen bleiben verfügbar.
- **Lokale Erkennung und Übersetzung:** whisper.cpp mit GGML-Whisper-Modellen und Argos Translate mit CTranslate2. Nach der Modellvorbereitung offline nutzbar. NVIDIA-Beschleunigung mit optionalem CUDA-Paket oder CPU-Modus.
- **Sprachen:** 25 Sprachen für Stimmen, Erkennung und Übersetzung (automatische Erkennung plus 24 Sprachen) und eine Oberfläche auf Deutsch, Englisch, Französisch und Spanisch. Whisper-Modelle werden bei Bedarf heruntergeladen; Argos-Übersetzungspakete werden für die gewählten Richtungen vorbereitet, bei Bedarf mit Englisch als Brücke.
- **Verlauf und Profile:** Zeilen bleiben während des Zuhörens im Speicher, zusammengeführt oder pro Kanal, mit Suche und TXT/JSON-Export; speichere eine komplette Einrichtung als Profil.
- **Assistent, Updates und saubere Deinstallation:** kleines eigenständiges Setup, In-App-Updates von GitHub, saubere Deinstallation mit optionalem Behalten von Einstellungen und Modellen, lokales technisches Protokoll und Diagnosebericht per Klick, ohne Audio oder Untertitel.

Voxora erfasst die gesamte ausgewählte Windows-Audioausgabe, einschließlich anderer Anwendungen. Einzelne Discord-Nutzer werden nicht isoliert oder als Sprecher identifiziert. Mikrofon- und Desktop-Untertitel laufen unabhängig. Um einem Freund die Übersetzung deiner Stimme zu zeigen, teile selbst das Fenster **Voxora — Meine Stimme** in Discord oder OBS.

## Download und Installation (Windows)

Lade **[Voxora-1.7.1-Rust-Setup.exe](https://github.com/SaruTeki/Voxora/releases/download/v1.7.1/Voxora-1.7.1-Rust-Setup.exe)** unter [Releases](https://github.com/SaruTeki/Voxora/releases) herunter.

1. Schließe Voxora und starte dann das Setup. Es installiert die Anwendung für dein Windows-Konto ohne Administratorrechte in `%LOCALAPPDATA%\Programs\VoxoraRust`. Es prüft seinen eingebetteten Inhalt per SHA-256, bevor es ihn entpackt. Es wird keine Python-Laufzeit installiert. Für eine stille Installation: `Voxora-1.7.1-Rust-Setup.exe --silent --no-launch`.
2. Öffne Voxora. Der Einrichtungsassistent hilft bei der Wahl beider Richtungen, beim Testen beider Audiogeräte, beim Anwenden der empfohlenen Einstellungen und beim Laden nur der fehlenden Teile. Bei NVIDIA lädt der Assistent das optionale CUDA-Paket (etwa 419 MB) und installiert es im Voxora-Datenordner.
3. Teste unter **Audio** beide Geräte: zuerst zwei Sekunden still bleiben, dann sprechen oder Discord-Audio abspielen. Es wird kein Audio gespeichert.
4. Übernimm die Empfehlung (NVIDIA + Small oder CPU + Base) und lade nur fehlende Whisper-Modelle und Argos-Pakete für deine Auswahl.
5. Schließe den Assistenten ab, sobald Modelle und Audiotests bereit sind. Du kannst ihn in der Seitenleiste als **Assistent** erneut öffnen oder „Später“ wählen.

Voxora legt eine Verknüpfung **Voxora (Rust)** auf dem Desktop und im Startmenü an und registriert **Voxora (Rust)** unter **Windows-Einstellungen > Apps > Installierte Apps**. Daten (Einstellungen, Profile, Modelle, CUDA-Paket und Stimmen) liegen in `%LOCALAPPDATA%\Voxora-rs`. Mit `VOXORA_DATA_DIR` wählst du einen anderen Ordner.

Voxora aktualisiert sich unter **Hilfe & Diagnose > Voxora aktualisieren**: **Nach Updates suchen** findet die neueste GitHub-Version, und **Jetzt aktualisieren** lädt das neue Setup, prüft dessen SHA-256, schließt Voxora, installiert das Update und startet die App neu. Updates behalten deine Daten. Gibt es kein Rust-Update-Manifest, öffnet die Karte die Release-Seite.

Um Voxora zu deinstallieren, nutze **Hilfe & Diagnose > Uninstall Voxora**, **Windows-Einstellungen > Apps > Installierte Apps > Voxora (Rust) > Deinstallieren** oder `Uninstall.exe` im Anwendungsordner. Voxora wird zuerst geschlossen und entfernt dann seine Dateien, Verknüpfungen und den Windows-Eintrag; du wählst, ob Einstellungen, Modelle und Stimmen in `%LOCALAPPDATA%\Voxora-rs` behalten oder gelöscht werden.

Die Setup-Datei ist etwa **31 MB (30,8 MiB)** groß. Voraussetzungen: Windows 10/11 (64 Bit) und Microsoft Edge WebView2 Runtime (in Windows 11 und aktuellen Windows-10-Versionen enthalten; installiere es bei Bedarf von Microsoft). Das Setup installiert WebView2 nicht. Eine kompatible NVIDIA-Karte mit aktuellem Treiber ist optional; das CUDA-Paket belegt entpackt etwa 0,6 GB. Internet ist für Modelle, das CUDA-Paket und Stimmen nötig. Nach der Modellvorbereitung funktionieren Erkennung und Übersetzung offline. Windows SmartScreen kann warnen, da das Setup nicht signiert ist.

Speicherplatz: etwa **85 MB** für die installierte Anwendung, **0,3–1,3 GB** für übliche Base/Small-Modelle und **0,6 GB** mehr mit dem CUDA-Paket. Größere Whisper-Modelle können mehrere GB benötigen.

### Nebeneinander mit Voxora 1.6.1

Voxora 1.7.1 ist eine separate Rust-Anwendung. Sie installiert in `%LOCALAPPDATA%\Programs\VoxoraRust` und nutzt `%LOCALAPPDATA%\Voxora-rs`; Voxora 1.6.1 und seine Daten in `%LOCALAPPDATA%\Voxora` bleiben unverändert. Du kannst beide Versionen behalten. Einstellungen, Profile, heruntergeladene Stimmen und Modelle werden nicht automatisch übernommen: Wähle deine Sprachen und lade die nötigen Modelle in 1.7.1.

Voraussetzungen: Windows 10/11 (64 Bit), Microsoft Edge WebView2 Runtime und genügend Speicherplatz. Eine kompatible NVIDIA-Karte mit Treiber ist optional; CPU-Modus ist verfügbar. Leistung und Qualität hängen von Rechner, Modell und Audio ab.

## Erste Schritte

1. Öffne **Audio**, wähle dieselbe Ausgabe wie Discord und dein Mikrofon. Teste beide und passe die Schwellenwerte an, falls Hintergrundgeräusche Zeilen auslösen. Um Übersetzungen vorlesen zu lassen, lade unter **Herunterladbare Stimmen** eine Stimme herunter und wähle sie unter **Wiedergabestimme**.
2. Öffne **Gespräch** und wähle in jedem Bereich die gesprochene und die gelesene Sprache.
3. Starte **Was ich höre** und/oder **Meine Stimme** mit den Schaltflächen auf den Sitzungskarten.
4. Öffne ein schwebendes Untertitelfenster und passe jeden Stil einzeln unter **Darstellung** (oder in der seitlichen Schublade) an.
5. Durchsuche die Zeilen im **Verlauf** und exportiere die aktive Ansicht als TXT oder JSON. Speichere deine liebste Einrichtung in **Profile**.

Vorbereitete Modelle ermöglichen Offline-Nutzung. Zum Herunterladen fehlender Modelle über „Modelle vorbereiten“ ist Internet nötig. Die automatische Spracherkennung kann bei kurzen Sätzen oder Hintergrundgeräuschen Fehler machen; eine feste Ausgangssprache ist oft zuverlässiger. Erkennung und Übersetzung können Fehler enthalten und benötigen Verarbeitungszeit.

## Datenschutz

Erkennung und Übersetzung laufen lokal. Die Anwendung speichert kein Audio. Der Verlauf bleibt im Arbeitsspeicher, sofern du ihn nicht selbst exportierst. Einstellungen und Profile werden lokal gespeichert. Das Protokoll speichert nur technische Ereignisse, niemals Audio oder Untertitel. Das Stummschalten in Discord stoppt die Mikrofonerfassung in Voxora nicht: Verwende dort die Stopptaste des Mikrofonkanals.

Die Oberfläche verwendet eine lokale WebView2-Seite. Windows, WebView2 und Drittanbieterbibliotheken haben eigene Verhaltensweisen und Bedingungen. Beim Herunterladen zusätzlicher Modelle werden deren Download-Dienste kontaktiert (Hugging Face und der Argos-Paketindex). Der Download des CUDA-Pakets und von Stimmen kontaktiert GitHub und Hugging Face; die Dateien bleiben im Datenordner von Voxora, bis du sie löschst.

## Quellcode und Komponenten

Die Anwendung ist in Rust mit Tauri geschrieben. Voraussetzungen: Windows 64 Bit, Rust stable mit der GNU-Toolchain `x86_64-pc-windows-gnu` und `w64devkit` in `%LOCALAPPDATA%\Programs\w64devkit\w64devkit`. Aus PowerShell:

```powershell
.\rust\build.ps1
.\rust\target\debug\voxora-desktop.exe
```

Das Skript bereitet die lokalen GNU-Werkzeuge und Ninja vor und startet dann Cargo. Für einen direkten `cargo`-Aufruf setze denselben `PATH` und `CMAKE_GENERATOR=Ninja` wie in [rust/README.md](rust/README.md). Der Debug-Build enthält die Oberflächensonde und die Selbsttest-Funktionen der Motoren.

Das Skript `rust/package.py` nutzt Python 3 nur auf dem Build-Rechner, um Setup und CUDA-Paket zu bauen; die installierte Anwendung nutzt kein Python. Starte `python .\rust\package.py` nach dem Build oder `python .\rust\package.py --skip-build`, um vorhandene Release-Binärdateien wiederzuverwenden. Die Ausgaben liegen in `rust/dist/`. Siehe [rust/README.md](rust/README.md) und [BUILD.md](BUILD.md) für native Motoren, Aufbau des Installers, Kommandozeilenoptionen und Tests.

Komponenten und Bedingungen stehen in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). Voxora 1.7.1 nutzt whisper.cpp, CTranslate2, Argos-Translate-Sprachpakete, SentencePiece, Piper, eSpeak NG, ONNX Runtime, Tauri, WebView2 und weitere Drittanbieterkomponenten; deren Lizenzen bleiben gültig. Voxora darf gemäß der [Voxora Free-Use License](LICENSE) kostenlos genutzt werden. Änderungen am Voxora-spezifischen Code und dessen Weiterverteilung benötigen die schriftliche Zustimmung von SaruTeki, vorbehaltlich gesetzlicher Rechte und der GitHub-Bedingungen. Einstellungen und die in der Anwendung angebotene Anpassung der Darstellung bleiben erlaubt. Drittanbieterkomponenten behalten ihre eigenen Lizenzen. Dies ist keine Open-Source-Lizenz.

## Fehler melden

Nutze [Issues](https://github.com/SaruTeki/Voxora/issues). Gib Windows-Version, GPU-/CPU-Modus und Schritte zur Reproduktion an. Entferne private Gespräche aus Screenshots und Protokollen, bevor du sie veröffentlichst.

Klicke am unteren Rand der Seitenleiste auf **Diagnose kopieren**, um Version, Windows-Build, GPU, Modell und letzten Fehler zu kopieren. Die dort genannte Datei `journal.log` enthält nur technische Ereignisse: kein Audio und keine Untertitel.
