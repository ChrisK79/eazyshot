// EazyShot - Bildschirmbereich mit Lupe auswaehlen und direkt in die Zwischenablage kopieren
// Version: 0.7.3 (10.12.2026 14:37)
// Changelog:
// 10.12.2026 14:37 - Einstellungen: Symbolstil wechselt beim Durchblaettern der Klappliste sofort in offenen Bildfenstern (live, Wunsch User); Abbrechen nimmt ihn zurueck, Registry erst bei OK
// 10.12.2026 14:37 - Bildfenster: Bild mit 2 px dunklem Rahmen + Schatten rechts unten (Variante B, Wunsch User), damit es sich vom Fenster abhebt; 5 px mehr Platz unter dem Bild
// 07.12.2026 13:48 - Symbole, Kacheln und Restzeit-x geglaettet per GDI+ (Kantenglaettung, TextRenderingHintAntiAlias) statt GDI RoundRect/DrawTextW - vorher pixelig (Rueckmeldung User)
// 07.12.2026 13:35 - Symbolstil der Knoepfe oben in den Einstellungen waehlbar (Wunsch User): A lila Kacheln, B Kachel je Funktion, C farbige Symbole (Standard, groesser), D helle Kacheln; Registry Symbolstil 0-3
// 07.12.2026 13:22 - Bildfenster: Titelleiste lila (Iconfarbe #534AB7, Schrift weiss, per DWM), Leiste oben (hell-lila) mit Kopieren, Schnellspeichern, Speichern, Pin, Zahnrad links + Restzeiten rechts; Malwerkzeuge in einer Zeile unten; Symbole oben einheitlich lila (Wunsch User)
// 07.12.2026 11:41 - schmale Fenster: Leiste mit zwei Zeilen (oben alle Malwerkzeuge, unten Hinweis/Restzeiten + Kopieren, Schnellspeichern, Speichern, Pin, Zahnrad) statt "..."-Menue (Wunsch User); Text-Werkzeug als Buchstabe "A"; Mindestbreite 384 px; Schalter --menue entfaellt
// 07.12.2026 10:42 - Fenster passend zum Screenshot (schmale Leiste Variante B mit "..."-Menue: X, Farben, eigene Farbe, Strichstaerke, Rueckgaengig, Pin, Restzeiten), Groesse nur im Titel, Titel nach Speichern mit vollem Pfad; Schnellspeichern (Blitz, Strg+Umschalt+S) in Ordner aus den Einstellungen (Standard Bilder\EazyShot, wird angelegt), Speichern-Dialog PNG oder JPG, Dateityp fuer Schnell-/Autospeichern; eigene Farbe (+, Windows-Farbwahl, gemerkt); Text-Werkzeug (tippen, Enter, Esc, Groesse per Knopf/Mausrad); --vorschau-breit, --menue
// 07.12.2026 10:04 - Malwerkzeuge im Bildfenster (Stift, Rechteck, Kreis, X, 4 Farben, Rueckgaengig/Strg+Z), Markierungen beim Kopieren/Speichern eingerechnet; Zahnrad + Tray "Einstellungen..." (einst.rs): Fensterposition, automatisch speichern nach X Minuten in Bilder, automatisch schliessen nach Y Minuten, Restzeit im Titel + x zum Abbrechen, Strichstaerke-Knopf (HKCU\Software\EazyShot); --vorschau mit Beispiel-Markierungen, --vorschau-speichern, --einstellungen
// 07.12.2026 09:31 - Bildfenster: Leiste unten, kleine Symbol-Knoepfe rechts (Kopieren, Speichern, Pin = immer oben), Erklaerung links bei Maus darueber; Einblendung Bildschirmmitte mit Icon (ein-/ausblenden, klickt durch)
// 07.12.2026 09:19 - je Screenshot ein eigenes Fenster (bild.rs): Leiste oben Kopieren / Speichern (PNG) / Immer oben, Strg+C, Strg+S, Esc; Meldung unten rechts entfaellt; neues Icon "Zack-Blitz"
// 07.12.2026 08:38 - umbenannt in EazyShot (eazyshot.exe, Tray, Startmenue EazyShot.lnk, Autostart-Wert EazyShot, Repo ChrisK79/eazyshot); alte Knips- und Knipsy-Eintraege werden beim Start entfernt
// 02.12.2026 13:53 - erste oeffentliche Fassung auf GitHub, neu nummeriert auf 0.1 (intern vorher 1.0 bis 1.4)
// 02.12.2026 13:50 - umbenannt in Knipsy (exe, Tray, Startmenue, Autostart, Repo ChrisK79/knipsy); alte Knips-Eintraege werden beim Start entfernt
// 02.12.2026 13:49 - Autoupdate ueber GitHub Releases ChrisK79/knips (update.rs), Menue "Nach Update suchen"
// 02.12.2026 13:40 - Tray-Menue: Haken "Mit Windows starten" (HKCU Run), Startmenue-Verknuepfung bei jedem Start
// 02.12.2026 13:31 - Druck-Taste belegt (z. B. Greenshot): alle 5 Sekunden neu versuchen, Meldung wenn frei
// 02.12.2026 13:24 - angelegt: Tray-Icon, Druck / Strg+Druck, Lupe (Variante C), Zwischenablage, Meldung
//
// Bedienung: Druck (oder Strg+Druck, oder Linksklick aufs Tray-Icon) friert den Bildschirm ein.
// Bereich mit der Maus aufziehen -> beim Loslassen liegt das Bild in der Zwischenablage und
// ein eigenes Fenster mit dem Bild geht auf (nochmal kopieren, als PNG speichern, immer oben).
// Pfeiltasten = Maus 1 Pixel, Esc / Rechtsklick = Abbruch. Rechtsklick aufs Tray-Icon = Beenden.
#![windows_subsystem = "windows"]

