// bild.rs - eigenes Fenster je Screenshot: oben das Bild, unten eine schmale Leiste:
// links Malwerkzeuge (Stift, Rechteck, Kreis, X), 4 Farben, Rueckgaengig; Mitte Groesse / Hinweis / Restzeit;
// rechts Kopieren / Speichern / Pin = immer oben / Zahnrad = Einstellungen. Dazu die Einblendung in der Bildschirmmitte.
// Strg+C = nochmal in die Zwischenablage, Strg+S = als PNG speichern, Strg+Z = letzte Markierung weg, Esc = schliessen.
// Markierungen liegen in Bildkoordinaten; Kopieren/Speichern/Autospeichern rechnen sie ins Bild.

use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::Graphics::GdiPlus::*;
use windows_sys::Win32::System::Com::CoTaskMemFree;
use windows_sys::Win32::System::SystemInformation::{GetLocalTime, GetTickCount64};
use windows_sys::Win32::UI::Controls::Dialogs::*;
use windows_sys::Win32::UI::HiDpi::GetDpiForWindow;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use crate::{app, einst, in_zwischenablage, rgb, schrift, wide};

pub const KLASSE: &str = "EazyShotBild";
pub const KLASSE_EIN: &str = "EazyShotEinblendung";
const LEISTE: f32 = 36.0; // Hoehe der Leiste unten (bei 100 %)
const RAND: f32 = 8.0; // Abstand Bild zum Fensterrand
const MIN_BREITE: f32 = 650.0; // Client-Breite: alle Knoepfe + ca. 120 px Text
const KNOPF_B: f32 = 30.0;
const KNOPF_H: f32 = 26.0;
const PUNKT_B: f32 = 20.0; // Platz je Farbpunkt
// Strichstaerken bei 100 % (Knopf in der Leiste wechselt reihum), Standard Index 1 = 3 px
pub const DICKEN: [f32; 4] = [2.0, 3.0, 5.0, 8.0];
const DICKE_NAMEN: [&str; 4] = ["d\u{fc}nn", "mittel", "dick", "sehr dick"];

// Symbole aus der Windows-Schrift "Segoe MDL2 Assets" (Windows 10 und 11)
const SYM_KOPIEREN: &str = "\u{E8C8}";
const SYM_SPEICHERN: &str = "\u{E74E}";
const SYM_PIN: &str = "\u{E840}"; // Pinned
const SYM_PIN_AN: &str = "\u{E842}"; // PinnedFill
const SYM_HAKEN: &str = "\u{E73E}";
const SYM_ZAHNRAD: &str = "\u{E713}";
const SYM_RUECK: &str = "\u{E7A7}";
const SYM_WERKZEUG: [&str; 4] = ["\u{E70F}", "\u{E739}", "\u{EA3A}", "\u{E711}"]; // Stift, Rechteck, Kreis, X

// Knopf-Nummern
const K_KOPIEREN: usize = 0;
const K_SPEICHERN: usize = 1;
const K_PIN: usize = 2;
const K_EINST: usize = 3;
const K_WERKZEUG: usize = 4; // 4..=7
const K_FARBE: usize = 8; // 8..=11
const K_DICKE: usize = 12;
const K_RUECK: usize = 13;
const ANZ: usize = 14;
const TIPPS: [&str; ANZ] = [
    "Kopieren (Strg+C)", "Als PNG speichern (Strg+S)", "Immer oben", "Einstellungen",
    "Stift", "Rechteck", "Kreis", "Durchstreichen (X)",
    "Rot", "Orange", "Blau", "Gr\u{fc}n", "Strichst\u{e4}rke", "R\u{fc}ckg\u{e4}ngig (Strg+Z)",
];

pub const FARBEN: [(u32, u32, u32); 4] = [(0xE2, 0x4B, 0x4A), (0xEF, 0x9F, 0x27), (0x37, 0x8A, 0xDD), (0x1D, 0x9E, 0x75)];

// Werkzeuge / Formen
pub const STIFT: u8 = 0;
pub const RECHTECK: u8 = 1;
pub const KREIS: u8 = 2;
pub const KREUZ: u8 = 3;

// Hinweis-Zustand (Haken auf dem Knopf, Text links)
const H_KEIN: u8 = 0;
const H_KOPIERT: u8 = 1;
const H_GESPEICHERT: u8 = 2;
const H_FEHLER: u8 = 3;
const H_AUTO_OK: u8 = 4;
const H_AUTO_FEHLER: u8 = 5;
const H_AUTO_SCHON: u8 = 6;
const H_VORSCHAU: u8 = 7;
const H_VORSCHAU_ZU: u8 = 8;
const H_ZU_FEHLER: u8 = 9;
const H_ABBR_SPEICHERN: u8 = 10;
const H_ABBR_ZU: u8 = 11;

// Timer: 1 = Hinweis zuruecksetzen, 2 = Autospeichern (Sekundentakt)
const T_HINWEIS: usize = 1;
const T_AUTO: usize = 2;

/// eine Markierung in Bildkoordinaten (Pixel des Screenshots)
#[derive(Clone)]
pub struct Form {
    pub art: u8,
    pub farbe: usize,
    pub staerke: f32,
    pub p: Vec<(f32, f32)>, // Stift: alle Punkte; sonst Start + Ende
}

struct Bild {
    w: i32,
    h: i32,
    pix: Vec<u8>, // BGRA, oben zuerst, ohne Markierungen
    oben: bool,
    hinweis: u8,
    hover: i32, // Knopf unter der Maus, -1 = keiner
    maus_drin: bool,
    werkzeug: i32, // -1 = keins (Fenster wie bis 0.4)
    farbe: usize,
    skala: f32, // DPI-Faktor bei der Aufnahme
    dicke: usize, // Index in DICKEN
    titel: String, // Fenstertitel ohne Restzeit
    titel_jetzt: String, // zuletzt gesetzter Titel (mit Restzeit)
    formen: Vec<Form>,
    neu: Option<Form>,
    gespeichert: bool, // aktueller Stand liegt schon als Datei vor
    auto_ende: u64,    // GetTickCount64-Zeitpunkt fuers Autospeichern, 0 = aus
    auto_an: bool,     // Autospeichern eingestellt (Schliessen dann nur, wenn gespeichert)
    zu_ende: u64,      // GetTickCount64-Zeitpunkt fuers automatische Schliessen, 0 = aus
    vorschau: bool,
    dialog: bool, // Speichern-Dialog offen
}

static mut LETZTER_ORDNER: Option<String> = None;
static mut GDIP_TOKEN: usize = 0;

fn skal(h: HWND) -> f32 {
    let d = unsafe { GetDpiForWindow(h) };
    if d == 0 { 1.0 } else { d as f32 / 96.0 }
}

fn zeitstempel() -> (String, String) {
    let mut t: windows_sys::Win32::Foundation::SYSTEMTIME = unsafe { zeroed() };
    unsafe { GetLocalTime(&mut t) };
    (
        format!("{:02}:{:02}", t.wHour, t.wMinute),
        format!("{:04}-{:02}-{:02}_{:02}{:02}{:02}", t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond),
    )
}

