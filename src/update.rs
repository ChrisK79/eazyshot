// update.rs - Autoupdate ueber GitHub Releases (ChrisK79/eazyshot)
// Ablauf: 60 s nach dem Start und dann alle 24 h (oder Menue "Nach Update suchen"):
//   releases/latest lesen -> tag_name neuer als VERSION? -> erste .exe der Assets laden
//   -> Groesse + SHA-256 (GitHub "digest") pruefen -> als <name>.new.exe neben die laufende exe
//   -> Hauptfenster bekommt WM_UPDATE -> laufende exe in <name>.old.exe umbenennen, neue an ihre Stelle,
//      neue mit --nach-update starten, alte beendet sich. Fehlschlag = alles zurueckbenennen.

use std::path::PathBuf;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Duration;
use windows_sys::Win32::Networking::WinHttp::*;
use windows_sys::Win32::Security::Cryptography::{BCryptHash, BCRYPT_SHA256_ALG_HANDLE};
use windows_sys::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};

pub const REPO: &str = "ChrisK79/eazyshot";
pub const WM_UPDATE: u32 = WM_APP + 2;
pub const BEREIT: usize = 1; // neue exe liegt geprueft bereit
pub const AKTUELL: usize = 2; // nur bei manueller Pruefung gemeldet
pub const FEHLER: usize = 3; // nur bei manueller Pruefung gemeldet

static LAEUFT: AtomicBool = AtomicBool::new(false);
pub static NEUE_VERSION: Mutex<String> = Mutex::new(String::new());
pub static FEHLERTEXT: Mutex<String> = Mutex::new(String::new());

pub fn pfade() -> Option<(PathBuf, PathBuf, PathBuf)> {
    let exe = std::env::current_exe().ok()?;
    let stamm = exe.file_stem()?.to_string_lossy().to_string();
    let neu = exe.with_file_name(format!("{}.new.exe", stamm));
    let alt = exe.with_file_name(format!("{}.old.exe", stamm));
    Some((exe, neu, alt))
}

/// Reste eines frueheren Updates wegraeumen (alte exe ist evtl. noch kurz gesperrt)
pub fn aufraeumen() {
    if let Some((_, _, alt)) = pfade() {
        for _ in 0..20 {
            if !alt.exists() || std::fs::remove_file(&alt).is_ok() {
                break;
            }
            std::thread::sleep(Duration::from_millis(500));
        }
    }
}

pub fn starten(hwnd: usize) {
    std::thread::spawn(move || {
        aufraeumen();
        std::thread::sleep(Duration::from_secs(60));
        loop {
            durchlauf(hwnd, false);
            std::thread::sleep(Duration::from_secs(24 * 3600));
        }
    });
}

pub fn jetzt_pruefen(hwnd: usize) {
    std::thread::spawn(move || durchlauf(hwnd, true));
}

fn melden(hwnd: usize, was: usize) {
    unsafe { PostMessageW(hwnd as _, WM_UPDATE, was, 0) };
}

fn durchlauf(hwnd: usize, manuell: bool) {
    if LAEUFT.swap(true, Ordering::SeqCst) {
        return;
    }
    match ablauf() {
        Ok(Some(tag)) => {
            *NEUE_VERSION.lock().unwrap() = tag;
            melden(hwnd, BEREIT);
        }
        Ok(None) => {
            if manuell {
                melden(hwnd, AKTUELL)
            }
        }
        Err(e) => {
            if manuell {
                *FEHLERTEXT.lock().unwrap() = e;
                melden(hwnd, FEHLER);
            }
        }
    }
    LAEUFT.store(false, Ordering::SeqCst);
}

fn ablauf() -> Result<Option<String>, String> {
    let api = format!("https://api.github.com/repos/{}/releases/latest", REPO);
    let json = String::from_utf8_lossy(&https_bytes(&api)?).to_string();
    let (tag, _) = json_wert(&json, "tag_name", 0).ok_or("Antwort ohne tag_name")?;
    if !neuer(&tag, crate::VERSION) {
        return Ok(None);
    }
    let datei = exe_asset(&json).ok_or(format!("Release {} hat keine .exe", tag))?;
    let daten = https_bytes(&datei.url)?;
    if daten.len() as u64 != datei.groesse {
        return Err(format!("Download unvollstaendig ({} statt {} Bytes)", daten.len(), datei.groesse));
    }
    if let Some(soll) = &datei.sha256 {
        if !sha256_hex(&daten).eq_ignore_ascii_case(soll) {
            return Err("SHA-256 passt nicht zu GitHub - Update verworfen".into());
        }
    }
    if daten.len() < 2 || &daten[..2] != b"MZ" {
        return Err("Download ist keine exe".into());
    }
    let (_, neu, _) = pfade().ok_or("exe-Pfad unbekannt")?;
    std::fs::write(&neu, &daten).map_err(|e| format!("{} nicht schreibbar: {}", neu.display(), e))?;
    Ok(Some(tag))
}