use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::DataExchange::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Com::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleFileNameW;
use windows_sys::Win32::System::Memory::*;
use windows_sys::Win32::System::Registry::*;
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::HiDpi::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

mod bild;
mod einst;
mod update;

pub const VERSION: &str = "0.7.3";
const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const RUN_WERT: &str = "EazyShot";
const ICO: &[u8] = include_bytes!("../eazyshot.ico");
const WM_TRAY: u32 = WM_APP + 1;
const CF_DIB_FMT: u32 = 8;
const ZOOM: i32 = 6;

fn rgb(r: u32, g: u32, b: u32) -> u32 {
    r | (g << 8) | (b << 16)
}
const GRUEN: (u32, u32, u32) = (0x97, 0xC4, 0x59);
const DUNKEL: (u32, u32, u32) = (0x2C, 0x2C, 0x2A);

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}
fn fill(dst: &mut [u16], s: &str) {
    for (i, c) in s.encode_utf16().take(dst.len() - 1).enumerate() {
        dst[i] = c;
    }
}

struct Puffer {
    dc: HDC,
    bmp: HBITMAP,
    alt: HGDIOBJ,
    bits: *mut u8,
}

struct App {
    hinst: HINSTANCE,
    haupt: HWND,
    overlay: HWND,
    icon_klein: HICON,
    icon_gross: HICON,
    taskbar_msg: u32,
    vx: i32,
    vy: i32,
    vw: i32,
    vh: i32,
    hell: Option<Puffer>,
    dunkel: Option<Puffer>,
    rueck: Option<Puffer>,
    zieht: bool,
    start: POINT,
    cur: POINT,
    taste1: bool,
    taste2: bool,
}

static mut APP: *mut App = null_mut();
fn app() -> &'static mut App {
    unsafe { &mut *APP }
}