/// Oeffnet ein neues Bildfenster. sx/sy = Bildschirmposition der Auswahl (oben links). Gibt das Fenster zurueck.
pub unsafe fn oeffnen(pix: Vec<u8>, w: i32, h: i32, sx: i32, sy: i32, arbeit: RECT, scale: f32, kopiert: bool) -> HWND {
    let a = app();
    let e = einst::holen();
    let b = Box::new(Bild {
        w,
        h,
        pix,
        oben: false,
        hinweis: if kopiert { H_KEIN } else { H_FEHLER },
        hover: -1,
        maus_drin: false,
        werkzeug: -1,
        farbe: 0,
        skala: scale,
        dicke: (e.dicke as usize).min(3),
        titel: String::new(),
        titel_jetzt: String::new(),
        formen: Vec::new(),
        neu: None,
        gespeichert: false,
        auto_ende: if e.auto_an { GetTickCount64() + e.auto_min as u64 * 60_000 } else { 0 },
        auto_an: e.auto_an,
        zu_ende: if e.auto_zu { GetTickCount64() + e.zu_min as u64 * 60_000 } else { 0 },
        vorschau: false,
        dialog: false,
    });
    let leiste = (LEISTE * scale) as i32;
    let rand = (RAND * scale) as i32;
    let stil = WS_OVERLAPPEDWINDOW;
    // Client-Groesse: Bild 1:1, mindestens MIN_BREITE, hoechstens 90 % des Arbeitsbereichs
    let mut cw = (w + 2 * rand).max((MIN_BREITE * scale) as i32);
    let mut ch = h + leiste + rand;
    let mut rc = RECT { left: 0, top: 0, right: cw, bottom: ch };
    AdjustWindowRectEx(&mut rc, stil, 0, 0);
    let rahmen_w = (rc.right - rc.left) - cw;
    let rahmen_h = (rc.bottom - rc.top) - ch;
    let max_w = (arbeit.right - arbeit.left) * 9 / 10;
    let max_h = (arbeit.bottom - arbeit.top) * 9 / 10;
    cw = cw.min(max_w - rahmen_w);
    ch = ch.min(max_h - rahmen_h);
    let fw = cw + rahmen_w;
    let fh = ch + rahmen_h;
    // Position nach Einstellung; "an der Stelle" = Fenster um Rand und Titelleiste nach links/oben versetzt
    let stelle = (sx - rand + rc.left, sy - rand + rc.top);
    let mut m: POINT = zeroed();
    GetCursorPos(&mut m);
    let hm = MonitorFromPoint(m, MONITOR_DEFAULTTONEAREST);
    let mut mi: MONITORINFO = zeroed();
    mi.cbSize = size_of::<MONITORINFO>() as u32;
    let arbeit_maus = if GetMonitorInfoW(hm, &mut mi) != 0 { mi.rcWork } else { arbeit };
    let (x, y) = einst::fenster_pos(&e, stelle, (m.x, m.y), (fw, fh), arbeit, arbeit_maus, (12.0 * scale) as i32);

    let auto = b.auto_ende != 0 || b.zu_ende != 0;
    let (uhr, _) = zeitstempel();
    let titel = format!("EazyShot - {} x {} - {}", w, h, uhr);
    let hwnd = CreateWindowExW(
        0,
        wide(KLASSE).as_ptr(),
        wide(&titel).as_ptr(),
        stil,
        x, y, fw, fh,
        null_mut(), null_mut(), a.hinst,
        Box::into_raw(b) as *const core::ffi::c_void,
    );
    if hwnd.is_null() {
        return hwnd;
    }
    if let Some(bb) = bild_von(hwnd) {
        bb.titel = titel.clone();
        titel_setzen(hwnd, bb);
    }
    SendMessageW(hwnd, WM_SETICON, ICON_SMALL as usize, a.icon_klein as isize);
    SendMessageW(hwnd, WM_SETICON, ICON_BIG as usize, a.icon_gross as isize);
    if auto {
        SetTimer(hwnd, T_AUTO, 1000, None);
    }
    ShowWindow(hwnd, SW_SHOW);
    SetForegroundWindow(hwnd);
    hwnd
}

/// fuer --vorschau: Beispiel-Markierungen, Werkzeug Rechteck aktiv, Restzeit sichtbar, speichert nie automatisch.
/// echt = true (--vorschau-speichern): Autospeichern laeuft wie bei einer echten Aufnahme nach den Einstellungen.
pub unsafe fn als_vorschau(h: HWND, echt: bool) {
    if let Some(b) = bild_von(h) {
        let st = b.skala * DICKEN[b.dicke];
        let (w, hh) = (b.w as f32, b.h as f32);
        let f = |art, farbe, p: Vec<(f32, f32)>| Form { art, farbe, staerke: st, p };
        b.formen.push(f(RECHTECK, 0, vec![(w * 0.06, hh * 0.10), (w * 0.42, hh * 0.45)]));
        b.formen.push(f(KREIS, 1, vec![(w * 0.52, hh * 0.12), (w * 0.92, hh * 0.55)]));
        b.formen.push(f(KREUZ, 2, vec![(w * 0.10, hh * 0.60), (w * 0.30, hh * 0.90)]));
        let welle: Vec<(f32, f32)> = (0..=60).map(|i| {
            let t = i as f32 / 60.0;
            (w * (0.42 + 0.50 * t), hh * (0.78 + 0.08 * (t * 12.0).sin()))
        }).collect();
        b.formen.push(f(STIFT, 3, welle));
        b.werkzeug = RECHTECK as i32;
        b.vorschau = !echt;
        if !echt {
            // beide Restzeiten zeigen (Vorschau speichert und schliesst nie)
            let e = einst::holen();
            if b.auto_ende == 0 {
                b.auto_ende = GetTickCount64() + e.auto_min as u64 * 60_000;
            }
            if b.zu_ende == 0 {
                b.zu_ende = GetTickCount64() + e.zu_min as u64 * 60_000;
            }
            SetTimer(h, T_AUTO, 1000, None);
            titel_setzen(h, b);
        }
        InvalidateRect(h, null(), 0);
    }
}

fn bild_von(h: HWND) -> Option<&'static mut Bild> {
    let p = unsafe { GetWindowLongPtrW(h, GWLP_USERDATA) } as *mut Bild;
    if p.is_null() { None } else { Some(unsafe { &mut *p }) }
}

// Knoepfe der Leiste unten: links Werkzeuge, Farben, Rueckgaengig; rechts Kopieren, Speichern, Pin, Zahnrad
fn knoepfe(s: f32, rc: &RECT) -> [RECT; ANZ] {
    let bw = (KNOPF_B * s) as i32;
    let bh = (KNOPF_H * s) as i32;
    let abst = (4.0 * s) as i32;
    let leiste = (LEISTE * s) as i32;
    let y = rc.bottom - leiste + (leiste - bh) / 2;
    let mut r = [RECT { left: 0, top: 0, right: 0, bottom: 0 }; ANZ];
    let mut x = rc.right - (8.0 * s) as i32 - 4 * bw - 3 * abst;
    for i in [K_KOPIEREN, K_SPEICHERN, K_PIN, K_EINST] {
        r[i] = RECT { left: x, top: y, right: x + bw, bottom: y + bh };
        x += bw + abst;
    }
    let mut x = (RAND * s) as i32;
    for i in 0..4 {
        r[K_WERKZEUG + i] = RECT { left: x, top: y, right: x + bw, bottom: y + bh };
        x += bw + (2.0 * s) as i32;
    }
    x += (6.0 * s) as i32;
    let pb = (PUNKT_B * s) as i32;
    for i in 0..4 {
        r[K_FARBE + i] = RECT { left: x, top: y, right: x + pb, bottom: y + bh };
        x += pb;
    }
    x += (6.0 * s) as i32;
    r[K_DICKE] = RECT { left: x, top: y, right: x + bw, bottom: y + bh };
    x += bw + (2.0 * s) as i32;
    r[K_RUECK] = RECT { left: x, top: y, right: x + bw, bottom: y + bh };
    r
}

