// einst.rs - Einstellungen: Werte in HKCU\Software\EazyShot (DWORD, Ordner als REG_SZ), Fensterposition berechnen,
// kleines Einstellungsfenster (Win32-Steuerelemente, Optik ueber Aktivierungskontext comctl32 v6).

use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};
use std::sync::Mutex;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::ApplicationInstallationAndServicing::*;
use windows_sys::Win32::System::Com::CoTaskMemFree;
use windows_sys::Win32::System::Registry::*;
use windows_sys::Win32::UI::HiDpi::GetDpiForMonitor;
use windows_sys::Win32::UI::HiDpi::MDT_EFFECTIVE_DPI;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{EnableWindow, SetFocus};
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use crate::{app, schrift, wide};

pub const SCHLUESSEL: &str = "Software\\EazyShot";
pub const KLASSE: &str = "EazyShotEinstellungen";

// Fenster oeffnen: 0 = an der aufgenommenen Stelle, 1 = bei der Maus, 2 = fest (Ecke)
pub const POS_STELLE: u32 = 0;
pub const POS_MAUS: u32 = 1;
pub const POS_FEST: u32 = 2;
pub const ECKEN: [&str; 5] = ["oben links", "oben rechts", "unten links", "unten rechts", "Mitte"];
// Symbolstil der Knoepfe oben (Kopieren, Schnellspeichern, Speichern, Pin, Zahnrad), Standard C
pub const SYMBOLSTILE: [&str; 4] = [
    "A - lila Kacheln, wei\u{df}e Symbole",
    "B - farbige Kachel je Funktion",
    "C - farbige Symbole (Standard)",
    "D - helle Kacheln, lila Symbole",
];

#[derive(Clone, Debug, PartialEq)]
pub struct Einst {
    pub position: u32,
    pub ecke: u32,
    pub auto_an: bool,
    pub auto_min: u32,
    pub auto_zu: bool,
    pub zu_min: u32,
    pub dicke: u32, // Strichstaerke-Index 0..3 (zuletzt gewaehlt)
    pub jpg: bool, // Schnell-/Autospeichern als JPG statt PNG (auch Vorauswahl im Speichern-Dialog)
    pub ordner: String, // Ordner fuer Schnell-/Autospeichern; leer = Bilder\EazyShot
    pub eigene: Option<u32>, // eigene Farbe 0xRRGGBB
    pub textgr: u32, // Schriftgroesse Text bei 100 % (8..120)
    pub symbole: u32, // Symbolstil Leiste oben: 0 A lila Kacheln, 1 B Kachel je Funktion, 2 C farbige Symbole, 3 D helle Kacheln
}

impl Einst {
    pub const fn standard() -> Einst {
        Einst {
            position: POS_STELLE,
            ecke: 3,
            auto_an: false,
            auto_min: 5,
            auto_zu: false,
            zu_min: 7,
            dicke: 1,
            jpg: false,
            ordner: String::new(),
            eigene: None,
            textgr: 20,
            symbole: 2,
        }
    }
}

static AKTUELL: Mutex<Einst> = Mutex::new(Einst::standard());
static mut FENSTER: HWND = null_mut();
// Symbolstil beim Oeffnen des Einstellungsfensters: Klappliste zeigt den Stil sofort in offenen Bildfenstern (live),
// Abbrechen/Schliessen ohne OK stellt diesen Wert wieder her. None = nichts zurueckzustellen (OK gedrueckt).
static mut SYMBOL_VORHER: Option<u32> = None;

/// alle offenen Bildfenster neu zeichnen (Symbolstil gilt sofort)
unsafe fn bildfenster_neu() {
    let k = wide(crate::bild::KLASSE);
    let mut b = FindWindowExW(null_mut(), null_mut(), k.as_ptr(), null());
    while !b.is_null() {
        InvalidateRect(b, null(), 0);
        b = FindWindowExW(null_mut(), b, k.as_ptr(), null());
    }
}

/// Symbolstil nur im Speicher setzen (Vorschau beim Durchblaettern), Registry erst bei OK
unsafe fn symbol_live(stil: u32) {
    if (stil as usize) < SYMBOLSTILE.len() {
        AKTUELL.lock().unwrap().symbole = stil;
        bildfenster_neu();
    }
}

