<div align="center">

<img src="assets/icon.png" width="128" alt="Kecksplorer">

# Kecksplorer

**Der Datei-Explorer, der nicht auf sich warten lässt.**

Findet jede Datei auf deinem PC, während du noch tippst. Zeigt dir, was deine Platte voll macht.<br>
Benennt hundert Fotos auf einmal um. Findet doppelte Dateien. Zeigt zwei Ordner nebeneinander.<br>
Aus Rust gebaut, ohne Rahmen, in Schwarz und Gold oder einer von vier anderen Farben.

![Windows](https://img.shields.io/badge/Windows-10%20%7C%2011-0c0c0c?style=flat-square&logo=windows&logoColor=d4af37)
![Rust](https://img.shields.io/badge/Rust-egui-0c0c0c?style=flat-square&logo=rust&logoColor=d4af37)
![Lizenz](https://img.shields.io/badge/Lizenz-MIT-0c0c0c?style=flat-square&labelColor=0c0c0c&color=d4af37)
![Telemetrie](https://img.shields.io/badge/Telemetrie-keine-0c0c0c?style=flat-square&labelColor=0c0c0c&color=d4af37)
![Adminrechte](https://img.shields.io/badge/Adminrechte-nicht%20n%C3%B6tig-0c0c0c?style=flat-square&labelColor=0c0c0c&color=d4af37)

**Deutsch** · [English](README.en.md)

<a href="../../releases/latest"><b>Herunterladen</b></a> · <a href="#funktionen">Funktionen</a> · <a href="#vergleich">Vergleich</a> · <a href="#tastenkürzel">Tastenkürzel</a>

<br>

<img src="assets/demo.gif" alt="Kecksplorer in Aktion" width="900">

</div>

## Gemessen, nicht geschätzt

| | |
|---|---|
| **10 bis 31 ms** | für eine Suche über **2.035.432 Dateien** |
| **63 s** | für den ersten Index, mit niedriger Priorität im Hintergrund |
| **≈ 65 MB** | Arbeitsspeicher, Index für das ganze Laufwerk inklusive |
| **6 MB** | die ganze App, eine einzige Datei |
| **0** | Anfragen ins Internet, solange du die Update-Prüfung nicht einschaltest |

Gemessen auf dem Entwicklungs-PC mit Windows 11.

## Funktionen

<table>
<tr>
<td width="50%" valign="top">

### Sofort-Suche
Eigener Index statt Windows-Suche. Ergebnisse erscheinen beim Tippen, über alle Laufwerke oder nur im aktuellen Ordner. Filter wie `ext:png`, `ext:jpg,webp` oder `typ:ordner`. Treffer werden hervorgehoben.

</td>
<td width="50%"><img src="assets/suche.png" alt="Suche"></td>
</tr>
<tr>
<td width="50%"><img src="assets/karte.png" alt="Speicher-Karte"></td>
<td width="50%" valign="top">

### Speicher-Karte
Ein Klick, und du siehst, wo dein Platz hin ist. Jeder Ordner wird so groß gezeichnet, wie er auf der Platte ist, mit seinen Unterordnern darin. Klick auf ein Feld, und du bist drin. `Strg+3`

</td>
</tr>
<tr>
<td width="50%" valign="top">

### Massen-Umbenennen
Viele Dateien markieren, `F2` drücken. Suchen und Ersetzen, laufende Nummern, Änderungsdatum. Die Vorschau zeigt jeden neuen Namen, bevor etwas passiert, und warnt bei doppelten Namen. Selbst Tauschen (`a` zu `b`, `b` zu `a`) klappt.

</td>
<td width="50%"><img src="assets/umbenennen.png" alt="Massen-Umbenennen"></td>
</tr>
<tr>
<td width="50%"><img src="assets/archiv.png" alt="ZIP wie einen Ordner öffnen"></td>
<td width="50%" valign="top">

### ZIP und Archive
Archive öffnen sich wie Ordner, mit allen Unterordnern. Dateien darin startest du mit Doppelklick. Rechtsklick packt alles Markierte in eine ZIP oder entpackt hier oder in einen eigenen Ordner. Nutzt das `tar` von Windows, keine Zusatzsoftware.

</td>
</tr>
<tr>
<td width="50%" valign="top">

### Explorer ersetzen
Ein Schalter in den Einstellungen, und Doppelklicks auf Ordner, `Win+E` und „Ordner öffnen“ aus anderen Programmen landen im Kecksplorer. Ausschalten stellt den Windows-Explorer sofort wieder her. Beim Deinstallieren passiert das automatisch.

</td>
<td width="50%"><img src="assets/einstellungen.png" alt="Einstellungen"></td>
</tr>
<tr>
<td width="50%"><img src="assets/split.png" alt="Zwei Ordner nebeneinander"></td>
<td width="50%" valign="top">

### Zwei Ordner nebeneinander
`Strg+D` teilt das Fenster. `Tab` wechselt die Seite, `F5` kopiert das Markierte auf die andere Seite, `F6` verschiebt es. Wie im Commander, nur hübscher.

</td>
</tr>
<tr>
<td width="50%" valign="top">

### Duplikate finden
Rechtsklick auf einen Ordner, *Duplikate suchen*. Verglichen wird der Inhalt per SHA-256, nicht der Name. Zuerst nach Größe, dann die ersten 64 KB, erst dann die ganze Datei, deshalb geht es schnell. Markieren, ab in den Papierkorb. Eine Datei pro Gruppe bleibt immer.

</td>
<td width="50%"><img src="assets/dupes.png" alt="Duplikate finden"></td>
</tr>
<tr>
<td width="50%"><img src="assets/quick.png" alt="Schnellansicht"></td>
<td width="50%" valign="top">

### Schnellansicht
`Leertaste` drücken, und Bild, Text oder Code erscheint groß über allem. Mit den Pfeiltasten blätterst du weiter, `Leertaste` oder `Esc` schließt.

</td>
</tr>
<tr>
<td width="50%" valign="top">

### Git-Status
In einem Git-Repo steht neben jeder Datei, ob sie neu, geändert oder gelöscht ist. Ordner mit Änderungen bekommen einen Punkt. Unten in der Leiste stehen Branch und Anzahl der Änderungen.

</td>
<td width="50%"><img src="assets/git.png" alt="Git-Status"></td>
</tr>
<tr>
<td width="50%"><img src="assets/farben.png" alt="Farbschema Ozean"></td>
<td width="50%" valign="top">

### Farbschemata
Gold, Lila, Ozean, Smaragd und Hell. Umschalten in den Einstellungen, sofort und ohne Neustart.

</td>
</tr>
<tr>
<td width="50%" valign="top">

### Kacheln und Vorschau
Echte Vorschaubilder von Windows für Fotos, Videos und PDFs. Die Vorschau-Leiste zeigt Bilder groß, Dateiinfos und die ersten Zeilen von Text und Code.

</td>
<td width="50%"><img src="assets/kacheln.png" alt="Kacheln mit Vorschau"></td>
</tr>
</table>

**Außerdem:** Ordnergrößen direkt in der Liste · Prüfsumme (SHA-256) mit Vergleich · OneDrive in der Suche, abschaltbar · Tabs in der Titelleiste · Befehlspalette mit `Strg+P` · klickbare Pfadleiste · Favoriten und Verlauf · natürliche Sortierung (`Clip2` vor `Clip10`) · Kopieren und Einfügen auch mit dem Windows-Explorer · Drag and Drop · Papierkorb · Netzwerkfreigaben über `\\server\freigabe`, ohne dass langsame Laufwerke das Fenster einfrieren · Laufwerke als Karten mit Füllstand

<img src="assets/dieser-pc.png" alt="Dieser PC" width="100%">

## Vergleich

| | Kecksplorer | Windows-Explorer |
|---|:---:|:---:|
| Dateisuche über das ganze Laufwerk | **Millisekunden**, eigener Index | Windows-Suchindex, außerhalb davon Live-Suche |
| Ordnergrößen sehen | **in der Liste und als Karte** | nur einzeln über *Eigenschaften* |
| Duplikate finden | **ja, nach Inhalt** | nein |
| Zwei Ordner nebeneinander | **ja** | nur zwei Fenster |
| Schnellansicht mit Leertaste | **ja** | nein |
| Massen-Umbenennen | **Muster, Nummern, Datum, Vorschau** | nur `Name (1)`, `Name (2)` |
| Zu einem Ordner springen | **`Strg+P`** | Pfad eintippen |
| Archive wie Ordner öffnen | ja | ZIP |
| Tabs | ja | ja |
| Vorschau für Code und Text | ja | teilweise |
| Läuft ohne Installation | ja, eine Datei | eingebaut |
| Quelltext offen | MIT | nein |

Kecksplorer ersetzt den Windows-Explorer nur, wenn du es einschaltest. Papierkorb, Systemsteuerung und andere Systemordner öffnet weiter Windows.

## Installieren

<img src="assets/installer.png" alt="Installer" width="420" align="right">

1. Unter [Releases](../../releases/latest) die Datei `Kecksplorer-Setup-0.3.0.exe` laden.
2. Starten, Optionen wählen, *Installieren* klicken.

Der Installer braucht **keine Adminrechte** und installiert nur für dein Benutzerkonto. Danach findest du Kecksplorer in der Windows-Suche und im Startmenü. Auf Wunsch kommt eine Verknüpfung auf den Desktop und *Mit Kecksplorer öffnen* in den Rechtsklick auf Ordner und Laufwerke.

Entfernen geht über *Einstellungen → Apps*. Lieber ohne Installation? `kecksplorer-0.3.0-portable.exe` laden und starten.

Beide Dateien sind nicht signiert. Windows SmartScreen fragt deshalb beim ersten Start nach: *Weitere Informationen → Trotzdem ausführen*.

<br clear="right">

Für Skripte:

```
Kecksplorer-Setup-0.3.0.exe --silent
uninstall.exe --uninstall --silent [--remove-data]
```

## Tastenkürzel

| Taste | Aktion | Taste | Aktion |
|---|---|---|---|
| `Strg+F` | Suchen | `Strg+C` / `X` / `V` | Kopieren / Ausschneiden / Einfügen |
| `Strg+P` | Zu Ordner springen | `F2` | Umbenennen, bei mehreren Massen-Umbenennen |
| `Strg+L` | Pfad eintippen | `Entf` | In den Papierkorb |
| `Strg+T` / `Strg+W` | Tab öffnen / schließen | `Strg+Umschalt+N` | Neuer Ordner |
| `Strg+Tab` | Nächster Tab | `Alt+Enter` | Eigenschaften |
| `Strg+1` / `2` / `3` | Liste / Kacheln / Speicher-Karte | `F5` / `Strg+R` | Neu laden |
| `Alt+P` | Vorschau ein / aus | `Strg+H` | Versteckte Dateien |
| `Alt+←` / `→` / `↑` | Zurück / Vor / Hoch | `Strg+A` | Alles auswählen |
| `Rücktaste` | Hoch | Buchstaben | Zur passenden Datei springen |
| `Leertaste` | Schnellansicht | `Strg+D` | Zwei Ordner nebeneinander |
| `Tab` | Seite wechseln (bei zwei Ordnern) | `F5` / `F6` | Auf die andere Seite kopieren / verschieben |

Die Maustasten Zurück und Vor funktionieren auch. Doppelklick auf die Titelleiste maximiert das Fenster.

## Selbst bauen

Voraussetzungen: [Rust](https://rustup.rs) und die *Visual Studio Build Tools* mit C++.

```
git clone https://github.com/KecksKruemmel/kecksplorer
cd kecksplorer
cargo build --release -p kecksplorer
cargo build --release -p kecksplorer-setup
```

Unter `target/release/` liegen dann `kecksplorer.exe` und `kecksplorer-setup.exe`, das die App gleich mit einbettet. Tests laufen mit `cargo test`.

<details>
<summary><b>Aufbau</b></summary>

| Datei | Inhalt |
|---|---|
| `src/index.rs` | Datei-Index, parallele Suche, Filter |
| `src/treemap.rs` | Ordnergrößen und Speicher-Karte |
| `src/bulk.rs` | Massen-Umbenennen mit Prüfung auf Konflikte |
| `src/archive.rs` | Archive lesen, packen, entpacken |
| `src/explorer.rs` | Explorer ersetzen und wiederherstellen |
| `src/hash.rs` | SHA-256 und Duplikate |
| `src/git.rs` | Git-Status |
| `src/sizes.rs` | Ordnergrößen im Hintergrund |
| `src/update.rs` | Optionale Update-Prüfung |
| `src/app.rs` | Tabs, Auswahl, Tastatur, Hintergrund-Aufgaben |
| `src/ui.rs`, `src/tools.rs` | Oberfläche |
| `src/window.rs` | Eigene Titelleiste, Ecken, Größe ändern |
| `src/shell.rs` | Vorschaubilder und Symbole über die Windows-Shell |
| `src/fsops.rs` | Kopieren, Papierkorb, Laufwerke, Eigenschaften |
| `installer/` | Setup und Deinstallation |

</details>

## Datenschutz

Kecksplorer schickt nichts ins Internet. Kein Konto, keine Statistiken. Die Update-Prüfung ist aus, bis du sie in den Einstellungen einschaltest. Dann fragt Kecksplorer beim Start einmal github.com nach der neuesten Version, sonst nichts. Index, Favoriten und Einstellungen liegen in `%LOCALAPPDATA%\Kecksplorer` und lassen sich jederzeit löschen.

## Geplant

- Paket für winget
- Eigene Farben selbst einstellen

## Lizenz

[MIT](LICENSE)
