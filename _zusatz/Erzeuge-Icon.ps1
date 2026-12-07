# Erzeuge-Icon.ps1 - zeichnet das Programm-Icon (Variante D "Zack-Blitz": Blitz im Auswahlrahmen) als eazyshot.ico
# Version: 2.0 (07.12.2026 09:19)
# Changelog:
# 07.12.2026 09:19 - neues Icon Variante D (vom User gewaehlt): lila Kachel, helle Auswahl-Ecken, gelber Blitz; bis 24 px nur Blitz
# 07.12.2026 08:38 - umbenannt in EazyShot (eazyshot.exe, eazyshot.ico, Repo ChrisK79/eazyshot)
# 02.12.2026 13:50 - umbenannt in Knipsy (knipsy.exe, knipsy.ico, Repo ChrisK79/knipsy)
# 02.12.2026 13:24 - angelegt
param([string]$PngVorschau = "")
Add-Type -AssemblyName System.Drawing
Write-Host "Erzeuge-Icon Version 2.0"
$ziel = Join-Path (Split-Path $PSScriptRoot -Parent) "eazyshot.ico"
$groessen = 16, 20, 24, 32, 40, 48, 64, 256
$lila  = [System.Drawing.Color]::FromArgb(255, 0x53, 0x4A, 0xB7)
$hell  = [System.Drawing.Color]::FromArgb(255, 0xCE, 0xCB, 0xF6)
$gelb  = [System.Drawing.Color]::FromArgb(255, 0xFA, 0xC7, 0x75)
$rand  = [System.Drawing.Color]::FromArgb(255, 0x3C, 0x34, 0x89)
function Neu-Pfad([double[]]$p, [double]$f) {
    $pts = New-Object 'System.Drawing.PointF[]' ($p.Count / 2)
    for ($i = 0; $i -lt $p.Count; $i += 2) { $pts[$i / 2] = New-Object System.Drawing.PointF ($p[$i] * $f), ($p[$i + 1] * $f) }
    $gp = New-Object System.Drawing.Drawing2D.GraphicsPath; $gp.AddPolygon($pts); $gp
}
$pngs = @()
foreach ($s in $groessen) {
    $bmp = New-Object System.Drawing.Bitmap $s, $s, ([System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode = 'AntiAlias'; $g.PixelOffsetMode = 'HighQuality'
    $g.Clear([System.Drawing.Color]::Transparent)
    $f = $s / 64.0
    $klein = $s -le 24
    # Kachel: abgerundetes Quadrat lila, feiner dunkler Rand (hebt sich auf hellem und dunklem Infobereich ab)
    $r = $(if ($klein) { 14 } else { 16 }) * $f
    $o = 1.5 * $f; $w = 64 * $f - 2 * $o
    $k = New-Object System.Drawing.Drawing2D.GraphicsPath
    $k.AddArc($o, $o, 2*$r, 2*$r, 180, 90); $k.AddArc($o+$w-2*$r, $o, 2*$r, 2*$r, 270, 90)
    $k.AddArc($o+$w-2*$r, $o+$w-2*$r, 2*$r, 2*$r, 0, 90); $k.AddArc($o, $o+$w-2*$r, 2*$r, 2*$r, 90, 90); $k.CloseFigure()
    $g.FillPath((New-Object System.Drawing.SolidBrush $lila), $k)
    if ($s -ge 32) { $g.DrawPath((New-Object System.Drawing.Pen $rand, ([Math]::Max(1, 1.5 * $f))), $k) }
    if ($klein) {
        # nur der Blitz, gross
        $blitz = Neu-Pfad @(37,7, 16,36, 30,36, 26,57, 48,26, 34,26) $f
    } else {
        # Auswahl-Ecken
        $st = New-Object System.Drawing.Pen $hell, (4.2 * $f)
        $st.StartCap = 'Round'; $st.EndCap = 'Round'; $st.LineJoin = 'Round'
        foreach ($e in @(@(12,22, 12,12, 22,12), @(42,12, 52,12, 52,22), @(52,42, 52,52, 42,52), @(22,52, 12,52, 12,42))) {
            $g.DrawLines($st, [System.Drawing.PointF[]]@(
                (New-Object System.Drawing.PointF ($e[0]*$f), ($e[1]*$f)),
                (New-Object System.Drawing.PointF ($e[2]*$f), ($e[3]*$f)),
                (New-Object System.Drawing.PointF ($e[4]*$f), ($e[5]*$f))))
        }
        $blitz = Neu-Pfad @(35.5,13.5, 20.5,35.5, 31,35.5, 27.5,50.5, 43.5,27.5, 33,27.5) $f
    }
    $g.FillPath((New-Object System.Drawing.SolidBrush $gelb), $blitz)
    $g.Dispose()
    if ($PngVorschau) { $bmp.Save("$PngVorschau-$s.png", [System.Drawing.Imaging.ImageFormat]::Png) }
    $ms = New-Object System.IO.MemoryStream
    $bmp.Save($ms, [System.Drawing.Imaging.ImageFormat]::Png)
    $bmp.Dispose()
    $pngs += ,($ms.ToArray())
}
# ICO-Datei mit PNG-Eintraegen schreiben
$out = New-Object System.IO.MemoryStream
$bw = New-Object System.IO.BinaryWriter $out
$bw.Write([UInt16]0); $bw.Write([UInt16]1); $bw.Write([UInt16]$groessen.Count)
$offset = 6 + 16 * $groessen.Count
for ($i = 0; $i -lt $groessen.Count; $i++) {
    $s = $groessen[$i]; $b = if ($s -ge 256) { 0 } else { $s }
    $bw.Write([byte]$b); $bw.Write([byte]$b); $bw.Write([byte]0); $bw.Write([byte]0)
    $bw.Write([UInt16]1); $bw.Write([UInt16]32)
    $bw.Write([UInt32]$pngs[$i].Length); $bw.Write([UInt32]$offset)
    $offset += $pngs[$i].Length
}
foreach ($p in $pngs) { $bw.Write($p) }
$bw.Flush()
[System.IO.File]::WriteAllBytes($ziel, $out.ToArray())
Write-Host "geschrieben: $ziel ($((Get-Item $ziel).Length) Bytes)"