pub fn holen() -> Einst {
    AKTUELL.lock().unwrap().clone()
}

/// Wert aus dem Bildfenster merken (Strichstaerke, Schriftgroesse, eigene Farbe; gilt fuer neue Fenster und den naechsten Start)
pub fn merken(f: impl FnOnce(&mut Einst)) {
    let mut e = holen();
    f(&mut e);
    schreiben(SCHLUESSEL, &e);
    *AKTUELL.lock().unwrap() = e;
}

/// beim Start: Werte aus der Registry lesen
pub fn laden() {
    *AKTUELL.lock().unwrap() = lesen(SCHLUESSEL);
}

/// Ordner "Bilder" des Benutzers (FOLDERID_Pictures)
pub fn bilder_ordner() -> String {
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

/// Standardordner fuer Schnell-/Autospeichern: Bilder\EazyShot
pub fn standard_ordner() -> String {
    let b = bilder_ordner();
    if b.is_empty() { b } else { format!("{}\\EazyShot", b) }
}

/// Ordner, in den Schnell-/Autospeichern schreibt (leer eingestellt = Standard)
pub fn ordner_voll(e: &Einst) -> String {
    let o = e.ordner.trim().trim_end_matches('\\');
    if o.is_empty() { standard_ordner() } else { o.to_string() }
}

fn dword(pfad: &str, name: &str) -> Option<u32> {
    let mut v = 0u32;
    let mut cb = 4u32;
    let r = unsafe {
        RegGetValueW(HKEY_CURRENT_USER, wide(pfad).as_ptr(), wide(name).as_ptr(), RRF_RT_REG_DWORD, null_mut(), &mut v as *mut u32 as *mut _, &mut cb)
    };
    if r == 0 { Some(v) } else { None }
}

fn text(pfad: &str, name: &str) -> Option<String> {
    let mut buf = vec![0u16; 1024];
    let mut cb = (buf.len() * 2) as u32;
    let r = unsafe {
        RegGetValueW(HKEY_CURRENT_USER, wide(pfad).as_ptr(), wide(name).as_ptr(), RRF_RT_REG_SZ, null_mut(), buf.as_mut_ptr() as *mut _, &mut cb)
    };
    if r != 0 {
        return None;
    }
    let n = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    Some(String::from_utf16_lossy(&buf[..n]))
}

/// liest die Werte; fehlende oder unsinnige Werte = Standard
pub fn lesen(pfad: &str) -> Einst {
    let s = Einst::standard();
    let position = dword(pfad, "FensterPosition").filter(|v| *v <= POS_FEST).unwrap_or(s.position);
    let ecke = dword(pfad, "FensterEcke").filter(|v| *v < ECKEN.len() as u32).unwrap_or(s.ecke);
    let auto_an = dword(pfad, "AutoSpeichern").map(|v| v != 0).unwrap_or(s.auto_an);
    let auto_min = dword(pfad, "AutoMinuten").filter(|v| (1..=120).contains(v)).unwrap_or(s.auto_min);
    let auto_zu = dword(pfad, "AutoSchliessen").map(|v| v != 0).unwrap_or(s.auto_zu);
    let zu_min = dword(pfad, "SchliessenMinuten").filter(|v| (1..=120).contains(v)).unwrap_or(s.zu_min);
    let dicke = dword(pfad, "Strichstaerke").filter(|v| *v < 4).unwrap_or(s.dicke);
    let jpg = dword(pfad, "Dateityp") == Some(1);
    let ordner = text(pfad, "Ordner").unwrap_or_default();
    let eigene = dword(pfad, "EigeneFarbe").filter(|v| *v <= 0xFF_FFFF);
    let textgr = dword(pfad, "Textgroesse").filter(|v| (8..=120).contains(v)).unwrap_or(s.textgr);
    let symbole = dword(pfad, "Symbolstil").filter(|v| *v < SYMBOLSTILE.len() as u32).unwrap_or(s.symbole);
    Einst { position, ecke, auto_an, auto_min, auto_zu, zu_min, dicke, jpg, ordner, eigene, textgr, symbole }
}

/// schreibt alle Werte (Schluessel wird bei Bedarf angelegt)
pub fn schreiben(pfad: &str, e: &Einst) -> bool {
    unsafe {
        let mut k: HKEY = null_mut();
        if RegCreateKeyExW(HKEY_CURRENT_USER, wide(pfad).as_ptr(), 0, null(), 0, KEY_SET_VALUE, null(), &mut k, null_mut()) != 0 {
            return false;
        }
        let mut ok = true;
        for (name, wert) in [
            ("FensterPosition", e.position),
            ("FensterEcke", e.ecke),
            ("AutoSpeichern", e.auto_an as u32),
            ("AutoMinuten", e.auto_min.clamp(1, 120)),
            ("AutoSchliessen", e.auto_zu as u32),
            ("SchliessenMinuten", e.zu_min.clamp(1, 120)),
            ("Strichstaerke", e.dicke.min(3)),
            ("Dateityp", e.jpg as u32),
            ("Textgroesse", e.textgr.clamp(8, 120)),
            ("Symbolstil", e.symbole.min(SYMBOLSTILE.len() as u32 - 1)),
        ] {
            ok &= RegSetValueExW(k, wide(name).as_ptr(), 0, REG_DWORD, &wert as *const u32 as *const u8, 4) == 0;
        }
        match e.eigene {
            Some(c) => {
                let c = c & 0xFF_FFFF;
                ok &= RegSetValueExW(k, wide("EigeneFarbe").as_ptr(), 0, REG_DWORD, &c as *const u32 as *const u8, 4) == 0;
            }
            None => {
                RegDeleteValueW(k, wide("EigeneFarbe").as_ptr());
            }
        }
        let o = wide(e.ordner.trim());
        ok &= RegSetValueExW(k, wide("Ordner").as_ptr(), 0, REG_SZ, o.as_ptr() as *const u8, (o.len() * 2) as u32) == 0;
        RegCloseKey(k);
        ok
    }
}

/// Fensterposition (oben links) nach Einstellung.
/// stelle = Position, bei der das Bild genau auf der aufgenommenen Stelle liegt; maus = Mauszeiger;
/// gr = Fenstergroesse; arbeit = Arbeitsbereich des Monitors der Auswahl, arbeit_maus = des Monitors unter der Maus.
pub fn fenster_pos(e: &Einst, stelle: (i32, i32), maus: (i32, i32), gr: (i32, i32), arbeit: RECT, arbeit_maus: RECT, abstand: i32) -> (i32, i32) {
    let (fw, fh) = gr;
    let (x, y, a) = match e.position {
        POS_MAUS => (maus.0 - fw / 2, maus.1 - fh / 2, arbeit_maus),
        POS_FEST => {
            let links = arbeit.left + abstand;
            let rechts = arbeit.right - abstand - fw;
            let oben = arbeit.top + abstand;
            let unten = arbeit.bottom - abstand - fh;
            let mitte = (arbeit.left + (arbeit.right - arbeit.left - fw) / 2, arbeit.top + (arbeit.bottom - arbeit.top - fh) / 2);
            let (x, y) = match e.ecke {
                0 => (links, oben),
                1 => (rechts, oben),
                2 => (links, unten),
                3 => (rechts, unten),
                _ => mitte,
            };
            (x, y, arbeit)
        }
        _ => (stelle.0, stelle.1, arbeit),
    };
    (x.min(a.right - fw).max(a.left), y.min(a.bottom - fh).max(a.top))
}

// ---------- Einstellungsfenster ----------

const ID_STELLE: i32 = 101;
const ID_MAUS: i32 = 102;
const ID_FEST: i32 = 103;
const ID_ECKE: i32 = 104;
const ID_AUTO: i32 = 105;
const ID_MIN: i32 = 106;
const ID_ZU: i32 = 107;
const ID_ZUMIN: i32 = 108;
const ID_ORDNER: i32 = 109;
const ID_WAHL: i32 = 110;
const ID_PNG: i32 = 111;
const ID_JPG: i32 = 112;
const ID_SYMBOLE: i32 = 113;

static mut AKTX: HANDLE = null_mut();

// Aktivierungskontext mit comctl32 v6 (Manifest-Ressource 124 aus shell32.dll), damit die Steuerelemente
// modern aussehen - die exe hat kein eigenes Manifest (GNU-Toolchain ohne windres)
unsafe fn aktx() -> HANDLE {
    if AKTX.is_null() {
        let mut sys = [0u16; 260];
        let n = windows_sys::Win32::System::SystemInformation::GetSystemDirectoryW(sys.as_mut_ptr(), 260) as usize;
        let pfad = wide(&format!("{}\\shell32.dll", String::from_utf16_lossy(&sys[..n])));
        let mut c: ACTCTXW = zeroed();
        c.cbSize = size_of::<ACTCTXW>() as u32;
        c.dwFlags = 8; // ACTCTX_FLAG_RESOURCE_NAME_VALID
        c.lpSource = pfad.as_ptr();
        c.lpResourceName = 124 as *const u16;
        let h = CreateActCtxW(&c);
        AKTX = if h == INVALID_HANDLE_VALUE { null_mut() } else { h };
    }
    AKTX
}

/// Einstellungsfenster oeffnen (nur eines; ist es offen, kommt es nach vorne)
pub unsafe fn oeffnen() {
    if !FENSTER.is_null() {
        ShowWindow(FENSTER, SW_RESTORE);
        SetForegroundWindow(FENSTER);
        return;
    }
    let a = app();
    let mut p: POINT = zeroed();
    GetCursorPos(&mut p);
    let hm = MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST);
    let mut mi: MONITORINFO = zeroed();
    mi.cbSize = size_of::<MONITORINFO>() as u32;
    GetMonitorInfoW(hm, &mut mi);
    let (mut dx, mut dy) = (96u32, 96u32);
    GetDpiForMonitor(hm, MDT_EFFECTIVE_DPI, &mut dx, &mut dy);
    let s = dx as f32 / 96.0;
    let z = |v: f32| (v * s) as i32;

    let stil = WS_CAPTION | WS_SYSMENU | WS_POPUP;
    let (cw, ch) = (z(400.0), z(486.0));
    let mut rc = RECT { left: 0, top: 0, right: cw, bottom: ch };
    AdjustWindowRectEx(&mut rc, stil, 0, WS_EX_DLGMODALFRAME);
    let (fw, fh) = (rc.right - rc.left, rc.bottom - rc.top);
    let w = mi.rcWork;
    let x = w.left + (w.right - w.left - fw) / 2;
    let y = w.top + (w.bottom - w.top - fh) / 2;

    let mut cookie = 0usize;
    let ctx = aktx();
    if !ctx.is_null() {
        ActivateActCtx(ctx, &mut cookie);
    }
    let h = CreateWindowExW(
        WS_EX_DLGMODALFRAME,
        wide(KLASSE).as_ptr(),
        wide("EazyShot - Einstellungen").as_ptr(),
        stil,
        x, y, fw, fh,
        null_mut(), null_mut(), a.hinst, null(),
    );
    if h.is_null() {
        if !ctx.is_null() {
            DeactivateActCtx(0, cookie);
        }
        return;
    }
    FENSTER = h;
    let f = schrift(z(12.5), false);
    let ff = schrift(z(12.5), true);
    let el = |klasse: &str, text: &str, st: u32, x: i32, y: i32, w: i32, hh: i32, id: i32, fett: bool| -> HWND {
        let c = CreateWindowExW(
            0, wide(klasse).as_ptr(), wide(text).as_ptr(), WS_CHILD | WS_VISIBLE | st,
            z(x as f32), z(y as f32), z(w as f32), z(hh as f32), h, id as isize as HMENU, a.hinst, null(),
        );
        SendMessageW(c, WM_SETFONT, if fett { ff } else { f } as usize, 1);
        c
    };
    let e = holen();
    let bs = |v: i32| v as u32;
    el("STATIC", "Fenster nach der Aufnahme \u{f6}ffnen", 0, 20, 16, 360, 20, 0, true);
    let r1 = el("BUTTON", "an der aufgenommenen Stelle", bs(BS_AUTORADIOBUTTON) | WS_GROUP | WS_TABSTOP, 32, 42, 340, 22, ID_STELLE, false);
    let r2 = el("BUTTON", "bei der Maus", bs(BS_AUTORADIOBUTTON), 32, 66, 340, 22, ID_MAUS, false);
    let r3 = el("BUTTON", "fest:", bs(BS_AUTORADIOBUTTON), 32, 90, 70, 22, ID_FEST, false);
    let cb = el("COMBOBOX", "", bs(CBS_DROPDOWNLIST) | WS_VSCROLL | WS_TABSTOP | WS_GROUP, 104, 89, 150, 200, ID_ECKE, false);
    for t in ECKEN {
        SendMessageW(cb, CB_ADDSTRING, 0, wide(t).as_ptr() as isize);
    }
    SendMessageW(cb, CB_SETCURSEL, e.ecke as usize, 0);
    let r = match e.position { POS_MAUS => r2, POS_FEST => r3, _ => r1 };
    SendMessageW(r, BM_SETCHECK, 1, 0);
    el("STATIC", "", 0x10 /* SS_ETCHEDHORZ */, 20, 128, 360, 2, 0, false);
    el("STATIC", "Schnell speichern und automatisch speichern", 0, 20, 142, 360, 20, 0, true);
    el("STATIC", "Ordner:", 0, 32, 172, 60, 20, 0, false);
    let eo = el("EDIT", &ordner_voll(&e), bs(ES_AUTOHSCROLL) | WS_BORDER | WS_TABSTOP | WS_GROUP, 94, 169, 244, 23, ID_ORDNER, false);
    SendMessageW(eo, windows_sys::Win32::UI::Controls::EM_LIMITTEXT, 900, 0);
    el("BUTTON", "...", WS_TABSTOP, 342, 168, 38, 25, ID_WAHL, false);
    el("STATIC", "Dateityp:", 0, 32, 202, 60, 20, 0, false);
    let rp = el("BUTTON", "PNG", bs(BS_AUTORADIOBUTTON) | WS_GROUP | WS_TABSTOP, 94, 199, 64, 22, ID_PNG, false);
    let rj = el("BUTTON", "JPG", bs(BS_AUTORADIOBUTTON), 162, 199, 64, 22, ID_JPG, false);
    SendMessageW(if e.jpg { rj } else { rp }, BM_SETCHECK, 1, 0);
    el("STATIC", "Datei: EazyShot_JJJJ-MM-TT_hhmmss.png / .jpg", 0, 32, 226, 350, 20, 0, false);
    el("STATIC", "", 0x10 /* SS_ETCHEDHORZ */, 20, 254, 360, 2, 0, false);
    el("STATIC", "Automatisch", 0, 20, 268, 360, 20, 0, true);
    let c1 = el("BUTTON", "nach", bs(BS_AUTOCHECKBOX) | WS_TABSTOP | WS_GROUP, 32, 296, 60, 22, ID_AUTO, false);
    let ed = el("EDIT", &e.auto_min.to_string(), bs(ES_NUMBER) | bs(ES_CENTER) | WS_BORDER | WS_TABSTOP, 94, 296, 44, 22, ID_MIN, false);
    SendMessageW(ed, windows_sys::Win32::UI::Controls::EM_LIMITTEXT, 3, 0);
    el("STATIC", "Minuten speichern (Ordner oben)", 0, 146, 299, 240, 20, 0, false);
    let c2 = el("BUTTON", "nach", bs(BS_AUTOCHECKBOX) | WS_TABSTOP, 32, 324, 60, 22, ID_ZU, false);
    let ed2 = el("EDIT", &e.zu_min.to_string(), bs(ES_NUMBER) | bs(ES_CENTER) | WS_BORDER | WS_TABSTOP, 94, 324, 44, 22, ID_ZUMIN, false);
    SendMessageW(ed2, windows_sys::Win32::UI::Controls::EM_LIMITTEXT, 3, 0);
    el("STATIC", "Minuten Fenster schlie\u{df}en", 0, 146, 327, 240, 20, 0, false);
    SendMessageW(c1, BM_SETCHECK, e.auto_an as usize, 0);
    SendMessageW(c2, BM_SETCHECK, e.auto_zu as usize, 0);
    el("STATIC", "Mit Speichern: schlie\u{df}t nur, wenn das Bild gespeichert ist.", 0, 52, 352, 330, 20, 0, false);
    el("STATIC", "", 0x10 /* SS_ETCHEDHORZ */, 20, 380, 360, 2, 0, false);
    el("STATIC", "Symbole oben:", 0, 20, 397, 100, 20, 0, true);
    let cs = el("COMBOBOX", "", bs(CBS_DROPDOWNLIST) | WS_VSCROLL | WS_TABSTOP | WS_GROUP, 124, 393, 256, 200, ID_SYMBOLE, false);
    for t in SYMBOLSTILE {
        SendMessageW(cs, CB_ADDSTRING, 0, wide(t).as_ptr() as isize);
    }
    SendMessageW(cs, CB_SETCURSEL, e.symbole as usize, 0);
    SYMBOL_VORHER = Some(e.symbole);
    el("STATIC", "", 0x10 /* SS_ETCHEDHORZ */, 20, 428, 360, 2, 0, false);
    el("BUTTON", "OK", bs(BS_DEFPUSHBUTTON) | WS_TABSTOP | WS_GROUP, 196, 444, 90, 28, IDOK, false);
    el("BUTTON", "Abbrechen", WS_TABSTOP, 292, 444, 90, 28, IDCANCEL, false);
    SetWindowLongPtrW(h, GWLP_USERDATA, Box::into_raw(Box::new((f, ff))) as isize);
    sperren(h);
    if !ctx.is_null() {
        DeactivateActCtx(0, cookie);
    }
    SendMessageW(h, WM_SETICON, ICON_SMALL as usize, a.icon_klein as isize);
    ShowWindow(h, SW_SHOW);
    SetForegroundWindow(h);
    SetFocus(r);
}

