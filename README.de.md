# Voxora

![Version](https://img.shields.io/badge/version-1.6.1-c4a7ff?style=flat-square)
![Plattform](https://img.shields.io/badge/plattform-Windows%2010%2F11%20x64-9d78ec?style=flat-square)
![Offline](https://img.shields.io/badge/offline%20nach%20den%20Modellen-93e0be?style=flat-square)

[English](README.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Español](README.es.md)

Kostenlose lokale Spracherkennung und Übersetzung für Windows und Discord, mit Live-Untertiteln in einem einzigen Fenster.

**[Voxora-1.6.1-Setup.exe herunterladen](https://github.com/SaruTeki/Voxora/releases/download/v1.6.1/Voxora-1.6.1-Setup.exe)** — das vollständige Offline-Setup (etwa 1,73 GB). Keine Patch-ZIP nötig. Siehe die [Versionshinweise zu 1.6.1](https://github.com/SaruTeki/Voxora/releases/tag/v1.6.1) oder [alle Versionen](https://github.com/SaruTeki/Voxora/releases).

## Neu in 1.6.1

- **Deinstallieren aus Voxora:** **Hilfe & Diagnose > Voxora deinstallieren** schließt Voxora, entfernt die Anwendungsdateien, die Verknüpfungen und den Windows-Eintrag und fragt dann, ob deine Einstellungen und Modelle behalten werden sollen.
- **Daten behalten oder löschen:** Behalte Einstellungen, Modelle, Profile und heruntergeladene Stimmen für eine spätere Installation oder lösche alles. Das Deinstallationsprogramm wartet, bis Voxora seine Dateien freigibt; Windows blockiert den Ordner nicht mehr.
- **Windows-Einstellungen:** Voxora erscheint unter **Windows-Einstellungen > Apps > Installierte Apps**, und eine Startmenü-Verknüpfung öffnet dasselbe Deinstallationsprogramm.

## Eine neue Oberfläche, ein Fenster für alles

Voxora 1.5 bringt eine neue Ein-Fenster-Oberfläche mit einer Navigationsleiste:

- **Gespräch** — zwei Live-Sitzungskarten für **Was ich höre** (Discord/Desktop-Ausgabe) und **Meine Stimme** (Mikrofon), jeweils mit eigenem Sprachpaar, Pegelanzeige und Start/Stopp-Schaltfläche; zwei Bereiche mit der aktuellen Zeile und früheren Zeilen; und eine seitliche **Darstellung**-Schublade, um Untertitel ohne Verlassen des Gesprächs anzupassen.
- **Audio** — Discord-Ausgabe und Mikrofon wählen, beide mit Live-Pegelanzeigen testen, pro Kanal einen eigenen Schwellenwert setzen und die Reaktionszeit der Untertitel anpassen.
- **Darstellung** — getrennte Stile für beide schwebenden Untertitelfenster (Schrift, Größe, Deckkraft, Farben mit Farbwähler, Ausrichtung, rahmenloser Modus, Originaltext, Anzeigedauer) mit Live-Vorschau und Zurücksetzen.
- **Profile** — Kombinationen aus Sprachen, Audioerfassung und Stil speichern und wieder laden.
- **Modelle** — Whisper-Modelle und Übersetzungssprachen wählen, Installiertes sehen und nur fehlende Modelle mit Pause und Fortsetzen herunterladen.
- **Verlauf** — zusammengeführte oder kanalgetrennte Ansicht, Suche und TXT/JSON-Export. Der Verlauf bleibt bis zum Export im Arbeitsspeicher.
- **Hilfe & Diagnose** — Übersicht zu Version, Windows, GPU und Modell; Zustand der Installation; lokales technisches Protokoll; Diagnosebericht kopieren oder speichern; und In-App-Updates von GitHub mit SHA-256-Prüfung und automatischem Neustart.
- **Einrichtungsassistent** — geführte Sprachwahl, Audiotests, empfohlene Einstellungen (NVIDIA + Small oder CPU + Base) und Download nur fehlender Modelle.

## Screenshots

Voxora, englische Oberfläche.

![Voxora — Gespräch mit Live-Untertiteln und Darstellungs-Schublade](docs/screenshots/conversation.png)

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
- **Herunterladbare Stimmen:** 131 kostenlose Piper-Stimmen für 25 Sprachen; lade sie in der App herunter und spiele Übersetzungen offline ab. Windows-Stimmen bleiben verfügbar.
- **Lokale Erkennung und Übersetzung:** faster-whisper mit Silero VAD und Argos Translate. Nach der Modellvorbereitung offline nutzbar. NVIDIA-Beschleunigung oder CPU-Modus.
- **Sprachen:** 25 Sprachen für Stimmen, Erkennung und Übersetzung (automatische Erkennung plus 24 Sprachen) und eine Oberfläche auf Deutsch, Englisch, Französisch und Spanisch. Übersetzungsmodelle werden bei Bedarf vorbereitet; Englisch dient bei Bedarf als Brücke.
- **Verlauf und Profile:** Zeilen bleiben während des Zuhörens im Speicher, zusammengeführt oder pro Kanal, mit Suche und TXT/JSON-Export; speichere eine komplette Einrichtung als Profil.
- **Assistent, Updates und saubere Deinstallation:** eigenständiges Setup, schnelles Update an Ort und Stelle, In-App-Updates von GitHub, saubere Deinstallation mit optionalem Behalten von Einstellungen und Modellen, lokales technisches Protokoll und Diagnosebericht per Klick, ohne Audio oder Untertitel.

Voxora erfasst die gesamte ausgewählte Windows-Audioausgabe, einschließlich anderer Anwendungen. Einzelne Discord-Nutzer werden nicht isoliert oder als Sprecher identifiziert. Mikrofon- und Desktop-Untertitel laufen unabhängig. Um einem Freund die Übersetzung deiner Stimme zu zeigen, teile selbst das Fenster **Voxora — Meine Stimme** in Discord oder OBS.

## Download und Installation (Windows)

Lade **[Voxora-1.6.1-Setup.exe](https://github.com/SaruTeki/Voxora/releases/download/v1.6.1/Voxora-1.6.1-Setup.exe)** unter [Releases](https://github.com/SaruTeki/Voxora/releases) herunter.

1. Schließe Voxora und starte dann das Setup. Es installiert die Anwendung und ihre Python-Laufzeit ohne Administratorrechte für dein Windows-Konto. Es prüft seinen Inhalt und installiert bei Bedarf Microsoft WebView2 nach Signaturprüfung.
2. Öffne Voxora. Der Einrichtungsassistent hilft bei der Wahl beider Richtungen, beim Testen beider Audiogeräte, beim Anwenden der empfohlenen Einstellungen und beim Laden nur fehlender Modelle.
3. Teste unter **Audio** beide Geräte: zuerst zwei Sekunden still bleiben, dann sprechen oder Discord-Audio abspielen. Es wird kein Audio gespeichert.
4. Übernimm die Empfehlung (NVIDIA + Small oder CPU + Base) und lade nur fehlende Modelle für deine Auswahl.
5. Schließe den Assistenten ab, sobald Modelle und Audiotests bereit sind. Du kannst ihn in der Seitenleiste als **Assistent** erneut öffnen oder „Später“ wählen.

Ist Voxora bereits installiert, erkennt das Setup es und bietet **Voxora aktualisieren** an. Dieses schnelle Update ersetzt nur die Anwendungsdateien und entfernt den alten Ordner `__pycache__`; Python-Laufzeit, Einstellungen und Modelle bleiben erhalten.

Voxora kann sich auch unter **Hilfe & Diagnose > Voxora aktualisieren** selbst aktualisieren: **Nach Updates suchen** findet die neueste GitHub-Version, und **Jetzt aktualisieren** lädt das Update-Paket, prüft dessen SHA-256, installiert es und startet Voxora neu. Gibt es kein Update-Paket, öffnet die Karte die Release-Seite.

Um Voxora zu deinstallieren, nutze **Hilfe & Diagnose > Voxora deinstallieren**, **Windows-Einstellungen > Apps > Installierte Apps**, die Startmenü-Verknüpfung **Voxora deinstallieren** oder `Uninstall.exe` im Anwendungsordner. Voxora wird zuerst geschlossen und entfernt dann seine Dateien; du wählst, ob Einstellungen und Modelle behalten oder gelöscht werden.

Über Durchsuchen kannst du Laufwerk und Installationsordner wählen. Bei einem eigenen Speicherort bleiben Modelle und Downloads auf demselben Laufwerk im gewählten Voxora-Ordner. Standardmäßig bleiben die Daten in LocalAppData/Voxora. Der Speicherort wird gespeichert. Pause beendet die Installation und entfernt die teilweise Kopie.

Das Setup ist eigenständig: Es lädt die Anwendung nicht herunter. Übersetzungsmodelle unterstützen Pause/Fortsetzen; Sprachmodelle nutzen den fortsetzbaren Hugging-Face-Cache. Starte unterbrochene Downloads erneut. Automatisch bereitet Französisch, Englisch, Deutsch und Spanisch vor; eine feste Ausgangssprache beschränkt Downloads auf die benötigten Richtungen. Manche Übersetzungen verwenden Englisch als Zwischensprache.

Die Setup-Datei ist etwa **1,73 GB (1,61 GiB)** groß. Internet ist für Modelle und bei Bedarf für Microsoft WebView2 nötig. Nach der Modellvorbereitung funktionieren Erkennung und Übersetzung offline. Windows SmartScreen kann warnen, da das Setup nicht signiert ist.

Speicherplatz: etwa **3,4 GB** für die Anwendung, **0,3–1,3 GB** für übliche Base/Small-Modelle und eine **1,73 GB** große Setup-Datei. Das Setup benötigt **7 GB frei**. Größere Modelle können mehr Platz benötigen.

### Manuelle / portable Installation

Das Setup 1.6.1 ist die unterstützte Installation. Es installiert die Anwendung und ihre Python-Laufzeit zusammen und lädt die Anwendung nicht herunter. Eine separate portable ZIP wird für diese Version nicht veröffentlicht.

Die installierte Version behält Einstellungen und Modelle in `%LOCALAPPDATA%/Voxora`; eine eigene Installation behält sie in ihrem Ordner `Data`. Kopiere `data-location.txt` nicht aus einer installierten Version in einen portablen Ordner.

Voraussetzungen: Windows 10/11 (64 Bit), Microsoft Edge WebView2 und genügend Speicherplatz. Eine kompatible NVIDIA-Karte mit Treiber ist optional; CPU-Modus ist verfügbar. Leistung und Qualität hängen von Rechner, Modell und Audio ab.

## Erste Schritte

1. Öffne **Audio**, wähle dieselbe Ausgabe wie Discord und dein Mikrofon. Teste beide und passe die Schwellenwerte an, falls Hintergrundgeräusche Zeilen auslösen. Um Übersetzungen vorlesen zu lassen, lade unter **Herunterladbare Stimmen** eine Stimme herunter und wähle sie unter **Wiedergabestimme**.
2. Öffne **Gespräch** und wähle in jedem Bereich die gesprochene und die gelesene Sprache.
3. Starte **Was ich höre** und/oder **Meine Stimme** mit den Schaltflächen auf den Sitzungskarten.
4. Öffne ein schwebendes Untertitelfenster und passe jeden Stil einzeln unter **Darstellung** (oder in der seitlichen Schublade) an.
5. Durchsuche die Zeilen im **Verlauf** und exportiere die aktive Ansicht als TXT oder JSON. Speichere deine liebste Einrichtung in **Profile**.

Vorbereitete Modelle ermöglichen Offline-Nutzung. Zum Herunterladen fehlender Modelle über „Modelle vorbereiten“ ist Internet nötig. Die automatische Spracherkennung kann bei kurzen Sätzen oder Hintergrundgeräuschen Fehler machen; eine feste Ausgangssprache ist oft zuverlässiger. Erkennung und Übersetzung können Fehler enthalten und benötigen Verarbeitungszeit.

## Datenschutz

Erkennung und Übersetzung laufen lokal. Die Anwendung speichert kein Audio. Der Verlauf bleibt im Arbeitsspeicher, sofern du ihn nicht selbst exportierst. Einstellungen und Profile werden lokal gespeichert. Das Protokoll speichert nur technische Ereignisse, niemals Audio oder Untertitel. Das Stummschalten in Discord stoppt die Mikrofonerfassung in Voxora nicht: Verwende dort die Stopptaste des Mikrofonkanals.

Die Oberfläche verwendet eine lokale WebView2-Seite. Windows, WebView2 und Drittanbieterbibliotheken haben eigene Verhaltensweisen und Bedingungen. Beim Herunterladen zusätzlicher Modelle werden deren Download-Dienste kontaktiert. Der Download einer Stimme kontaktiert Hugging Face; die Dateien bleiben im Datenordner von Voxora, bis du sie in der App löschst.

## Quellcode und Komponenten

Anweisungen zum Start aus dem Quellcode findest du im [englischen Handbuch](README.md#run-from-source), zum Launcher in [BUILD.md](BUILD.md). Die EXE allein ist nicht eigenständig: sie startet die danebenliegende portable Python-Laufzeit. Die Piper-Sprach-Engine liegt in `vendor/` und wird aus dem Anwendungsordner geladen. Komponenten und Bedingungen stehen in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). Voxora darf gemäß der [Voxora Free-Use License](LICENSE) kostenlos genutzt werden. Änderungen am Voxora-spezifischen Code und dessen Weiterverteilung benötigen die schriftliche Zustimmung von SaruTeki, vorbehaltlich gesetzlicher Rechte und der GitHub-Bedingungen. Einstellungen und die in der Anwendung angebotene Anpassung der Darstellung bleiben erlaubt. Drittanbieterkomponenten behalten ihre eigenen Lizenzen. Dies ist keine Open-Source-Lizenz.

## Fehler melden

Nutze [Issues](https://github.com/SaruTeki/Voxora/issues). Gib Windows-Version, GPU-/CPU-Modus und Schritte zur Reproduktion an. Entferne private Gespräche aus Screenshots und Protokollen, bevor du sie veröffentlichst.

Klicke am unteren Rand der Seitenleiste auf **Diagnose kopieren**, um Version, Windows-Build, GPU, Modell und letzten Fehler zu kopieren. Die dort genannte Datei `journal.log` enthält nur technische Ereignisse: kein Audio und keine Untertitel.
