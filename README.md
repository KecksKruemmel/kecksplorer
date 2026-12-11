<div align="center">

<img src="assets/logo.svg" width="96" alt="Kecksplorer Logo">

# Kecksplorer

**Der Datei-Explorer, der nicht auf sich warten lässt.**

Schnell, dunkel, aus Rust gebaut. Findet jede Datei auf deinem PC, während du noch tippst.

![Windows](https://img.shields.io/badge/Windows-10%20%7C%2011-0c0c0c?style=flat-square&logo=windows&logoColor=d4af37)
![Rust](https://img.shields.io/badge/Rust-egui-0c0c0c?style=flat-square&logo=rust&logoColor=d4af37)
![Lizenz](https://img.shields.io/badge/Lizenz-MIT-0c0c0c?style=flat-square&labelColor=0c0c0c&color=d4af37)
![Telemetrie](https://img.shields.io/badge/Telemetrie-keine-0c0c0c?style=flat-square&labelColor=0c0c0c&color=d4af37)

<img src="assets/kacheln.png" alt="Kachelansicht mit Vorschau" width="900">

</div>

## Warum noch ein Explorer?

Der Windows-Explorer braucht für eine Suche gern mal eine halbe Minute. Kecksplorer legt beim ersten Start einen eigenen Index an und sucht danach über **2 Millionen Dateien in rund 30 Millisekunden**. Ohne Adminrechte, ohne Hintergrunddienst, ohne dass irgendetwas dein Gerät verlässt.

Der Index läuft mit niedriger Priorität für CPU und Festplatte. Du kannst nebenbei spielen.

## Funktionen

**Suchen**
- Sofort-Suche über alle Laufwerke, Ergebnisse erscheinen beim Tippen
- Filter: `ext:png`, `ext:jpg,png,webp`, `typ:ordner`, mehrere Wörter gleichzeitig
- Umschalten zwischen *überall* und *nur in diesem Ordner*
- Befehlspalette mit `Strg+P`: zu jedem Ordner springen, auch zu Favoriten und zuletzt besuchten

**Ansehen**
- Liste oder Kacheln mit echten Vorschaubildern von Windows (Fotos, Videos, PDFs)
- Vorschau-Leiste mit Bild, Dateiinfos und den ersten Zeilen von Text- und Code-Dateien
- Klickbare Pfadleiste, Tabs, natürliche Sortierung (`Clip2` vor `Clip10`)
- Laufwerke als Karten mit Speicherbalken

**Arbeiten**
- Mehrfachauswahl mit `Strg` und `Umschalt`
- Kopieren, Ausschneiden, Einfügen, auch hin und her mit dem Windows-Explorer
- Dateien ins Fenster ziehen zum Kopieren, mit `Umschalt` zum Verschieben
- Umbenennen, neuer Ordner, Papierkorb, Öffnen mit, Eigenschaften, Terminal im Ordner
- Netzwerkfreigaben direkt über `\\server\freigabe`, langsame Laufwerke frieren das Fenster nicht ein

<table>
<tr>
<td><img src="assets/suche.png" alt="Suche"></td>
<td><img src="assets/vorschau.png" alt="Liste mit Code-Vorschau"></td>
</tr>
<tr>
<td align="center">Suche mit Filter</td>
<td align="center">Vorschau für Code</td>
</tr>
</table>

<img src="assets/dieser-pc.png" alt="Dieser PC" width="100%">

## Installieren

<img src="assets/installer.png" alt="Installer" width="420" align="right">

1. Unter [Releases](../../releases/latest) die Datei `Kecksplorer-Setup-0.1.0.exe` laden.
2. Starten, Optionen wählen, *Installieren* klicken. Fertig.

Der Installer braucht **keine Adminrechte** und installiert nur für dein Benutzerkonto. Auf Wunsch legt er an:

- einen Eintrag im Startmenü
- eine Verknüpfung auf dem Desktop
- *Mit Kecksplorer öffnen* im Rechtsklick auf Ordner, Laufwerke und Ordnerhintergründe

Entfernen geht ganz normal über *Einstellungen → Apps*. Lieber ohne Installation? Dann einfach `kecksplorer-0.1.0-portable.exe` laden und starten.

Beide Dateien sind nicht signiert. Windows SmartScreen fragt deshalb beim ersten Start nach: *Weitere Informationen → Trotzdem ausführen*.

<br clear="right">

Für Skripte und Paketmanager:

```
Kecksplorer-Setup-0.1.0.exe --silent
uninstall.exe --uninstall --silent [--remove-data]
```

## Tastenkürzel

| Taste | Aktion |
|---|---|
| `Strg+F` | Suchen |
| `Strg+P` | Zu Ordner springen |
| `Strg+L` | Pfad eintippen |
| `Strg+T` / `Strg+W` | Tab öffnen / schließen |
| `Strg+Tab` | Nächster Tab |
| `Strg+1` / `Strg+2` | Liste / Kacheln |
| `Alt+P` | Vorschau ein / aus |
| `Alt+←` / `Alt+→` / `Alt+↑` | Zurück / Vor / Hoch |
| `Rücktaste` | Hoch |
| `Strg+A` | Alles auswählen |
| `Strg+C` / `Strg+X` / `Strg+V` | Kopieren / Ausschneiden / Einfügen |
| `F2` | Umbenennen |
| `Entf` | In den Papierkorb |
| `Strg+Umschalt+N` | Neuer Ordner |
| `Alt+Enter` | Eigenschaften |
| `F5` | Neu laden |
| `Strg+H` | Versteckte Dateien |
| Buchstaben tippen | Zur passenden Datei springen |

Die Maustasten Zurück und Vor funktionieren auch.

## Selbst bauen

Voraussetzungen: [Rust](https://rustup.rs) und die *Visual Studio Build Tools* mit C++.

```
git clone https://github.com/KecksKruemmel/kecksplorer
cd kecksplorer
cargo build --release -p kecksplorer
cargo build --release -p kecksplorer-setup
```

Danach liegen unter `target/release/` die App `kecksplorer.exe` und der Installer `kecksplorer-setup.exe`, der die App gleich mit einbettet. Tests laufen mit `cargo test`.

Kecksplorer lässt sich mit einem Pfad starten, zum Beispiel `kecksplorer.exe D:\Fotos`.

### Aufbau

| Datei | Inhalt |
|---|---|
| `src/index.rs` | Datei-Index, parallele Suche, Filter |
| `src/app.rs` | Tabs, Auswahl, Tastatur, Hintergrund-Aufgaben |
| `src/ui.rs` | Oberfläche: Liste, Kacheln, Vorschau, Palette |
| `src/shell.rs` | Vorschaubilder und Symbole über die Windows-Shell |
| `src/fsops.rs` | Kopieren, Papierkorb, Laufwerke, Eigenschaften |
| `src/clipboard.rs` | Zwischenablage im Explorer-Format |
| `installer/` | Setup und Deinstallation |

## Datenschutz

Kecksplorer schickt nichts ins Internet. Kein Konto, keine Statistiken, keine Update-Abfrage. Index, Favoriten und Einstellungen liegen in `%LOCALAPPDATA%\Kecksplorer` und lassen sich jederzeit löschen.

## Geplant

- Ordnergrößen und Speicher-Karte
- Duplikate finden
- Massen-Umbenennen mit Vorschau
- Archive wie Ordner öffnen
- Optional als Standard für `Win+E`
- Paket für winget

## Lizenz

[MIT](LICENSE)