// Klappliste nur bei "fest", Minutenfelder nur bei Haken an
unsafe fn sperren(h: HWND) {
    let an = |id| SendMessageW(GetDlgItem(h, id), BM_GETCHECK, 0, 0) == 1;
    EnableWindow(GetDlgItem(h, ID_ECKE), an(ID_FEST) as i32);
    EnableWindow(GetDlgItem(h, ID_MIN), an(ID_AUTO) as i32);
    EnableWindow(GetDlgItem(h, ID_ZUMIN), an(ID_ZU) as i32);
}

unsafe fn feldtext(h: HWND, id: i32) -> String {
    let mut buf = [0u16; 1024];
    let n = GetWindowTextW(GetDlgItem(h, id), buf.as_mut_ptr(), buf.len() as i32) as usize;
    String::from_utf16_lossy(&buf[..n]).trim().to_string()
}

unsafe fn minuten(h: HWND, id: i32) -> u32 {
    feldtext(h, id).parse().unwrap_or(0)
}

// Ordnerauswahl (SHBrowseForFolderW), startet im eingetragenen Ordner
unsafe extern "system" fn wahl_start(hw: HWND, msg: u32, _lp: LPARAM, daten: LPARAM) -> i32 {
    if msg == 1 {
        // BFFM_INITIALIZED -> BFFM_SETSELECTIONW
        SendMessageW(hw, WM_USER + 103, 1, daten);
    }
    0
}