fn main() {
    unsafe {
        // Einzelinstanz; nach einem Update wartet die neue exe, bis die alte beendet ist
        let nach_update = std::env::args().any(|x| x == "--nach-update");
        let mutex_name = wide("Local\\EazyShotEinzelinstanz");
        let mut versuche = if nach_update { 50 } else { 1 };
        loop {
            let m = CreateMutexW(null(), 1, mutex_name.as_ptr());
            if GetLastError() != ERROR_ALREADY_EXISTS {
                break;
            }
            CloseHandle(m);
            versuche -= 1;
            if versuche == 0 {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(200));
        }
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let hinst = GetModuleHandleW(null());
        let a = Box::new(App {
            hinst,
            haupt: null_mut(),
            overlay: null_mut(),
            icon_klein: icon_aus_ico(GetSystemMetrics(SM_CXSMICON)),
            icon_gross: icon_aus_ico(64),
            taskbar_msg: RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()),
            vx: 0,
            vy: 0,
            vw: 0,
            vh: 0,
            hell: None,
            dunkel: None,
            rueck: None,
            zieht: false,
            start: POINT { x: 0, y: 0 },
            cur: POINT { x: 0, y: 0 },
            taste1: false,
            taste2: false,
        });
        APP = Box::into_raw(a);
        let a = app();

        klasse("EazyShotHaupt", Some(haupt_proc), null_mut(), a.icon_gross);
        klasse("EazyShotOverlay", Some(overlay_proc), LoadCursorW(null_mut(), IDC_CROSS), a.icon_gross);
        klasse(bild::KLASSE, Some(bild::bild_proc), LoadCursorW(null_mut(), IDC_ARROW), a.icon_gross);
        klasse(bild::KLASSE_EIN, Some(bild::ein_proc), LoadCursorW(null_mut(), IDC_ARROW), a.icon_gross);
        klasse(einst::KLASSE, Some(einst::einst_proc), LoadCursorW(null_mut(), IDC_ARROW), a.icon_gross);
        einst::laden();

        a.haupt = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            wide("EazyShotHaupt").as_ptr(),
            wide("EazyShot").as_ptr(),
            WS_POPUP,
            0, 0, 0, 0,
            null_mut(), null_mut(), hinst, null(),
        );
        tray(NIM_ADD);
        alte_eintraege_weg();
        startmenue_verknuepfung();
        if autostart_an() {
            autostart_setzen(true); // Pfad nachziehen, falls die exe verschoben wurde
        }
        update::starten(a.haupt as usize);
        if nach_update {
            sprechblase("EazyShot", &format!("Aktualisiert auf Version {}.", VERSION));
        }
        // --vorschau: Bildfenster (mit Beispiel-Markierungen) + Einblendung mit erzeugtem Beispielbild
        // (ohne Aufnahme, ohne Zwischenablage, speichert nie automatisch); --einstellungen: Einstellungsfenster
        // --vorschau-speichern: wie --vorschau, aber Autospeichern nach den Einstellungen (Pruefung ohne Eingabe-Simulation)
        // --vorschau-breit: breites Beispielbild (alles in einer Zeile, Werkzeug Text aktiv)
        let echt = std::env::args().any(|x| x == "--vorschau-speichern");
        let breit = std::env::args().any(|x| x == "--vorschau-breit");
        if echt || breit || std::env::args().any(|x| x == "--vorschau") {
            let (bw, bh) = if breit { (820i32, 260i32) } else { (360i32, 200i32) };
            let mut pix = vec![255u8; (bw * bh * 4) as usize];
            for y in 0..bh {
                for x in 0..bw {
                    let i = ((y * bw + x) * 4) as usize;
                    pix[i] = (0xB7 - (y * 40 / bh)) as u8;
                    pix[i + 1] = (0x4A + (x * 60 / bw)) as u8;
                    pix[i + 2] = (0x53 + (x * 80 / bw)) as u8;
                }
            }
            let mut arbeit: RECT = zeroed();
            SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut arbeit as *mut RECT as *mut _, 0);
            let scale = GetDpiForSystem() as f32 / 96.0;
            let hb = bild::oeffnen(pix, bw, bh, arbeit.left + 200, arbeit.top + 150, arbeit, scale, true);
            bild::als_vorschau(hb, echt, breit);
            bild::einblenden(bw, bh, true, arbeit, scale);
        }
        if std::env::args().any(|x| x == "--einstellungen") {
            einst::oeffnen();
        }

        if !tasten_holen() {
            sprechblase(
                "EazyShot",
                "Druck-Taste ist belegt (Greenshot, OneDrive oder Windows-Ausschneidetool?). EazyShot versucht es alle 5 Sekunden weiter. Bis dahin: Klick aufs Symbol.",
            );
            SetTimer(a.haupt, 1, 5000, None);
        }

        let mut msg: MSG = zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            if einst::dialog_nachricht(&msg) {
                continue; // Tab, Enter, Esc im Einstellungsfenster
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

// Druck (id 1) und Strg+Druck (id 2) registrieren, fehlende nachholen; true wenn Druck da ist
unsafe fn tasten_holen() -> bool {
    let a = app();
    if !a.taste1 {
        a.taste1 = RegisterHotKey(a.haupt, 1, MOD_NOREPEAT, VK_SNAPSHOT as u32) != 0;
    }
    if !a.taste2 {
        a.taste2 = RegisterHotKey(a.haupt, 2, MOD_CONTROL | MOD_NOREPEAT, VK_SNAPSHOT as u32) != 0;
    }
    a.taste1
}

unsafe fn klasse(name: &str, proc_: WNDPROC, cursor: HCURSOR, icon: HICON) {
    let n = wide(name);
    let mut wc: WNDCLASSW = zeroed();
    wc.lpfnWndProc = proc_;
    wc.hInstance = app().hinst;
    wc.hCursor = cursor;
    wc.hIcon = icon;
    wc.lpszClassName = n.as_ptr();
    if name == einst::KLASSE {
        wc.hbrBackground = (COLOR_WINDOW + 1) as usize as HBRUSH; // Dialogflaeche weiss wie die Steuerelemente
    }
    RegisterClassW(&wc);
    std::mem::forget(n);
}

unsafe fn icon_aus_ico(groesse: i32) -> HICON {
    // ICO-Verzeichnis lesen, naechstgroesseren Eintrag waehlen (PNG-Daten)
    let anzahl = u16::from_le_bytes([ICO[4], ICO[5]]) as usize;
    let mut beste: Option<(i32, usize, usize)> = None;
    for i in 0..anzahl {
        let e = 6 + 16 * i;
        let w = if ICO[e] == 0 { 256 } else { ICO[e] as i32 };
        let len = u32::from_le_bytes([ICO[e + 8], ICO[e + 9], ICO[e + 10], ICO[e + 11]]) as usize;
        let off = u32::from_le_bytes([ICO[e + 12], ICO[e + 13], ICO[e + 14], ICO[e + 15]]) as usize;
        let besser = match beste {
            None => true,
            Some((bw, _, _)) => (w >= groesse && (bw < groesse || w < bw)) || (bw < groesse && w > bw),
        };
        if besser {
            beste = Some((w, off, len));
        }
    }
    let (_, off, len) = beste.unwrap();
    CreateIconFromResourceEx(ICO[off..].as_ptr(), len as u32, 1, 0x30000, groesse, groesse, 0)
}

unsafe fn tray(aktion: u32) {
    let a = app();
    let mut nid: NOTIFYICONDATAW = zeroed();
    nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = a.haupt;
    nid.uID = 1;
    nid.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
    nid.uCallbackMessage = WM_TRAY;
    nid.hIcon = a.icon_klein;
    fill(&mut nid.szTip, &format!("EazyShot {} - Druck = Bereich kopieren", VERSION));
    Shell_NotifyIconW(aktion, &nid);
}

unsafe fn sprechblase(titel: &str, text: &str) {
    let a = app();
    let mut nid: NOTIFYICONDATAW = zeroed();
    nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = a.haupt;
    nid.uID = 1;
    nid.uFlags = NIF_INFO;
    fill(&mut nid.szInfoTitle, titel);
    fill(&mut nid.szInfo, text);
    nid.dwInfoFlags = NIIF_INFO;
    Shell_NotifyIconW(NIM_MODIFY, &nid);
}

unsafe fn menue() {
    let a = app();
    let m = CreatePopupMenu();
    AppendMenuW(m, MF_STRING | MF_GRAYED, 0, wide(&format!("EazyShot {}", VERSION)).as_ptr());
    AppendMenuW(m, MF_SEPARATOR, 0, null());
    AppendMenuW(m, MF_STRING, 10, wide("Bereich aufnehmen\tDruck").as_ptr());
    let haken = if autostart_an() { MF_CHECKED } else { MF_UNCHECKED };
    AppendMenuW(m, MF_STRING | haken, 12, wide("Mit Windows starten").as_ptr());
    AppendMenuW(m, MF_STRING, 14, wide("Einstellungen...").as_ptr());
    AppendMenuW(m, MF_STRING, 13, wide("Nach Update suchen").as_ptr());
    AppendMenuW(m, MF_SEPARATOR, 0, null());
    AppendMenuW(m, MF_STRING, 11, wide("Beenden").as_ptr());
    let mut p: POINT = zeroed();
    GetCursorPos(&mut p);
    SetForegroundWindow(a.haupt);
    let id = TrackPopupMenu(m, TPM_RETURNCMD | TPM_RIGHTBUTTON, p.x, p.y, 0, a.haupt, null());
    DestroyMenu(m);
    match id {
        10 => aufnahme_starten(),
        13 => update::jetzt_pruefen(a.haupt as usize),
        14 => einst::oeffnen(),
        12 => {
            let neu = !autostart_an();
            autostart_setzen(neu);
            sprechblase("EazyShot", if neu { "Startet ab jetzt mit Windows." } else { "Startet nicht mehr mit Windows." });
        }
        11 => {
            tray(NIM_DELETE);
            DestroyWindow(a.haupt);
        }
        _ => {}
    }
}

// ---------- Update einspielen (nie waehrend einer Aufnahme) ----------

unsafe fn update_einspielen() {
    let a = app();
    if !a.overlay.is_null() {
        SetTimer(a.haupt, 2, 30_000, None);
        return;
    }
    let neu = update::NEUE_VERSION.lock().unwrap().clone();
    match update::installieren() {
        Ok(()) => {
            tray(NIM_DELETE);
            DestroyWindow(a.haupt);
        }
        Err(e) => sprechblase("EazyShot - Update", &format!("Update auf {} fehlgeschlagen: {}", neu, e)),
    }
}

// ---------- Autostart und Startmenue ----------

// Vorgaenger hiessen "Knips" (bis 1.3) und "Knipsy" (0.1): deren Autostart-Werte und Startmenue-Verknuepfungen
// entfernen; war dort Autostart an, wird er fuer EazyShot uebernommen
unsafe fn alte_eintraege_weg() {
    for name in ["Knips", "Knipsy"] {
        let alt = wide(name);
        let mut buf = [0u16; 1024];
        let mut cb = (buf.len() * 2) as u32;
        let war_an = RegGetValueW(HKEY_CURRENT_USER, wide(RUN_KEY).as_ptr(), alt.as_ptr(), RRF_RT_REG_SZ, null_mut(), buf.as_mut_ptr() as *mut _, &mut cb) == 0;
        if war_an {
            RegDeleteKeyValueW(HKEY_CURRENT_USER, wide(RUN_KEY).as_ptr(), alt.as_ptr());
            autostart_setzen(true);
        }
        if let Ok(appdata) = std::env::var("APPDATA") {
            let _ = std::fs::remove_file(format!("{}\\Microsoft\\Windows\\Start Menu\\Programs\\{}.lnk", appdata, name));
        }
    }
}

fn exe_pfad() -> String {
    let mut buf = [0u16; 1024];
    let n = unsafe { GetModuleFileNameW(null_mut(), buf.as_mut_ptr(), buf.len() as u32) } as usize;
    String::from_utf16_lossy(&buf[..n])
}

unsafe fn autostart_an() -> bool {
    let mut buf = [0u16; 1024];
    let mut cb = (buf.len() * 2) as u32;
    RegGetValueW(
        HKEY_CURRENT_USER,
        wide(RUN_KEY).as_ptr(),
        wide(RUN_WERT).as_ptr(),
        RRF_RT_REG_SZ,
        null_mut(),
        buf.as_mut_ptr() as *mut _,
        &mut cb,
    ) == 0
}

unsafe fn autostart_setzen(an: bool) {
    if an {
        let wert = wide(&format!("\"{}\"", exe_pfad()));
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            wide(RUN_KEY).as_ptr(),
            wide(RUN_WERT).as_ptr(),
            REG_SZ,
            wert.as_ptr() as *const _,
            (wert.len() * 2) as u32,
        );
    } else {
        RegDeleteKeyValueW(HKEY_CURRENT_USER, wide(RUN_KEY).as_ptr(), wide(RUN_WERT).as_ptr());
    }
}

