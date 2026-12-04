# Voxora

[English](README.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Español](README.es.md)

Kostenlose lokale Spracherkennung und Übersetzung für Windows und Discord, nach Installation der Modelle auch offline nutzbar.

**1.5.2:** Ruckelnde Audiopegelanzeigen behoben. Die Pegel werden unabhängig von Modellprüfungen erfasst und für beide Kanäle flüssiger animiert. Voxora öffnet sich jetzt in der Bildschirmmitte.

**Korrektur 1.5.1:** Wiederholte Modelldownload-Klicks melden keine angeblich aktive Aufnahme mehr. Der Assistent erscheint automatisch nur einmal und bleibt im Menü verfügbar. Farbauswahl-Markierungen bleiben bei jeder Breite rund. Setup kann eine vorhandene 1.5.0-Laufzeit im selben Installationsordner verwenden; sonst lädt es die geprüfte Laufzeit und wendet die kleine 1.5.2-Korrektur an.

**Empfohlener Download: nur `Voxora-1.5.2-Setup.exe`.** Setup lädt Laufzeit und Korrektur automatisch. Die Patch-ZIP muss nicht manuell heruntergeladen werden.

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
- Verlauf nebeneinander und getrennte TXT-/JSON-Exporte.
- Lokale Spracherkennung mit faster-whisper und Übersetzung mit Argos Translate.
- Oberfläche auf Deutsch, Englisch, Französisch und Spanisch; vorbereitete Übersetzungsmodelle für diese vier Sprachen.
- Beschleunigung mit kompatiblen NVIDIA-Grafikkarten oder Verarbeitung auf der CPU.

Voxora erfasst die gesamte ausgewählte Audioausgabe, einschließlich anderer Anwendungen. Einzelne Discord-Nutzer werden nicht isoliert oder als Sprecher identifiziert. Um einem Freund die Übersetzung Ihrer Stimme zu zeigen, teilen Sie selbst das Fenster „Voxora — Meine Stimme“ in Discord oder OBS.

## Download und Installation

Über Durchsuchen kannst du Laufwerk und Installationsordner wählen. Bei einem eigenen Speicherort bleiben Modelle und Downloads auf demselben Laufwerk im gewählten Voxora-Ordner. Standardmäßig bleiben die Daten in LocalAppData/Voxora. Der Speicherort wird gespeichert. Verbindungen haben ein Zeitlimit, Pause reagiert sofort und fehlende Release-Dateien werden deutlich gemeldet.

### Empfohlen: ein Setup-Programm