unsafe fn ordner_waehlen(h: HWND) {
    let start = wide(&feldtext(h, ID_ORDNER));
    let titel = wide("Ordner f\u{fc}r Schnellspeichern und automatisches Speichern");
    let mut name = [0u16; 260];
    let mut bi: BROWSEINFOW = zeroed();
    bi.hwndOwner = h;
    bi.pszDisplayName = name.as_mut_ptr();
    bi.lpszTitle = titel.as_ptr();
    bi.ulFlags = BIF_RETURNONLYFSDIRS | BIF_NEWDIALOGSTYLE;
    bi.lpfn = Some(wahl_start);
    bi.lParam = start.as_ptr() as isize;
    let pidl = SHBrowseForFolderW(&bi);
    if pidl.is_null() {
        return;
    }
    let mut pfad = [0u16; 1024];
    if SHGetPathFromIDListW(pidl, pfad.as_mut_ptr()) != 0 {
        SetWindowTextW(GetDlgItem(h, ID_ORDNER), pfad.as_ptr());
    }
    CoTaskMemFree(pidl as *const _);
}

unsafe fn uebernehmen(h: HWND) -> bool {
    let an = |id| SendMessageW(GetDlgItem(h, id), BM_GETCHECK, 0, 0) == 1;
    let min = minuten(h, ID_MIN);
    let zu_min = minuten(h, ID_ZUMIN);
    for (haken, wert, feld) in [(ID_AUTO, min, ID_MIN), (ID_ZU, zu_min, ID_ZUMIN)] {
        if an(haken) && !(1..=120).contains(&wert) {
            MessageBoxW(h, wide("Minuten bitte von 1 bis 120.").as_ptr(), wide("EazyShot").as_ptr(), MB_ICONWARNING);
            SetFocus(GetDlgItem(h, feld));
            return false;
        }
    }
    // Ordner: voller Pfad (C:\... oder \\Server\...); leer oder Standard = Bilder\EazyShot (folgt dem Bilder-Ordner)
    let mut ordner = feldtext(h, ID_ORDNER).trim_end_matches('\\').to_string();
    let b: Vec<char> = ordner.chars().collect();
    let voll = (b.len() >= 3 && b[1] == ':' && b[2] == '\\') || ordner.starts_with("\\\\");
    if !ordner.is_empty() && !voll {
        MessageBoxW(h, wide("Ordner bitte als vollst\u{e4}ndigen Pfad angeben (z. B. C:\\Bilder\\EazyShot).").as_ptr(), wide("EazyShot").as_ptr(), MB_ICONWARNING);
        SetFocus(GetDlgItem(h, ID_ORDNER));
        return false;
    }
    if ordner.eq_ignore_ascii_case(&standard_ordner()) {
        ordner.clear();
    }
    let alt = holen();
    let ecke = SendMessageW(GetDlgItem(h, ID_ECKE), CB_GETCURSEL, 0, 0);
    let sym = SendMessageW(GetDlgItem(h, ID_SYMBOLE), CB_GETCURSEL, 0, 0);
    let e = Einst {
        symbole: if (0..SYMBOLSTILE.len() as isize).contains(&sym) { sym as u32 } else { alt.symbole },
        position: if an(ID_MAUS) { POS_MAUS } else if an(ID_FEST) { POS_FEST } else { POS_STELLE },
        ecke: if (0..5).contains(&ecke) { ecke as u32 } else { alt.ecke },
        auto_an: an(ID_AUTO),
        auto_min: if (1..=120).contains(&min) { min } else { alt.auto_min },
        auto_zu: an(ID_ZU),
        zu_min: if (1..=120).contains(&zu_min) { zu_min } else { alt.zu_min },
        jpg: an(ID_JPG),
        ordner,
        ..alt
    };
    if !schreiben(SCHLUESSEL, &e) {
        MessageBoxW(h, wide("Konnte die Einstellungen nicht speichern (HKCU\\Software\\EazyShot).").as_ptr(), wide("EazyShot").as_ptr(), MB_ICONWARNING);
    }
    *AKTUELL.lock().unwrap() = e;
    true
}

