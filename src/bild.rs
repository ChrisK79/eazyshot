// bild.rs - eigenes Fenster je Screenshot: Leiste oben (Kopieren, Speichern, Immer oben), darunter das Bild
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
const LEISTE: f32 = 44.0; // Hoehe der Leiste (bei 100 %)
const RAND: f32 = 8.0; // Abstand Bild zum Fensterrand
const MIN_BREITE: f32 = 440.0; // Leiste samt Groessenangabe muss ganz sichtbar sein

// Hinweis-Zustand des Kopieren-Knopfs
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
        hinweis: if kopiert { H_KOPIERT } else { H_FEHLER },
        hover: -1,
        maus_drin: false,
    });
    let leiste = (LEISTE * scale) as i32;
    let rand = (RAND * scale) as i32;
    let stil = WS_OVERLAPPEDWINDOW;
    // Client-Groesse: Bild 1:1, mindestens so breit wie die Leiste, hoechstens 90 % des Arbeitsbereichs
    let mut cw = (w + 2 * rand).max((MIN_BREITE * scale) as i32);
    let mut ch = h + leiste + 2 * rand;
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
    // Bild an der aufgenommenen Stelle: Fenster um Rand, Leiste und Titelleiste nach links/oben versetzt
    let mut x = sx - rand + rc.left;
    let mut y = sy - leiste - rand + rc.top;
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
    SetTimer(hwnd, 1, 1600, None);
}

fn bild_von(h: HWND) -> Option<&'static mut Bild> {
    let p = unsafe { GetWindowLongPtrW(h, GWLP_USERDATA) } as *mut Bild;
    if p.is_null() { None } else { Some(unsafe { &mut *p }) }
}

// Knoepfe in Client-Koordinaten: 0 Kopieren, 1 Speichern, 2 Immer oben
fn knoepfe(s: f32) -> [RECT; 3] {
    let y = (7.0 * s) as i32;
    let hh = (30.0 * s) as i32;
    let breiten = [118.0, 104.0, 112.0];
    let mut x = (8.0 * s) as i32;
    let mut r = [RECT { left: 0, top: 0, right: 0, bottom: 0 }; 3];
    for i in 0..3 {
        let bw = (breiten[i] * s) as i32;
        r[i] = RECT { left: x, top: y, right: x + bw, bottom: y + hh };
        x += bw + (6.0 * s) as i32;
    }
    r
}

fn treffer(s: f32, x: i32, y: i32) -> i32 {
    for (i, r) in knoepfe(s).iter().enumerate() {
        if x >= r.left && x < r.right && y >= r.top && y < r.bottom {
            return i as i32;
        }
    }
    -1
}

