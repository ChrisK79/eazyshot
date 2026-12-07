# EazyShot

[![Download](https://img.shields.io/github/v/release/ChrisK79/eazyshot?label=Download&style=for-the-badge&color=2ea44f)](https://github.com/ChrisK79/eazyshot/releases/latest/download/eazyshot.exe)

**Windows** `eazyshot.exe` – one file, no installation, about 400 KB.

A tiny screenshot tool: press **Print Screen**, drag a region with the magnifier, and the image is in your clipboard – a short notice fades in and out in the middle of the screen. Every screenshot also opens its own small window to copy it again or save it as PNG. No editor, no settings.

*Formerly Knipsy. Version 0.1 updates itself to EazyShot; old autostart and Start menu entries are replaced automatically.*

| Select a region with the magnifier | One window per screenshot (already in the clipboard) |
|---|---|
| ![Region selection with magnifier](assets/auswahl.png) | ![Screenshot window with copy, save and pin icons](assets/fenster.png) |

## Download and start

1. Click **Download** above (or get `eazyshot.exe` from the [release page](https://github.com/ChrisK79/eazyshot/releases/latest)) and put it in a folder of its own, e.g. `%LOCALAPPDATA%\Programs\EazyShot\`.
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
| Screenshot window | small icons bottom right: **copy** (**Ctrl+C**) = to the clipboard again, **save** (**Ctrl+S**) = PNG file, **pin** = always on top; **Esc** = close. Hover an icon to see what it does. |
| Menu | right-click the tray icon: capture, *Start with Windows*, check for updates, exit |

- The screen freezes and darkens, a round 6× magnifier follows the cursor (coordinates, or the selection size while dragging).
- After release the image is in the clipboard, a short notice with the icon fades in and out in the middle of the screen (click-through), and a new window opens right where you captured it (one window per screenshot, so older shots stay at hand). The window can be resized; large images are scaled down to fit.
- All monitors, per-monitor DPI.
- *Start with Windows* is a checkbox in the tray menu (per user, `HKCU\...\Run`). A Start menu entry *EazyShot* is created on first start.
- **Auto-update:** EazyShot checks this repository's latest release 60 s after start and once a day. A newer `eazyshot.exe` is downloaded, checked against GitHub's SHA-256 digest, swapped in and restarted.

If another tool (Greenshot, OneDrive, Windows *Print Screen opens Snipping Tool*) owns the Print Screen key, EazyShot tells you and keeps retrying every 5 seconds; the tray icon always works.

Note: the user interface is in German.

## Deutsch

[**eazyshot.exe herunterladen**](https://github.com/ChrisK79/eazyshot/releases/latest/download/eazyshot.exe) – eine Datei, keine Installation.

Kleines Screenshot-Tool für Windows: **Druck** drücken, Bereich mit Lupe aufziehen, beim Loslassen liegt das Bild in der Zwischenablage und ein eigenes Fenster mit dem Bild geht auf (je Screenshot ein Fenster): kleine Symbole unten rechts: Kopieren (Strg+C) legt es erneut in die Zwischenablage, Speichern (Strg+S) als PNG, Pin hält das Fenster immer oben, Esc schließt. In der Bildschirmmitte blendet kurz „Screenshot in der Zwischenablage“ ein und aus. Beim Aufziehen bricht Esc ab, Pfeiltasten verschieben um 1 Pixel. Rechtsklick aufs Symbol im Infobereich: Haken *Mit Windows starten*, *Nach Update suchen*, *Beenden*. Updates kommen automatisch aus diesem Repository.

## Build

Rust (stable, tested with 1.100, target `x86_64-pc-windows-gnu` or MSVC):

```powershell
cargo build --release
.\_zusatz\Setze-ExeIcon.ps1   # writes eazyshot.ico into the exe (Explorer icon)
```

Only dependency: [`windows-sys`](https://crates.io/crates/windows-sys). Releases are made with `_zusatz\Release-GitHub.ps1` (tag `v<VERSION>`, asset `eazyshot.exe`).

## License

MIT, see [LICENSE](LICENSE).
