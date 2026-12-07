// bild.rs - eigenes Fenster je Screenshot: oben das Bild, unten eine schmale Leiste.
// Breites Fenster: alles in einer Zeile - links Stift, Rechteck, Kreis, Text, X, Farben (+ eigene), Strichstaerke,
// Rueckgaengig, Mitte Hinweis / Restzeiten; rechts Kopieren, Schnellspeichern, Speichern, Pin, Zahnrad.
// Schmales Fenster (Variante B): links Stift, Rechteck, Kreis, Text, aktuelle Farbe, "..." (kleines Menue mit X,
// Farben, eigener Farbe, Strichstaerke/Schriftgroesse, Rueckgaengig, Pin, Restzeiten); rechts Kopieren,
// Schnellspeichern, Speichern, Zahnrad. Dazu die Einblendung in der Bildschirmmitte.
// Strg+C = kopieren, Strg+S = speichern unter, Strg+Umschalt+S = schnell speichern, Strg+Z = rueckgaengig, Esc = schliessen.
// Markierungen (auch Text) liegen in Bildkoordinaten; Kopieren/Speichern/Autospeichern rechnen sie ins Bild.

use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::Graphics::GdiPlus::*;
use windows_sys::Win32::System::SystemInformation::{GetLocalTime, GetTickCount64};
use windows_sys::Win32::UI::Controls::Dialogs::*;
use windows_sys::Win32::UI::HiDpi::GetDpiForWindow;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use crate::{app, einst, in_zwischenablage, rgb, schrift, wide};

pub const KLASSE: &str = "EazyShotBild";
pub const KLASSE_EIN: &str = "EazyShotEinblendung";
pub const KLASSE_MENUE: &str = "EazyShotMenue";
const LEISTE: f32 = 36.0; // Hoehe der Leiste unten (bei 100 %)
const RAND: f32 = 8.0; // Abstand Bild zum Fensterrand
const MIN_BREITE: f32 = 332.0; // Client-Breite der schmalen Leiste (Variante B)
const MITTE_BREIT: f32 = 210.0; // so viel Platz braucht die Mitte, damit alles in eine Zeile kommt (2 Restzeiten)
const KNOPF_B: f32 = 30.0;
const KNOPF_H: f32 = 26.0;
const PUNKT_B: f32 = 20.0; // Platz je Farbpunkt
const MENUE_B: f32 = 210.0; // Breite des "..."-Menues
// Strichstaerken bei 100 % (Knopf in der Leiste wechselt reihum), Standard Index 1 = 3 px
pub const DICKEN: [f32; 4] = [2.0, 3.0, 5.0, 8.0];
const DICKE_NAMEN: [&str; 4] = ["d\u{fc}nn", "mittel", "dick", "sehr dick"];
// Schriftgroessen Text bei 100 % (gleicher Knopf wechselt reihum, Mausrad in 2er-Schritten 8..120)
pub const TEXTGR: [u32; 4] = [14, 20, 28, 40];

// Symbole aus der Windows-Schrift "Segoe MDL2 Assets" (Windows 10 und 11)
const SYM_KOPIEREN: &str = "\u{E8C8}";
const SYM_SCHNELL: &str = "\u{E945}"; // LightningBolt
const SYM_SPEICHERN: &str = "\u{E74E}";
const SYM_PIN: &str = "\u{E840}"; // Pinned
const SYM_PIN_AN: &str = "\u{E842}"; // PinnedFill
const SYM_HAKEN: &str = "\u{E73E}";
const SYM_ZAHNRAD: &str = "\u{E713}";
const SYM_RUECK: &str = "\u{E7A7}";
const SYM_MEHR: &str = "\u{E712}";
const SYM_PLUS: &str = "\u{E710}";
// je Werkzeug-Art: Stift, Rechteck, Kreis, X, Text
const SYM_WERKZEUG: [&str; 5] = ["\u{E70F}", "\u{E739}", "\u{EA3A}", "\u{E711}", "\u{E8D2}"];

// Knopf-Nummern
const K_KOPIEREN: usize = 0;
const K_SCHNELL: usize = 1;
const K_SPEICHERN: usize = 2;
const K_PIN: usize = 3;
const K_EINST: usize = 4;
const K_WERKZEUG: usize = 5; // 5..=9 = K_WERKZEUG + Art
const K_FARBE: usize = 10; // 10..=13 feste Farben, 14 = eigene
const K_PLUS: usize = 15;
const K_DICKE: usize = 16;
const K_RUECK: usize = 17;
const K_MEHR: usize = 18;
const K_AKT: usize = 19; // aktuelle Farbe (schmale Leiste)
const ANZ: usize = 20;
const K_X: i32 = ANZ as i32; // Restzeit-x: K_X + 0 Speichern, K_X + 1 Schliessen
const TIPPS: [&str; ANZ] = [
    "Kopieren (Strg+C)",
    "Schnell speichern in den Ordner (Strg+Umschalt+S)",
    "Speichern unter: PNG oder JPG (Strg+S)",
    "Immer oben",
    "Einstellungen",
    "Stift",
    "Rechteck",
    "Kreis",
    "Durchstreichen (X)",
    "Text: ins Bild klicken und tippen",
    "Rot",
    "Orange",
    "Blau",
    "Gr\u{fc}n",
    "Eigene Farbe",
    "Eigene Farbe w\u{e4}hlen...",
    "Strichst\u{e4}rke",
    "R\u{fc}ckg\u{e4}ngig (Strg+Z)",
    "Mehr: X, Farben, Strichst\u{e4}rke, R\u{fc}ckg\u{e4}ngig, Pin",
    "Farbe w\u{e4}hlen",
];

pub const FARBEN: [(u32, u32, u32); 4] = [(0xE2, 0x4B, 0x4A), (0xEF, 0x9F, 0x27), (0x37, 0x8A, 0xDD), (0x1D, 0x9E, 0x75)];

// Werkzeuge / Formen
pub const STIFT: u8 = 0;
pub const RECHTECK: u8 = 1;
pub const KREIS: u8 = 2;
pub const KREUZ: u8 = 3;
pub const TEXT: u8 = 4;
const REIHE_BREIT: [u8; 5] = [STIFT, RECHTECK, KREIS, TEXT, KREUZ];

// Hinweis-Zustand (Haken auf dem Knopf, Text in der Mitte)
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
const H_SCHNELL_OK: u8 = 12;
const H_SCHNELL_FEHLER: u8 = 13;

// Timer: 1 = Hinweis zuruecksetzen, 2 = Autospeichern (Sekundentakt)
const T_HINWEIS: usize = 1;
const T_AUTO: usize = 2;

/// eine Markierung in Bildkoordinaten (Pixel des Screenshots)
#[derive(Clone)]
pub struct Form {
    pub art: u8,
    pub farbe: (u32, u32, u32),
    pub staerke: f32, // Strichstaerke; bei Text die Schriftgroesse in Pixel
    pub p: Vec<(f32, f32)>, // Stift: alle Punkte; Text: oben links; sonst Start + Ende
    pub text: String,
}

struct Bild {
    w: i32,
    h: i32,
    pix: Vec<u8>, // BGRA, oben zuerst, ohne Markierungen
    oben: bool,
    hinweis: u8,
    hover: i32, // Knopf unter der Maus, -1 = keiner
    maus_drin: bool,
    werkzeug: i32, // -1 = keins
    farbe: usize, // 0..3 feste Farben, 4 = eigene
    eigene: Option<(u32, u32, u32)>,
    skala: f32, // DPI-Faktor bei der Aufnahme
    dicke: usize, // Index in DICKEN
    text_gr: u32, // Schriftgroesse bei 100 %
    uhr: String, // Uhrzeit der Aufnahme
    titel: String, // Fenstertitel ohne Restzeit
    titel_jetzt: String, // zuletzt gesetzter Titel (mit Restzeit)
    formen: Vec<Form>,
    neu: Option<Form>, // gerade gezogene Form oder Text beim Tippen
    tippt: bool, // neu ist ein Text, der gerade getippt wird
    hoch: u16, // erste Haelfte eines UTF-16-Paars (WM_CHAR)
    gespeichert: bool, // aktueller Stand liegt schon als Datei vor
    auto_ende: u64,    // GetTickCount64-Zeitpunkt fuers Autospeichern, 0 = aus
    auto_an: bool,     // Autospeichern eingestellt (Schliessen dann nur, wenn gespeichert)
    zu_ende: u64,      // GetTickCount64-Zeitpunkt fuers automatische Schliessen, 0 = aus
    vorschau: bool,
    dialog: bool, // Speichern- oder Farbdialog offen
    menue: HWND,  // offenes "..."-Menue
    menue_hover: i32,
    gerade_zu: bool, // Menue wurde mit diesem Klick geschlossen (nicht gleich wieder oeffnen)
}