// Verknuepfung %APPDATA%\Microsoft\Windows\Start Menu\Programs\EazyShot.lnk per IShellLinkW (COM-Vtable von Hand)
unsafe fn vt(obj: *mut core::ffi::c_void, idx: usize) -> *const core::ffi::c_void {
    let tab = *(obj as *const *const *const core::ffi::c_void);
    *tab.add(idx)
}

unsafe fn startmenue_verknuepfung() {
    let appdata = match std::env::var("APPDATA") {
        Ok(v) => v,
        Err(_) => return,
    };
    let lnk = format!("{}\\Microsoft\\Windows\\Start Menu\\Programs\\EazyShot.lnk", appdata);
    let exe = exe_pfad();
    let ordner = exe.rsplit_once('\\').map(|x| x.0.to_string()).unwrap_or_default();
    let clsid_shelllink = windows_sys::core::GUID::from_u128(0x00021401_0000_0000_c000_000000000046);
    let iid_shelllinkw = windows_sys::core::GUID::from_u128(0x000214f9_0000_0000_c000_000000000046);
    let iid_persistfile = windows_sys::core::GUID::from_u128(0x0000010b_0000_0000_c000_000000000046);
    CoInitializeEx(null(), COINIT_APARTMENTTHREADED as u32);
    let mut sl: *mut core::ffi::c_void = null_mut();
    if CoCreateInstance(&clsid_shelllink, null_mut(), CLSCTX_INPROC_SERVER, &iid_shelllinkw, &mut sl) != 0 || sl.is_null() {
        return;
    }
    type Set1 = unsafe extern "system" fn(*mut core::ffi::c_void, *const u16) -> i32;
    type SetIcon = unsafe extern "system" fn(*mut core::ffi::c_void, *const u16, i32) -> i32;
    type Qi = unsafe extern "system" fn(*mut core::ffi::c_void, *const windows_sys::core::GUID, *mut *mut core::ffi::c_void) -> i32;
    type Rel = unsafe extern "system" fn(*mut core::ffi::c_void) -> u32;
    type Save = unsafe extern "system" fn(*mut core::ffi::c_void, *const u16, i32) -> i32;
    let we = wide(&exe);
    let wo = wide(&ordner);
    let wd = wide("Screenshot mit Lupe direkt in die Zwischenablage (Druck-Taste)");
    std::mem::transmute::<_, Set1>(vt(sl, 20))(sl, we.as_ptr()); // SetPath
    std::mem::transmute::<_, Set1>(vt(sl, 9))(sl, wo.as_ptr()); // SetWorkingDirectory
    std::mem::transmute::<_, Set1>(vt(sl, 7))(sl, wd.as_ptr()); // SetDescription
    std::mem::transmute::<_, SetIcon>(vt(sl, 17))(sl, we.as_ptr(), 0); // SetIconLocation
    let mut pf: *mut core::ffi::c_void = null_mut();
    if std::mem::transmute::<_, Qi>(vt(sl, 0))(sl, &iid_persistfile, &mut pf) == 0 && !pf.is_null() {
        let wl = wide(&lnk);
        std::mem::transmute::<_, Save>(vt(pf, 6))(pf, wl.as_ptr(), 1); // IPersistFile::Save
        std::mem::transmute::<_, Rel>(vt(pf, 2))(pf);
    }
    std::mem::transmute::<_, Rel>(vt(sl, 2))(sl);
}