/// Tauscht die exe und startet die neue. Ok = jetzt beenden.
pub fn installieren() -> Result<(), String> {
    let (exe, neu, alt) = pfade().ok_or("exe-Pfad unbekannt")?;
    if !neu.exists() {
        return Err("keine neue exe vorhanden".into());
    }
    let _ = std::fs::remove_file(&alt);
    std::fs::rename(&exe, &alt).map_err(|e| format!("umbenennen: {}", e))?;
    if let Err(e) = std::fs::rename(&neu, &exe) {
        let _ = std::fs::rename(&alt, &exe);
        return Err(format!("neue exe einsetzen: {}", e));
    }
    if let Err(e) = std::process::Command::new(&exe).arg("--nach-update").spawn() {
        let _ = std::fs::rename(&exe, &neu);
        let _ = std::fs::rename(&alt, &exe);
        return Err(format!("neue exe starten: {}", e));
    }
    Ok(())
}

/// "v1.3" > "1.2" ? (Ziffernteile numerisch, fehlende Teile = 0)
pub fn neuer(tag: &str, jetzt: &str) -> bool {
    let teile = |s: &str| -> Vec<u32> {
        s.trim_start_matches(|c| c == 'v' || c == 'V')
            .split('.')
            .map(|t| t.chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse().unwrap_or(0))
            .collect()
    };
    let (a, b) = (teile(tag), teile(jetzt));
    for i in 0..a.len().max(b.len()) {
        let (x, y) = (*a.get(i).unwrap_or(&0), *b.get(i).unwrap_or(&0));
        if x != y {
            return x > y;
        }
    }
    false
}

// ---------- JSON (nur die paar Felder, die gebraucht werden) ----------

/// Wert zu "key" ab Position `ab`: (Wert ohne Anfuehrungszeichen, Position des Schluessels)
fn json_wert(s: &str, key: &str, ab: usize) -> Option<(String, usize)> {
    let muster = format!("\"{}\"", key);
    let pos = s[ab..].find(&muster)? + ab;
    let rest = s[pos + muster.len()..].trim_start();
    let rest = rest.strip_prefix(':')?.trim_start();
    if let Some(r) = rest.strip_prefix('"') {
        Some((r[..r.find('"')?].to_string(), pos))
    } else {
        let ende = rest.find(|c| c == ',' || c == '}' || c == '\n').unwrap_or(rest.len());
        Some((rest[..ende].trim().to_string(), pos))
    }
}

/// letztes Vorkommen von "key" vor Position `bis`
fn json_wert_davor(s: &str, key: &str, bis: usize) -> Option<String> {
    let muster = format!("\"{}\"", key);
    let pos = s[..bis].rfind(&muster)?;
    json_wert(s, key, pos).map(|x| x.0)
}

struct Datei {
    url: String,
    groesse: u64,
    sha256: Option<String>,
}

/// erste .exe unter assets; size und digest stehen bei GitHub vor browser_download_url
fn exe_asset(s: &str) -> Option<Datei> {
    let mut ab = s.find("\"assets\"")?;
    while let Some((url, pos)) = json_wert(s, "browser_download_url", ab) {
        if url.to_ascii_lowercase().ends_with(".exe") {
            let groesse = json_wert_davor(s, "size", pos)?.parse().ok()?;
            let sha256 = json_wert_davor(s, "digest", pos).and_then(|d| d.strip_prefix("sha256:").map(|x| x.to_string()));
            return Some(Datei { url, groesse, sha256 });
        }
        ab = pos + 1;
    }
    None
}

fn sha256_hex(daten: &[u8]) -> String {
    let mut aus = [0u8; 32];
    unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, null(), 0, daten.as_ptr(), daten.len() as u32, aus.as_mut_ptr(), 32) };
    aus.iter().map(|b| format!("{:02x}", b)).collect()
}