/// fuer die Nachrichtenschleife: Tab, Enter, Esc im Einstellungsfenster
pub unsafe fn dialog_nachricht(m: &MSG) -> bool {
    !FENSTER.is_null() && IsDialogMessageW(FENSTER, m) != 0
}

pub unsafe extern "system" fn einst_proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_COMMAND => {
            let id = (wp & 0xFFFF) as i32;
            match id {
                IDOK => {
                    if uebernehmen(h) {
                        SYMBOL_VORHER = None;
                        DestroyWindow(h);
                        bildfenster_neu();
                    }
                }
                IDCANCEL => {
                    DestroyWindow(h);
                }
                ID_WAHL => ordner_waehlen(h),
                // Klappliste Symbole: jede Auswahl (Pfeiltasten, Mausrad, Klick) sofort in den Bildfenstern zeigen
                ID_SYMBOLE if ((wp >> 16) & 0xFFFF) as u32 == CBN_SELCHANGE => {
                    let sel = SendMessageW(GetDlgItem(h, ID_SYMBOLE), CB_GETCURSEL, 0, 0);
                    if sel >= 0 {
                        symbol_live(sel as u32);
                    }
                }
                ID_STELLE | ID_MAUS | ID_FEST | ID_AUTO | ID_ZU => sperren(h),
                _ => {}
            }
            0
        }
        WM_CTLCOLORSTATIC => {
            SetBkColor(wp as HDC, GetSysColor(COLOR_WINDOW));
            GetSysColorBrush(COLOR_WINDOW) as isize
        }
        WM_CLOSE => {
            DestroyWindow(h);
            0
        }
        WM_DESTROY => {
            FENSTER = null_mut();
            // ohne OK geschlossen: live gezeigten Symbolstil zuruecknehmen
            let vorher = SYMBOL_VORHER;
            SYMBOL_VORHER = None;
            if let Some(v) = vorher {
                symbol_live(v);
            }
            let p = GetWindowLongPtrW(h, GWLP_USERDATA) as *mut (HFONT, HFONT);
            SetWindowLongPtrW(h, GWLP_USERDATA, 0);
            if !p.is_null() {
                let b = Box::from_raw(p);
                DeleteObject(b.0);
                DeleteObject(b.1);
            }
            0
        }
        _ => DefWindowProcW(h, msg, wp, lp),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(l: i32, t: i32, rr: i32, b: i32) -> RECT {
        RECT { left: l, top: t, right: rr, bottom: b }
    }

    #[test]
    fn position() {
        let arbeit = r(0, 0, 1920, 1040);
        let zweiter = r(1920, 0, 3840, 1040);
        let gr = (500, 300);
        let mut e = Einst::standard();
        // an der Stelle, am Rand eingefangen
        assert_eq!(fenster_pos(&e, (100, 200), (0, 0), gr, arbeit, arbeit, 8), (100, 200));
        assert_eq!(fenster_pos(&e, (1700, 900), (0, 0), gr, arbeit, arbeit, 8), (1420, 740));
        assert_eq!(fenster_pos(&e, (-20, -5), (0, 0), gr, arbeit, arbeit, 8), (0, 0));
        // bei der Maus: Mitte unter der Maus, Monitor der Maus
        e.position = POS_MAUS;
        assert_eq!(fenster_pos(&e, (0, 0), (2500, 500), gr, arbeit, zweiter, 8), (2250, 350));
        assert_eq!(fenster_pos(&e, (0, 0), (1930, 10), gr, arbeit, zweiter, 8), (1920, 0));
        // fest
        e.position = POS_FEST;
        let erwartet = [(8, 8), (1412, 8), (8, 732), (1412, 732), (710, 370)];
        for (i, w) in erwartet.iter().enumerate() {
            e.ecke = i as u32;
            assert_eq!(fenster_pos(&e, (0, 0), (0, 0), gr, arbeit, zweiter, 8), *w, "Ecke {}", ECKEN[i]);
        }
        println!("OK Positionen");
    }

    #[test]
    fn registry() {
        let pfad = "Software\\EazyShotPruefung";
        unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, wide(pfad).as_ptr()) };
        // leer = Standard
        assert_eq!(lesen(pfad), Einst::standard());
        let e = Einst {
            position: POS_FEST,
            ecke: 4,
            auto_an: true,
            auto_min: 17,
            auto_zu: true,
            zu_min: 33,
            dicke: 3,
            jpg: true,
            ordner: "D:\\Ablage\\Sch\u{f6}ne Bilder".to_string(),
            eigene: Some(0x12_34AB),
            textgr: 40,
            symbole: 3,
        };
        assert!(schreiben(pfad, &e));
        assert_eq!(lesen(pfad), e);
        // eigene Farbe weg -> Wert geloescht
        assert!(schreiben(pfad, &Einst { eigene: None, ..e.clone() }));
        assert_eq!(dword(pfad, "EigeneFarbe"), None);
        // unsinnige Werte -> Standard je Wert
        let kaputt = Einst { position: 9, ecke: 7, auto_an: false, auto_min: 500, auto_zu: false, zu_min: 0, dicke: 9, ..Einst::standard() };
        assert!(schreiben(pfad, &Einst { auto_min: 120, ..kaputt }));
        let g = lesen(pfad);
        assert_eq!((g.position, g.ecke, g.auto_min, g.zu_min, g.dicke), (POS_STELLE, 3, 120, 1, 3));
        // Ordner leer = Standard Bilder\EazyShot
        assert!(ordner_voll(&g).ends_with("\\EazyShot"), "{}", ordner_voll(&g));
        unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, wide(pfad).as_ptr()) };
        assert_eq!(dword(pfad, "AutoMinuten"), None);
        println!("OK Registry HKCU\\{} geschrieben, gelesen, geloescht; Standardordner {}", pfad, ordner_voll(&g));
    }
}