static mut LETZTER_ORDNER: Option<String> = None;
static mut GDIP_TOKEN: usize = 0;
static mut EIGENE_LISTE: [u32; 16] = [0x00FF_FFFF; 16];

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

fn farbe_aus(c: u32) -> (u32, u32, u32) {
    ((c >> 16) & 0xFF, (c >> 8) & 0xFF, c & 0xFF)
}

fn farbwert(b: &Bild) -> (u32, u32, u32) {
    if b.farbe < 4 { FARBEN[b.farbe] } else { b.eigene.unwrap_or(FARBEN[0]) }
}

fn textmodus(b: &Bild) -> bool {
    b.tippt || b.werkzeug == TEXT as i32
}

fn zieht(b: &Bild) -> bool {
    b.neu.is_some() && !b.tippt
}

/// Oeffnet ein neues Bildfenster. sx/sy = Bildschirmposition der Auswahl (oben links). Gibt das Fenster zurueck.
pub unsafe fn oeffnen(pix: Vec<u8>, w: i32, h: i32, sx: i32, sy: i32, arbeit: RECT, scale: f32, kopiert: bool) -> HWND {
    let a = app();
    let e = einst::holen();
    let (uhr, _) = zeitstempel();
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
        eigene: e.eigene.map(farbe_aus),
        skala: scale,
        dicke: (e.dicke as usize).min(3),
        text_gr: e.textgr,
        uhr: uhr.clone(),
        titel: String::new(),
        titel_jetzt: String::new(),
        formen: Vec::new(),
        neu: None,
        tippt: false,
        hoch: 0,
        gespeichert: false,
        auto_ende: if e.auto_an { GetTickCount64() + e.auto_min as u64 * 60_000 } else { 0 },
        auto_an: e.auto_an,
        zu_ende: if e.auto_zu { GetTickCount64() + e.zu_min as u64 * 60_000 } else { 0 },
        vorschau: false,
        dialog: false,
        menue: null_mut(),
        menue_hover: -1,
        gerade_zu: false,
    });
    let leiste = (LEISTE * scale) as i32;
    let rand = (RAND * scale) as i32;
    let stil = WS_OVERLAPPEDWINDOW;
    // Client-Groesse: Bild 1:1, mindestens die schmale Leiste, hoechstens 90 % des Arbeitsbereichs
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

