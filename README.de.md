# Voxora

[English](README.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Español](README.es.md)

Kostenlose lokale Spracherkennung und Übersetzung für Windows und Discord, nach Installation der Modelle auch offline nutzbar.

**1.5.3:** Neue Ein-Fenster-Oberfläche mit Navigationsleiste, Sitzungskarten, Darstellungsleiste, zusammengeführter Historie, Profilen und Hilfe & Diagnose. Lokales technisches Journal und Diagnosebericht ergänzt. Leeres Fenster bei fehlendem optionalen Paket und hängende Audiotests bei stummen Loopback-Geräten behoben. Das Setup ist jetzt eigenständig und offline; es prüft seinen Inhalt.

**Empfohlener Download: nur `Voxora-1.5.3-Setup.exe`.** Es enthält die Anwendung und ihre Python-Laufzeit. Keine Patch-ZIP nötig.

## Screenshots

Gesprächsansicht und getrennte Untertitelstile (englische Oberfläche, Erfassung gestoppt).

![Voxora — Conversation](docs/screenshots/conversation.png)

<details>
<summary>Unabhängige Darstellungseinstellungen für beide Untertitelfenster.</summary>

![Voxora — Appearance](docs/screenshots/appearance.png)

</details>

## Funktionen

- Zwei unabhängige Audiokanäle: Discord/Desktop-Ausgabe und Mikrofon.
- Zwei Untertitelfenster mit getrennten Einstellungen für Schrift, Größe, Farben, Deckkraft, Ausrichtung und Originaltext.
- Zusammengeführte und kanalgetrennte Historie mit TXT/JSON-Export.
- Lokale Spracherkennung mit faster-whisper und Übersetzung mit Argos Translate.
- Oberfläche auf Deutsch, Englisch, Französisch und Spanisch; vorbereitete Übersetzungsmodelle für diese vier Sprachen.
- Beschleunigung mit kompatiblen NVIDIA-Grafikkarten oder Verarbeitung auf der CPU.

Voxora erfasst die gesamte ausgewählte Audioausgabe, einschließlich anderer Anwendungen. Einzelne Discord-Nutzer werden nicht isoliert oder als Sprecher identifiziert. Um einem Freund die Übersetzung Ihrer Stimme zu zeigen, teilen Sie selbst das Fenster „Voxora — Meine Stimme“ in Discord oder OBS.

## Download und Installation

Über Durchsuchen kannst du Laufwerk und Installationsordner wählen. Bei einem eigenen Speicherort bleiben Modelle und Downloads auf demselben Laufwerk im gewählten Voxora-Ordner. Standardmäßig bleiben die Daten in LocalAppData/Voxora. Der Speicherort wird gespeichert. Pause beendet die Installation und entfernt die teilweise Kopie.

### Empfohlen: ein Setup-Programm

