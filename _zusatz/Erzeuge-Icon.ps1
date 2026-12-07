# Erzeuge-Icon.ps1 - zeichnet das Programm-Icon (Lupe mit Fadenkreuz) als eazyshot.ico
# Version: 1.2 (07.12.2026 08:38)
# Changelog:
# 07.12.2026 08:38 - umbenannt in EazyShot (eazyshot.exe, eazyshot.ico, Repo ChrisK79/eazyshot)
# 02.12.2026 13:50 - umbenannt in Knipsy (knipsy.exe, knipsy.ico, Repo ChrisK79/knipsy)
# 02.12.2026 13:24 - angelegt
Add-Type -AssemblyName System.Drawing
Write-Host "Erzeuge-Icon Version 1.2"
$ziel = Join-Path (Split-Path $PSScriptRoot -Parent) "eazyshot.ico"
$groessen = 16, 24, 32, 48, 64, 256
$pngs = @()
foreach ($s in $groessen) {
    $bmp = New-Object System.Drawing.Bitmap $s, $s, ([System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode = 'AntiAlias'
    $g.Clear([System.Drawing.Color]::Transparent)
    $f = $s / 64.0
    # Hintergrund: abgerundetes Quadrat dunkelblau
    $r = 14 * $f
    $pfad = New-Object System.Drawing.Drawing2D.GraphicsPath
    $w = $s - 1
    $pfad.AddArc(0, 0, 2*$r, 2*$r, 180, 90)
    $pfad.AddArc($w-2*$r, 0, 2*$r, 2*$r, 270, 90)
    $pfad.AddArc($w-2*$r, $w-2*$r, 2*$r, 2*$r, 0, 90)
    $pfad.AddArc(0, $w-2*$r, 2*$r, 2*$r, 90, 90)
    $pfad.CloseFigure()
    $g.FillPath((New-Object System.Drawing.SolidBrush ([System.Drawing.Color]::FromArgb(255, 0x18, 0x5F, 0xA5))), $pfad)
    # Lupenkreis gruen
    $gruen = [System.Drawing.Color]::FromArgb(255, 0x97, 0xC4, 0x59)
    $stift = New-Object System.Drawing.Pen $gruen, ([Math]::Max(1.5, 5 * $f))
    $g.FillEllipse((New-Object System.Drawing.SolidBrush ([System.Drawing.Color]::FromArgb(255, 0x2C, 0x2C, 0x2A))), 12*$f, 12*$f, 40*$f, 40*$f)
    $g.DrawEllipse($stift, 12*$f, 12*$f, 40*$f, 40*$f)
    # Fadenkreuz
    $fs = New-Object System.Drawing.Pen ([System.Drawing.Color]::White), ([Math]::Max(1, 3 * $f))
    $g.DrawLine($fs, 32*$f, 20*$f, 32*$f, 44*$f)
    $g.DrawLine($fs, 20*$f, 32*$f, 44*$f, 32*$f)
    $g.Dispose()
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