unsafe extern "system" fn haupt_proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let a = app();
    match msg {
        WM_HOTKEY => {
            aufnahme_starten();
            0
        }
        update::WM_UPDATE => {
            match wp {
                update::BEREIT => update_einspielen(),
                update::AKTUELL => sprechblase("EazyShot", &format!("EazyShot {} ist aktuell.", VERSION)),
                _ => sprechblase("EazyShot - Update", &update::FEHLERTEXT.lock().unwrap().clone()),
            }
            0
        }
        WM_TIMER if wp == 2 => {
            KillTimer(h, 2);
            update_einspielen();
            0
        }
        WM_TIMER => {
            if tasten_holen() && a.taste2 {
                KillTimer(h, 1);
                sprechblase("EazyShot", "Druck-Taste ist jetzt frei und gehoert EazyShot.");
            }
            0
        }
        WM_TRAY => {
            match (lp & 0xFFFF) as u32 {
                WM_LBUTTONUP => aufnahme_starten(),
                WM_RBUTTONUP | WM_CONTEXTMENU => menue(),
                _ => {}
            }
            0
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        _ => {
            if msg == a.taskbar_msg && a.taskbar_msg != 0 {
                tray(NIM_ADD);
            }
            DefWindowProcW(h, msg, wp, lp)
        }
    }
}

// ---------- Aufnahme ----------