Lade **[Voxora-1.5.3-Setup.exe](https://github.com/SaruTeki/Voxora/releases/download/v1.5.3/Voxora-1.5.3-Setup.exe)** unter [Releases](https://github.com/SaruTeki/Voxora/releases) herunter.

1. Schließe Voxora und starte dann das Setup. Es installiert die Anwendung und ihre Python-Laufzeit ohne Administratorrechte für dein Windows-Konto. Es prüft seinen Inhalt und installiert bei Bedarf Microsoft WebView2 nach Signaturprüfung.
2. Öffne Voxora und wähle beide Übersetzungsrichtungen im Assistenten.
3. Teste Mikrofon und Discord-Ausgabe: zuerst zwei Sekunden still bleiben, dann sprechen oder Audio abspielen. Es wird kein Audio gespeichert.
4. Übernimm die Empfehlung (NVIDIA + Small oder CPU + Base) und lade nur fehlende Modelle für deine Auswahl.
5. Schließe den Assistenten nach erfolgreichen Audio- und Modellprüfungen ab. Er bleibt über das Menü erreichbar; „Später“ erlaubt die manuelle Einrichtung.

Ist Voxora bereits installiert, erkennt das Setup es und bietet **Voxora aktualisieren** an. Dieses schnelle Update ersetzt nur die Anwendungsdateien; Python-Laufzeit, Einstellungen und Modelle bleiben erhalten. Voxora kann auch in **Hilfe & Diagnose > Voxora aktualisieren** nach Updates suchen: **Nach Updates suchen** findet die neueste GitHub-Version, und **Jetzt aktualisieren** lädt das Update-Paket, prüft dessen SHA-256, installiert es und startet Voxora neu. Gibt es kein Update-Paket, öffnet die Karte die Release-Seite. Das Setup ist eigenständig: Es lädt die Anwendung nicht herunter. Übersetzungsmodelle unterstützen Pause/Fortsetzen; Sprachmodelle nutzen den fortsetzbaren Hugging-Face-Cache. Starte unterbrochene Downloads erneut. Automatisch bereitet Französisch, Englisch, Deutsch und Spanisch vor; eine feste Ausgangssprache beschränkt Downloads auf die benötigten Richtungen. Manche Übersetzungen verwenden Englisch als Zwischensprache.

Die Setup-Datei ist etwa **1,77 GB (1,65 GiB)** groß. Sie installiert die Anwendung ohne Download. Internet ist für Modelle und bei Bedarf für Microsoft WebView2 nötig. Nach der Modellvorbereitung funktionieren Erkennung und Übersetzung offline.

Speicherplatz: etwa **3,3 GB** für die Anwendung, **0,3–1,3 GB** für übliche Base/Small-Modelle und eine **1,77 GB** große Setup-Datei. Das Setup benötigt **7 GB frei**. Größere Modelle können mehr Platz benötigen.

### Manuelle / portable Installation

Das Setup 1.5.3 ist die unterstützte Installation. Es installiert die Anwendung und ihre Python-Laufzeit zusammen und lädt die Anwendung nicht herunter. Eine separate portable ZIP wird für diese Version nicht veröffentlicht.

Die installierte Version behält Einstellungen und Modelle in `%LOCALAPPDATA%/Voxora`; eine eigene Installation behält sie in ihrem Ordner `Data`. Kopiere `data-location.txt` nicht aus einer installierten Version in einen portablen Ordner.

Voraussetzungen: Windows 10/11 (64 Bit), Microsoft Edge WebView2 und genügend Speicherplatz. Eine kompatible NVIDIA-Karte mit Treiber ist optional; CPU-Modus ist verfügbar. Leistung und Qualität hängen von Rechner, Modell und Audio ab.

## Verwendung

1. Wählen Sie unter Audio dieselbe Audioausgabe wie in Discord und Ihr Mikrofon.
2. Stellen Sie in jeder Spalte Ausgangs- und Zielsprache ein.
3. Starten Sie die Ausgabe- und/oder Mikrofonerfassung.
4. Öffnen Sie die Untertitelfenster und passen Sie deren Darstellung getrennt an.
5. Exportieren Sie die aktive Verlaufsansicht (zusammengeführt oder pro Kanal) als TXT oder JSON.

Vorbereitete Modelle ermöglichen Offline-Nutzung. Zum Herunterladen fehlender Modelle über „Modelle vorbereiten“ ist Internet nötig. Weitere angebotene Sprachen benötigen kompatible Modelle. Die automatische Spracherkennung kann bei kurzen Sätzen oder Hintergrundgeräuschen Fehler machen; eine feste Ausgangssprache ist oft zuverlässiger. Erkennung und Übersetzung können Fehler enthalten und benötigen Verarbeitungszeit.

## Datenschutz

Erkennung und Übersetzung laufen lokal. Die Anwendung speichert kein Audio. Der Verlauf bleibt im Arbeitsspeicher, sofern Sie ihn nicht selbst exportieren. Einstellungen und Profile werden lokal gespeichert. Das Stummschalten in Discord stoppt die Mikrofonerfassung in Voxora nicht: Verwenden Sie dort die Stopptaste des Mikrofonkanals.

Die Oberfläche verwendet eine lokale WebView2-Seite. Windows, WebView2 und Drittanbieterbibliotheken haben eigene Verhaltensweisen und Bedingungen. Beim Herunterladen zusätzlicher Modelle werden deren Download-Dienste kontaktiert.

## Quellcode und Komponenten

Anweisungen zum Start aus dem Quellcode finden Sie im [englischen Handbuch](README.md#run-from-source), zum Launcher in [BUILD.md](BUILD.md). Die EXE allein ist nicht eigenständig: Sie startet die danebenliegende portable Python-Laufzeit. Komponenten und Bedingungen stehen in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). Voxora darf gemäß der [Voxora Free-Use License](LICENSE) kostenlos genutzt werden. Änderungen am Voxora-spezifischen Code und dessen Weiterverteilung benötigen die schriftliche Zustimmung von SaruTeki, vorbehaltlich gesetzlicher Rechte und der GitHub-Bedingungen. Einstellungen und die in der Anwendung angebotene Anpassung der Darstellung bleiben erlaubt. Drittanbieterkomponenten behalten ihre eigenen Lizenzen. Dies ist keine Open-Source-Lizenz.

## Fehler melden

Nutzen Sie [Issues](https://github.com/SaruTeki/Voxora/issues). Geben Sie Windows-Version, GPU-/CPU-Modus und Schritte zur Reproduktion an. Entfernen Sie private Gespräche aus Screenshots und Protokollen, bevor Sie diese veröffentlichen.