Lade **[Voxora-1.5.2-Setup.exe](https://github.com/SaruTeki/Voxora/releases/download/v1.5.2/Voxora-1.5.2-Setup.exe)** unter [Releases](https://github.com/SaruTeki/Voxora/releases) herunter.

1. Starte Setup. Es lädt die Anwendung und installiert sie ohne Administratorrechte für dein Windows-Konto. Falls WebView2 fehlt, wird die offizielle Microsoft-Komponente nach Signaturprüfung installiert.
2. Öffne Voxora und wähle beide Übersetzungsrichtungen im Assistenten.
3. Teste Mikrofon und Discord-Ausgabe: zuerst zwei Sekunden still bleiben, dann sprechen oder Audio abspielen. Es wird kein Audio gespeichert.
4. Übernimm die Empfehlung (NVIDIA + Small oder CPU + Base) und lade nur fehlende Modelle für deine Auswahl.
5. Schließe den Assistenten nach erfolgreichen Audio- und Modellprüfungen ab. Er bleibt über das Menü erreichbar; „Später“ erlaubt die manuelle Einrichtung.

Unterbrochene Anwendungsdownloads werden fortgesetzt. Übersetzungsmodelle unterstützen Pause/Fortsetzen; Sprachmodelle nutzen den fortsetzbaren Hugging-Face-Cache. Starte unterbrochene Downloads erneut. Automatisch bereitet Französisch, Englisch, Deutsch und Spanisch vor; eine feste Ausgangssprache beschränkt Downloads auf die benötigten Richtungen. Manche Übersetzungen verwenden Englisch als Zwischensprache.

Die Setup-EXE ist klein, lädt aber etwa **1,75 GB** für die Anwendung und danach die ausgewählten Modelle. Mehrere GB freier Speicher sind nötig. Internet ist für Downloads erforderlich; danach funktionieren Erkennung und Übersetzung offline.

Speicherplatz: etwa **3,3 GB** für die Anwendung, **0,3–1,3 GB** für übliche Base/Small-Modelle und **1,75 GB** für den temporären Download. Setup benötigt **7 GB frei** und entfernt seine ZIP nach erfolgreicher Installation. Größere Modelle können mehr Platz benötigen.

### Manuelle / portable Installation

Für Version 1.5.2 zuerst die 1.5.0-Anwendungs-ZIP entpacken, danach [Voxora-1.5.2-Patch.zip](https://github.com/SaruTeki/Voxora/releases/download/v1.5.2/Voxora-1.5.2-Patch.zip) in denselben Zielordner entpacken, Voxora-Ordner zusammenführen und Dateien ersetzen. Die Setup-EXE erledigt dies automatisch.

Entpacke `Voxora-1.5.0-App-Windows.zip` vollständig und starte `Voxora.exe`. Bereite Modelle im Assistenten vor oder verwende einen kompatiblen `models/`-Ordner. Das optionale [Modellpaket 1.4.0](https://github.com/SaruTeki/Voxora/releases/download/v1.4.0/Voxora-1.4.0-Models.zip) bleibt kompatibel: seinen Ordner `Voxora/models/` in die portable Installation übernehmen.

Die installierte Version speichert Einstellungen und Modelle in `%LOCALAPPDATA%/Voxora`, die portable Version neben der Anwendung. Alle portablen Dateien zusammen behalten. `data-location.txt` nicht aus einer installierten Version in eine portable kopieren.

Voraussetzungen: Windows 10/11 (64 Bit), Microsoft Edge WebView2 und genügend Speicherplatz. Eine kompatible NVIDIA-Karte mit Treiber ist optional; CPU-Modus ist verfügbar. Leistung und Qualität hängen von Rechner, Modell und Audio ab.

## Verwendung

1. Wählen Sie unter Audio dieselbe Audioausgabe wie in Discord und Ihr Mikrofon.
2. Stellen Sie in jeder Spalte Ausgangs- und Zielsprache ein.
3. Starten Sie die Ausgabe- und/oder Mikrofonerfassung.
4. Öffnen Sie die Untertitelfenster und passen Sie deren Darstellung getrennt an.
5. Exportieren Sie die Verläufe über den jeweiligen Exportknopf.

Vorbereitete Modelle ermöglichen Offline-Nutzung. Zum Herunterladen fehlender Modelle über „Modelle vorbereiten“ ist Internet nötig. Weitere angebotene Sprachen benötigen kompatible Modelle. Die automatische Spracherkennung kann bei kurzen Sätzen oder Hintergrundgeräuschen Fehler machen; eine feste Ausgangssprache ist oft zuverlässiger. Erkennung und Übersetzung können Fehler enthalten und benötigen Verarbeitungszeit.

## Datenschutz

Erkennung und Übersetzung laufen lokal. Die Anwendung speichert kein Audio. Der Verlauf bleibt im Arbeitsspeicher, sofern Sie ihn nicht selbst exportieren. Einstellungen und Profile werden lokal gespeichert. Das Stummschalten in Discord stoppt die Mikrofonerfassung in Voxora nicht: Verwenden Sie dort die Stopptaste des Mikrofonkanals.

Die Oberfläche verwendet eine lokale WebView2-Seite. Windows, WebView2 und Drittanbieterbibliotheken haben eigene Verhaltensweisen und Bedingungen. Beim Herunterladen zusätzlicher Modelle werden deren Download-Dienste kontaktiert.

## Quellcode und Komponenten

Anweisungen zum Start aus dem Quellcode finden Sie im [englischen Handbuch](README.md#run-from-source), zum Launcher in [BUILD.md](BUILD.md). Die EXE allein ist nicht eigenständig: Sie startet die danebenliegende portable Python-Laufzeit. Komponenten und Bedingungen stehen in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). Voxora darf gemäß der [Voxora Free-Use License](LICENSE) kostenlos genutzt werden. Änderungen am Voxora-spezifischen Code und dessen Weiterverteilung benötigen die schriftliche Zustimmung von SaruTeki, vorbehaltlich gesetzlicher Rechte und der GitHub-Bedingungen. Einstellungen und die in der Anwendung angebotene Anpassung der Darstellung bleiben erlaubt. Drittanbieterkomponenten behalten ihre eigenen Lizenzen. Dies ist keine Open-Source-Lizenz.

## Fehler melden

Nutzen Sie [Issues](https://github.com/SaruTeki/Voxora/issues). Geben Sie Windows-Version, GPU-/CPU-Modus und Schritte zur Reproduktion an. Entfernen Sie private Gespräche aus Screenshots und Protokollen, bevor Sie diese veröffentlichen.
