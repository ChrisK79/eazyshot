// bild.rs - eigenes Fenster je Screenshot: oben das Bild, unten eine schmale Leiste (links Groesse bzw. Hinweis,
// rechts kleine Symbol-Knoepfe Kopieren / Speichern / Pin = immer oben). Dazu die Einblendung in der Bildschirmmitte.
// Strg+C = nochmal in die Zwischenablage, Strg+S = als PNG speichern, Esc = Fenster schliessen.
// Das Fenster sitzt beim Oeffnen so, dass das Bild genau an der aufgenommenen Stelle liegt.

use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::Graphics::GdiPlus::*;
use windows_sys::Win32::System::Com::CoTaskMemFree;
use windows_sys::Win32::System::SystemInformation::GetLocalTime;
use windows_sys::Win32::UI::Controls::Dialogs::*;
use windows_sys::Win32::UI::HiDpi::GetDpiForWindow;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use crate::{app, in_zwischenablage, rgb, schrift, wide};

pub const KLASSE: &str = "EazyShotBild";
pub const KLASSE_EIN: &str = "EazyShotEinblendung";
const LEISTE: f32 = 36.0; // Hoehe der Leiste unten (bei 100 %)
const RAND: f32 = 8.0; // Abstand Bild zum Fensterrand
const MIN_BREITE: f32 = 340.0;
const KNOPF_B: f32 = 30.0;
const KNOPF_H: f32 = 26.0;

// Symbole aus der Windows-Schrift "Segoe MDL2 Assets" (Windows 10 und 11)
const SYM_KOPIEREN: &str = "\u{E8C8}";
const SYM_SPEICHERN: &str = "\u{E74E}";
const SYM_PIN: &str = "\u{E840}"; // Pinned
const SYM_PIN_AN: &str = "\u{E842}"; // PinnedFill
const SYM_HAKEN: &str = "\u{E73E}";
const TIPPS: [&str; 3] = ["Kopieren (Strg+C)", "Als PNG speichern (Strg+S)", "Immer oben"];

// Hinweis-Zustand (Haken auf dem Knopf, Text links)
const H_KEIN: u8 = 0;
const H_KOPIERT: u8 = 1;
const H_GESPEICHERT: u8 = 2;
const H_FEHLER: u8 = 3;

