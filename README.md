# Knipsy

[![Download](https://img.shields.io/github/v/release/ChrisK79/knipsy?label=Download&style=for-the-badge&color=2ea44f)](https://github.com/ChrisK79/knipsy/releases/latest/download/knipsy.exe)

**Windows** `knipsy.exe` – one file, no installation, about 400 KB.

A tiny screenshot tool: press **Print Screen**, drag a region with the magnifier, and the image is in your clipboard. No editor, no settings, no files.

| Select a region with the magnifier | Copied to the clipboard |
|---|---|
| ![Region selection with magnifier](assets/auswahl.png) | ![Notice after copying](assets/meldung.png) |

## Download and start

1. Click **Download** above (or get `knipsy.exe` from the [release page](https://github.com/ChrisK79/knipsy/releases/latest)) and put it in a folder of its own, e.g. `%LOCALAPPDATA%\Programs\Knipsy\`.
2. Start it. The exe is not code-signed, so Windows SmartScreen may warn the first time: *More info → Run anyway*.
3. Right-click the tray icon → *Mit Windows starten* sets up autostart. Updates install themselves.

Windows 10/11, no admin rights needed. Use at your own risk.

## How it works

| Action | Key / mouse |
| --- | --- |
| Start capture | **Print Screen**, **Ctrl+Print Screen**, or left-click the tray icon |
| Select region | drag with the left mouse button, release = copied to clipboard |
| Move 1 pixel | arrow keys |
| Cancel | **Esc** or right-click |
| Menu | right-click the tray icon: capture, *Start with Windows*, check for updates, exit |

- The screen freezes and darkens, a round 6× magnifier follows the cursor (coordinates, or the selection size while dragging).
- After release a short notice shows the size, e.g. *812 x 540 Pixel in der Zwischenablage*.
- All monitors, per-monitor DPI.
- *Start with Windows* is a checkbox in the tray menu (per user, `HKCU\...\Run`). A Start menu entry *Knipsy* is created on first start.
- **Auto-update:** Knipsy checks this repository's latest release 60 s after start and once a day. A newer `knipsy.exe` is downloaded, checked against GitHub's SHA-256 digest, swapped in and restarted.

If another tool (Greenshot, OneDrive, Windows *Print Screen opens Snipping Tool*) owns the Print Screen key, Knipsy tells you and keeps retrying every 5 seconds; the tray icon always works.

Note: the user interface is in German.

## Deutsch

[**knipsy.exe herunterladen**](https://github.com/ChrisK79/knipsy/releases/latest/download/knipsy.exe) – eine Datei, keine Installation.

Kleines Screenshot-Tool für Windows: **Druck** drücken, Bereich mit Lupe aufziehen, beim Loslassen liegt das Bild in der Zwischenablage. Esc bricht ab, Pfeiltasten verschieben um 1 Pixel. Rechtsklick aufs Symbol im Infobereich: Haken *Mit Windows starten*, *Nach Update suchen*, *Beenden*. Updates kommen automatisch aus diesem Repository.

## Build

Rust (stable, tested with 1.100, target `x86_64-pc-windows-gnu` or MSVC):

```powershell
cargo build --release
.\_zusatz\Setze-ExeIcon.ps1   # writes knipsy.ico into the exe (Explorer icon)
```

Only dependency: [`windows-sys`](https://crates.io/crates/windows-sys). Releases are made with `_zusatz\Release-GitHub.ps1` (tag `v<VERSION>`, asset `knipsy.exe`).

## License

MIT, see [LICENSE](LICENSE).
