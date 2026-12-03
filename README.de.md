# Voxora

[English](README.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Español](README.es.md)

Kostenlose lokale Spracherkennung und Übersetzung für Windows und Discord, nach Installation der Modelle auch offline nutzbar.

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

Laden Sie unter [Releases](https://github.com/SaruTeki/Voxora/releases) beide Dateien derselben Version herunter:

1. `Voxora-1.4.0-App-Windows.zip`
2. `Voxora-1.4.0-Models.zip`

Entpacken Sie beide ZIP-Dateien in denselben Zielordner und führen Sie die enthaltenen `Voxora`-Ordner zusammen. `Voxora.exe`, `desktop.py`, `python/` und `models/` müssen gemeinsam im Ordner `Voxora` liegen. Starten Sie `Voxora.exe` und behalten Sie alle Dateien bei. Beide ZIPs sind eigenständige Archive, keine nummerierten Teile.

Voraussetzungen: Windows 10/11 (64 Bit), Microsoft Edge WebView2 und genügend Speicherplatz für die entpackten Dateien. Für den GPU-Modus sind eine kompatible NVIDIA-Karte und ein passender Treiber nötig. Wählen Sie sonst CPU-Verarbeitung; Geschwindigkeit und Verzögerung hängen vom Rechner ab.

## Verwendung

1. Wählen Sie unter Audio dieselbe Audioausgabe wie in Discord und Ihr Mikrofon.
2. Stellen Sie in jeder Spalte Ausgangs- und Zielsprache ein.
3. Starten Sie die Ausgabe- und/oder Mikrofonerfassung.
4. Öffnen Sie die Untertitelfenster und passen Sie deren Darstellung getrennt an.
5. Exportieren Sie die Verläufe über den jeweiligen Exportknopf.

Die enthaltenen Modelle ermöglichen Offline-Nutzung. Zum Herunterladen fehlender Modelle über „Modelle vorbereiten“ ist Internet nötig. Weitere angebotene Sprachen benötigen kompatible Modelle. Die automatische Spracherkennung kann bei kurzen Sätzen oder Hintergrundgeräuschen Fehler machen; eine feste Ausgangssprache ist oft zuverlässiger. Erkennung und Übersetzung können Fehler enthalten und benötigen Verarbeitungszeit.

## Datenschutz

Erkennung und Übersetzung laufen lokal. Die Anwendung speichert kein Audio. Der Verlauf bleibt im Arbeitsspeicher, sofern Sie ihn nicht selbst exportieren. Einstellungen und Profile werden lokal gespeichert. Das Stummschalten in Discord stoppt die Mikrofonerfassung in Voxora nicht: Verwenden Sie dort die Stopptaste des Mikrofonkanals.

Die Oberfläche verwendet eine lokale WebView2-Seite. Windows, WebView2 und Drittanbieterbibliotheken haben eigene Verhaltensweisen und Bedingungen. Beim Herunterladen zusätzlicher Modelle werden deren Download-Dienste kontaktiert.

## Quellcode und Komponenten

Anweisungen zum Start aus dem Quellcode finden Sie im [englischen Handbuch](README.md#run-from-source), zum Launcher in [BUILD.md](BUILD.md). Die EXE allein ist nicht eigenständig: Sie startet die danebenliegende portable Python-Laufzeit. Komponenten und Bedingungen stehen in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). Voxora darf gemäß der [Voxora Free-Use License](LICENSE) kostenlos genutzt werden. Änderungen am Voxora-spezifischen Code und dessen Weiterverteilung benötigen die schriftliche Zustimmung von SaruTeki, vorbehaltlich gesetzlicher Rechte und der GitHub-Bedingungen. Einstellungen und die in der Anwendung angebotene Anpassung der Darstellung bleiben erlaubt. Drittanbieterkomponenten behalten ihre eigenen Lizenzen. Dies ist keine Open-Source-Lizenz.

## Fehler melden

Nutzen Sie [Issues](https://github.com/SaruTeki/Voxora/issues). Geben Sie Windows-Version, GPU-/CPU-Modus und Schritte zur Reproduktion an. Entfernen Sie private Gespräche aus Screenshots und Protokollen, bevor Sie diese veröffentlichen.