struct Bild {
    w: i32,
    h: i32,
    pix: Vec<u8>, // BGRA, oben zuerst
    oben: bool,
    hinweis: u8,
    hover: i32, // Knopf unter der Maus, -1 = keiner
    maus_drin: bool,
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

/// Oeffnet ein neues Bildfenster. sx/sy = Bildschirmposition der Auswahl (oben links).
pub unsafe fn oeffnen(pix: Vec<u8>, w: i32, h: i32, sx: i32, sy: i32, arbeit: RECT, scale: f32, kopiert: bool) {
    let a = app();
    let b = Box::new(Bild {
        w,
        h,
        pix,
        oben: false,
        hinweis: if kopiert { H_KEIN } else { H_FEHLER },
        hover: -1,
        maus_drin: false,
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
    // Bild an der aufgenommenen Stelle: Fenster um Rand und Titelleiste nach links/oben versetzt
    let mut x = sx - rand + rc.left;
    let mut y = sy - rand + rc.top;
    x = x.max(arbeit.left).min(arbeit.right - fw);
    y = y.max(arbeit.top).min(arbeit.bottom - fh);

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
        return;
    }
    SendMessageW(hwnd, WM_SETICON, ICON_SMALL as usize, a.icon_klein as isize);
    SendMessageW(hwnd, WM_SETICON, ICON_BIG as usize, a.icon_gross as isize);
    ShowWindow(hwnd, SW_SHOW);
    SetForegroundWindow(hwnd);
}

fn bild_von(h: HWND) -> Option<&'static mut Bild> {
    let p = unsafe { GetWindowLongPtrW(h, GWLP_USERDATA) } as *mut Bild;
    if p.is_null() { None } else { Some(unsafe { &mut *p }) }
}

// Knoepfe rechts in der Leiste unten: 0 Kopieren, 1 Speichern, 2 Pin
fn knoepfe(s: f32, rc: &RECT) -> [RECT; 3] {
    let bw = (KNOPF_B * s) as i32;
    let bh = (KNOPF_H * s) as i32;
    let abst = (4.0 * s) as i32;
    let leiste = (LEISTE * s) as i32;
    let y = rc.bottom - leiste + (leiste - bh) / 2;
    let mut x = rc.right - (8.0 * s) as i32 - 3 * bw - 2 * abst;
    let mut r = [RECT { left: 0, top: 0, right: 0, bottom: 0 }; 3];
    for i in 0..3 {
        r[i] = RECT { left: x, top: y, right: x + bw, bottom: y + bh };
        x += bw + abst;
    }
    r
}

fn treffer(h: HWND, x: i32, y: i32) -> i32 {
    let mut rc: RECT = unsafe { zeroed() };
    unsafe { GetClientRect(h, &mut rc) };
    for (i, r) in knoepfe(skal(h), &rc).iter().enumerate() {
        if x >= r.left && x < r.right && y >= r.top && y < r.bottom {
            return i as i32;
        }
    }
    -1
}

unsafe fn symbolschrift(px: i32) -> HFONT {
    CreateFontW(-px, 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 4, 0, wide("Segoe MDL2 Assets").as_ptr())
}

unsafe fn zeichne(h: HWND, dc: HDC, b: &Bild) {
    let s = skal(h);
    let mut rc: RECT = zeroed();
    GetClientRect(h, &mut rc);
    let leiste = (LEISTE * s) as i32;
    let rand = (RAND * s) as i32;

    // Hintergrund: Bildbereich und Leiste in einem ruhigen Grau, feine Linie ueber der Leiste
    let bg = CreateSolidBrush(rgb(0xF3, 0xF2, 0xEF));
    FillRect(dc, &rc, bg);
    DeleteObject(bg);

    // Knoepfe: nur Symbole, flach; Rahmen/Flaeche nur bei Maus darueber oder wenn aktiv
    let k = knoepfe(s, &rc);
    let sym = symbolschrift((15.0 * s) as i32);
    SetBkMode(dc, TRANSPARENT as _);
    for i in 0..3 {
        let aktiv_pin = i == 2 && b.oben;
        let haken = (i == 0 && b.hinweis == H_KOPIERT) || (i == 1 && b.hinweis == H_GESPEICHERT);
        let fehler = i == 0 && b.hinweis == H_FEHLER;
        let (fuell, rahmen, farbe) = if fehler {
            (Some(rgb(0xFC, 0xEB, 0xEB)), Some(rgb(0xE2, 0x4B, 0x4A)), rgb(0xA3, 0x2D, 0x2D))
        } else if haken {
            (Some(rgb(0xEA, 0xF3, 0xDE)), Some(rgb(0x97, 0xC4, 0x59)), rgb(0x3B, 0x6D, 0x11))
        } else if aktiv_pin {
            (Some(rgb(0xEE, 0xED, 0xFE)), Some(rgb(0x7F, 0x77, 0xDD)), rgb(0x3C, 0x34, 0x89))
        } else if b.hover == i as i32 {
            (Some(rgb(0xE4, 0xE2, 0xDC)), None, rgb(0x2C, 0x2C, 0x2A))
        } else {
            (None, None, rgb(0x44, 0x44, 0x41))
        };
        if let Some(f) = fuell {
            let pinsel = CreateSolidBrush(f);
            let stift = match rahmen {
                Some(r) => CreatePen(PS_SOLID, 1, r),
                None => CreatePen(PS_SOLID, 1, f),
            };
            let ap = SelectObject(dc, pinsel);
            let ast = SelectObject(dc, stift);
            let ecke = (8.0 * s) as i32;
            RoundRect(dc, k[i].left, k[i].top, k[i].right, k[i].bottom, ecke, ecke);
            SelectObject(dc, ap);
            SelectObject(dc, ast);
            DeleteObject(pinsel);
            DeleteObject(stift);
        }
        let zeichen = if haken {
            SYM_HAKEN
        } else {
            match i {
                0 => SYM_KOPIEREN,
                1 => SYM_SPEICHERN,
                _ => if b.oben { SYM_PIN_AN } else { SYM_PIN },
            }
        };
        let af = SelectObject(dc, sym);
        SetTextColor(dc, farbe);
        let mut tr = k[i];
        DrawTextW(dc, wide(zeichen).as_ptr(), -1, &mut tr, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        SelectObject(dc, af);
    }
    DeleteObject(sym);

    // links in der Leiste: Hinweis, Knopf-Erklaerung bei Maus darueber, sonst Groesse
    let (text, farbe) = match b.hinweis {
        H_KOPIERT => ("In der Zwischenablage".to_string(), rgb(0x3B, 0x6D, 0x11)),
        H_GESPEICHERT => ("Gespeichert".to_string(), rgb(0x3B, 0x6D, 0x11)),
        H_FEHLER => ("Zwischenablage war gesperrt - nochmal kopieren".to_string(), rgb(0xA3, 0x2D, 0x2D)),
        _ if b.hover >= 0 => (TIPPS[b.hover as usize].to_string(), rgb(0x44, 0x44, 0x41)),
        _ => (format!("{} x {}", b.w, b.h), rgb(0x88, 0x87, 0x80)),
    };
    let f = schrift((12.0 * s) as i32, false);
    let af = SelectObject(dc, f);
    SetTextColor(dc, farbe);
    let mut gr = RECT { left: rand + (2.0 * s) as i32, top: rc.bottom - leiste, right: k[0].left - (6.0 * s) as i32, bottom: rc.bottom };
    DrawTextW(dc, wide(&text).as_ptr(), -1, &mut gr, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    SelectObject(dc, af);
    DeleteObject(f);

    // Bild: 1:1, bei zu kleinem Fenster verkleinert (Seitenverhaeltnis bleibt)
    let aw = (rc.right - 2 * rand).max(1);
    let ah = (rc.bottom - leiste - rand).max(1);
    let fak = (aw as f32 / b.w as f32).min(ah as f32 / b.h as f32).min(1.0);
    let dw = ((b.w as f32 * fak) as i32).max(1);
    let dh = ((b.h as f32 * fak) as i32).max(1);
    let (bx, by) = (rand, rand);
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
}


unsafe fn kopieren(h: HWND, b: &mut Bild) {
    let ok = in_zwischenablage(h, &b.pix, b.w, b.h);
    b.hinweis = if ok { H_KOPIERT } else { H_FEHLER };
    InvalidateRect(h, null(), 0);
    SetTimer(h, 1, 1600, None);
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
        None => {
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
    if GetSaveFileNameW(&mut of) == 0 {
        return; // abgebrochen
    }
    let n = datei.iter().position(|&c| c == 0).unwrap_or(datei.len());
    let pfad = String::from_utf16_lossy(&datei[..n]);
    if let Some((o, _)) = pfad.rsplit_once('\\') {
        *std::ptr::addr_of_mut!(LETZTER_ORDNER) = Some(o.to_string());
    }
    if png_schreiben(&pfad, b) {
        b.hinweis = H_GESPEICHERT;
        SetWindowTextW(h, wide(&format!("EazyShot - {} x {} - {}", b.w, b.h, pfad)).as_ptr());
    } else {
        MessageBoxW(h, wide(&format!("Konnte nicht speichern:\n{}", pfad)).as_ptr(), wide("EazyShot").as_ptr(), MB_ICONWARNING);
    }
    InvalidateRect(h, null(), 0);
    SetTimer(h, 1, 1600, None);
}

// PNG ueber GDI+ (in Windows enthalten, keine Abhaengigkeit)
unsafe fn png_schreiben(pfad: &str, b: &Bild) -> bool {
    if *std::ptr::addr_of!(GDIP_TOKEN) == 0 {
        let ein = GdiplusStartupInput { GdiplusVersion: 1, DebugEventCallback: 0, SuppressBackgroundThread: 0, SuppressExternalCodecs: 0 };
        let mut tok = 0usize;
        if GdiplusStartup(&mut tok, &ein, null_mut()) != 0 {
            return false;
        }
        *std::ptr::addr_of_mut!(GDIP_TOKEN) = tok;
    }
    let png = windows_sys::core::GUID::from_u128(0x557cf406_1a04_11d3_9a73_0000f81ef32e);
    let mut bmp: *mut GpBitmap = null_mut();
    // PixelFormat32bppRGB = 0x22009 (Alphakanal wird ignoriert)
    if GdipCreateBitmapFromScan0(b.w, b.h, b.w * 4, 0x22009, b.pix.as_ptr(), &mut bmp) != 0 || bmp.is_null() {
        return false;
    }
    let ok = GdipSaveImageToFile(bmp as *mut GpImage, wide(pfad).as_ptr(), &png, null()) == 0;
    GdipDisposeImage(bmp as *mut GpImage);
    ok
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
            // doppelt gepuffert gegen Flackern beim Ziehen der Fenstergroesse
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
        WM_MOUSEMOVE => {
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
            if (lp & 0xFFFF) as u32 == HTCLIENT && treffer(h, p.x, p.y) >= 0 {
                SetCursor(LoadCursorW(null_mut(), IDC_HAND));
                return 1;
            }
            DefWindowProcW(h, msg, wp, lp)
        }
        WM_LBUTTONUP => {
            match treffer(h, px, py) {
                0 => kopieren(h, b),
                1 => speichern(h, b),
                2 => {
                    b.oben = !b.oben;
                    SetWindowPos(h, if b.oben { HWND_TOPMOST } else { HWND_NOTOPMOST }, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE);
                    InvalidateRect(h, null(), 0);
                }
                _ => {}
            }
            0
        }
        WM_KEYDOWN => {
            let strg = GetKeyState(VK_CONTROL as i32) < 0;
            match wp as u16 {
                VK_ESCAPE => {
                    DestroyWindow(h);
                }
                0x43 if strg => kopieren(h, b), // Strg+C
                0x53 if strg => speichern(h, b), // Strg+S
                _ => {}
            }
            0
        }
        WM_TIMER => {
            KillTimer(h, 1);
            if b.hinweis != H_FEHLER {
                b.hinweis = H_KEIN;
                InvalidateRect(h, null(), 0);
            }
            0
        }
        WM_GETMINMAXINFO => {
            let mm = lp as *mut MINMAXINFO;
            let s = skal(h);
            (*mm).ptMinTrackSize.x = (MIN_BREITE * s) as i32;
            (*mm).ptMinTrackSize.y = ((LEISTE + 2.0 * RAND + 60.0) * s) as i32;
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
    // PNG ueber GDI+ schreiben: Datei entsteht im Temp-Ordner, beginnt mit der PNG-Signatur, wird wieder geloescht
    #[test]
    fn png_speichern() {
        let b = super::Bild { w: 3, h: 2, pix: vec![200u8; 3 * 2 * 4], oben: false, hinweis: 0, hover: -1, maus_drin: false };
        let pfad = std::env::temp_dir().join("eazyshot_pruefung.png");
        let p = pfad.to_string_lossy().to_string();
        assert!(unsafe { super::png_schreiben(&p, &b) });
        let d = std::fs::read(&pfad).unwrap();
        let _ = std::fs::remove_file(&pfad);
        assert_eq!(&d[..8], &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]);
        println!("OK PNG {} Bytes", d.len());
    }
}
