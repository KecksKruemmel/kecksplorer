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

1. Unter [Releases](../../releases) die neueste `kecksplorer.exe` laden.
2. Irgendwo ablegen und starten. Keine Installation nötig.

Die Datei ist nicht signiert. Windows SmartScreen fragt deshalb beim ersten Start nach: *Weitere Informationen → Trotzdem ausführen*. Wer lieber selbst baut, findet die Anleitung unten.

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
cargo build --release
```

Die fertige Datei liegt unter `target/release/kecksplorer.exe`. Tests laufen mit `cargo test`.

Kecksplorer lässt sich mit einem Pfad starten, zum Beispiel `kecksplorer.exe D:\Fotos`.

## Datenschutz

Kecksplorer schickt nichts ins Internet. Kein Konto, keine Statistiken, keine Update-Abfrage. Index, Favoriten und Einstellungen liegen in `%LOCALAPPDATA%\Kecksplorer` und lassen sich jederzeit löschen.

## Geplant

- Ordnergrößen und Speicher-Karte
- Duplikate finden
- Massen-Umbenennen mit Vorschau
- Archive wie Ordner öffnen
- Optional als Standard für `Win+E`

## Lizenz

[MIT](LICENSE)