unsafe fn zeichne(h: HWND, dc: HDC, b: &Bild) {
    let s = skal(h);
    let mut rc: RECT = zeroed();
    GetClientRect(h, &mut rc);
    let leiste = (LEISTE * s) as i32;
    let rand = (RAND * s) as i32;

    // Hintergrund Bildbereich + Leiste
    let bg = CreateSolidBrush(rgb(0xE9, 0xE8, 0xE4));
    FillRect(dc, &rc, bg);
    DeleteObject(bg);
    let lb = CreateSolidBrush(rgb(0xFB, 0xFB, 0xFA));
    let lr = RECT { left: 0, top: 0, right: rc.right, bottom: leiste };
    FillRect(dc, &lr, lb);
    DeleteObject(lb);
    let linie = CreateSolidBrush(rgb(0xD3, 0xD1, 0xC7));
    let lz = RECT { left: 0, top: leiste - 1, right: rc.right, bottom: leiste };
    FillRect(dc, &lz, linie);
    DeleteObject(linie);

    // Knoepfe
    let f = schrift((13.0 * s) as i32, false);
    let ff = schrift((13.0 * s) as i32, true);
    SetBkMode(dc, TRANSPARENT as _);
    let k = knoepfe(s);
    let haken = "\u{2713}";
    for i in 0..3 {
        let (text, fuell, rahmen, schriftfarbe, fett) = match i {
            0 => {
                let t = match b.hinweis {
                    H_KOPIERT => format!("{} Kopiert", haken),
                    H_GESPEICHERT => format!("{} Gespeichert", haken),
                    H_FEHLER => "Nochmal kopieren".to_string(),
                    _ => "Kopieren".to_string(),
                };
                if b.hinweis == H_FEHLER {
                    (t, rgb(0xFC, 0xEB, 0xEB), rgb(0xE2, 0x4B, 0x4A), rgb(0x79, 0x1F, 0x1F), true)
                } else {
                    let f = if b.hover == 0 { rgb(0xDB, 0xEB, 0xC6) } else { rgb(0xEA, 0xF3, 0xDE) };
                    (t, f, rgb(0x97, 0xC4, 0x59), rgb(0x27, 0x50, 0x0A), true)
                }
            }
            1 => {
                let f = if b.hover == 1 { rgb(0xEE, 0xED, 0xE8) } else { rgb(0xFF, 0xFF, 0xFF) };
                ("Speichern".to_string(), f, rgb(0xB4, 0xB2, 0xA9), rgb(0x2C, 0x2C, 0x2A), false)
            }
            _ => {
                if b.oben {
                    ("Immer oben".to_string(), rgb(0xEE, 0xED, 0xFE), rgb(0x7F, 0x77, 0xDD), rgb(0x3C, 0x34, 0x89), true)
                } else {
                    let f = if b.hover == 2 { rgb(0xEE, 0xED, 0xE8) } else { rgb(0xFF, 0xFF, 0xFF) };
                    ("Immer oben".to_string(), f, rgb(0xB4, 0xB2, 0xA9), rgb(0x2C, 0x2C, 0x2A), false)
                }
            }
        };
        let pinsel = CreateSolidBrush(fuell);
        let stift = CreatePen(PS_SOLID, 1, rahmen);
        let ap = SelectObject(dc, pinsel);
        let ast = SelectObject(dc, stift);
        let ecke = (10.0 * s) as i32;
        RoundRect(dc, k[i].left, k[i].top, k[i].right, k[i].bottom, ecke, ecke);
        SelectObject(dc, ap);
        SelectObject(dc, ast);
        DeleteObject(pinsel);
        DeleteObject(stift);
        let af = SelectObject(dc, if fett { ff } else { f });
        SetTextColor(dc, schriftfarbe);
        let mut tr = k[i];
        DrawTextW(dc, wide(&text).as_ptr(), -1, &mut tr, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        SelectObject(dc, af);
    }

    // Groesse rechts in der Leiste
    let af = SelectObject(dc, f);
    SetTextColor(dc, rgb(0x88, 0x87, 0x80));
    let mut gr = RECT { left: k[2].right + (8.0 * s) as i32, top: 0, right: rc.right - (10.0 * s) as i32, bottom: leiste };
    DrawTextW(dc, wide(&format!("{} x {}", b.w, b.h)).as_ptr(), -1, &mut gr, DT_RIGHT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS);
    SelectObject(dc, af);
    DeleteObject(f);
    DeleteObject(ff);

    // Bild: 1:1, bei zu kleinem Fenster verkleinert (Seitenverhaeltnis bleibt)
    let aw = (rc.right - 2 * rand).max(1);
    let ah = (rc.bottom - leiste - 2 * rand).max(1);
    let fak = (aw as f32 / b.w as f32).min(ah as f32 / b.h as f32).min(1.0);
    let dw = ((b.w as f32 * fak) as i32).max(1);
    let dh = ((b.h as f32 * fak) as i32).max(1);
    let (bx, by) = (rand, leiste + rand);
    let rahmen = CreateSolidBrush(rgb(0xB4, 0xB2, 0xA9));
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
            let t = treffer(skal(h), px, py);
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
            if (lp & 0xFFFF) as u32 == HTCLIENT && treffer(skal(h), p.x, p.y) >= 0 {
                SetCursor(LoadCursorW(null_mut(), IDC_HAND));
                return 1;
            }
            DefWindowProcW(h, msg, wp, lp)
        }
        WM_LBUTTONUP => {
            match treffer(skal(h), px, py) {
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
