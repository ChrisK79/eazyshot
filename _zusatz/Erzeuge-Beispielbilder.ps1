# Erzeuge-Beispielbilder.ps1 - Beispielbilder fuer die README (assets\auswahl.png, assets\meldung.png)
# Version: 1.2 (07.12.2026 09:19)
# Changelog:
# 07.12.2026 09:19 - statt Meldung wird das neue Bildfenster fotografiert (assetsenster.png) und geprueft: Strg+C legt das Bild erneut ab, Esc schliesst
# 07.12.2026 08:38 - umbenannt in EazyShot (Prozess eazyshot, Fensterklassen EazyShotOverlay/EazyShotToast)
# 02.12.2026 14:00 - angelegt
#
# Zeigt ein neutrales Demo-Fenster, startet die Aufnahme per Druck-Taste, zieht einen Bereich auf und
# fotografiert NUR das Demo-Fenster (keine privaten Bildschirminhalte). EazyShot muss laufen.
# Maus und Tastatur werden simuliert - waehrenddessen nichts anfassen. Klicks nur, wenn das Overlay vorne ist.
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type @"
using System; using System.Runtime.InteropServices; using System.Text;
public static class D {
 [DllImport("user32.dll")] public static extern void keybd_event(byte vk, byte scan, uint f, UIntPtr e);
 [DllImport("user32.dll")] public static extern void mouse_event(uint f, int x, int y, uint d, UIntPtr e);
 [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
 [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
 [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
 [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern int GetClassName(IntPtr h, StringBuilder s, int n);
 [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern IntPtr FindWindow(string c, string t);
 [StructLayout(LayoutKind.Sequential)] public struct R { public int L, T, Ri, B; }
 [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out R r);
 [DllImport("dwmapi.dll")] public static extern int DwmGetWindowAttribute(IntPtr h, int a, out R r, int n);
}
"@
Write-Host "Erzeuge-Beispielbilder Version 1.2"
[D]::SetProcessDPIAware() | Out-Null
$ziel = Join-Path (Split-Path $PSScriptRoot -Parent) "assets"
New-Item -ItemType Directory -Force $ziel | Out-Null
if (-not (Get-Process eazyshot -ErrorAction SilentlyContinue)) { throw "eazyshot.exe laeuft nicht" }

function Warte([int]$ms) { $ende = (Get-Date).AddMilliseconds($ms); while ((Get-Date) -lt $ende) { [System.Windows.Forms.Application]::DoEvents(); Start-Sleep -Milliseconds 15 } }
function Foto($x, $y, $w, $h, $datei) {
    $b = New-Object System.Drawing.Bitmap $w, $h
    $g = [System.Drawing.Graphics]::FromImage($b); $g.CopyFromScreen($x, $y, 0, 0, $b.Size); $g.Dispose()
    $b.Save($datei, [System.Drawing.Imaging.ImageFormat]::Png); $b.Dispose()
}

# --- neutrales Demo-Bild: kleines Diagramm-Fenster ---
$W = 960; $H = 600
$bild = New-Object System.Drawing.Bitmap $W, $H
$g = [System.Drawing.Graphics]::FromImage($bild)
$g.SmoothingMode = 'AntiAlias'; $g.TextRenderingHint = 'ClearTypeGridFit'
$g.Clear([System.Drawing.Color]::FromArgb(246, 246, 243))
$g.FillRectangle((New-Object System.Drawing.SolidBrush ([System.Drawing.Color]::FromArgb(24, 95, 165))), 0, 0, $W, 56)
$weiss = [System.Drawing.Brushes]::White
$g.DrawString("Wetter Monatsuebersicht", (New-Object System.Drawing.Font "Segoe UI", 16, ([System.Drawing.FontStyle]::Bold)), $weiss, 24, 12)
$f = New-Object System.Drawing.Font "Segoe UI", 11
$grau = New-Object System.Drawing.SolidBrush ([System.Drawing.Color]::FromArgb(95, 94, 90))
$monate = "Jan","Feb","Mar","Apr","Mai","Jun","Jul","Aug","Sep","Okt","Nov","Dez"
$werte = 3, 5, 9, 14, 18, 22, 25, 24, 19, 13, 7, 4
$farben = @([System.Drawing.Color]::FromArgb(55,138,221), [System.Drawing.Color]::FromArgb(29,158,117), [System.Drawing.Color]::FromArgb(239,159,39), [System.Drawing.Color]::FromArgb(216,90,48))
$basis = 470; $x0 = 70
$stift = New-Object System.Drawing.Pen ([System.Drawing.Color]::FromArgb(211,209,199)), 1
for ($i = 0; $i -le 5; $i++) { $yy = $basis - $i * 70; $g.DrawLine($stift, $x0 - 10, $yy, $W - 40, $yy); $g.DrawString("$($i*5) C", $f, $grau, 14, $yy - 10) }
for ($i = 0; $i -lt 12; $i++) {
    $hb = $werte[$i] * 14; $x = $x0 + $i * 72
    $c = $farben[[Math]::Min(3, [Math]::Floor($werte[$i] / 7))]
    $g.FillRectangle((New-Object System.Drawing.SolidBrush $c), $x, $basis - $hb, 44, $hb)
    $g.DrawString($monate[$i], $f, $grau, $x + 6, $basis + 8)
    $g.DrawString("$($werte[$i])", $f, $grau, $x + 12, $basis - $hb - 24)
}
$g.DrawString("Durchschnittstemperatur pro Monat (Beispieldaten)", $f, $grau, $x0, 520)
$g.Dispose()

$form = New-Object System.Windows.Forms.Form
$form.FormBorderStyle = 'None'; $form.StartPosition = 'Manual'; $form.TopMost = $true; $form.ShowInTaskbar = $false
$prim = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
$fx = $prim.Left + 120; $fy = $prim.Top + 120
$form.Bounds = New-Object System.Drawing.Rectangle $fx, $fy, $W, $H
$form.BackgroundImage = $bild
$form.Show(); $form.Activate(); Warte 600

# --- Aufnahme starten ---
[D]::SetCursorPos($fx + 200, $fy + 150) | Out-Null; Warte 200
[D]::keybd_event(0x2C, 0, 0, [UIntPtr]::Zero); [D]::keybd_event(0x2C, 0, 2, [UIntPtr]::Zero)
Warte 800
$sb = New-Object System.Text.StringBuilder 64; [D]::GetClassName([D]::GetForegroundWindow(), $sb, 64) | Out-Null
if ($sb.ToString() -ne "EazyShotOverlay") { $form.Close(); throw "Overlay nicht vorne ('$($sb.ToString())') - keine Klicks gesendet" }
[D]::mouse_event(2, 0, 0, 0, [UIntPtr]::Zero)
for ($i = 1; $i -le 12; $i++) { [D]::SetCursorPos($fx + 200 + 25 * $i, $fy + 150 + 14 * $i) | Out-Null; Warte 30 }
Warte 400
Foto $fx $fy $W $H (Join-Path $ziel "auswahl.png")
[D]::mouse_event(4, 0, 0, 0, [UIntPtr]::Zero)
Warte 500
$t = [IntPtr]::Zero; for ($k = 0; $k -lt 20 -and $t -eq [IntPtr]::Zero; $k++) { $t = [D]::FindWindow("EazyShotBild", [NullString]::Value); if ($t -eq [IntPtr]::Zero) { Warte 100 } }
$form.Close()
if ($t -eq [IntPtr]::Zero) { throw "Bildfenster nicht gefunden" }
$img = [System.Windows.Forms.Clipboard]::GetImage()
if ($img) { Write-Host "Zwischenablage nach Aufnahme: $($img.Width) x $($img.Height)" } else { Write-Host "FEHLER: Zwischenablage leer" }
Warte 700
$r = New-Object D+R; [D]::DwmGetWindowAttribute($t, 9, [ref]$r, 16) | Out-Null   # 9 = sichtbare Raender ohne Schatten
Write-Host "Bildfenster: $($r.Ri - $r.L) x $($r.B - $r.T) an $($r.L),$($r.T)"
Foto $r.L $r.T ($r.Ri - $r.L) ($r.B - $r.T) (Join-Path $ziel "fenster.png")
# Strg+C im Fenster: Zwischenablage vorher leeren
[System.Windows.Forms.Clipboard]::Clear(); Warte 200
$sb = New-Object System.Text.StringBuilder 64; [D]::GetClassName([D]::GetForegroundWindow(), $sb, 64) | Out-Null
if ($sb.ToString() -ne "EazyShotBild") { throw "Bildfenster nicht vorne ('$($sb.ToString())') - keine Tasten gesendet" }
[D]::keybd_event(0x11, 0, 0, [UIntPtr]::Zero); [D]::keybd_event(0x43, 0, 0, [UIntPtr]::Zero); [D]::keybd_event(0x43, 0, 2, [UIntPtr]::Zero); [D]::keybd_event(0x11, 0, 2, [UIntPtr]::Zero)
Warte 500
$img = [System.Windows.Forms.Clipboard]::GetImage()
if ($img) { Write-Host "Strg+C im Fenster: $($img.Width) x $($img.Height)" } else { Write-Host "FEHLER: Strg+C hat nichts abgelegt" }
[D]::keybd_event(0x1B, 0, 0, [UIntPtr]::Zero); [D]::keybd_event(0x1B, 0, 2, [UIntPtr]::Zero)
Warte 400
Write-Host "Fenster nach Esc noch da: $([D]::FindWindow('EazyShotBild', [NullString]::Value) -ne [IntPtr]::Zero)"
Get-ChildItem $ziel | ForEach-Object { Write-Host "$($_.Name) $($_.Length) Bytes" }