// Restzeiten in der Leiste: je laufendem Ablauf (0 = Speichern, 1 = Schliessen) Text + kleines x zum Abbrechen
const K_X: i32 = ANZ as i32; // Treffer-Nummer K_X + Art
fn zeit_knoepfe(s: f32, rc: &RECT, b: &Bild) -> Vec<(usize, RECT, RECT)> {
    let k = knoepfe(s, rc);
    let leiste = (LEISTE * s) as i32;
    let mut x = k[K_RUECK].right + (10.0 * s) as i32;
    let xb = (16.0 * s) as i32;
    let tw = (80.0 * s) as i32;
    let mut v = Vec::new();
    for (art, ende) in [(0usize, b.auto_ende), (1, b.zu_ende)] {
        if ende != 0 {
            let oben = rc.bottom - leiste;
            let ym = oben + leiste / 2;
            v.push((art, RECT { left: x, top: oben, right: x + tw, bottom: rc.bottom }, RECT { left: x + tw, top: ym - xb / 2, right: x + tw + xb, bottom: ym + xb / 2 }));
            x += tw + xb + (8.0 * s) as i32;
        }
    }
    v
}

fn treffer(h: HWND, x: i32, y: i32) -> i32 {
    let mut rc: RECT = unsafe { zeroed() };
    unsafe { GetClientRect(h, &mut rc) };
    let drin = |r: &RECT| x >= r.left && x < r.right && y >= r.top && y < r.bottom;
    for (i, r) in knoepfe(skal(h), &rc).iter().enumerate() {
        if drin(r) {
            return i as i32;
        }
    }
    if let Some(b) = bild_von(h) {
        for (art, _, xr) in zeit_knoepfe(skal(h), &rc, b) {
            if drin(&xr) {
                return K_X + art as i32;
            }
        }
    }
    -1
}

// Fenstertitel: "EazyShot - B x H - Uhrzeit - speichert in 4:12" (nur setzen, wenn er sich aendert)
unsafe fn titel_setzen(h: HWND, b: &mut Bild) {
    let t = match restzeit(b) {
        Some(r) => format!("{} - {}", b.titel, r),
        None => b.titel.clone(),
    };
    if t != b.titel_jetzt {
        SetWindowTextW(h, wide(&t).as_ptr());
        b.titel_jetzt = t;
    }
}

// Lage des Bildes im Fenster: x, y, Breite, Hoehe, Faktor (1:1 oder verkleinert)
fn bildlage(s: f32, rc: &RECT, b: &Bild) -> (i32, i32, i32, i32, f32) {
    let leiste = (LEISTE * s) as i32;
    let rand = (RAND * s) as i32;
    let aw = (rc.right - 2 * rand).max(1);
    let ah = (rc.bottom - leiste - rand).max(1);
    let fak = (aw as f32 / b.w as f32).min(ah as f32 / b.h as f32).min(1.0);
    let dw = ((b.w as f32 * fak) as i32).max(1);
    let dh = ((b.h as f32 * fak) as i32).max(1);
    (rand, rand, dw, dh, fak)
}

// Client-Punkt -> Bildkoordinate (am Bildrand eingefangen); None wenn ausserhalb und streng
fn ins_bild(h: HWND, b: &Bild, x: i32, y: i32, streng: bool) -> Option<(f32, f32)> {
    let mut rc: RECT = unsafe { zeroed() };
    unsafe { GetClientRect(h, &mut rc) };
    let (bx, by, dw, dh, fak) = bildlage(skal(h), &rc, b);
    if streng && (x < bx || y < by || x >= bx + dw || y >= by + dh) {
        return None;
    }
    let ix = ((x - bx) as f32 / fak).clamp(0.0, b.w as f32);
    let iy = ((y - by) as f32 / fak).clamp(0.0, b.h as f32);
    Some((ix, iy))
}

unsafe fn symbolschrift(px: i32) -> HFONT {
    CreateFontW(-px, 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 4, 0, wide("Segoe MDL2 Assets").as_ptr())
}

// ---------- GDI+: geglaettete Markierungen ----------

unsafe fn gdip_an() -> bool {
    if *std::ptr::addr_of!(GDIP_TOKEN) == 0 {
        let ein = GdiplusStartupInput { GdiplusVersion: 1, DebugEventCallback: 0, SuppressBackgroundThread: 0, SuppressExternalCodecs: 0 };
        let mut tok = 0usize;
        if GdiplusStartup(&mut tok, &ein, null_mut()) != 0 {
            return false;
        }
        *std::ptr::addr_of_mut!(GDIP_TOKEN) = tok;
    }
    true
}

fn argb(c: (u32, u32, u32)) -> u32 {
    0xFF00_0000 | (c.0 << 16) | (c.1 << 8) | c.2
}

/// zeichnet Formen (Bildkoordinaten) mit Versatz ox/oy und Faktor fak
unsafe fn formen_malen<'a>(g: *mut GpGraphics, formen: impl Iterator<Item = &'a Form>, ox: f32, oy: f32, fak: f32) {
    for f in formen {
        let mut pen: *mut GpPen = null_mut();
        if GdipCreatePen1(argb(FARBEN[f.farbe % 4]), (f.staerke * fak).max(1.0), UnitPixel, &mut pen) != 0 {
            continue;
        }
        GdipSetPenStartCap(pen, LineCapRound);
        GdipSetPenEndCap(pen, LineCapRound);
        GdipSetPenLineJoin(pen, LineJoinRound);
        let p: Vec<PointF> = f.p.iter().map(|&(x, y)| PointF { X: ox + x * fak, Y: oy + y * fak }).collect();
        if p.len() >= 2 {
            let (a, z) = (p[0], p[p.len() - 1]);
            let (x0, y0, x1, y1) = (a.X.min(z.X), a.Y.min(z.Y), a.X.max(z.X), a.Y.max(z.Y));
            match f.art {
                STIFT => {
                    GdipDrawLines(g, pen, p.as_ptr(), p.len() as i32);
                }
                RECHTECK => {
                    GdipDrawRectangle(g, pen, x0, y0, x1 - x0, y1 - y0);
                }
                KREIS => {
                    GdipDrawEllipse(g, pen, x0, y0, x1 - x0, y1 - y0);
                }
                _ => {
                    GdipDrawLine(g, pen, x0, y0, x1, y1);
                    GdipDrawLine(g, pen, x0, y1, x1, y0);
                }
            }
        }
        GdipDeletePen(pen);
    }
}

/// Bild mit eingerechneten Markierungen (Kopie; ohne Markierungen = unveraendert)
pub fn zusammenrechnen(pix: &[u8], w: i32, h: i32, formen: &[Form]) -> Vec<u8> {
    let mut neu = pix.to_vec();
    if formen.is_empty() {
        return neu;
    }
    unsafe {
        if !gdip_an() {
            return neu;
        }
        let mut bmp: *mut GpBitmap = null_mut();
        // PixelFormat32bppARGB = 0x26200A; GDI+ schreibt direkt in den Puffer
        if GdipCreateBitmapFromScan0(w, h, w * 4, 0x26200A, neu.as_mut_ptr(), &mut bmp) != 0 || bmp.is_null() {
            return neu;
        }
        let mut g: *mut GpGraphics = null_mut();
        if GdipGetImageGraphicsContext(bmp as *mut GpImage, &mut g) == 0 && !g.is_null() {
            GdipSetSmoothingMode(g, SmoothingModeAntiAlias);
            GdipSetPixelOffsetMode(g, PixelOffsetModeHalf);
            formen_malen(g, formen.iter(), 0.0, 0.0, 1.0);
            GdipDeleteGraphics(g);
        }
        GdipDisposeImage(bmp as *mut GpImage);
    }
    for i in (3..neu.len()).step_by(4) {
        neu[i] = 255;
    }
    neu
}

fn endbild(b: &Bild) -> Vec<u8> {
    zusammenrechnen(&b.pix, b.w, b.h, &b.formen)
}

// ---------- Zeichnen ----------

