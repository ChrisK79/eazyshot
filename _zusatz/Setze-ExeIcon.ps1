# Setze-ExeIcon.ps1 - schreibt eazyshot.ico als Programm-Icon in die fertige eazyshot.exe (Explorer-Symbol)
# Version: 1.2 (07.12.2026 08:38)
# Changelog:
# 07.12.2026 08:38 - umbenannt in EazyShot (eazyshot.exe, eazyshot.ico, Repo ChrisK79/eazyshot)
# 02.12.2026 13:50 - umbenannt in Knipsy (knipsy.exe, knipsy.ico, Repo ChrisK79/knipsy)
# 02.12.2026 13:24 - angelegt (noetig, weil die GNU-Toolchain kein windres mitbringt)
param(
    [string]$Exe = (Join-Path (Split-Path $PSScriptRoot -Parent) "target\release\eazyshot.exe"),
    [string]$Ico = (Join-Path (Split-Path $PSScriptRoot -Parent) "eazyshot.ico")
)
Write-Host "Setze-ExeIcon Version 1.2"
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class ResW {
    [DllImport("kernel32.dll", SetLastError=true, CharSet=CharSet.Unicode)]
    public static extern IntPtr BeginUpdateResource(string file, bool deleteExisting);
    [DllImport("kernel32.dll", SetLastError=true)]
    public static extern bool UpdateResource(IntPtr h, IntPtr type, IntPtr name, ushort lang, byte[] data, uint size);
    [DllImport("kernel32.dll", SetLastError=true)]
    public static extern bool EndUpdateResource(IntPtr h, bool discard);
}
"@
$b = [IO.File]::ReadAllBytes($Ico)
$n = [BitConverter]::ToUInt16($b, 4)
$h = [ResW]::BeginUpdateResource($Exe, $false)
if ($h -eq [IntPtr]::Zero) { throw "BeginUpdateResource fehlgeschlagen: $([Runtime.InteropServices.Marshal]::GetLastWin32Error())" }
$grp = New-Object IO.MemoryStream
$bw = New-Object IO.BinaryWriter $grp
$bw.Write([UInt16]0); $bw.Write([UInt16]1); $bw.Write([UInt16]$n)
for ($i = 0; $i -lt $n; $i++) {
    $e = 6 + 16 * $i
    $len = [BitConverter]::ToUInt32($b, $e + 8)
    $off = [BitConverter]::ToUInt32($b, $e + 12)
    $daten = New-Object byte[] $len
    [Array]::Copy($b, $off, $daten, 0, $len)
    $ok = [ResW]::UpdateResource($h, [IntPtr]3, [IntPtr]($i + 1), 0, $daten, $len)
    if (-not $ok) { throw "UpdateResource RT_ICON $($i+1) fehlgeschlagen" }
    $bw.Write($b, $e, 12)
    $bw.Write([UInt16]($i + 1))
}
$bw.Flush()
$g = $grp.ToArray()
if (-not [ResW]::UpdateResource($h, [IntPtr]14, [IntPtr]1, 0, $g, $g.Length)) { throw "UpdateResource RT_GROUP_ICON fehlgeschlagen" }
if (-not [ResW]::EndUpdateResource($h, $false)) { throw "EndUpdateResource fehlgeschlagen" }
Write-Host "Icon gesetzt: $Exe ($([math]::Round((Get-Item $Exe).Length / 1KB)) KB)"