// ---------- HTTPS per WinHTTP (Proxy und Zertifikate wie Windows, folgt Weiterleitungen) ----------

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn https_bytes(url: &str) -> Result<Vec<u8>, String> {
    unsafe {
        let wurl = wide(url);
        let mut uc: URL_COMPONENTS = std::mem::zeroed();
        uc.dwStructSize = std::mem::size_of::<URL_COMPONENTS>() as u32;
        uc.dwHostNameLength = u32::MAX;
        uc.dwUrlPathLength = u32::MAX;
        uc.dwExtraInfoLength = u32::MAX;
        if WinHttpCrackUrl(wurl.as_ptr(), 0, 0, &mut uc) == 0 {
            return Err(format!("Adresse ungueltig: {}", url));
        }
        let host: Vec<u16> = std::slice::from_raw_parts(uc.lpszHostName, uc.dwHostNameLength as usize)
            .iter().copied().chain(std::iter::once(0)).collect();
        let mut pfad: Vec<u16> = std::slice::from_raw_parts(uc.lpszUrlPath, uc.dwUrlPathLength as usize).to_vec();
        if uc.dwExtraInfoLength > 0 {
            pfad.extend_from_slice(std::slice::from_raw_parts(uc.lpszExtraInfo, uc.dwExtraInfoLength as usize));
        }
        pfad.push(0);
        let sitzung = WinHttpOpen(
            wide(&format!("EazyShot/{}", crate::VERSION)).as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            null(), null(), 0,
        );
        if sitzung.is_null() {
            return Err("WinHTTP nicht verfuegbar".into());
        }
        WinHttpSetTimeouts(sitzung, 10_000, 10_000, 15_000, 60_000);
        let mut griffe = vec![sitzung];
        let ergebnis = (|| {
            let verb = WinHttpConnect(sitzung, host.as_ptr(), uc.nPort, 0);
            if verb.is_null() {
                return Err("keine Verbindung zu GitHub".to_string());
            }
            griffe.push(verb);
            let anf = WinHttpOpenRequest(verb, wide("GET").as_ptr(), pfad.as_ptr(), null(), null(), null(), WINHTTP_FLAG_SECURE);
            if anf.is_null() {
                return Err("Anfrage nicht moeglich".to_string());
            }
            griffe.push(anf);
            let kopf = wide("Accept: application/vnd.github+json, application/octet-stream\r\n");
            if WinHttpSendRequest(anf, kopf.as_ptr(), u32::MAX, null(), 0, 0, 0) == 0 || WinHttpReceiveResponse(anf, null_mut()) == 0 {
                return Err("GitHub nicht erreichbar (Netz/Proxy?)".to_string());
            }
            let mut code: u32 = 0;
            let mut groesse = 4u32;
            WinHttpQueryHeaders(anf, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, null(), &mut code as *mut u32 as *mut _, &mut groesse, null_mut());
            if code == 404 {
                return Err(format!("kein Release auf github.com/{} (Repo noch nicht da?)", REPO));
            }
            if code != 200 {
                return Err(format!("GitHub antwortet HTTP {}", code));
            }
            let mut daten = Vec::new();
            let mut puffer = vec![0u8; 64 * 1024];
            loop {
                let mut n: u32 = 0;
                if WinHttpReadData(anf, puffer.as_mut_ptr() as *mut _, puffer.len() as u32, &mut n) == 0 {
                    return Err("Download abgebrochen".to_string());
                }
                if n == 0 {
                    break;
                }
                daten.extend_from_slice(&puffer[..n as usize]);
            }
            Ok(daten)
        })();
        for h in griffe.into_iter().rev() {
            WinHttpCloseHandle(h);
        }
        ergebnis
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versionen() {
        assert!(neuer("v1.4", "1.3"));
        assert!(neuer("1.3.1", "1.3"));
        assert!(neuer("v2.0", "1.13"));
        assert!(!neuer("v1.3", "1.3"));
        assert!(!neuer("v1.3.0", "1.3"));
        assert!(!neuer("v1.2.9", "1.3"));
    }

    // echtes oeffentliches Release mit exe + digest: Kette Netz -> JSON -> Download -> SHA-256 (schreibt nichts)
    #[test]
    fn github_echt() {
        let json = String::from_utf8_lossy(&https_bytes("https://api.github.com/repos/IcHiAT/mausi/releases/latest").unwrap()).to_string();
        let (tag, _) = json_wert(&json, "tag_name", 0).unwrap();
        let d = exe_asset(&json).unwrap();
        let daten = https_bytes(&d.url).unwrap();
        assert_eq!(daten.len() as u64, d.groesse);
        let soll = d.sha256.clone().expect("digest fehlt");
        assert_eq!(sha256_hex(&daten), soll);
        println!("OK tag={} bytes={} sha256={}", tag, daten.len(), soll);
    }

    // tauscht die laufende Test-exe gegen eine Kopie von sich selbst (wie ein echtes Update), startet sie mit --nach-update
    #[test]
    #[ignore]
    fn tausch_im_betrieb() {
        let (exe, neu, alt) = pfade().unwrap();
        std::fs::copy(&exe, &neu).unwrap();
        installieren().unwrap();
        assert!(exe.exists() && alt.exists() && !neu.exists());
        println!("OK getauscht: {} (alt: {})", exe.display(), alt.display());
    }

    // eigenes Release: tag lesbar, exe ladbar, SHA-256 = digest; gleiche Version = kein Update
    #[test]
    fn eigenes_release() {
        let json = String::from_utf8_lossy(&https_bytes(&format!("https://api.github.com/repos/{}/releases/latest", REPO)).unwrap()).to_string();
        let (tag, _) = json_wert(&json, "tag_name", 0).unwrap();
        let d = exe_asset(&json).unwrap();
        let daten = https_bytes(&d.url).unwrap();
        assert_eq!(daten.len() as u64, d.groesse);
        assert_eq!(sha256_hex(&daten), d.sha256.clone().expect("digest fehlt"));
        println!("OK {} tag={} bytes={} neuer als {}? {}", REPO, tag, daten.len(), crate::VERSION, neuer(&tag, crate::VERSION));
    }
}