unsafe fn knopf_flaeche(dc: HDC, r: &RECT, fuell: u32, rahmen: Option<u32>, s: f32) {
    let pinsel = CreateSolidBrush(fuell);
    let stift = CreatePen(PS_SOLID, 1, rahmen.unwrap_or(fuell));
    let ap = SelectObject(dc, pinsel);
    let ast = SelectObject(dc, stift);
    let ecke = (8.0 * s) as i32;
    RoundRect(dc, r.left, r.top, r.right, r.bottom, ecke, ecke);
    SelectObject(dc, ap);
    SelectObject(dc, ast);
    DeleteObject(pinsel);
    DeleteObject(stift);
}

fn restzeit(b: &Bild) -> Option<String> {
    // naechstes Ereignis: Speichern oder Schliessen
    let (ende, was) = match (b.auto_ende, b.zu_ende) {
        (0, 0) => return None,
        (a, z) if a != 0 && (z == 0 || a <= z) => (a, "speichert"),
        (_, z) => (z, "schlie\u{df}t"),
    };
    let rest = ende.saturating_sub(unsafe { GetTickCount64() }) / 1000;
    Some(format!("{} in {}:{:02}", was, rest / 60, rest % 60))
}

unsafe fn zeichne(h: HWND, dc: HDC, b: &Bild) {
    let s = skal(h);
    let mut rc: RECT = zeroed();
    GetClientRect(h, &mut rc);
    let leiste = (LEISTE * s) as i32;

    // Hintergrund: Bildbereich und Leiste in einem ruhigen Grau
    let bg = CreateSolidBrush(rgb(0xF3, 0xF2, 0xEF));
    FillRect(dc, &rc, bg);
    DeleteObject(bg);

    // Knoepfe: nur Symbole, flach; Flaeche nur bei Maus darueber oder wenn aktiv
    let k = knoepfe(s, &rc);
    let sym = symbolschrift((15.0 * s) as i32);
    SetBkMode(dc, TRANSPARENT as _);
    let af = SelectObject(dc, sym);
    for i in (0..ANZ).filter(|i| !(K_FARBE..K_FARBE + 4).contains(i)) {
        let aktiv = (i == K_PIN && b.oben) || (i >= K_WERKZEUG && i < K_WERKZEUG + 4 && b.werkzeug == (i - K_WERKZEUG) as i32);
        let haken = (i == K_KOPIEREN && b.hinweis == H_KOPIERT)
            || (i == K_SPEICHERN && matches!(b.hinweis, H_GESPEICHERT | H_AUTO_OK));
        let fehler = (i == K_KOPIEREN && b.hinweis == H_FEHLER) || (i == K_SPEICHERN && b.hinweis == H_AUTO_FEHLER);
        let leer = i == K_RUECK && b.formen.is_empty();
        let (fuell, rahmen, farbe) = if fehler {
            (Some(rgb(0xFC, 0xEB, 0xEB)), Some(rgb(0xE2, 0x4B, 0x4A)), rgb(0xA3, 0x2D, 0x2D))
        } else if haken {
            (Some(rgb(0xEA, 0xF3, 0xDE)), Some(rgb(0x97, 0xC4, 0x59)), rgb(0x3B, 0x6D, 0x11))
        } else if aktiv {
            (Some(rgb(0xEE, 0xED, 0xFE)), Some(rgb(0x7F, 0x77, 0xDD)), rgb(0x3C, 0x34, 0x89))
        } else if leer {
            (None, None, rgb(0xB4, 0xB2, 0xA9))
        } else if b.hover == i as i32 {
            (Some(rgb(0xE4, 0xE2, 0xDC)), None, rgb(0x2C, 0x2C, 0x2A))
        } else {
            (None, None, rgb(0x44, 0x44, 0x41))
        };
        if let Some(f) = fuell {
            knopf_flaeche(dc, &k[i], f, rahmen, s);
        }
        let zeichen = if haken {
            SYM_HAKEN
        } else {
            match i {
                K_KOPIEREN => SYM_KOPIEREN,
                K_SPEICHERN => SYM_SPEICHERN,
                K_PIN => if b.oben { SYM_PIN_AN } else { SYM_PIN },
                K_EINST => SYM_ZAHNRAD,
                K_RUECK => SYM_RUECK,
                K_DICKE => "",
                _ => SYM_WERKZEUG[i - K_WERKZEUG],
            }
        };
        SetTextColor(dc, farbe);
        let mut tr = k[i];
        DrawTextW(dc, wide(zeichen).as_ptr(), -1, &mut tr, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
    }
    SelectObject(dc, af);
    DeleteObject(sym);
    // feine Trennlinien zwischen Werkzeugen / Farben / Rueckgaengig
    let linie = CreatePen(PS_SOLID, 1, rgb(0xD3, 0xD1, 0xC7));
    let al = SelectObject(dc, linie);
    for x in [(k[K_WERKZEUG + 3].right + k[K_FARBE].left) / 2, (k[K_FARBE + 3].right + k[K_DICKE].left) / 2] {
        MoveToEx(dc, x, k[K_RUECK].top + (4.0 * s) as i32, null_mut());
        LineTo(dc, x, k[K_RUECK].bottom - (4.0 * s) as i32);
    }
    SelectObject(dc, al);
    DeleteObject(linie);

    // Mitte der Leiste: Hinweis, Knopf-Erklaerung bei Maus darueber, Restzeit, sonst Groesse
    let gruen = rgb(0x3B, 0x6D, 0x11);
    let rot = rgb(0xA3, 0x2D, 0x2D);
    let (text, farbe) = match b.hinweis {
        H_KOPIERT => ("In der Zwischenablage".to_string(), gruen),
        H_GESPEICHERT => ("Gespeichert".to_string(), gruen),
        H_FEHLER => ("Zwischenablage gesperrt - nochmal kopieren".to_string(), rot),
        H_AUTO_OK => ("Automatisch gespeichert (Bilder)".to_string(), gruen),
        H_AUTO_FEHLER => ("Automatisch speichern fehlgeschlagen".to_string(), rot),
        H_AUTO_SCHON => ("Schon gespeichert - nicht nochmal".to_string(), gruen),
        H_VORSCHAU => ("Vorschau: nichts gespeichert".to_string(), rgb(0x44, 0x44, 0x41)),
        H_VORSCHAU_ZU => ("Vorschau: nicht geschlossen".to_string(), rgb(0x44, 0x44, 0x41)),
        H_ZU_FEHLER => ("Nicht gespeichert - Fenster bleibt offen".to_string(), rot),
        H_ABBR_SPEICHERN => ("Automatisch speichern abgebrochen".to_string(), rgb(0x44, 0x44, 0x41)),
        H_ABBR_ZU => ("Automatisch schlie\u{df}en abgebrochen".to_string(), rgb(0x44, 0x44, 0x41)),
        _ if b.hover == K_X => ("Automatisch speichern abbrechen".to_string(), rgb(0x44, 0x44, 0x41)),
        _ if b.hover == K_X + 1 => ("Automatisch schlie\u{df}en abbrechen".to_string(), rgb(0x44, 0x44, 0x41)),
        _ if b.hover == K_DICKE as i32 => (format!("Strichst\u{e4}rke: {} (Klick = wechseln)", DICKE_NAMEN[b.dicke]), rgb(0x44, 0x44, 0x41)),
        _ if b.hover >= 0 => (TIPPS[b.hover as usize].to_string(), rgb(0x44, 0x44, 0x41)),
        _ => (String::new(), 0),
    };
    let mut gr = RECT { left: k[K_RUECK].right + (10.0 * s) as i32, top: rc.bottom - leiste, right: k[K_KOPIEREN].left - (6.0 * s) as i32, bottom: rc.bottom };
    let zk = zeit_knoepfe(s, &rc, b);
    let zeigt_zeiten = text.is_empty() && !zk.is_empty() || b.hover >= K_X;
    let f = schrift((12.0 * s) as i32, false);
    let af = SelectObject(dc, f);
    if zeigt_zeiten {
        // Restzeiten mit kleinem x zum Abbrechen; Erklaerung bei Maus ueber dem x rechts daneben
        let jetzt = GetTickCount64();
        for (art, mut tr, xr) in zk.iter().copied() {
            let ende = if art == 0 { b.auto_ende } else { b.zu_ende };
            let rest = ende.saturating_sub(jetzt) / 1000;
            let t = format!("{} {}:{:02}", if art == 0 { "speichert" } else { "schlie\u{df}t" }, rest / 60, rest % 60);
            SetTextColor(dc, rgb(0x53, 0x4A, 0xB7));
            DrawTextW(dc, wide(&t).as_ptr(), -1, &mut tr, DT_RIGHT | DT_VCENTER | DT_SINGLELINE);
            let drauf = b.hover == K_X + art as i32;
            if drauf {
                knopf_flaeche(dc, &xr, rgb(0xFC, 0xEB, 0xEB), None, s);
            }
            let xs = symbolschrift((8.0 * s) as i32);
            let ax = SelectObject(dc, xs);
            SetTextColor(dc, if drauf { rgb(0xA3, 0x2D, 0x2D) } else { rgb(0x88, 0x87, 0x80) });
            let mut xr2 = xr;
            DrawTextW(dc, wide("\u{E711}").as_ptr(), -1, &mut xr2, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
            SelectObject(dc, ax);
            DeleteObject(xs);
        }
        if !text.is_empty() {
            // Erklaerung zum x hinter den Restzeiten
            if let Some(l) = zk.last() {
                gr.left = l.2.right + (8.0 * s) as i32;
            }
            SetTextColor(dc, farbe);
            DrawTextW(dc, wide(&text).as_ptr(), -1, &mut gr, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
        }
    } else if gr.right - gr.left > (30.0 * s) as i32 {
        let (t, c) = if text.is_empty() { (format!("{} x {}", b.w, b.h), rgb(0x88, 0x87, 0x80)) } else { (text, farbe) };
        SetTextColor(dc, c);
        DrawTextW(dc, wide(&t).as_ptr(), -1, &mut gr, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    }
    SelectObject(dc, af);
    DeleteObject(f);

    // Bild: 1:1, bei zu kleinem Fenster verkleinert (Seitenverhaeltnis bleibt)
    let (bx, by, dw, dh, fak) = bildlage(s, &rc, b);
    let rahmen = CreateSolidBrush(rgb(0xD3, 0xD1, 0xC7));
    let rr = RECT { left: bx - 1, top: by - 1, right: bx + dw + 1, bottom: by + dh + 1 };
    FrameRect(dc, &rr, rahmen);
    DeleteObject(rahmen);
    let mut bi: BITMAPINFO = zeroed();
    bi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
    bi.bmiHeader.biWidth = b.w;
    bi.bmiHeader.biHeight = -b.h;
    bi.bmiHeader.biPlanes = 1;
    bi.bmiHeader.biBitCount = 32;
    SetStretchBltMode(dc, if fak < 1.0 { HALFTONE } else { COLORONCOLOR });
    SetBrushOrgEx(dc, 0, 0, null_mut());
    StretchDIBits(dc, bx, by, dw, dh, 0, 0, b.w, b.h, b.pix.as_ptr() as *const _, &bi, DIB_RGB_COLORS, SRCCOPY);

    // GDI+: Markierungen auf dem Bild (geglaettet, auf das Bild beschnitten) und Farbpunkte
    if gdip_an() {
        let mut g: *mut GpGraphics = null_mut();
        if GdipCreateFromHDC(dc, &mut g) == 0 && !g.is_null() {
            GdipSetSmoothingMode(g, SmoothingModeAntiAlias);
            GdipSetPixelOffsetMode(g, PixelOffsetModeHalf);
            for i in 0..4 {
                let r = k[K_FARBE + i];
                let (cx, cy) = ((r.left + r.right) as f32 / 2.0, (r.top + r.bottom) as f32 / 2.0);
                let mut pin: *mut GpSolidFill = null_mut();
                GdipCreateSolidFill(argb(FARBEN[i]), &mut pin);
                let d = 12.0 * s;
                GdipFillEllipse(g, pin as *mut GpBrush, cx - d / 2.0, cy - d / 2.0, d, d);
                GdipDeleteBrush(pin as *mut GpBrush);
                let ring = if i == b.farbe { Some(argb(FARBEN[i])) } else if b.hover == (K_FARBE + i) as i32 { Some(0xFFB4B2A9) } else { None };
                if let Some(c) = ring {
                    let mut pen: *mut GpPen = null_mut();
                    GdipCreatePen1(c, 1.6 * s, UnitPixel, &mut pen);
                    let d2 = 18.0 * s;
                    GdipDrawEllipse(g, pen, cx - d2 / 2.0, cy - d2 / 2.0, d2, d2);
                    GdipDeletePen(pen);
                }
            }
            // Strichstaerke-Knopf: Linie in gewaehlter Staerke und Farbe
            {
                let r = k[K_DICKE];
                let (cx, cy) = ((r.left + r.right) as f32 / 2.0, (r.top + r.bottom) as f32 / 2.0);
                let mut pen: *mut GpPen = null_mut();
                GdipCreatePen1(argb(FARBEN[b.farbe]), DICKEN[b.dicke] * s, UnitPixel, &mut pen);
                GdipSetPenStartCap(pen, LineCapRound);
                GdipSetPenEndCap(pen, LineCapRound);
                let l = 7.0 * s;
                GdipDrawLine(g, pen, cx - l, cy, cx + l, cy);
                GdipDeletePen(pen);
            }
            GdipSetClipRect(g, bx as f32, by as f32, dw as f32, dh as f32, CombineModeReplace);
            formen_malen(g, b.formen.iter().chain(b.neu.iter()), bx as f32, by as f32, fak);
            GdipDeleteGraphics(g);
        }
    }
}

// ---------- Aktionen ----------

unsafe fn hinweis(h: HWND, b: &mut Bild, was: u8, ms: u32) {
    b.hinweis = was;
    InvalidateRect(h, null(), 0);
    SetTimer(h, T_HINWEIS, ms, None);
}

unsafe fn kopieren(h: HWND, b: &mut Bild) {
    let pix = endbild(b);
    let ok = in_zwischenablage(h, &pix, b.w, b.h);
    hinweis(h, b, if ok { H_KOPIERT } else { H_FEHLER }, 1600);
}

fn bilder_ordner() -> String {
    unsafe {
        let mut p: windows_sys::core::PWSTR = null_mut();
        let mut o = String::new();
        if SHGetKnownFolderPath(&FOLDERID_Pictures, 0, null_mut(), &mut p) == 0 && !p.is_null() {
            let mut n = 0;
            while *p.add(n) != 0 {
                n += 1;
            }
            o = String::from_utf16_lossy(std::slice::from_raw_parts(p, n));
        }
        if !p.is_null() {
            CoTaskMemFree(p as *const _);
        }
        o
    }
}

unsafe fn speichern(h: HWND, b: &mut Bild) {
    let (_, stempel) = zeitstempel();
    let mut datei = [0u16; 1024];
    for (i, c) in format!("EazyShot_{}.png", stempel).encode_utf16().enumerate() {
        datei[i] = c;
    }
    // Startordner: zuletzt benutzter Ordner, sonst "Bilder"
    let ordner = match (*std::ptr::addr_of!(LETZTER_ORDNER)).clone() {
        Some(o) => o,
        None => bilder_ordner(),
    };
    let w_ordner = wide(&ordner);
    let filter: Vec<u16> = "PNG-Bild (*.png)\0*.png\0\0".encode_utf16().collect();
    let endung = wide("png");
    let titel = wide("Screenshot speichern");
    let mut of: OPENFILENAMEW = zeroed();
    of.lStructSize = size_of::<OPENFILENAMEW>() as u32;
    of.hwndOwner = h;
    of.lpstrFilter = filter.as_ptr();
    of.lpstrFile = datei.as_mut_ptr();
    of.nMaxFile = datei.len() as u32;
    of.lpstrInitialDir = if ordner.is_empty() { null() } else { w_ordner.as_ptr() };
    of.lpstrTitle = titel.as_ptr();
    of.lpstrDefExt = endung.as_ptr();
    of.Flags = OFN_OVERWRITEPROMPT | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR | OFN_EXPLORER;
    b.dialog = true;
    let gewaehlt = GetSaveFileNameW(&mut of) != 0;
    b.dialog = false;
    if !gewaehlt {
        return; // abgebrochen
    }
    let n = datei.iter().position(|&c| c == 0).unwrap_or(datei.len());
    let pfad = String::from_utf16_lossy(&datei[..n]);
    if let Some((o, _)) = pfad.rsplit_once('\\') {
        *std::ptr::addr_of_mut!(LETZTER_ORDNER) = Some(o.to_string());
    }
    if png_schreiben(&pfad, &endbild(b), b.w, b.h) {
        b.gespeichert = true;
        b.titel = format!("EazyShot - {} x {} - {}", b.w, b.h, pfad);
        titel_setzen(h, b);
        hinweis(h, b, H_GESPEICHERT, 1600);
    } else {
        MessageBoxW(h, wide(&format!("Konnte nicht speichern:\n{}", pfad)).as_ptr(), wide("EazyShot").as_ptr(), MB_ICONWARNING);
    }
}

/// Autospeichern nach Ablauf der Zeit. Gibt true zurueck, wenn der aktuelle Stand als Datei vorliegt.
/// Liegt er schon vor (manuell gespeichert, danach nichts gemalt), wird nicht nochmal gespeichert.
unsafe fn auto_speichern(h: HWND, b: &mut Bild) -> bool {
    b.auto_ende = 0;
    if b.vorschau {
        hinweis(h, b, H_VORSCHAU, 4000);
        return false;
    }
    if b.gespeichert {
        hinweis(h, b, H_AUTO_SCHON, 4000);
        return true;
    }
    let ordner = bilder_ordner();
    let (_, stempel) = zeitstempel();
    let mut pfad = format!("{}\\EazyShot_{}.png", ordner, stempel);
    let mut n = 2;
    while std::path::Path::new(&pfad).exists() {
        pfad = format!("{}\\EazyShot_{}_{}.png", ordner, stempel, n);
        n += 1;
    }
    if !ordner.is_empty() && png_schreiben(&pfad, &endbild(b), b.w, b.h) {
        b.gespeichert = true;
        b.titel = format!("EazyShot - {} x {} - {}", b.w, b.h, pfad);
        titel_setzen(h, b);
        hinweis(h, b, H_AUTO_OK, 4000);
        true
    } else {
        b.hinweis = H_AUTO_FEHLER; // bleibt stehen, Fenster bleibt offen
        InvalidateRect(h, null(), 0);
        false
    }
}

/// automatisch schliessen nach eigener Zeit. Ist Autospeichern eingestellt und das Bild noch nicht gespeichert,
/// wird zuerst gespeichert; scheitert das, bleibt das Fenster offen. Gibt true zurueck, wenn das Fenster zu ist.
unsafe fn auto_schliessen(h: HWND, b: &mut Bild) -> bool {
    b.zu_ende = 0;
    if b.vorschau {
        hinweis(h, b, H_VORSCHAU_ZU, 4000);
        return false;
    }
    if b.auto_an && !b.gespeichert && !auto_speichern(h, b) {
        b.hinweis = H_ZU_FEHLER;
        InvalidateRect(h, null(), 0);
        return false;
    }
    DestroyWindow(h);
    true
}

// PNG ueber GDI+ (in Windows enthalten, keine Abhaengigkeit)
unsafe fn png_schreiben(pfad: &str, pix: &[u8], w: i32, h: i32) -> bool {
    if !gdip_an() {
        return false;
    }
    let png = windows_sys::core::GUID::from_u128(0x557cf406_1a04_11d3_9a73_0000f81ef32e);
    let mut bmp: *mut GpBitmap = null_mut();
    // PixelFormat32bppRGB = 0x22009 (Alphakanal wird ignoriert)
    if GdipCreateBitmapFromScan0(w, h, w * 4, 0x22009, pix.as_ptr(), &mut bmp) != 0 || bmp.is_null() {
        return false;
    }
    let ok = GdipSaveImageToFile(bmp as *mut GpImage, wide(pfad).as_ptr(), &png, null()) == 0;
    GdipDisposeImage(bmp as *mut GpImage);
    ok
}

unsafe fn rueckgaengig(h: HWND, b: &mut Bild) {
    if b.formen.pop().is_some() {
        b.gespeichert = false;
        InvalidateRect(h, null(), 0);
    }
}

// laufende Form abschliessen (Maus losgelassen oder Fang verloren)
unsafe fn form_fertig(h: HWND, b: &mut Bild) {
    if let Some(mut f) = b.neu.take() {
        let ok = if f.art == STIFT {
            if f.p.len() == 1 {
                let (x, y) = f.p[0];
                f.p.push((x + 0.5, y)); // Klick = Punkt
            }
            true
        } else {
            let (a, z) = (f.p[0], f.p[f.p.len() - 1]);
            (a.0 - z.0).abs() >= 2.0 || (a.1 - z.1).abs() >= 2.0
        };
        if ok {
            b.formen.push(f);
            b.gespeichert = false;
        }
        InvalidateRect(h, null(), 0);
    }
}

pub unsafe extern "system" fn bild_proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if msg == WM_NCCREATE {
        let cs = lp as *const CREATESTRUCTW;
        SetWindowLongPtrW(h, GWLP_USERDATA, (*cs).lpCreateParams as isize);
        return DefWindowProcW(h, msg, wp, lp);
    }
    let b = match bild_von(h) {
        Some(b) => b,
        None => return DefWindowProcW(h, msg, wp, lp),
    };
    let px = (lp & 0xFFFF) as i16 as i32;
    let py = ((lp >> 16) & 0xFFFF) as i16 as i32;
    match msg {
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = zeroed();
            let dc = BeginPaint(h, &mut ps);
            // doppelt gepuffert gegen Flackern beim Ziehen der Fenstergroesse und beim Malen
            let mut rc: RECT = zeroed();
            GetClientRect(h, &mut rc);
            let mdc = CreateCompatibleDC(dc);
            let mbmp = CreateCompatibleBitmap(dc, rc.right.max(1), rc.bottom.max(1));
            let alt = SelectObject(mdc, mbmp);
            zeichne(h, mdc, b);
            BitBlt(dc, 0, 0, rc.right, rc.bottom, mdc, 0, 0, SRCCOPY);
            SelectObject(mdc, alt);
            DeleteObject(mbmp);
            DeleteDC(mdc);
            EndPaint(h, &ps);
            0
        }
        WM_LBUTTONDOWN => {
            if b.werkzeug >= 0 && treffer(h, px, py) < 0 {
                if let Some(p) = ins_bild(h, b, px, py, true) {
                    b.neu = Some(Form { art: b.werkzeug as u8, farbe: b.farbe, staerke: b.skala * DICKEN[b.dicke], p: vec![p] });
                    SetCapture(h);
                    InvalidateRect(h, null(), 0);
                }
            }
            0
        }
        WM_MOUSEMOVE => {
            if b.neu.is_some() {
                if let Some(p) = ins_bild(h, b, px, py, false) {
                    let f = b.neu.as_mut().unwrap();
                    if f.art == STIFT {
                        let l = f.p[f.p.len() - 1];
                        if (l.0 - p.0).abs() + (l.1 - p.1).abs() >= 1.0 {
                            f.p.push(p);
                        }
                    } else if f.p.len() == 1 {
                        f.p.push(p);
                    } else {
                        f.p[1] = p;
                    }
                    InvalidateRect(h, null(), 0);
                }
                return 0;
            }
            if !b.maus_drin {
                let mut tme: TRACKMOUSEEVENT = zeroed();
                tme.cbSize = size_of::<TRACKMOUSEEVENT>() as u32;
                tme.dwFlags = TME_LEAVE;
                tme.hwndTrack = h;
                TrackMouseEvent(&mut tme);
                b.maus_drin = true;
            }
            let t = treffer(h, px, py);
            if t != b.hover {
                b.hover = t;
                InvalidateRect(h, null(), 0);
            }
            0
        }
        windows_sys::Win32::UI::Controls::WM_MOUSELEAVE => {
            b.maus_drin = false;
            if b.hover != -1 {
                b.hover = -1;
                InvalidateRect(h, null(), 0);
            }
            0
        }
        WM_SETCURSOR => {
            let mut p: POINT = zeroed();
            GetCursorPos(&mut p);
            ScreenToClient(h, &mut p);
            if (lp & 0xFFFF) as u32 == HTCLIENT {
                if treffer(h, p.x, p.y) >= 0 {
                    SetCursor(LoadCursorW(null_mut(), IDC_HAND));
                    return 1;
                }
                if b.werkzeug >= 0 && ins_bild(h, b, p.x, p.y, true).is_some() {
                    SetCursor(LoadCursorW(null_mut(), IDC_CROSS));
                    return 1;
                }
            }
            DefWindowProcW(h, msg, wp, lp)
        }
        WM_LBUTTONUP => {
            if b.neu.is_some() {
                ReleaseCapture(); // WM_CAPTURECHANGED schliesst die Form ab
                form_fertig(h, b);
                return 0;
            }
            match treffer(h, px, py) {
                0 => kopieren(h, b),
                1 => speichern(h, b),
                2 => {
                    b.oben = !b.oben;
                    SetWindowPos(h, if b.oben { HWND_TOPMOST } else { HWND_NOTOPMOST }, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE);
                    InvalidateRect(h, null(), 0);
                }
                3 => einst::oeffnen(),
                t @ 4..=7 => {
                    let w = t - K_WERKZEUG as i32;
                    b.werkzeug = if b.werkzeug == w { -1 } else { w };
                    InvalidateRect(h, null(), 0);
                }
                t @ 8..=11 => {
                    b.farbe = (t - K_FARBE as i32) as usize;
                    InvalidateRect(h, null(), 0);
                }
                12 => {
                    b.dicke = (b.dicke + 1) % DICKEN.len();
                    einst::dicke_merken(b.dicke as u32);
                    InvalidateRect(h, null(), 0);
                }
                13 => rueckgaengig(h, b),
                t if t == K_X => {
                    b.auto_ende = 0;
                    b.auto_an = false; // auch beim Schliessen nicht mehr speichern
                    titel_setzen(h, b);
                    hinweis(h, b, H_ABBR_SPEICHERN, 2500);
                }
                t if t == K_X + 1 => {
                    b.zu_ende = 0;
                    titel_setzen(h, b);
                    hinweis(h, b, H_ABBR_ZU, 2500);
                }
                _ => {}
            }
            0
        }
        WM_CAPTURECHANGED => {
            form_fertig(h, b);
            0
        }
        WM_KEYDOWN => {
            let strg = GetKeyState(VK_CONTROL as i32) < 0;
            match wp as u16 {
                VK_ESCAPE => {
                    if b.neu.is_some() {
                        b.neu = None;
                        ReleaseCapture();
                        InvalidateRect(h, null(), 0);
                    } else {
                        DestroyWindow(h);
                    }
                }
                0x43 if strg => kopieren(h, b), // Strg+C
                0x53 if strg => speichern(h, b), // Strg+S
                0x5A if strg => rueckgaengig(h, b), // Strg+Z
                _ => {}
            }
            0
        }
        WM_TIMER => {
            if wp == T_AUTO {
                // nicht waehrend Speichern-Dialog oder Malen - eine Sekunde spaeter nochmal
                let jetzt = GetTickCount64();
                if !b.dialog && b.neu.is_none() {
                    if b.auto_ende != 0 && jetzt >= b.auto_ende {
                        auto_speichern(h, b);
                    }
                    if b.zu_ende != 0 && jetzt >= b.zu_ende && auto_schliessen(h, b) {
                        return 0; // Fenster ist zu
                    }
                }
                titel_setzen(h, b);
                if b.auto_ende == 0 && b.zu_ende == 0 {
                    KillTimer(h, T_AUTO);
                } else {
                    let mut rc: RECT = zeroed();
                    GetClientRect(h, &mut rc);
                    rc.top = rc.bottom - (LEISTE * skal(h)) as i32;
                    InvalidateRect(h, &rc, 0);
                }
                return 0;
            }
            KillTimer(h, T_HINWEIS);
            if !matches!(b.hinweis, H_FEHLER | H_AUTO_FEHLER | H_ZU_FEHLER) {
                b.hinweis = H_KEIN;
                InvalidateRect(h, null(), 0);
            }
            0
        }
        WM_GETMINMAXINFO => {
            let mm = lp as *mut MINMAXINFO;
            let s = skal(h);
            let mut r = RECT { left: 0, top: 0, right: (MIN_BREITE * s) as i32, bottom: ((LEISTE + 2.0 * RAND + 60.0) * s) as i32 };
            AdjustWindowRectEx(&mut r, WS_OVERLAPPEDWINDOW, 0, 0);
            (*mm).ptMinTrackSize.x = r.right - r.left;
            (*mm).ptMinTrackSize.y = r.bottom - r.top;
            0
        }
        WM_DPICHANGED => {
            let r = &*(lp as *const RECT);
            SetWindowPos(h, null_mut(), r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE);
            InvalidateRect(h, null(), 0);
            0
        }
        WM_SIZE => {
            InvalidateRect(h, null(), 0);
            DefWindowProcW(h, msg, wp, lp)
        }
        WM_NCDESTROY => {
            let p = GetWindowLongPtrW(h, GWLP_USERDATA) as *mut Bild;
            SetWindowLongPtrW(h, GWLP_USERDATA, 0);
            if !p.is_null() {
                drop(Box::from_raw(p));
            }
            DefWindowProcW(h, msg, wp, lp)
        }
        _ => DefWindowProcW(h, msg, wp, lp),
    }
}

// ---------- Einblendung in der Bildschirmmitte (ein-/ausblenden, klickt durch) ----------

struct Ein {
    zeile2: String,
    ok: bool,
    start: u64,
    icon: HICON,
}

static mut EIN_HWND: HWND = null_mut();
const EIN_REIN: u64 = 150; // ms einblenden
const EIN_STEHT: u64 = 900; // ms stehen
const EIN_RAUS: u64 = 400; // ms ausblenden
const EIN_ALPHA: f32 = 240.0;

/// Kurze Einblendung mittig im Arbeitsbereich: Icon + "Screenshot in der Zwischenablage" + Groesse
pub unsafe fn einblenden(w: i32, h: i32, ok: bool, arbeit: RECT, scale: f32) {
    let a = app();
    let alt = EIN_HWND;
    if !alt.is_null() {
        DestroyWindow(alt);
    }
    let ew = (390.0 * scale) as i32;
    let eh = (72.0 * scale) as i32;
    let x = arbeit.left + ((arbeit.right - arbeit.left) - ew) / 2;
    let y = arbeit.top + ((arbeit.bottom - arbeit.top) - eh) / 2;
    let e = Box::new(Ein {
        zeile2: if ok { format!("{} x {} Pixel", w, h) } else { "Im Fenster nochmal kopieren".to_string() },
        ok,
        start: windows_sys::Win32::System::SystemInformation::GetTickCount64(),
        icon: crate::icon_aus_ico((40.0 * scale) as i32),
    });
    let hwnd = CreateWindowExW(
        WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
        wide(KLASSE_EIN).as_ptr(),
        wide("EazyShot").as_ptr(),
        WS_POPUP,
        x, y, ew, eh,
        null_mut(), null_mut(), a.hinst,
        Box::into_raw(e) as *const core::ffi::c_void,
    );
    if hwnd.is_null() {
        return;
    }
    EIN_HWND = hwnd;
    let ecke = (18.0 * scale) as i32;
    SetWindowRgn(hwnd, CreateRoundRectRgn(0, 0, ew + 1, eh + 1, ecke, ecke), 0);
    SetLayeredWindowAttributes(hwnd, 0, 0, LWA_ALPHA);
    ShowWindow(hwnd, SW_SHOWNOACTIVATE);
    SetTimer(hwnd, 1, 15, None);
}

pub unsafe extern "system" fn ein_proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if msg == WM_NCCREATE {
        let cs = lp as *const CREATESTRUCTW;
        SetWindowLongPtrW(h, GWLP_USERDATA, (*cs).lpCreateParams as isize);
        return DefWindowProcW(h, msg, wp, lp);
    }
    let p = GetWindowLongPtrW(h, GWLP_USERDATA) as *mut Ein;
    if p.is_null() {
        return DefWindowProcW(h, msg, wp, lp);
    }
    let e = &mut *p;
    match msg {
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = zeroed();
            let dc = BeginPaint(h, &mut ps);
            let s = skal(h);
            let mut rc: RECT = zeroed();
            GetClientRect(h, &mut rc);
            let bg = CreateSolidBrush(rgb(0x2C, 0x2C, 0x2A));
            FillRect(dc, &rc, bg);
            DeleteObject(bg);
            let ig = (40.0 * s) as i32;
            let links = (16.0 * s) as i32;
            DrawIconEx(dc, links, (rc.bottom - ig) / 2, e.icon, ig, ig, 0, null_mut(), DI_NORMAL);
            SetBkMode(dc, TRANSPARENT as _);
            let tx = links * 2 + ig - (4.0 * s) as i32;
            let f1 = schrift((15.0 * s) as i32, true);
            let af = SelectObject(dc, f1);
            SetTextColor(dc, if e.ok { rgb(0xF1, 0xEF, 0xE8) } else { rgb(0xF7, 0xC1, 0xC1) });
            let z1 = if e.ok { "Screenshot in der Zwischenablage" } else { "Zwischenablage war gesperrt" };
            let mut r1 = RECT { left: tx, top: (14.0 * s) as i32, right: rc.right - links, bottom: rc.bottom / 2 + (2.0 * s) as i32 };
            DrawTextW(dc, wide(z1).as_ptr(), -1, &mut r1, DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS);
            let f2 = schrift((12.0 * s) as i32, false);
            SelectObject(dc, f2);
            SetTextColor(dc, rgb(0xB4, 0xB2, 0xA9));
            let mut r2 = RECT { left: tx, top: rc.bottom / 2 + (3.0 * s) as i32, right: rc.right - links, bottom: rc.bottom };
            DrawTextW(dc, wide(&e.zeile2).as_ptr(), -1, &mut r2, DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS);
            SelectObject(dc, af);
            DeleteObject(f1);
            DeleteObject(f2);
            EndPaint(h, &ps);
            0
        }
        WM_TIMER => {
            let t = windows_sys::Win32::System::SystemInformation::GetTickCount64().saturating_sub(e.start);
            let alpha = if t < EIN_REIN {
                EIN_ALPHA * t as f32 / EIN_REIN as f32
            } else if t < EIN_REIN + EIN_STEHT {
                EIN_ALPHA
            } else if t < EIN_REIN + EIN_STEHT + EIN_RAUS {
                EIN_ALPHA * (1.0 - (t - EIN_REIN - EIN_STEHT) as f32 / EIN_RAUS as f32)
            } else {
                DestroyWindow(h);
                return 0;
            };
            SetLayeredWindowAttributes(h, 0, alpha as u8, LWA_ALPHA);
            0
        }
        WM_NCHITTEST => HTTRANSPARENT as isize,
        WM_DESTROY => {
            if EIN_HWND == h {
                EIN_HWND = null_mut();
            }
            0
        }
        WM_NCDESTROY => {
            SetWindowLongPtrW(h, GWLP_USERDATA, 0);
            let e = Box::from_raw(p);
            DestroyIcon(e.icon);
            DefWindowProcW(h, msg, wp, lp)
        }
        _ => DefWindowProcW(h, msg, wp, lp),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // PNG ueber GDI+ schreiben: Datei entsteht im Temp-Ordner, beginnt mit der PNG-Signatur, wird wieder geloescht
    #[test]
    fn png_speichern() {
        let pix = vec![200u8; 3 * 2 * 4];
        let pfad = std::env::temp_dir().join("eazyshot_pruefung.png");
        let p = pfad.to_string_lossy().to_string();
        assert!(unsafe { png_schreiben(&p, &pix, 3, 2) });
        let d = std::fs::read(&pfad).unwrap();
        let _ = std::fs::remove_file(&pfad);
        assert_eq!(&d[..8], &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]);
        println!("OK PNG {} Bytes", d.len());
    }

    // Markierungen ins Bild rechnen: Rahmen rot, Inneres unveraendert, X in der Mitte blau, Original bleibt
    #[test]
    fn markierungen_zusammenrechnen() {
        let (w, h) = (60i32, 40i32);
        let weiss = vec![255u8; (w * h * 4) as usize];
        let px = |v: &Vec<u8>, x: i32, y: i32| {
            let i = ((y * w + x) * 4) as usize;
            (v[i + 2], v[i + 1], v[i], v[i + 3]) // R, G, B, A
        };
        assert_eq!(zusammenrechnen(&weiss, w, h, &[]), weiss);
        let formen = vec![
            Form { art: RECHTECK, farbe: 0, staerke: 3.0, p: vec![(5.0, 5.0), (30.0, 30.0)] },
            Form { art: KREUZ, farbe: 2, staerke: 3.0, p: vec![(35.0, 5.0), (55.0, 35.0)] },
        ];
        let neu = zusammenrechnen(&weiss, w, h, &formen);
        assert_eq!(weiss[0], 255, "Original unveraendert");
        let rand = px(&neu, 5, 17);
        assert!(rand.0 > 200 && rand.1 < 120 && rand.2 < 120, "Rahmen rot: {:?}", rand);
        assert_eq!(px(&neu, 17, 17), (255, 255, 255, 255), "Inneres weiss");
        let mitte = px(&neu, 45, 20);
        assert!(mitte.2 > 180 && mitte.0 < 120, "X-Mitte blau: {:?}", mitte);
        assert_eq!(px(&neu, 58, 2), (255, 255, 255, 255), "ausserhalb weiss");
        assert!(neu.iter().skip(3).step_by(4).all(|&a| a == 255), "Alpha 255");
        println!("OK Rand {:?}, X-Mitte {:?}", rand, mitte);
    }
}