unsafe fn puffer(ref_dc: HDC, w: i32, h: i32) -> Puffer {
    let mut bi: BITMAPINFO = zeroed();
    bi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
    bi.bmiHeader.biWidth = w;
    bi.bmiHeader.biHeight = -h;
    bi.bmiHeader.biPlanes = 1;
    bi.bmiHeader.biBitCount = 32;
    let mut bits: *mut core::ffi::c_void = null_mut();
    let bmp = CreateDIBSection(ref_dc, &bi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
    let dc = CreateCompatibleDC(ref_dc);
    let alt = SelectObject(dc, bmp);
    Puffer { dc, bmp, alt, bits: bits as *mut u8 }
}

unsafe fn puffer_frei(p: Option<Puffer>) {
    if let Some(p) = p {
        SelectObject(p.dc, p.alt);
        DeleteObject(p.bmp);
        DeleteDC(p.dc);
    }
}

unsafe fn aufnahme_starten() {
    let a = app();
    if !a.overlay.is_null() {
        return;
    }
    a.vx = GetSystemMetrics(SM_XVIRTUALSCREEN);
    a.vy = GetSystemMetrics(SM_YVIRTUALSCREEN);
    a.vw = GetSystemMetrics(SM_CXVIRTUALSCREEN);
    a.vh = GetSystemMetrics(SM_CYVIRTUALSCREEN);
    let screen = GetDC(null_mut());
    let hell = puffer(screen, a.vw, a.vh);
    BitBlt(hell.dc, 0, 0, a.vw, a.vh, screen, a.vx, a.vy, SRCCOPY | CAPTUREBLT);
    let dunkel = puffer(screen, a.vw, a.vh);
    let rueck = puffer(screen, a.vw, a.vh);
    ReleaseDC(null_mut(), screen);
    GdiFlush();
    // abgedunkelte Kopie (ca. 45 % Helligkeit)
    let n = (a.vw as usize) * (a.vh as usize) * 4;
    let src = std::slice::from_raw_parts(hell.bits, n);
    let dst = std::slice::from_raw_parts_mut(dunkel.bits, n);
    for i in 0..n {
        dst[i] = ((src[i] as u32 * 115) >> 8) as u8;
    }
    a.hell = Some(hell);
    a.dunkel = Some(dunkel);
    a.rueck = Some(rueck);
    a.zieht = false;
    let mut p: POINT = zeroed();
    GetCursorPos(&mut p);
    a.cur = POINT { x: p.x - a.vx, y: p.y - a.vy };

    a.overlay = CreateWindowExW(
        WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
        wide("EazyShotOverlay").as_ptr(),
        wide("EazyShot").as_ptr(),
        WS_POPUP,
        a.vx, a.vy, a.vw, a.vh,
        null_mut(), null_mut(), a.hinst, null(),
    );
    ShowWindow(a.overlay, SW_SHOW);
    SetForegroundWindow(a.overlay);
    SetFocus(a.overlay);
}

unsafe fn aufnahme_ende() {
    let a = app();
    if !a.overlay.is_null() {
        let o = a.overlay;
        a.overlay = null_mut();
        DestroyWindow(o);
    }
    puffer_frei(a.hell.take());
    puffer_frei(a.dunkel.take());
    puffer_frei(a.rueck.take());
}

fn auswahl(a: &App) -> RECT {
    RECT {
        left: a.start.x.min(a.cur.x),
        top: a.start.y.min(a.cur.y),
        right: a.start.x.max(a.cur.x) + 1,
        bottom: a.start.y.max(a.cur.y) + 1,
    }
}

// Monitor unter einem Punkt (Client-Koordinaten): Rechteck in Client-Koordinaten, Arbeitsbereich, Skalierung
unsafe fn monitor(a: &App, x: i32, y: i32) -> (RECT, RECT, f32) {
    let hm = MonitorFromPoint(POINT { x: x + a.vx, y: y + a.vy }, MONITOR_DEFAULTTONEAREST);
    let mut mi: MONITORINFO = zeroed();
    mi.cbSize = size_of::<MONITORINFO>() as u32;
    GetMonitorInfoW(hm, &mut mi);
    let (mut dx, mut dy) = (96u32, 96u32);
    GetDpiForMonitor(hm, MDT_EFFECTIVE_DPI, &mut dx, &mut dy);
    let r = mi.rcMonitor;
    (
        RECT { left: r.left - a.vx, top: r.top - a.vy, right: r.right - a.vx, bottom: r.bottom - a.vy },
        mi.rcWork,
        dx as f32 / 96.0,
    )
}

unsafe fn schrift(px: i32, fett: bool) -> HFONT {
    CreateFontW(
        -px, 0, 0, 0,
        if fett { 600 } else { 400 },
        0, 0, 0, 1, 0, 0, 5, 0,
        wide("Segoe UI").as_ptr(),
    )
}

unsafe fn zeichnen(a: &App) {
    let rueck = a.rueck.as_ref().unwrap();
    let hell = a.hell.as_ref().unwrap();
    let dunkel = a.dunkel.as_ref().unwrap();
    let dc = rueck.dc;
    let gruen = rgb(GRUEN.0, GRUEN.1, GRUEN.2);
    BitBlt(dc, 0, 0, a.vw, a.vh, dunkel.dc, 0, 0, SRCCOPY);

    let leer = GetStockObject(NULL_BRUSH);
    if a.zieht {
        let r = auswahl(a);
        BitBlt(dc, r.left, r.top, r.right - r.left, r.bottom - r.top, hell.dc, r.left, r.top, SRCCOPY);
        let pen = CreatePen(PS_SOLID, 1, gruen);
        let ap = SelectObject(dc, pen);
        let ab = SelectObject(dc, leer);
        Rectangle(dc, r.left - 1, r.top - 1, r.right + 1, r.bottom + 1);
        SelectObject(dc, ap);
        SelectObject(dc, ab);
        DeleteObject(pen);
    }

    // gestrichelte Linien quer ueber den Bildschirm
    let (cx, cy) = (a.cur.x, a.cur.y);
    SetBkMode(dc, TRANSPARENT as _);
    let pen = CreatePen(PS_DOT, 1, gruen);
    let ap = SelectObject(dc, pen);
    MoveToEx(dc, 0, cy, null_mut());
    LineTo(dc, a.vw, cy);
    MoveToEx(dc, cx, 0, null_mut());
    LineTo(dc, cx, a.vh);
    SelectObject(dc, ap);
    DeleteObject(pen);

    // Lupe
    let (mon, _, scale) = monitor(a, cx, cy);
    let mut s = ((150.0 * scale) / ZOOM as f32) as i32;
    if s % 2 == 0 {
        s += 1;
    }
    let m = s * ZOOM;
    let gap = (22.0 * scale) as i32;
    let mut mx = cx + gap;
    let mut my = cy + gap;
    if mx + m > mon.right {
        mx = cx - gap - m;
    }
    if my + m > mon.bottom {
        my = cy - gap - m;
    }
    let rgn = CreateEllipticRgn(mx, my, mx + m + 1, my + m + 1);
    SelectClipRgn(dc, rgn);
    let bg = CreateSolidBrush(rgb(DUNKEL.0, DUNKEL.1, DUNKEL.2));
    FillRect(dc, &RECT { left: mx, top: my, right: mx + m, bottom: my + m }, bg);
    // Quellbereich, am Rand des Gesamtbildes abgeschnitten
    let sx = cx - s / 2;
    let sy = cy - s / 2;
    let x0 = sx.max(0);
    let y0 = sy.max(0);
    let x1 = (sx + s).min(a.vw);
    let y1 = (sy + s).min(a.vh);
    if x1 > x0 && y1 > y0 {
        SetStretchBltMode(dc, COLORONCOLOR);
        StretchBlt(
            dc,
            mx + (x0 - sx) * ZOOM,
            my + (y0 - sy) * ZOOM,
            (x1 - x0) * ZOOM,
            (y1 - y0) * ZOOM,
            hell.dc, x0, y0, x1 - x0, y1 - y0, SRCCOPY,
        );
    }
    // Fadenkreuz in der Lupe, Mittelpixel umrandet
    let zx = mx + (s / 2) * ZOOM;
    let zy = my + (s / 2) * ZOOM;
    let pen = CreatePen(PS_SOLID, 1, gruen);
    let ap = SelectObject(dc, pen);
    let ab = SelectObject(dc, leer);
    MoveToEx(dc, mx, zy + ZOOM / 2, null_mut());
    LineTo(dc, zx, zy + ZOOM / 2);
    MoveToEx(dc, zx + ZOOM, zy + ZOOM / 2, null_mut());
    LineTo(dc, mx + m, zy + ZOOM / 2);
    MoveToEx(dc, zx + ZOOM / 2, my, null_mut());
    LineTo(dc, zx + ZOOM / 2, zy);
    MoveToEx(dc, zx + ZOOM / 2, zy + ZOOM, null_mut());
    LineTo(dc, zx + ZOOM / 2, my + m);
    Rectangle(dc, zx - 1, zy - 1, zx + ZOOM + 1, zy + ZOOM + 1);
    SelectObject(dc, ap);
    DeleteObject(pen);
    // Beschriftung unten in der Lupe
    let text = if a.zieht {
        let r = auswahl(a);
        format!("{} x {}", r.right - r.left, r.bottom - r.top)
    } else {
        format!("{}, {}", cx + a.vx, cy + a.vy)
    };
    let th = (20.0 * scale) as i32;
    let tr = RECT { left: mx + m / 5, top: my + m * 72 / 100, right: mx + m - m / 5, bottom: my + m * 72 / 100 + th };
    FillRect(dc, &tr, bg);
    let f = schrift((12.0 * scale) as i32, false);
    let af = SelectObject(dc, f);
    SetTextColor(dc, rgb(255, 255, 255));
    let mut tr2 = tr;
    let w = wide(&text);
    DrawTextW(dc, w.as_ptr(), -1, &mut tr2, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
    SelectObject(dc, af);
    DeleteObject(f);
    DeleteObject(bg);
    SelectClipRgn(dc, null_mut());
    DeleteObject(rgn);
    // Rand der Lupe
    let pen = CreatePen(PS_SOLID, (2.0 * scale).max(2.0) as i32, gruen);
    let ap = SelectObject(dc, pen);
    Ellipse(dc, mx, my, mx + m + 1, my + m + 1);
    SelectObject(dc, ap);
    SelectObject(dc, ab);
    DeleteObject(pen);
}

// Auswahl aus dem eingefrorenen Bild kopieren: BGRA, oben zuerst, Alpha 255
unsafe fn ausschnitt(a: &App, r: RECT) -> Vec<u8> {
    let hell = a.hell.as_ref().unwrap();
    let w = (r.right - r.left) as usize;
    let h = (r.bottom - r.top) as usize;
    let quelle = std::slice::from_raw_parts(hell.bits, (a.vw as usize) * (a.vh as usize) * 4);
    let mut pix = vec![0u8; w * h * 4];
    for y in 0..h {
        let s0 = ((r.top as usize + y) * a.vw as usize + r.left as usize) * 4;
        pix[y * w * 4..(y + 1) * w * 4].copy_from_slice(&quelle[s0..s0 + w * 4]);
    }
    for i in (3..pix.len()).step_by(4) {
        pix[i] = 255;
    }
    pix
}

// Bild (BGRA, oben zuerst) als 24-Bit-DIB in die Zwischenablage
pub(crate) unsafe fn in_zwischenablage(owner: HWND, pix: &[u8], w: i32, h: i32) -> bool {
    let stride = ((w * 3 + 3) & !3) as usize;
    let kopf = size_of::<BITMAPINFOHEADER>();
    let groesse = kopf + stride * h as usize;
    let hmem = GlobalAlloc(GMEM_MOVEABLE, groesse);
    if hmem.is_null() {
        return false;
    }
    let p = GlobalLock(hmem) as *mut u8;
    let bih = p as *mut BITMAPINFOHEADER;
    *bih = zeroed();
    (*bih).biSize = kopf as u32;
    (*bih).biWidth = w;
    (*bih).biHeight = h;
    (*bih).biPlanes = 1;
    (*bih).biBitCount = 24;
    (*bih).biSizeImage = (stride * h as usize) as u32;
    let daten = std::slice::from_raw_parts_mut(p.add(kopf), stride * h as usize);
    for zeile in 0..h as usize {
        let sy = h as usize - 1 - zeile;
        let s0 = sy * w as usize * 4;
        let d0 = zeile * stride;
        for x in 0..w as usize {
            daten[d0 + x * 3] = pix[s0 + x * 4];
            daten[d0 + x * 3 + 1] = pix[s0 + x * 4 + 1];
            daten[d0 + x * 3 + 2] = pix[s0 + x * 4 + 2];
        }
    }
    GlobalUnlock(hmem);
    let mut offen = false;
    for _ in 0..10 {
        if OpenClipboard(owner) != 0 {
            offen = true;
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(30));
    }
    if !offen {
        GlobalFree(hmem);
        return false;
    }
    EmptyClipboard();
    let ok = !SetClipboardData(CF_DIB_FMT, hmem).is_null();
    CloseClipboard();
    if !ok {
        GlobalFree(hmem);
    }
    ok
}

unsafe extern "system" fn overlay_proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let a = app();
    let px = (lp & 0xFFFF) as i16 as i32;
    let py = ((lp >> 16) & 0xFFFF) as i16 as i32;
    match msg {
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = zeroed();
            let dc = BeginPaint(h, &mut ps);
            if a.rueck.is_some() {
                zeichnen(a);
                let r = ps.rcPaint;
                BitBlt(dc, r.left, r.top, r.right - r.left, r.bottom - r.top, a.rueck.as_ref().unwrap().dc, r.left, r.top, SRCCOPY);
            }
            EndPaint(h, &ps);
            0
        }
        WM_MOUSEMOVE => {
            a.cur = POINT { x: px, y: py };
            InvalidateRect(h, null(), 0);
            0
        }
        WM_LBUTTONDOWN => {
            a.zieht = true;
            a.start = POINT { x: px, y: py };
            a.cur = a.start;
            SetCapture(h);
            InvalidateRect(h, null(), 0);
            0
        }
        WM_LBUTTONUP => {
            if a.zieht {
                ReleaseCapture();
                a.cur = POINT { x: px, y: py };
                let r = auswahl(a);
                let (w, hh) = (r.right - r.left, r.bottom - r.top);
                if w >= 3 && hh >= 3 {
                    let pix = ausschnitt(a, r);
                    let ok = in_zwischenablage(a.haupt, &pix, w, hh);
                    let (_, arbeit, scale) = monitor(a, r.left, r.top);
                    let (sx, sy) = (a.vx + r.left, a.vy + r.top);
                    aufnahme_ende();
                    bild::oeffnen(pix, w, hh, sx, sy, arbeit, scale, ok);
                    bild::einblenden(w, hh, ok, arbeit, scale);
                } else {
                    a.zieht = false;
                    InvalidateRect(h, null(), 0);
                }
            }
            0
        }
        WM_RBUTTONUP => {
            abbruch(h);
            0
        }
        WM_KEYDOWN => {
            let mut p: POINT = zeroed();
            GetCursorPos(&mut p);
            match wp as u16 {
                VK_ESCAPE => abbruch(h),
                VK_LEFT => { SetCursorPos(p.x - 1, p.y); }
                VK_RIGHT => { SetCursorPos(p.x + 1, p.y); }
                VK_UP => { SetCursorPos(p.x, p.y - 1); }
                VK_DOWN => { SetCursorPos(p.x, p.y + 1); }
                _ => {}
            }
            0
        }
        WM_DPICHANGED => 0,
        WM_DESTROY => {
            if a.overlay == h {
                a.overlay = null_mut();
                puffer_frei(a.hell.take());
                puffer_frei(a.dunkel.take());
                puffer_frei(a.rueck.take());
            }
            0
        }
        _ => DefWindowProcW(h, msg, wp, lp),
    }
}

unsafe fn abbruch(h: HWND) {
    let a = app();
    if a.zieht {
        a.zieht = false;
        ReleaseCapture();
        InvalidateRect(h, null(), 0);
    } else {
        aufnahme_ende();
    }
}

