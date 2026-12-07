# EazyShot

[![Download](https://img.shields.io/github/v/release/ChrisK79/eazyshot?label=Download&style=for-the-badge&color=2ea44f)](https://github.com/ChrisK79/eazyshot/releases/latest/download/eazyshot.exe)

**Windows** `eazyshot.exe` – one file, no installation, about 500 KB.

A tiny screenshot tool: press **Print Screen**, drag a region with the magnifier, and the image is in your clipboard – a short notice fades in and out in the middle of the screen. Every screenshot also opens its own small window, sized to the screenshot, to mark it up (pen, rectangle, circle, text, cross-out), copy it again, quick-save it with one click or save it as PNG or JPG – optionally saved automatically after a few minutes.

*Formerly Knipsy. Version 0.1 updates itself to EazyShot; old autostart and Start menu entries are replaced automatically.*

| Select a region with the magnifier | One window per screenshot: mark up, copy, save |
|---|---|
| ![Region selection with magnifier](assets/auswahl.png) | ![Wide screenshot window: all tools in one row, text marking](assets/fenster.png) |

| Small screenshot: compact bar, more behind "…" |
|---|
| ![Narrow screenshot window with the "…" menu open: X, colors, custom color, line width, undo, pin, countdowns](assets/fenster-schmal.png) |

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
| Mark up | screenshot window, bottom left: **pen**, **rectangle**, **circle**, **text**, **X** (cross-out), 4 colors plus your own (**+** opens the Windows color picker, remembered), **line width** (click cycles thin / medium / thick / extra thick, remembered), **undo** (**Ctrl+Z**). Click the active tool again to switch drawing off. |
| Text | choose the text tool, click into the image and type. **Enter** = new line, **Backspace** deletes, **Esc** or a click next to it = done. Size: the line-width button shows "A20" while text is active (click cycles 14 / 20 / 28 / 40 px), or the **mouse wheel** while typing. Color = current color. Undo removes the text. |
| Screenshot window | bottom right: **copy** (**Ctrl+C**) = to the clipboard again, **quick save** (lightning, **Ctrl+Shift+S**) = straight into your folder without a dialog, **save** (**Ctrl+S**) = dialog, PNG or JPG, **pin** = always on top, **gear** = settings; **Esc** = close. Copy and save include your markings. Hover an icon to see what it does. |
| Small screenshots | the window fits the screenshot (from about 330 px wide). The bar then shows pen, rectangle, circle, text, the current color and **…** – a small menu with X, all colors, custom color, line width / text size, undo, pin and the countdowns. Wide windows show everything in one row. |
| Menu | right-click the tray icon: capture, *Start with Windows*, settings, check for updates, exit |

- The screen freezes and darkens, a round 6× magnifier follows the cursor (coordinates, or the selection size while dragging).
- After release the image is in the clipboard (without markings – mark it up and press copy again), a short notice with the icon fades in and out in the middle of the screen (click-through), and a new window opens (one window per screenshot, so older shots stay at hand). The window can be resized; large images are scaled down to fit, markings stay in image pixels.
- The title bar shows size and time of the capture; after saving also the file: "EazyShot - 360 x 200 - 10:39 - gespeichert: C:\…\EazyShot_2026-12-07_104020.jpg".
- All monitors, per-monitor DPI.
- *Start with Windows* is a checkbox in the tray menu (per user, `HKCU\...\Run`). A Start menu entry *EazyShot* is created on first start.
- **Auto-update:** EazyShot checks this repository's latest release 60 s after start and once a day. A newer `eazyshot.exe` is downloaded, checked against GitHub's SHA-256 digest, swapped in and restarted.

### Settings

![Settings window](assets/einstellungen.png)

Gear icon in the screenshot window or *Einstellungen…* in the tray menu. Stored per user in `HKCU\Software\EazyShot`.

- **Open the window:** where you captured (default), at the mouse, or fixed: top left / top right / bottom left / bottom right / center of the work area.
- **Folder and file type** for quick save and auto-save: default *Pictures\EazyShot* (created automatically), **…** picks another folder; PNG (default) or JPG (quality 90). The file type is also preselected in the save dialog. File name `EazyShot_YYYY-MM-DD_hhmmss.png` / `.jpg`.
- **Save automatically** after 1–120 minutes (default 5) into that folder, with markings. If you already saved the current state yourself, it is not saved a second time.
- **Close the window automatically** after its own 1–120 minutes (default 7). With auto-save on, the window only closes once the image is saved (if the close time comes first, it saves right then); if saving fails, the window stays open with a red hint. Without auto-save it just closes.
- The title bar shows the next event ("EazyShot - 360 x 200 - 10:04 - speichert in 4:56"); the bar at the bottom (or the **…** menu in small windows) shows each countdown with a small **×** – click it to cancel auto-save or auto-close for this window.

If another tool (Greenshot, OneDrive, Windows *Print Screen opens Snipping Tool*) owns the Print Screen key, EazyShot tells you and keeps retrying every 5 seconds; the tray icon always works.

Note: the user interface is in German.

## Deutsch

[**eazyshot.exe herunterladen**](https://github.com/ChrisK79/eazyshot/releases/latest/download/eazyshot.exe) – eine Datei, keine Installation.

Kleines Screenshot-Tool für Windows: **Druck** drücken, Bereich mit Lupe aufziehen, beim Loslassen liegt das Bild in der Zwischenablage und ein eigenes Fenster mit dem Bild geht auf (je Screenshot ein Fenster, so groß wie der Screenshot, mindestens ca. 330 px breit). Unten links Malwerkzeuge: Stift, Rechteck, Kreis, Text, X zum Durchstreichen, 4 Farben plus eigene Farbe (**+** öffnet die Windows-Farbwahl, wird gemerkt), Strichstärke (Klick wechselt dünn / mittel / dick / sehr dick, wird gemerkt), Rückgängig (Strg+Z). Unten rechts: Kopieren (Strg+C) legt das Bild samt Markierungen erneut in die Zwischenablage, **Schnellspeichern** (Blitz, Strg+Umschalt+S) speichert ohne Dialog in den eingestellten Ordner, Speichern (Strg+S) mit Dialog als PNG oder JPG, Pin hält das Fenster immer oben, Zahnrad öffnet die Einstellungen, Esc schließt. Bei schmalen Screenshots zeigt die Leiste nur Stift, Rechteck, Kreis, Text, die aktuelle Farbe und **…** – dahinter ein kleines Menü mit X, allen Farben, eigener Farbe, Strichstärke/Schriftgröße, Rückgängig, Pin und den Restzeiten. In der Bildschirmmitte blendet kurz „Screenshot in der Zwischenablage“ ein und aus. Beim Aufziehen bricht Esc ab, Pfeiltasten verschieben um 1 Pixel.

**Text:** Werkzeug Text wählen, ins Bild klicken, tippen; Enter = neue Zeile, Rücktaste löscht, Esc oder Klick daneben = fertig. Größe über den Knopf „A20“ (14 / 20 / 28 / 40 px) oder das Mausrad beim Tippen, Farbe = aktuelle Farbe. Rückgängig entfernt den Text.

**Einstellungen** (Zahnrad oder Rechtsklick aufs Symbol im Infobereich → *Einstellungen…*, gespeichert unter `HKCU\Software\EazyShot`): Fenster öffnen an der aufgenommenen Stelle, bei der Maus oder fest (Ecke oder Mitte); Ordner für Schnell- und automatisches Speichern (Standard „Bilder\EazyShot“, wird angelegt; **…** wählt einen anderen) und Dateityp PNG (Standard) oder JPG; nach X Minuten (1–120, Standard 5) automatisch in diesen Ordner speichern; nach Y Minuten (1–120, Standard 7) Fenster automatisch schließen – ist Speichern an, schließt es nur, wenn das Bild gespeichert ist (kommt das Schließen zuerst, wird dabei gespeichert; bei Fehler bleibt es offen). Die Titelleiste zeigt Größe, Uhrzeit, nach dem Speichern den vollen Dateipfad („… - gespeichert: C:\…\EazyShot_2026-12-07_104020.jpg“) und was als Nächstes passiert („speichert in 4:56“); jede Restzeit steht mit kleinem **×** unten in der Leiste bzw. im **…**-Menü – Klick bricht Speichern bzw. Schließen für dieses Fenster ab. Wurde der aktuelle Stand schon gespeichert, speichert EazyShot nicht noch einmal.

Rechtsklick aufs Symbol im Infobereich: Haken *Mit Windows starten*, *Einstellungen…*, *Nach Update suchen*, *Beenden*. Updates kommen automatisch aus diesem Repository.

## Build

Rust (stable, tested with 1.100, target `x86_64-pc-windows-gnu` or MSVC):

```powershell
cargo build --release
.\_zusatz\Setze-ExeIcon.ps1   # writes eazyshot.ico into the exe (Explorer icon)
```

Only dependency: [`windows-sys`](https://crates.io/crates/windows-sys). Releases are made with `_zusatz\Release-GitHub.ps1` (tag `v<VERSION>`, asset `eazyshot.exe`).

Checks without a real capture: `eazyshot.exe --vorschau` (small window with sample markings + notice), `--vorschau-breit` (wide window, text tool active), `--menue` (together with `--vorschau`: open the "…" menu), `--einstellungen` (settings window), `--vorschau-speichern` (like `--vorschau`, but auto-save follows the settings). Close a running instance first.

## License

MIT, see [LICENSE](LICENSE).