/// fuer --vorschau: Beispiel-Markierungen (mit Text), Werkzeug aktiv, Restzeit sichtbar, speichert nie automatisch.
/// echt = true (--vorschau-speichern): Autospeichern laeuft wie bei einer echten Aufnahme nach den Einstellungen.
/// breit = Werkzeug Text aktiv (Knopf zeigt die Schriftgroesse), sonst Rechteck.
pub unsafe fn als_vorschau(h: HWND, echt: bool, breit: bool) {
    if let Some(b) = bild_von(h) {
        let st = b.skala * DICKEN[b.dicke];
        let (w, hh) = (b.w as f32, b.h as f32);
        let f = |art, farbe: usize, p: Vec<(f32, f32)>| Form { art, farbe: FARBEN[farbe], staerke: st, p, text: String::new() };
        b.formen.push(f(RECHTECK, 0, vec![(w * 0.06, hh * 0.10), (w * 0.42, hh * 0.45)]));
        b.formen.push(f(KREIS, 1, vec![(w * 0.52, hh * 0.12), (w * 0.92, hh * 0.55)]));
        b.formen.push(f(KREUZ, 2, vec![(w * 0.10, hh * 0.60), (w * 0.30, hh * 0.90)]));
        let welle: Vec<(f32, f32)> = (0..=60).map(|i| {
            let t = i as f32 / 60.0;
            (w * (0.42 + 0.50 * t), hh * (0.80 + 0.08 * (t * 12.0).sin()))
        }).collect();
        b.formen.push(f(STIFT, 3, welle));
        b.formen.push(Form {
            art: TEXT,
            farbe: (0xFF, 0xFF, 0xFF),
            staerke: b.skala * b.text_gr as f32,
            p: vec![(w * 0.36, hh * 0.56)],
            text: "Text-Markierung".to_string(),
        });
        b.werkzeug = if breit { TEXT as i32 } else { RECHTECK as i32 };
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

/// fuer --menue: "..."-Menue sofort aufklappen (Foto der Vorschau)
pub unsafe fn menue_zeigen(h: HWND) {
    if let Some(b) = bild_von(h) {
        menue_auf(h, b);
    }
}

fn bild_von(h: HWND) -> Option<&'static mut Bild> {
    let p = unsafe { GetWindowLongPtrW(h, GWLP_USERDATA) } as *mut Bild;
    if p.is_null() { None } else { Some(unsafe { &mut *p }) }
}

// ---------- Aufteilung der Leiste ----------

struct Lage {
    r: [Option<RECT>; ANZ],
    breit: bool,
    mitte: RECT, // Platz fuer Hinweis / Restzeiten
}

fn farb_anzahl(b: &Bild) -> usize {
    if b.eigene.is_some() { 5 } else { 4 }
}

// breit: alles in einer Zeile; reicht der Platz in der Mitte nicht, schmale Leiste (Variante B)
fn lage(s: f32, rc: &RECT, b: &Bild) -> Lage {
    let z = |v: f32| (v * s) as i32;
    let (bw, bh, pb) = (z(KNOPF_B), z(KNOPF_H), z(PUNKT_B));
    let leiste = z(LEISTE);
    let y = rc.bottom - leiste + (leiste - bh) / 2;
    let kn = |x: i32, w: i32| Some(RECT { left: x, top: y, right: x + w, bottom: y + bh });
    let mut r: [Option<RECT>; ANZ] = [None; ANZ];
    let mut x = z(RAND);
    for art in REIHE_BREIT {
        r[K_WERKZEUG + art as usize] = kn(x, bw);
        x += bw + z(2.0);
    }
    x += z(6.0);
    for i in 0..farb_anzahl(b) {
        r[K_FARBE + i] = kn(x, pb);
        x += pb;
    }
    r[K_PLUS] = kn(x, pb);
    x += pb + z(6.0);
    r[K_DICKE] = kn(x, bw);
    x += bw + z(2.0);
    r[K_RUECK] = kn(x, bw);
    x += bw;
    let abst = z(4.0);
    let rechts = rc.right - z(8.0) - 5 * bw - 4 * abst;
    let mut xr = rechts;
    for i in [K_KOPIEREN, K_SCHNELL, K_SPEICHERN, K_PIN, K_EINST] {
        r[i] = kn(xr, bw);
        xr += bw + abst;
    }
    let mitte = RECT { left: x + z(10.0), top: rc.bottom - leiste, right: rechts - z(6.0), bottom: rc.bottom };
    if mitte.right - mitte.left >= z(MITTE_BREIT) {
        return Lage { r, breit: true, mitte };
    }
    // schmal: Stift, Rechteck, Kreis, Text, aktuelle Farbe, "..." | Kopieren, Schnell, Speichern, Zahnrad
    let mut r: [Option<RECT>; ANZ] = [None; ANZ];
    let mut x = z(RAND);
    for art in [STIFT, RECHTECK, KREIS, TEXT] {
        r[K_WERKZEUG + art as usize] = kn(x, bw);
        x += bw + z(2.0);
    }
    x += z(2.0);
    r[K_AKT] = kn(x, pb);
    x += pb + z(2.0);
    r[K_MEHR] = kn(x, bw);
    x += bw;
    let abst = z(2.0);
    let rechts = rc.right - z(8.0) - 4 * bw - 3 * abst;
    let mut xr = rechts;
    for i in [K_KOPIEREN, K_SCHNELL, K_SPEICHERN, K_EINST] {
        r[i] = kn(xr, bw);
        xr += bw + abst;
    }
    let mitte = RECT { left: x + z(8.0), top: rc.bottom - leiste, right: rechts - z(6.0), bottom: rc.bottom };
    Lage { r, breit: false, mitte }
}

// Restzeiten in der breiten Leiste: je laufendem Ablauf (0 = Speichern, 1 = Schliessen) Text + kleines x
fn zeit_knoepfe(s: f32, mitte: &RECT, b: &Bild) -> Vec<(usize, RECT, RECT)> {
    let mut x = mitte.left;
    let xb = (16.0 * s) as i32;
    let tw = (80.0 * s) as i32;
    let ym = (mitte.top + mitte.bottom) / 2;
    let mut v = Vec::new();
    for (art, ende) in [(0usize, b.auto_ende), (1, b.zu_ende)] {
        if ende != 0 {
            v.push((art, RECT { left: x, top: mitte.top, right: x + tw, bottom: mitte.bottom }, RECT { left: x + tw, top: ym - xb / 2, right: x + tw + xb, bottom: ym + xb / 2 }));
            x += tw + xb + (8.0 * s) as i32;
        }
    }
    v
}

fn drin(r: &RECT, x: i32, y: i32) -> bool {
    x >= r.left && x < r.right && y >= r.top && y < r.bottom
}

fn treffer(h: HWND, b: &Bild, x: i32, y: i32) -> i32 {
    let mut rc: RECT = unsafe { zeroed() };
    unsafe { GetClientRect(h, &mut rc) };
    let s = skal(h);
    let l = lage(s, &rc, b);
    for (i, r) in l.r.iter().enumerate() {
        if let Some(r) = r {
            if drin(r, x, y) {
                return i as i32;
            }
        }
    }
    if l.breit {
        for (art, _, xr) in zeit_knoepfe(s, &l.mitte, b) {
            if drin(&xr, x, y) {
                return K_X + art as i32;
            }
        }
    }
    -1
}

// "..."-Menue: Zeile 1 X, Strichstaerke, Rueckgaengig, Pin; Zeile 2 Farben + "+"; dann Restzeiten; unten Erklaerung
struct MLage {
    w: i32,
    h: i32,
    r: [Option<RECT>; ANZ],
    zeiten: Vec<(usize, RECT, RECT)>,
    tipp: RECT,
}

fn menue_lage(s: f32, b: &Bild) -> MLage {
    let z = |v: f32| (v * s) as i32;
    let (bw, bh, pb) = (z(KNOPF_B), z(KNOPF_H), z(PUNKT_B));
    let pad = z(8.0);
    let w = z(MENUE_B);
    let mut r: [Option<RECT>; ANZ] = [None; ANZ];
    let mut y = pad;
    let mut x = pad;
    for i in [K_WERKZEUG + KREUZ as usize, K_DICKE, K_RUECK, K_PIN] {
        r[i] = Some(RECT { left: x, top: y, right: x + bw, bottom: y + bh });
        x += bw + z(4.0);
    }
    y += bh + z(4.0);
    let mut x = pad;
    for i in 0..farb_anzahl(b) {
        r[K_FARBE + i] = Some(RECT { left: x, top: y, right: x + pb, bottom: y + bh });
        x += pb + z(2.0);
    }
    r[K_PLUS] = Some(RECT { left: x, top: y, right: x + pb, bottom: y + bh });
    y += bh + z(6.0);
    let mut zeiten = Vec::new();
    for (art, ende) in [(0usize, b.auto_ende), (1, b.zu_ende)] {
        if ende != 0 {
            let zh = z(22.0);
            let xb = z(16.0);
            let tr = RECT { left: pad + z(4.0), top: y, right: pad + z(110.0), bottom: y + zh };
            let xr = RECT { left: tr.right + z(4.0), top: y + (zh - xb) / 2, right: tr.right + z(4.0) + xb, bottom: y + (zh + xb) / 2 };
            zeiten.push((art, tr, xr));
            y += zh;
        }
    }
    let tipp = RECT { left: pad + z(4.0), top: y, right: w - pad, bottom: y + z(20.0) };
    y += z(20.0) + pad / 2;
    MLage { w, h: y, r, zeiten, tipp }
}

fn menue_treffer(s: f32, b: &Bild, x: i32, y: i32) -> i32 {
    let ml = menue_lage(s, b);
    for (i, r) in ml.r.iter().enumerate() {
        if let Some(r) = r {
            if drin(r, x, y) {
                return i as i32;
            }
        }
    }
    for (art, _, xr) in ml.zeiten {
        if drin(&xr, x, y) {
            return K_X + art as i32;
        }
    }
    -1
}

// Fenstertitel: "EazyShot - B x H - Uhrzeit [- gespeichert: Pfad] - speichert in 4:12" (nur setzen, wenn er sich aendert)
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

unsafe fn gespeichert_titel(h: HWND, b: &mut Bild, pfad: &str) {
    b.gespeichert = true;
    b.titel = format!("EazyShot - {} x {} - {} - gespeichert: {}", b.w, b.h, b.uhr, pfad);
    titel_setzen(h, b);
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

/// Text (Segoe UI fett) an f.p[0]; tippen = mit Schreibmarke "|" und gestricheltem Rahmen
unsafe fn text_malen(g: *mut GpGraphics, f: &Form, ox: f32, oy: f32, fak: f32, tippen: bool) {
    if f.p.is_empty() {
        return;
    }
    let mut fam: *mut GpFontFamily = null_mut();
    if GdipCreateFontFamilyFromName(wide("Segoe UI").as_ptr(), null_mut(), &mut fam) != 0 || fam.is_null() {
        return;
    }
    let mut font: *mut GpFont = null_mut();
    if GdipCreateFont(fam, (f.staerke * fak).max(4.0), FontStyleBold, UnitPixel, &mut font) == 0 && !font.is_null() {
        let mut pin: *mut GpSolidFill = null_mut();
        GdipCreateSolidFill(argb(f.farbe), &mut pin);
        let t = if tippen { format!("{}|", f.text) } else { f.text.clone() };
        let tw: Vec<u16> = t.encode_utf16().collect();
        let lr = RectF { X: ox + f.p[0].0 * fak, Y: oy + f.p[0].1 * fak, Width: 0.0, Height: 0.0 };
        GdipSetTextRenderingHint(g, TextRenderingHintAntiAlias);
        GdipDrawString(g, tw.as_ptr(), tw.len() as i32, font, &lr, null(), pin as *mut GpBrush);
        if tippen {
            let mut bb: RectF = zeroed();
            GdipMeasureString(g, tw.as_ptr(), tw.len() as i32, font, &lr, null(), &mut bb, null_mut(), null_mut());
            let mut pen: *mut GpPen = null_mut();
            GdipCreatePen1(0xFF88_8780, 1.0, UnitPixel, &mut pen);
            GdipSetPenDashStyle(pen, DashStyleDash);
            GdipDrawRectangle(g, pen, bb.X - 2.0, bb.Y - 1.0, bb.Width + 4.0, bb.Height + 2.0);
            GdipDeletePen(pen);
        }
        GdipDeleteBrush(pin as *mut GpBrush);
        GdipDeleteFont(font);
    }
    GdipDeleteFontFamily(fam);
}

/// zeichnet Formen (Bildkoordinaten) mit Versatz ox/oy und Faktor fak
unsafe fn formen_malen<'a>(g: *mut GpGraphics, formen: impl Iterator<Item = &'a Form>, ox: f32, oy: f32, fak: f32) {
    for f in formen {
        if f.art == TEXT {
            text_malen(g, f, ox, oy, fak, false);
            continue;
        }
        let mut pen: *mut GpPen = null_mut();
        if GdipCreatePen1(argb(f.farbe), (f.staerke * fak).max(1.0), UnitPixel, &mut pen) != 0 {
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

// ein Knopf (Symbol, flach; Flaeche bei Maus darueber, aktiv, Haken oder Fehler). Farbpunkte malt GDI+.
unsafe fn knopf_zeichnen(dc: HDC, s: f32, b: &Bild, i: usize, r: &RECT, hover: i32, sym: HFONT) {
    if (K_FARBE..K_FARBE + 5).contains(&i) || i == K_AKT {
        return;
    }
    let wz = (K_WERKZEUG..K_WERKZEUG + 5).contains(&i);
    let aktiv = (i == K_PIN && b.oben) || (wz && b.werkzeug == (i - K_WERKZEUG) as i32) || (i == K_MEHR && !b.menue.is_null());
    let haken = (i == K_KOPIEREN && b.hinweis == H_KOPIERT)
        || (i == K_SPEICHERN && b.hinweis == H_GESPEICHERT)
        || (i == K_SCHNELL && matches!(b.hinweis, H_SCHNELL_OK | H_AUTO_OK));
    let fehler = (i == K_KOPIEREN && b.hinweis == H_FEHLER) || (i == K_SCHNELL && matches!(b.hinweis, H_AUTO_FEHLER | H_SCHNELL_FEHLER | H_ZU_FEHLER));
    let leer = i == K_RUECK && b.formen.is_empty();
    let (fuell, rahmen, farbe) = if fehler {
        (Some(rgb(0xFC, 0xEB, 0xEB)), Some(rgb(0xE2, 0x4B, 0x4A)), rgb(0xA3, 0x2D, 0x2D))
    } else if haken {
        (Some(rgb(0xEA, 0xF3, 0xDE)), Some(rgb(0x97, 0xC4, 0x59)), rgb(0x3B, 0x6D, 0x11))
    } else if aktiv {
        (Some(rgb(0xEE, 0xED, 0xFE)), Some(rgb(0x7F, 0x77, 0xDD)), rgb(0x3C, 0x34, 0x89))
    } else if leer {
        (None, None, rgb(0xB4, 0xB2, 0xA9))
    } else if hover == i as i32 {
        (Some(rgb(0xE4, 0xE2, 0xDC)), None, rgb(0x2C, 0x2C, 0x2A))
    } else {
        (None, None, rgb(0x44, 0x44, 0x41))
    };
    if let Some(f) = fuell {
        knopf_flaeche(dc, r, f, rahmen, s);
    }
    SetTextColor(dc, farbe);
    let mut tr = *r;
    if i == K_DICKE {
        // Strichstaerke = Linie (GDI+); bei Text "A" + Schriftgroesse
        if textmodus(b) {
            let f = schrift((11.0 * s) as i32, true);
            let af = SelectObject(dc, f);
            DrawTextW(dc, wide(&format!("A{}", b.text_gr)).as_ptr(), -1, &mut tr, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
            SelectObject(dc, af);
            DeleteObject(f);
        }
        return;
    }
    let zeichen = if haken {
        SYM_HAKEN
    } else {
        match i {
            K_KOPIEREN => SYM_KOPIEREN,
            K_SCHNELL => SYM_SCHNELL,
            K_SPEICHERN => SYM_SPEICHERN,
            K_PIN => if b.oben { SYM_PIN_AN } else { SYM_PIN },
            K_EINST => SYM_ZAHNRAD,
            K_RUECK => SYM_RUECK,
            K_PLUS => SYM_PLUS,
            K_MEHR => SYM_MEHR,
            _ => SYM_WERKZEUG[i - K_WERKZEUG],
        }
    };
    let af = SelectObject(dc, sym);
    DrawTextW(dc, wide(zeichen).as_ptr(), -1, &mut tr, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
    SelectObject(dc, af);
}

unsafe fn punkt(g: *mut GpGraphics, s: f32, r: &RECT, c: (u32, u32, u32), ring: Option<u32>) {
    let (cx, cy) = ((r.left + r.right) as f32 / 2.0, (r.top + r.bottom) as f32 / 2.0);
    let mut pin: *mut GpSolidFill = null_mut();
    GdipCreateSolidFill(argb(c), &mut pin);
    let d = 12.0 * s;
    GdipFillEllipse(g, pin as *mut GpBrush, cx - d / 2.0, cy - d / 2.0, d, d);
    GdipDeleteBrush(pin as *mut GpBrush);
    if let Some(rc) = ring {
        let mut pen: *mut GpPen = null_mut();
        GdipCreatePen1(rc, 1.6 * s, UnitPixel, &mut pen);
        let d2 = 18.0 * s;
        GdipDrawEllipse(g, pen, cx - d2 / 2.0, cy - d2 / 2.0, d2, d2);
        GdipDeletePen(pen);
    }
}

// GDI+-Teile der Knoepfe: Farbpunkte, aktuelle Farbe, Strichstaerke-Linie
unsafe fn punkte_zeichnen(g: *mut GpGraphics, s: f32, b: &Bild, r: &[Option<RECT>; ANZ], hover: i32) {
    for i in 0..5 {
        if let Some(rr) = r[K_FARBE + i] {
            let c = if i < 4 { FARBEN[i] } else { b.eigene.unwrap_or(FARBEN[0]) };
            let ring = if i == b.farbe { Some(argb(c)) } else if hover == (K_FARBE + i) as i32 { Some(0xFFB4_B2A9) } else { None };
            punkt(g, s, &rr, c, ring);
        }
    }
    if let Some(rr) = r[K_AKT] {
        let c = farbwert(b);
        punkt(g, s, &rr, c, Some(if hover == K_AKT as i32 { 0xFFB4_B2A9 } else { argb(c) }));
    }
    if let Some(rr) = r[K_DICKE] {
        if !textmodus(b) {
            let (cx, cy) = ((rr.left + rr.right) as f32 / 2.0, (rr.top + rr.bottom) as f32 / 2.0);
            let mut pen: *mut GpPen = null_mut();
            GdipCreatePen1(argb(farbwert(b)), DICKEN[b.dicke] * s, UnitPixel, &mut pen);
            GdipSetPenStartCap(pen, LineCapRound);
            GdipSetPenEndCap(pen, LineCapRound);
            let l = 7.0 * s;
            GdipDrawLine(g, pen, cx - l, cy, cx + l, cy);
            GdipDeletePen(pen);
        }
    }
}

// Erklaerung zu einem Knopf (Maus darueber)
fn hover_tipp(b: &Bild, hover: i32) -> String {
    if hover == K_X {
        "Automatisch speichern abbrechen".to_string()
    } else if hover == K_X + 1 {
        "Automatisch schlie\u{df}en abbrechen".to_string()
    } else if hover == K_DICKE as i32 {
        if textmodus(b) {
            format!("Schriftgr\u{f6}\u{df}e {} (Klick, Mausrad)", b.text_gr)
        } else {
            format!("Strichst\u{e4}rke: {} (Klick = wechseln)", DICKE_NAMEN[b.dicke])
        }
    } else if hover >= 0 && (hover as usize) < ANZ {
        TIPPS[hover as usize].to_string()
    } else {
        String::new()
    }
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

    let l = lage(s, &rc, b);
    let sym = symbolschrift((15.0 * s) as i32);
    SetBkMode(dc, TRANSPARENT as _);
    for i in 0..ANZ {
        if let Some(r) = l.r[i] {
            knopf_zeichnen(dc, s, b, i, &r, b.hover, sym);
        }
    }
    DeleteObject(sym);
    // feine Trennlinien zwischen Werkzeugen / Farben / Strichstaerke
    let k = &l.r;
    let mitte_x = |a: Option<RECT>, z: Option<RECT>| match (a, z) {
        (Some(a), Some(z)) => Some((a.right + z.left) / 2),
        _ => None,
    };
    let trenn = if l.breit {
        vec![mitte_x(k[K_WERKZEUG + KREUZ as usize], k[K_FARBE]), mitte_x(k[K_PLUS], k[K_DICKE])]
    } else {
        vec![mitte_x(k[K_WERKZEUG + TEXT as usize], k[K_AKT])]
    };
    let linie = CreatePen(PS_SOLID, 1, rgb(0xD3, 0xD1, 0xC7));
    let al = SelectObject(dc, linie);
    let ky = k[K_KOPIEREN].unwrap_or(rc);
    for x in trenn.into_iter().flatten() {
        MoveToEx(dc, x, ky.top + (4.0 * s) as i32, null_mut());
        LineTo(dc, x, ky.bottom - (4.0 * s) as i32);
    }
    SelectObject(dc, al);
    DeleteObject(linie);

    // Mitte der Leiste: Hinweis, Knopf-Erklaerung bei Maus darueber, Restzeiten (nur breit)
    let gruen = rgb(0x3B, 0x6D, 0x11);
    let rot = rgb(0xA3, 0x2D, 0x2D);
    let grau = rgb(0x44, 0x44, 0x41);
    let (text, farbe) = match b.hinweis {
        H_KOPIERT => ("In der Zwischenablage".to_string(), gruen),
        H_GESPEICHERT | H_SCHNELL_OK => ("Gespeichert".to_string(), gruen),
        H_FEHLER => ("Zwischenablage gesperrt - nochmal kopieren".to_string(), rot),
        H_AUTO_OK => ("Automatisch gespeichert".to_string(), gruen),
        H_AUTO_FEHLER => ("Automatisch speichern fehlgeschlagen".to_string(), rot),
        H_SCHNELL_FEHLER => ("Speichern fehlgeschlagen (Ordner?)".to_string(), rot),
        H_AUTO_SCHON => ("Schon gespeichert - nicht nochmal".to_string(), gruen),
        H_VORSCHAU => ("Vorschau: nichts gespeichert".to_string(), grau),
        H_VORSCHAU_ZU => ("Vorschau: nicht geschlossen".to_string(), grau),
        H_ZU_FEHLER => ("Nicht gespeichert - Fenster bleibt offen".to_string(), rot),
        H_ABBR_SPEICHERN => ("Automatisch speichern abgebrochen".to_string(), grau),
        H_ABBR_ZU => ("Automatisch schlie\u{df}en abgebrochen".to_string(), grau),
        _ => (hover_tipp(b, b.hover), grau),
    };
    let mut gr = l.mitte;
    let zk = if l.breit { zeit_knoepfe(s, &l.mitte, b) } else { Vec::new() };
    let zeigt_zeiten = !zk.is_empty() && (b.hinweis == H_KEIN && (b.hover < 0 || b.hover >= K_X) || text.is_empty());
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
            x_zeichnen(dc, s, &xr, b.hover == K_X + art as i32);
        }
        if !text.is_empty() {
            if let Some(l) = zk.last() {
                gr.left = l.2.right + (8.0 * s) as i32;
            }
            SetTextColor(dc, farbe);
            DrawTextW(dc, wide(&text).as_ptr(), -1, &mut gr, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
        }
    } else if !text.is_empty() && gr.right - gr.left > (30.0 * s) as i32 {
        SetTextColor(dc, farbe);
        DrawTextW(dc, wide(&text).as_ptr(), -1, &mut gr, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    }
    SelectObject(dc, af);
    DeleteObject(f);
    let _ = leiste;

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

    // GDI+: Farbpunkte, Strichstaerke, Markierungen auf dem Bild (geglaettet, auf das Bild beschnitten)
    if gdip_an() {
        let mut g: *mut GpGraphics = null_mut();
        if GdipCreateFromHDC(dc, &mut g) == 0 && !g.is_null() {
            GdipSetSmoothingMode(g, SmoothingModeAntiAlias);
            GdipSetPixelOffsetMode(g, PixelOffsetModeHalf);
            punkte_zeichnen(g, s, b, &l.r, b.hover);
            GdipSetClipRect(g, bx as f32, by as f32, dw as f32, dh as f32, CombineModeReplace);
            formen_malen(g, b.formen.iter(), bx as f32, by as f32, fak);
            if let Some(n) = &b.neu {
                if b.tippt {
                    text_malen(g, n, bx as f32, by as f32, fak, true);
                } else {
                    formen_malen(g, std::iter::once(n), bx as f32, by as f32, fak);
                }
            }
            GdipDeleteGraphics(g);
        }
    }
}

// kleines x zum Abbrechen einer Restzeit
unsafe fn x_zeichnen(dc: HDC, s: f32, xr: &RECT, drauf: bool) {
    if drauf {
        knopf_flaeche(dc, xr, rgb(0xFC, 0xEB, 0xEB), None, s);
    }
    let xs = symbolschrift((8.0 * s) as i32);
    let ax = SelectObject(dc, xs);
    SetTextColor(dc, if drauf { rgb(0xA3, 0x2D, 0x2D) } else { rgb(0x88, 0x87, 0x80) });
    let mut xr2 = *xr;
    DrawTextW(dc, wide("\u{E711}").as_ptr(), -1, &mut xr2, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
    SelectObject(dc, ax);
    DeleteObject(xs);
}

// ---------- "..."-Menue (eigenes kleines Fenster ueber der Leiste, nimmt den Fokus nicht) ----------

unsafe fn menue_auf(h: HWND, b: &mut Bild) {
    if !b.menue.is_null() {
        return;
    }
    let s = skal(h);
    let ml = menue_lage(s, b);
    let mut rc: RECT = zeroed();
    GetClientRect(h, &mut rc);
    let l = lage(s, &rc, b);
    let anker = l.r[K_MEHR].or(l.r[K_AKT]).unwrap_or(RECT { left: 0, top: rc.bottom, right: 0, bottom: rc.bottom });
    let mut p = POINT { x: anker.left, y: anker.top };
    ClientToScreen(h, &mut p);
    let mut q = POINT { x: anker.left, y: anker.bottom };
    ClientToScreen(h, &mut q);
    let mut mi: MONITORINFO = zeroed();
    mi.cbSize = size_of::<MONITORINFO>() as u32;
    GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut mi);
    let a = mi.rcWork;
    let mut x = p.x - (ml.w - (anker.right - anker.left)) / 2;
    let mut y = p.y - (4.0 * s) as i32 - ml.h; // ueber dem Knopf
    if y < a.top {
        y = q.y + (4.0 * s) as i32; // kein Platz oben: darunter
    }
    x = x.min(a.right - ml.w).max(a.left);
    y = y.min(a.bottom - ml.h).max(a.top);
    let ex = WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | if b.oben { WS_EX_TOPMOST } else { 0 };
    let m = CreateWindowExW(ex, wide(KLASSE_MENUE).as_ptr(), wide("EazyShot").as_ptr(), WS_POPUP, x, y, ml.w, ml.h, h, null_mut(), app().hinst, null());
    if m.is_null() {
        return;
    }
    b.menue = m;
    b.menue_hover = -1;
    ShowWindow(m, SW_SHOWNOACTIVATE);
    InvalidateRect(h, null(), 0);
}

unsafe fn menue_zu(h: HWND, b: &mut Bild) {
    if !b.menue.is_null() {
        let m = b.menue;
        b.menue = null_mut();
        DestroyWindow(m);
        InvalidateRect(h, null(), 0);
    }
}

// Inhalt geaendert: neu zeichnen; Hoehe anders (Restzeit weg, eigene Farbe dazu) -> neu aufklappen
unsafe fn menue_anpassen(h: HWND, b: &mut Bild) {
    if b.menue.is_null() {
        return;
    }
    let ml = menue_lage(skal(h), b);
    let mut wr: RECT = zeroed();
    GetWindowRect(b.menue, &mut wr);
    if wr.bottom - wr.top != ml.h {
        menue_zu(h, b);
        menue_auf(h, b);
    } else {
        InvalidateRect(b.menue, null(), 0);
    }
}

unsafe fn menue_zeichnen(dc: HDC, s: f32, b: &Bild) {
    let ml = menue_lage(s, b);
    let rc = RECT { left: 0, top: 0, right: ml.w, bottom: ml.h };
    let bg = CreateSolidBrush(rgb(0xFB, 0xFA, 0xF8));
    FillRect(dc, &rc, bg);
    DeleteObject(bg);
    let rahmen = CreateSolidBrush(rgb(0xD3, 0xD1, 0xC7));
    FrameRect(dc, &rc, rahmen);
    DeleteObject(rahmen);
    SetBkMode(dc, TRANSPARENT as _);
    let sym = symbolschrift((15.0 * s) as i32);
    for i in 0..ANZ {
        if let Some(r) = ml.r[i] {
            knopf_zeichnen(dc, s, b, i, &r, b.menue_hover, sym);
        }
    }
    DeleteObject(sym);
    let f = schrift((12.0 * s) as i32, false);
    let af = SelectObject(dc, f);
    let jetzt = GetTickCount64();
    for (art, mut tr, xr) in ml.zeiten.iter().copied() {
        let ende = if art == 0 { b.auto_ende } else { b.zu_ende };
        let rest = ende.saturating_sub(jetzt) / 1000;
        let t = format!("{} in {}:{:02}", if art == 0 { "speichert" } else { "schlie\u{df}t" }, rest / 60, rest % 60);
        SetTextColor(dc, rgb(0x53, 0x4A, 0xB7));
        DrawTextW(dc, wide(&t).as_ptr(), -1, &mut tr, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
        x_zeichnen(dc, s, &xr, b.menue_hover == K_X + art as i32);
    }
    let f2 = schrift((11.0 * s) as i32, false);
    SelectObject(dc, f2);
    SetTextColor(dc, rgb(0x88, 0x87, 0x80));
    let mut tr = ml.tipp;
    let t = hover_tipp(b, b.menue_hover);
    DrawTextW(dc, wide(&t).as_ptr(), -1, &mut tr, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    SelectObject(dc, af);
    DeleteObject(f);
    DeleteObject(f2);
    if gdip_an() {
        let mut g: *mut GpGraphics = null_mut();
        if GdipCreateFromHDC(dc, &mut g) == 0 && !g.is_null() {
            GdipSetSmoothingMode(g, SmoothingModeAntiAlias);
            GdipSetPixelOffsetMode(g, PixelOffsetModeHalf);
            punkte_zeichnen(g, s, b, &ml.r, b.menue_hover);
            GdipDeleteGraphics(g);
        }
    }
}

pub unsafe extern "system" fn menue_proc(m: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let h = GetWindow(m, GW_OWNER);
    let b = match bild_von(h) {
        Some(b) if b.menue == m => b,
        _ => return DefWindowProcW(m, msg, wp, lp),
    };
    let s = skal(h);
    let px = (lp & 0xFFFF) as i16 as i32;
    let py = ((lp >> 16) & 0xFFFF) as i16 as i32;
    match msg {
        WM_MOUSEACTIVATE => MA_NOACTIVATE as isize,
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = zeroed();
            let dc = BeginPaint(m, &mut ps);
            let mut rc: RECT = zeroed();
            GetClientRect(m, &mut rc);
            let mdc = CreateCompatibleDC(dc);
            let mbmp = CreateCompatibleBitmap(dc, rc.right.max(1), rc.bottom.max(1));
            let alt = SelectObject(mdc, mbmp);
            menue_zeichnen(mdc, s, b);
            BitBlt(dc, 0, 0, rc.right, rc.bottom, mdc, 0, 0, SRCCOPY);
            SelectObject(mdc, alt);
            DeleteObject(mbmp);
            DeleteDC(mdc);
            EndPaint(m, &ps);
            0
        }
        WM_MOUSEMOVE => {
            let mut tme: TRACKMOUSEEVENT = zeroed();
            tme.cbSize = size_of::<TRACKMOUSEEVENT>() as u32;
            tme.dwFlags = TME_LEAVE;
            tme.hwndTrack = m;
            TrackMouseEvent(&mut tme);
            let t = menue_treffer(s, b, px, py);
            if t != b.menue_hover {
                b.menue_hover = t;
                InvalidateRect(m, null(), 0);
            }
            0
        }
        windows_sys::Win32::UI::Controls::WM_MOUSELEAVE => {
            if b.menue_hover != -1 {
                b.menue_hover = -1;
                InvalidateRect(m, null(), 0);
            }
            0
        }
        WM_SETCURSOR => {
            let mut p: POINT = zeroed();
            GetCursorPos(&mut p);
            ScreenToClient(m, &mut p);
            SetCursor(LoadCursorW(null_mut(), if menue_treffer(s, b, p.x, p.y) >= 0 { IDC_HAND } else { IDC_ARROW }));
            1
        }
        WM_LBUTTONUP => {
            let t = menue_treffer(s, b, px, py);
            if t >= 0 {
                aktion(h, b, t);
            }
            0
        }
        _ => DefWindowProcW(m, msg, wp, lp),
    }
}

// ---------- Aktionen ----------

unsafe fn hinweis(h: HWND, b: &mut Bild, was: u8, ms: u32) {
    b.hinweis = was;
    InvalidateRect(h, null(), 0);
    SetTimer(h, T_HINWEIS, ms, None);
}

/// ein Knopf wurde geklickt (Leiste oder "..."-Menue)
unsafe fn aktion(h: HWND, b: &mut Bild, t: i32) {
    if t == K_X {
        b.auto_ende = 0;
        b.auto_an = false; // auch beim Schliessen nicht mehr speichern
        titel_setzen(h, b);
        hinweis(h, b, H_ABBR_SPEICHERN, 2500);
        menue_anpassen(h, b);
        return;
    }
    if t == K_X + 1 {
        b.zu_ende = 0;
        titel_setzen(h, b);
        hinweis(h, b, H_ABBR_ZU, 2500);
        menue_anpassen(h, b);
        return;
    }
    if t < 0 || t as usize >= ANZ {
        return;
    }
    let i = t as usize;
    match i {
        K_KOPIEREN => kopieren(h, b),
        K_SCHNELL => schnell(h, b),
        K_SPEICHERN => speichern(h, b),
        K_PIN => {
            b.oben = !b.oben;
            SetWindowPos(h, if b.oben { HWND_TOPMOST } else { HWND_NOTOPMOST }, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
            if !b.menue.is_null() {
                SetWindowPos(b.menue, if b.oben { HWND_TOPMOST } else { HWND_NOTOPMOST }, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
            }
        }
        K_EINST => {
            menue_zu(h, b);
            einst::oeffnen();
        }
        _ if (K_WERKZEUG..K_WERKZEUG + 5).contains(&i) => {
            text_fertig(h, b);
            let w = (i - K_WERKZEUG) as i32;
            b.werkzeug = if b.werkzeug == w { -1 } else { w };
            if w == KREUZ as i32 {
                menue_zu(h, b);
            }
        }
        _ if (K_FARBE..K_FARBE + 5).contains(&i) => {
            b.farbe = i - K_FARBE;
            let c = farbwert(b);
            if let (true, Some(n)) = (b.tippt, b.neu.as_mut()) {
                n.farbe = c;
            }
            menue_zu(h, b);
        }
        K_PLUS => {
            menue_zu(h, b);
            eigene_farbe(h, b);
        }
        K_DICKE => {
            if textmodus(b) {
                b.text_gr = TEXTGR.iter().copied().find(|&g| g > b.text_gr).unwrap_or(TEXTGR[0]);
                text_groesse(h, b);
            } else {
                b.dicke = (b.dicke + 1) % DICKEN.len();
                einst::merken(|e| e.dicke = b.dicke as u32);
            }
        }
        K_RUECK => rueckgaengig(h, b),
        K_MEHR | K_AKT => {
            if !b.gerade_zu {
                menue_auf(h, b);
            }
        }
        _ => {}
    }
    b.gerade_zu = false;
    InvalidateRect(h, null(), 0);
    if !b.menue.is_null() {
        InvalidateRect(b.menue, null(), 0);
    }
}

// Schriftgroesse geaendert (Knopf oder Mausrad): merken, beim Tippen sofort anwenden
unsafe fn text_groesse(h: HWND, b: &mut Bild) {
    let g = b.text_gr;
    einst::merken(|e| e.textgr = g);
    let st = b.skala * g as f32;
    if let (true, Some(n)) = (b.tippt, b.neu.as_mut()) {
        n.staerke = st;
    }
    InvalidateRect(h, null(), 0);
}

// Windows-Farbwahl; gewaehlte Farbe wird 5. Farbpunkt und gemerkt (Registry EigeneFarbe)
unsafe fn eigene_farbe(h: HWND, b: &mut Bild) {
    let start = b.eigene.unwrap_or(farbwert(b));
    let mut cc: CHOOSECOLORW = zeroed();
    cc.lStructSize = size_of::<CHOOSECOLORW>() as u32;
    cc.hwndOwner = h;
    cc.rgbResult = rgb(start.0, start.1, start.2);
    cc.lpCustColors = std::ptr::addr_of_mut!(EIGENE_LISTE) as *mut u32;
    cc.Flags = CC_RGBINIT | CC_FULLOPEN;
    b.dialog = true;
    let ok = ChooseColorW(&mut cc) != 0;
    b.dialog = false;
    if ok {
        let c = cc.rgbResult;
        let t = (c & 0xFF, (c >> 8) & 0xFF, (c >> 16) & 0xFF);
        b.eigene = Some(t);
        b.farbe = 4;
        einst::merken(|e| e.eigene = Some((t.0 << 16) | (t.1 << 8) | t.2));
        if let (true, Some(n)) = (b.tippt, b.neu.as_mut()) {
            n.farbe = t;
        }
        InvalidateRect(h, null(), 0);
    }
}

// Text fertig (Esc, Klick daneben, anderes Werkzeug, Kopieren/Speichern): leerer Text verschwindet
unsafe fn text_fertig(h: HWND, b: &mut Bild) {
    if !b.tippt {
        return;
    }
    b.tippt = false;
    b.hoch = 0;
    if let Some(f) = b.neu.take() {
        if !f.text.trim().is_empty() {
            b.formen.push(f);
            b.gespeichert = false;
        }
    }
    InvalidateRect(h, null(), 0);
}

unsafe fn kopieren(h: HWND, b: &mut Bild) {
    text_fertig(h, b);
    let pix = endbild(b);
    let ok = in_zwischenablage(h, &pix, b.w, b.h);
    hinweis(h, b, if ok { H_KOPIERT } else { H_FEHLER }, 1600);
}

fn endung(jpg: bool) -> &'static str {
    if jpg { "jpg" } else { "png" }
}

unsafe fn speichern(h: HWND, b: &mut Bild) {
    text_fertig(h, b);
    let e = einst::holen();
    let (_, stempel) = zeitstempel();
    let mut datei = [0u16; 1024];
    for (i, c) in format!("EazyShot_{}.{}", stempel, endung(e.jpg)).encode_utf16().enumerate() {
        datei[i] = c;
    }
    // Startordner: zuletzt benutzter Ordner, sonst "Bilder"
    let ordner = match (*std::ptr::addr_of!(LETZTER_ORDNER)).clone() {
        Some(o) => o,
        None => einst::bilder_ordner(),
    };
    let w_ordner = wide(&ordner);
    let filter: Vec<u16> = "PNG-Bild (*.png)\0*.png\0JPG-Bild (*.jpg)\0*.jpg\0\0".encode_utf16().collect();
    let defext = wide(endung(e.jpg));
    let titel = wide("Screenshot speichern");
    let mut of: OPENFILENAMEW = zeroed();
    of.lStructSize = size_of::<OPENFILENAMEW>() as u32;
    of.hwndOwner = h;
    of.lpstrFilter = filter.as_ptr();
    of.nFilterIndex = if e.jpg { 2 } else { 1 };
    of.lpstrFile = datei.as_mut_ptr();
    of.nMaxFile = datei.len() as u32;
    of.lpstrInitialDir = if ordner.is_empty() { null() } else { w_ordner.as_ptr() };
    of.lpstrTitle = titel.as_ptr();
    of.lpstrDefExt = defext.as_ptr();
    of.Flags = OFN_OVERWRITEPROMPT | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR | OFN_EXPLORER;
    b.dialog = true;
    let gewaehlt = GetSaveFileNameW(&mut of) != 0;
    b.dialog = false;
    if !gewaehlt {
        return; // abgebrochen
    }
    let n = datei.iter().position(|&c| c == 0).unwrap_or(datei.len());
    let mut pfad = String::from_utf16_lossy(&datei[..n]);
    // Dateityp nach Endung; ohne passende Endung nach gewaehltem Filter (und Endung anhaengen)
    let klein = pfad.to_lowercase();
    let jpg = if klein.ends_with(".jpg") || klein.ends_with(".jpeg") {
        true
    } else if klein.ends_with(".png") {
        false
    } else {
        let j = of.nFilterIndex == 2;
        pfad.push('.');
        pfad.push_str(endung(j));
        j
    };
    if let Some((o, _)) = pfad.rsplit_once('\\') {
        *std::ptr::addr_of_mut!(LETZTER_ORDNER) = Some(o.to_string());
    }
    if bild_schreiben(&pfad, &endbild(b), b.w, b.h, jpg) {
        gespeichert_titel(h, b, &pfad);
        hinweis(h, b, H_GESPEICHERT, 1600);
    } else {
        MessageBoxW(h, wide(&format!("Konnte nicht speichern:\n{}", pfad)).as_ptr(), wide("EazyShot").as_ptr(), MB_ICONWARNING);
    }
}

/// ohne Dialog in den Ordner aus den Einstellungen (wird angelegt), Name EazyShot_JJJJ-MM-TT_hhmmss[_2].png/.jpg
unsafe fn ablegen(h: HWND, b: &mut Bild) -> Option<String> {
    let e = einst::holen();
    let ordner = einst::ordner_voll(&e);
    if ordner.is_empty() || std::fs::create_dir_all(&ordner).is_err() {
        return None;
    }
    let ext = endung(e.jpg);
    let (_, stempel) = zeitstempel();
    let mut pfad = format!("{}\\EazyShot_{}.{}", ordner, stempel, ext);
    let mut n = 2;
    while std::path::Path::new(&pfad).exists() {
        pfad = format!("{}\\EazyShot_{}_{}.{}", ordner, stempel, n, ext);
        n += 1;
    }
    if bild_schreiben(&pfad, &endbild(b), b.w, b.h, e.jpg) {
        gespeichert_titel(h, b, &pfad);
        Some(pfad)
    } else {
        None
    }
}

unsafe fn schnell(h: HWND, b: &mut Bild) {
    text_fertig(h, b);
    if ablegen(h, b).is_some() {
        hinweis(h, b, H_SCHNELL_OK, 1600);
    } else {
        hinweis(h, b, H_SCHNELL_FEHLER, 4000);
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
    if ablegen(h, b).is_some() {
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

// PNG oder JPG (Qualitaet 90) ueber GDI+ (in Windows enthalten, keine Abhaengigkeit)
unsafe fn bild_schreiben(pfad: &str, pix: &[u8], w: i32, h: i32, jpg: bool) -> bool {
    if !gdip_an() {
        return false;
    }
    let png = windows_sys::core::GUID::from_u128(0x557cf406_1a04_11d3_9a73_0000f81ef32e);
    let jpeg = windows_sys::core::GUID::from_u128(0x557cf401_1a04_11d3_9a73_0000f81ef32e);
    let mut bmp: *mut GpBitmap = null_mut();
    // PixelFormat32bppRGB = 0x22009 (Alphakanal wird ignoriert)
    if GdipCreateBitmapFromScan0(w, h, w * 4, 0x22009, pix.as_ptr(), &mut bmp) != 0 || bmp.is_null() {
        return false;
    }
    let ok = if jpg {
        let mut q: u32 = 90;
        let par = EncoderParameters {
            Count: 1,
            Parameter: [EncoderParameter {
                Guid: windows_sys::core::GUID::from_u128(0x1d5be4b5_fa4a_452d_9cdd_5db35105e7eb), // EncoderQuality
                NumberOfValues: 1,
                Type: 4, // EncoderParameterValueTypeLong
                Value: &mut q as *mut u32 as *mut core::ffi::c_void,
            }],
        };
        GdipSaveImageToFile(bmp as *mut GpImage, wide(pfad).as_ptr(), &jpeg, &par) == 0
    } else {
        GdipSaveImageToFile(bmp as *mut GpImage, wide(pfad).as_ptr(), &png, null()) == 0
    };
    GdipDisposeImage(bmp as *mut GpImage);
    ok
}

unsafe fn rueckgaengig(h: HWND, b: &mut Bild) {
    text_fertig(h, b);
    if b.formen.pop().is_some() {
        b.gespeichert = false;
        InvalidateRect(h, null(), 0);
    }
}

// laufende Form abschliessen (Maus losgelassen oder Fang verloren)
unsafe fn form_fertig(h: HWND, b: &mut Bild) {
    if b.tippt {
        return;
    }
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
            b.gerade_zu = false;
            if !b.menue.is_null() {
                menue_zu(h, b);
                b.gerade_zu = true;
            }
            if treffer(h, b, px, py) < 0 {
                if b.tippt {
                    text_fertig(h, b); // Klick daneben = fertig
                } else if b.werkzeug == TEXT as i32 {
                    if let Some((x, y)) = ins_bild(h, b, px, py, true) {
                        let gr = b.skala * b.text_gr as f32;
                        b.neu = Some(Form { art: TEXT, farbe: farbwert(b), staerke: gr, p: vec![(x, (y - gr * 0.6).max(0.0))], text: String::new() });
                        b.tippt = true;
                        InvalidateRect(h, null(), 0);
                    }
                } else if b.werkzeug >= 0 {
                    if let Some(p) = ins_bild(h, b, px, py, true) {
                        b.neu = Some(Form { art: b.werkzeug as u8, farbe: farbwert(b), staerke: b.skala * DICKEN[b.dicke], p: vec![p], text: String::new() });
                        SetCapture(h);
                        InvalidateRect(h, null(), 0);
                    }
                }
            }
            0
        }
        WM_MOUSEMOVE => {
            if zieht(b) {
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
            let t = treffer(h, b, px, py);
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
                if treffer(h, b, p.x, p.y) >= 0 {
                    SetCursor(LoadCursorW(null_mut(), IDC_HAND));
                    return 1;
                }
                if b.werkzeug >= 0 && ins_bild(h, b, p.x, p.y, true).is_some() {
                    SetCursor(LoadCursorW(null_mut(), if b.werkzeug == TEXT as i32 { IDC_IBEAM } else { IDC_CROSS }));
                    return 1;
                }
            }
            DefWindowProcW(h, msg, wp, lp)
        }
        WM_LBUTTONUP => {
            if zieht(b) {
                ReleaseCapture(); // WM_CAPTURECHANGED schliesst die Form ab
                form_fertig(h, b);
                return 0;
            }
            let t = treffer(h, b, px, py);
            if t >= 0 {
                aktion(h, b, t);
            }
            b.gerade_zu = false;
            0
        }
        WM_CAPTURECHANGED => {
            form_fertig(h, b);
            0
        }
        WM_CHAR => {
            if b.tippt {
                let c = wp as u16;
                if let Some(f) = b.neu.as_mut() {
                    match c {
                        0x08 => {
                            f.text.pop();
                        }
                        0x0D => f.text.push('\n'),
                        0xD800..=0xDBFF => b.hoch = c,
                        0xDC00..=0xDFFF => {
                            if b.hoch != 0 {
                                if let Some(ch) = char::decode_utf16([b.hoch, c]).next().and_then(|r| r.ok()) {
                                    f.text.push(ch);
                                }
                            }
                            b.hoch = 0;
                        }
                        c if c >= 0x20 && c != 0x7F => {
                            if let Some(ch) = char::from_u32(c as u32) {
                                f.text.push(ch);
                            }
                        }
                        _ => {}
                    }
                }
                InvalidateRect(h, null(), 0);
            }
            0
        }
        WM_MOUSEWHEEL => {
            if textmodus(b) {
                let d = ((wp >> 16) & 0xFFFF) as i16 as i32;
                let g = b.text_gr as i32 + if d > 0 { 2 } else { -2 };
                b.text_gr = g.clamp(8, 120) as u32;
                text_groesse(h, b);
                return 0;
            }
            DefWindowProcW(h, msg, wp, lp)
        }
        WM_KEYDOWN => {
            let strg = GetKeyState(VK_CONTROL as i32) < 0;
            let umsch = GetKeyState(VK_SHIFT as i32) < 0;
            match wp as u16 {
                VK_ESCAPE => {
                    if !b.menue.is_null() {
                        menue_zu(h, b);
                    } else if b.tippt {
                        text_fertig(h, b);
                    } else if b.neu.is_some() {
                        b.neu = None;
                        ReleaseCapture();
                        InvalidateRect(h, null(), 0);
                    } else {
                        DestroyWindow(h);
                    }
                }
                0x43 if strg => kopieren(h, b), // Strg+C
                0x53 if strg && umsch => schnell(h, b), // Strg+Umschalt+S
                0x53 if strg => speichern(h, b), // Strg+S
                0x5A if strg => rueckgaengig(h, b), // Strg+Z
                _ => {}
            }
            0
        }
        WM_ACTIVATE => {
            if (wp & 0xFFFF) as u32 == WA_INACTIVE && !b.vorschau {
                menue_zu(h, b);
            }
            DefWindowProcW(h, msg, wp, lp)
        }
        WM_MOVE => {
            menue_zu(h, b);
            DefWindowProcW(h, msg, wp, lp)
        }
        WM_TIMER => {
            if wp == T_AUTO {
                // nicht waehrend Speichern-/Farbdialog oder Malen - eine Sekunde spaeter nochmal; Tippen wird abgeschlossen
                let jetzt = GetTickCount64();
                let faellig = (b.auto_ende != 0 && jetzt >= b.auto_ende) || (b.zu_ende != 0 && jetzt >= b.zu_ende);
                if faellig && !b.dialog {
                    text_fertig(h, b);
                }
                if !b.dialog && !zieht(b) {
                    if b.auto_ende != 0 && jetzt >= b.auto_ende {
                        auto_speichern(h, b);
                        menue_anpassen(h, b);
                    }
                    if b.zu_ende != 0 && jetzt >= b.zu_ende {
                        if auto_schliessen(h, b) {
                            return 0; // Fenster ist zu
                        }
                        menue_anpassen(h, b);
                    }
                }
                titel_setzen(h, b);
                if !b.menue.is_null() {
                    InvalidateRect(b.menue, null(), 0);
                }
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
            menue_zu(h, b);
            let r = &*(lp as *const RECT);
            SetWindowPos(h, null_mut(), r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE);
            InvalidateRect(h, null(), 0);
            0
        }
        WM_SIZE => {
            menue_zu(h, b);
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

    // PNG und JPG ueber GDI+ schreiben: Datei entsteht im Temp-Ordner, Signatur stimmt, wird wieder geloescht
    #[test]
    fn png_jpg_speichern() {
        let pix = vec![200u8; 3 * 2 * 4];
        for (jpg, kopf) in [(false, vec![0x89u8, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]), (true, vec![0xFFu8, 0xD8, 0xFF])] {
            let pfad = std::env::temp_dir().join(format!("eazyshot_pruefung.{}", endung(jpg)));
            let p = pfad.to_string_lossy().to_string();
            assert!(unsafe { bild_schreiben(&p, &pix, 3, 2, jpg) });
            let d = std::fs::read(&pfad).unwrap();
            let _ = std::fs::remove_file(&pfad);
            assert_eq!(&d[..kopf.len()], &kopf[..]);
            println!("OK {} {} Bytes", endung(jpg), d.len());
        }
    }

    fn px(v: &[u8], w: i32, x: i32, y: i32) -> (u8, u8, u8, u8) {
        let i = ((y * w + x) * 4) as usize;
        (v[i + 2], v[i + 1], v[i], v[i + 3]) // R, G, B, A
    }

    fn form(art: u8, farbe: (u32, u32, u32), staerke: f32, p: Vec<(f32, f32)>, text: &str) -> Form {
        Form { art, farbe, staerke, p, text: text.to_string() }
    }

    // Markierungen ins Bild rechnen: Rahmen rot, Inneres unveraendert, X in der Mitte blau, Original bleibt
    #[test]
    fn markierungen_zusammenrechnen() {
        let (w, h) = (60i32, 40i32);
        let weiss = vec![255u8; (w * h * 4) as usize];
        assert_eq!(zusammenrechnen(&weiss, w, h, &[]), weiss);
        let formen = vec![
            form(RECHTECK, FARBEN[0], 3.0, vec![(5.0, 5.0), (30.0, 30.0)], ""),
            form(KREUZ, FARBEN[2], 3.0, vec![(35.0, 5.0), (55.0, 35.0)], ""),
        ];
        let neu = zusammenrechnen(&weiss, w, h, &formen);
        assert_eq!(weiss[0], 255, "Original unveraendert");
        let rand = px(&neu, w, 5, 17);
        assert!(rand.0 > 200 && rand.1 < 120 && rand.2 < 120, "Rahmen rot: {:?}", rand);
        assert_eq!(px(&neu, w, 17, 17), (255, 255, 255, 255), "Inneres weiss");
        let mitte = px(&neu, w, 45, 20);
        assert!(mitte.2 > 180 && mitte.0 < 120, "X-Mitte blau: {:?}", mitte);
        assert_eq!(px(&neu, w, 58, 2), (255, 255, 255, 255), "ausserhalb weiss");
        assert!(neu.iter().skip(3).step_by(4).all(|&a| a == 255), "Alpha 255");
        println!("OK Rand {:?}, X-Mitte {:?}", rand, mitte);
    }

    // Text einrechnen: Pixel in Textfarbe (eigene Farbe Lila) nur im Textbereich, Rest weiss, leere Liste unveraendert
    #[test]
    fn text_zusammenrechnen() {
        let (w, h) = (160i32, 60i32);
        let weiss = vec![255u8; (w * h * 4) as usize];
        let lila = (0x53, 0x4A, 0xB7);
        let neu = zusammenrechnen(&weiss, w, h, &[form(TEXT, lila, 28.0, vec![(4.0, 4.0)], "EazyShot")]);
        let mut treffer = 0;
        let mut ausserhalb = 0;
        for y in 0..h {
            for x in 0..w {
                let (r, g, b, _) = px(&neu, w, x, y);
                let nah = (r as i32 - 0x53).abs() < 24 && (g as i32 - 0x4A).abs() < 24 && (b as i32 - 0xB7).abs() < 24;
                if nah {
                    treffer += 1;
                    if y > 50 {
                        ausserhalb += 1;
                    }
                }
            }
        }
        assert!(treffer > 100, "Pixel in Textfarbe: {}", treffer);
        assert_eq!(ausserhalb, 0, "Text unter y 50");
        assert_eq!(px(&neu, w, w - 2, h - 2), (255, 255, 255, 255), "Ecke weiss");
        println!("OK Text: {} Pixel in Textfarbe", treffer);
    }
}
