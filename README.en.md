<div align="center">

<img src="assets/icon.png" width="128" alt="Kecksplorer">

# Kecksplorer

**The file explorer that doesn't keep you waiting.**

Finds any file on your PC while you are still typing. Shows you what fills up your drive.<br>
Renames a hundred photos at once. Finds duplicate files. Shows two folders side by side.<br>
Built in Rust, frameless, black and gold or one of four other color schemes.

![Windows](https://img.shields.io/badge/Windows-10%20%7C%2011-0c0c0c?style=flat-square&logo=windows&logoColor=d4af37)
![Rust](https://img.shields.io/badge/Rust-egui-0c0c0c?style=flat-square&logo=rust&logoColor=d4af37)
![License](https://img.shields.io/badge/License-MIT-0c0c0c?style=flat-square&labelColor=0c0c0c&color=d4af37)
![Telemetry](https://img.shields.io/badge/Telemetry-none-0c0c0c?style=flat-square&labelColor=0c0c0c&color=d4af37)
![Admin](https://img.shields.io/badge/Admin%20rights-not%20needed-0c0c0c?style=flat-square&labelColor=0c0c0c&color=d4af37)

[Deutsch](README.md) · **English**

<a href="../../releases/latest"><b>Download</b></a> · <a href="#features">Features</a> · <a href="#comparison">Comparison</a> · <a href="#shortcuts">Shortcuts</a>

<br>

<img src="assets/demo.gif" alt="Kecksplorer in action" width="900">

<sub>The interface is in German for now.</sub>

</div>

## Measured, not guessed

| | |
|---|---|
| **10 to 31 ms** | to search **2,035,432 files** |
| **63 s** | to build the first index, at low priority in the background |
| **≈ 65 MB** | of memory, including the index for the whole drive |
| **6 MB** | for the whole app, a single file |
| **0** | requests to the internet, unless you turn on the update check |

Measured on the development PC running Windows 11.

## Features

<table>
<tr>
<td width="50%" valign="top">

### Instant search
Its own index instead of Windows Search. Results show up as you type, across all drives or only in the current folder. Filters like `ext:png`, `ext:jpg,webp` or `typ:ordner` (folders only). Matches are highlighted.

</td>
<td width="50%"><img src="assets/suche.png" alt="Search"></td>
</tr>
<tr>
<td width="50%"><img src="assets/karte.png" alt="Storage map"></td>
<td width="50%" valign="top">

### Storage map
One click and you see where your space went. Every folder is drawn as large as it is on disk, with its subfolders inside. Click a tile to go in. `Ctrl+3`

</td>
</tr>
<tr>
<td width="50%" valign="top">

### Bulk rename
Select many files, press `F2`. Find and replace, running numbers, modification date. The preview shows every new name before anything happens and warns about duplicates. Even swapping (`a` to `b`, `b` to `a`) works.

</td>
<td width="50%"><img src="assets/umbenennen.png" alt="Bulk rename"></td>
</tr>
<tr>
<td width="50%"><img src="assets/archiv.png" alt="ZIP opened like a folder"></td>
<td width="50%" valign="top">

### ZIP and archives
Archives open like folders, subfolders included. Double-click a file inside to start it. Right-click packs everything selected into a ZIP or extracts here or into its own folder. Uses the `tar` that ships with Windows, no extra software.

</td>
</tr>
<tr>
<td width="50%" valign="top">

### Replace Explorer
One switch in the settings, and double-clicks on folders, `Win+E` and "open folder" from other programs land in Kecksplorer. Switching it off brings Windows Explorer back right away. Uninstalling does this automatically.

</td>
<td width="50%"><img src="assets/einstellungen.png" alt="Settings"></td>
</tr>
<tr>
<td width="50%"><img src="assets/split.png" alt="Two folders side by side"></td>
<td width="50%" valign="top">

### Two folders side by side
`Ctrl+D` splits the window. `Tab` switches sides, `F5` copies the selection to the other side, `F6` moves it. Like a commander, only prettier.

</td>
</tr>
<tr>
<td width="50%" valign="top">

### Find duplicates
Right-click a folder, *Duplikate suchen*. Files are compared by content with SHA-256, not by name. First by size, then the first 64 KB, only then the whole file, so it stays fast. Tick them, send them to the recycle bin. One file per group always stays.

</td>
<td width="50%"><img src="assets/dupes.png" alt="Find duplicates"></td>
</tr>
<tr>
<td width="50%"><img src="assets/quick.png" alt="Quick look"></td>
<td width="50%" valign="top">

### Quick look
Press `Space` and the image, text or code shows up large above everything. Arrow keys flip to the next file, `Space` or `Esc` closes.

</td>
</tr>
<tr>
<td width="50%" valign="top">

### Git status
Inside a Git repo every file shows whether it is new, modified or deleted. Folders with changes get a dot. The status bar shows the branch and the number of changes.

</td>
<td width="50%"><img src="assets/git.png" alt="Git status"></td>
</tr>
<tr>
<td width="50%"><img src="assets/farben.png" alt="Ocean color scheme"></td>
<td width="50%" valign="top">

### Color schemes
Gold, purple, ocean, emerald and light. Switch in the settings, instantly, no restart.

</td>
</tr>
<tr>
<td width="50%" valign="top">

### Tiles and preview
Real Windows thumbnails for photos, videos and PDFs. The preview pane shows images large, file details and the first lines of text and code.

</td>
<td width="50%"><img src="assets/kacheln.png" alt="Tiles with preview"></td>
</tr>
</table>

**Also:** folder sizes right in the list · checksums (SHA-256) with compare · OneDrive in search, can be turned off · tabs in the title bar · command palette with `Ctrl+P` · clickable breadcrumbs · favorites and history · natural sorting (`Clip2` before `Clip10`) · copy and paste with Windows Explorer in both directions · drag and drop · recycle bin · network shares via `\\server\share` without slow drives freezing the window · drives as cards with fill level

<img src="assets/dieser-pc.png" alt="This PC" width="100%">

## Comparison

| | Kecksplorer | Windows Explorer |
|---|:---:|:---:|
| File search across the whole drive | **milliseconds**, own index | Windows Search index, live search outside it |
| See folder sizes | **in the list and as a map** | one at a time via *Properties* |
| Find duplicates | **yes, by content** | no |
| Two folders side by side | **yes** | only two windows |
| Quick look with Space | **yes** | no |
| Bulk rename | **patterns, numbers, dates, preview** | only `Name (1)`, `Name (2)` |
| Jump to any folder | **`Ctrl+P`** | type the path |
| Open archives like folders | yes | ZIP |
| Tabs | yes | yes |
| Preview for code and text | yes | partly |
| Runs without installing | yes, one file | built in |
| Open source | MIT | no |

Kecksplorer only replaces Windows Explorer if you switch it on. Recycle bin, Control Panel and other system folders still open in Windows.

## Install

<img src="assets/installer.png" alt="Installer" width="420" align="right">

1. Download `Kecksplorer-Setup-0.3.0.exe` from [Releases](../../releases/latest).
2. Run it, pick your options, click *Installieren*.

The installer needs **no admin rights** and installs for your user account only. Afterwards Kecksplorer shows up in Windows search and the Start menu. Optionally it adds a desktop shortcut and *Mit Kecksplorer öffnen* (open with Kecksplorer) to the right-click menu of folders and drives.

Remove it via *Settings → Apps*. Prefer no install? Download `kecksplorer-0.3.0-portable.exe` and run it.

Both files are unsigned, so Windows SmartScreen asks on first launch: *More info → Run anyway*.

<br clear="right">

For scripts:

```
Kecksplorer-Setup-0.3.0.exe --silent
uninstall.exe --uninstall --silent [--remove-data]
```

## Shortcuts

| Key | Action | Key | Action |
|---|---|---|---|
| `Ctrl+F` | Search | `Ctrl+C` / `X` / `V` | Copy / cut / paste |
| `Ctrl+P` | Jump to folder | `F2` | Rename, bulk rename for several |
| `Ctrl+L` | Type a path | `Del` | Move to recycle bin |
| `Ctrl+T` / `Ctrl+W` | Open / close tab | `Ctrl+Shift+N` | New folder |
| `Ctrl+Tab` | Next tab | `Alt+Enter` | Properties |
| `Ctrl+1` / `2` / `3` | List / tiles / storage map | `F5` / `Ctrl+R` | Reload |
| `Alt+P` | Toggle preview | `Ctrl+H` | Hidden files |
| `Alt+←` / `→` / `↑` | Back / forward / up | `Ctrl+A` | Select all |
| `Backspace` | Up | Letters | Jump to matching file |
| `Space` | Quick look | `Ctrl+D` | Two folders side by side |
| `Tab` | Switch side (two folders) | `F5` / `F6` | Copy / move to the other side |

The back and forward mouse buttons work too. Double-click the title bar to maximize.

## Build it yourself

Requirements: [Rust](https://rustup.rs) and the *Visual Studio Build Tools* with C++.

```
git clone https://github.com/KecksKruemmel/kecksplorer
cd kecksplorer
cargo build --release -p kecksplorer
cargo build --release -p kecksplorer-setup
```

`target/release/` then holds `kecksplorer.exe` and `kecksplorer-setup.exe`, which embeds the app. Run the tests with `cargo test`.

## Privacy

Kecksplorer sends nothing to the internet. No account, no statistics. The update check stays off until you turn it on in the settings. Then Kecksplorer asks github.com once at startup for the latest version, nothing else. Index, favorites and settings live in `%LOCALAPPDATA%\Kecksplorer` and can be deleted at any time.

## License

[MIT](LICENSE)
