// einst.rs - Einstellungen: Werte in HKCU\Software\EazyShot (DWORD), Fensterposition berechnen,
// kleines Einstellungsfenster (Win32-Steuerelemente, Optik ueber Aktivierungskontext comctl32 v6).

use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};
use std::sync::Mutex;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::ApplicationInstallationAndServicing::*;
use windows_sys::Win32::System::Registry::*;
use windows_sys::Win32::UI::HiDpi::GetDpiForMonitor;
use windows_sys::Win32::UI::HiDpi::MDT_EFFECTIVE_DPI;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{EnableWindow, SetFocus};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use crate::{app, schrift, wide};

pub const SCHLUESSEL: &str = "Software\\EazyShot";
pub const KLASSE: &str = "EazyShotEinstellungen";

// Fenster oeffnen: 0 = an der aufgenommenen Stelle, 1 = bei der Maus, 2 = fest (Ecke)
pub const POS_STELLE: u32 = 0;
pub const POS_MAUS: u32 = 1;
pub const POS_FEST: u32 = 2;
pub const ECKEN: [&str; 5] = ["oben links", "oben rechts", "unten links", "unten rechts", "Mitte"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Einst {
    pub position: u32,
    pub ecke: u32,
    pub auto_an: bool,
    pub auto_min: u32,
    pub auto_zu: bool,
    pub zu_min: u32,
    pub dicke: u32, // Strichstaerke-Index 0..3 (zuletzt gewaehlt)
}

impl Einst {
    pub const fn standard() -> Einst {
        Einst { position: POS_STELLE, ecke: 3, auto_an: false, auto_min: 5, auto_zu: false, zu_min: 7, dicke: 1 }
    }
}

static AKTUELL: Mutex<Einst> = Mutex::new(Einst::standard());
static mut FENSTER: HWND = null_mut();

pub fn holen() -> Einst {
    *AKTUELL.lock().unwrap()
}

/// Strichstaerke aus dem Bildfenster merken (gilt fuer neue Fenster und den naechsten Start)
pub fn dicke_merken(d: u32) {
    let mut e = holen();
    e.dicke = d.min(3);
    *AKTUELL.lock().unwrap() = e;
    schreiben(SCHLUESSEL, &e);
}

/// beim Start: Werte aus der Registry lesen
pub fn laden() {
    *AKTUELL.lock().unwrap() = lesen(SCHLUESSEL);
}

fn dword(pfad: &str, name: &str) -> Option<u32> {
    let mut v = 0u32;
    let mut cb = 4u32;
    let r = unsafe {
        RegGetValueW(HKEY_CURRENT_USER, wide(pfad).as_ptr(), wide(name).as_ptr(), RRF_RT_REG_DWORD, null_mut(), &mut v as *mut u32 as *mut _, &mut cb)
    };
    if r == 0 { Some(v) } else { None }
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
    Einst { position, ecke, auto_an, auto_min, auto_zu, zu_min, dicke }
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
        ] {
            ok &= RegSetValueExW(k, wide(name).as_ptr(), 0, REG_DWORD, &wert as *const u32 as *const u8, 4) == 0;
        }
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
    let (cw, ch) = (z(400.0), z(338.0));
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
    el("STATIC", "Automatisch", 0, 20, 142, 360, 20, 0, true);
    let c1 = el("BUTTON", "nach", bs(BS_AUTOCHECKBOX) | WS_TABSTOP | WS_GROUP, 32, 170, 60, 22, ID_AUTO, false);
    let ed = el("EDIT", &e.auto_min.to_string(), bs(ES_NUMBER) | bs(ES_CENTER) | WS_BORDER | WS_TABSTOP, 94, 170, 44, 22, ID_MIN, false);
    SendMessageW(ed, windows_sys::Win32::UI::Controls::EM_LIMITTEXT, 3, 0);
    el("STATIC", "Minuten als PNG in \"Bilder\" speichern", 0, 146, 173, 240, 20, 0, false);
    let c2 = el("BUTTON", "nach", bs(BS_AUTOCHECKBOX) | WS_TABSTOP, 32, 198, 60, 22, ID_ZU, false);
    let ed2 = el("EDIT", &e.zu_min.to_string(), bs(ES_NUMBER) | bs(ES_CENTER) | WS_BORDER | WS_TABSTOP, 94, 198, 44, 22, ID_ZUMIN, false);
    SendMessageW(ed2, windows_sys::Win32::UI::Controls::EM_LIMITTEXT, 3, 0);
    el("STATIC", "Minuten Fenster schlie\u{df}en", 0, 146, 201, 240, 20, 0, false);
    SendMessageW(c1, BM_SETCHECK, e.auto_an as usize, 0);
    SendMessageW(c2, BM_SETCHECK, e.auto_zu as usize, 0);
    el("STATIC", "Datei: EazyShot_JJJJ-MM-TT_hhmmss.png", 0, 52, 228, 330, 20, 0, false);
    el("STATIC", "Mit Speichern: schlie\u{df}t nur, wenn das Bild gespeichert ist.", 0, 52, 248, 330, 20, 0, false);
    el("STATIC", "", 0x10 /* SS_ETCHEDHORZ */, 20, 278, 360, 2, 0, false);
    el("BUTTON", "OK", bs(BS_DEFPUSHBUTTON) | WS_TABSTOP | WS_GROUP, 196, 294, 90, 28, IDOK, false);
    el("BUTTON", "Abbrechen", WS_TABSTOP, 292, 294, 90, 28, IDCANCEL, false);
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

unsafe fn minuten(h: HWND, id: i32) -> u32 {
    let mut buf = [0u16; 8];
    let n = GetWindowTextW(GetDlgItem(h, id), buf.as_mut_ptr(), 8) as usize;
    String::from_utf16_lossy(&buf[..n]).trim().parse().unwrap_or(0)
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
    let alt = holen();
    let ecke = SendMessageW(GetDlgItem(h, ID_ECKE), CB_GETCURSEL, 0, 0);
    let e = Einst {
        position: if an(ID_MAUS) { POS_MAUS } else if an(ID_FEST) { POS_FEST } else { POS_STELLE },
        ecke: if (0..5).contains(&ecke) { ecke as u32 } else { alt.ecke },
        auto_an: an(ID_AUTO),
        auto_min: if (1..=120).contains(&min) { min } else { alt.auto_min },
        auto_zu: an(ID_ZU),
        zu_min: if (1..=120).contains(&zu_min) { zu_min } else { alt.zu_min },
        dicke: alt.dicke,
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
                        DestroyWindow(h);
                    }
                }
                IDCANCEL => {
                    DestroyWindow(h);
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
        let e = Einst { position: POS_FEST, ecke: 4, auto_an: true, auto_min: 17, auto_zu: true, zu_min: 33, dicke: 3 };
        assert!(schreiben(pfad, &e));
        assert_eq!(lesen(pfad), e);
        // unsinnige Werte -> Standard je Wert
        let kaputt = Einst { position: 9, ecke: 7, auto_an: false, auto_min: 500, auto_zu: false, zu_min: 0, dicke: 9 };
        assert!(schreiben(pfad, &Einst { auto_min: 120, ..kaputt }));
        let g = lesen(pfad);
        assert_eq!((g.position, g.ecke, g.auto_min, g.zu_min, g.dicke), (POS_STELLE, 3, 120, 1, 3));
        unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, wide(pfad).as_ptr()) };
        assert_eq!(dword(pfad, "AutoMinuten"), None);
        println!("OK Registry HKCU\\{} geschrieben, gelesen, geloescht", pfad);
    }
}
