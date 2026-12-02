# Release-GitHub.ps1 - baut knipsy.exe (mit Icon) und legt ein GitHub-Release an, das das Autoupdate findet
# Version: 1.3 (02.12.2026 13:57)
# Changelog:
# 02.12.2026 13:57 - kein Abbruch mehr durch stderr von cargo (ErrorActionPreference Continue, Pruefung per LASTEXITCODE); Upload direkt aus target\release (lokale exe darf laufen)
# 02.12.2026 13:53 - Pruefung "Release gibt es schon" bricht bei stderr von gh nicht mehr ab
# 02.12.2026 13:50 - umbenannt in Knipsy (knipsy.exe, knipsy.ico, Repo ChrisK79/knipsy)
# 02.12.2026 13:49 - angelegt
#
# Voraussetzung: Repo github.com/ChrisK79/knipsy OEFFENTLICH (Autoupdate laedt ohne Anmeldung), gh angemeldet.
# Version kommt aus src\main.rs (pub const VERSION) -> Tag v<VERSION>, Asset knipsy.exe.
param([string]$Notiz = "")
$ErrorActionPreference = "Continue"   # PS 5.1: stderr von cargo/gh waere sonst ein Abbruch; Fehler ueber $LASTEXITCODE
Write-Host "Release-GitHub Version 1.3"
$wurzel = Split-Path $PSScriptRoot -Parent
Set-Location $wurzel
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
$ver = (Select-String -Path "src\main.rs" -Pattern 'pub const VERSION: &str = "([0-9.]+)"').Matches[0].Groups[1].Value
$tag = "v$ver"
Write-Host "Version $ver -> Tag $tag"
gh release view $tag --repo ChrisK79/knipsy *> $null; $gibt = ($LASTEXITCODE -eq 0)
if ($gibt) { throw "Release $tag gibt es schon - VERSION in src\main.rs hochzaehlen" }
cargo build --release
if ($LASTEXITCODE -ne 0) { throw "cargo build fehlgeschlagen" }
& "$PSScriptRoot\Setze-ExeIcon.ps1"
$exe = Join-Path $wurzel "target\release\knipsy.exe"
Copy-Item $exe "knipsy.exe" -Force -ErrorAction SilentlyContinue   # laeuft knipsy gerade, bleibt die lokale Kopie alt
if (-not $Notiz) { $Notiz = "Knipsy $ver" }
gh release create $tag $exe --repo ChrisK79/knipsy --title "Knipsy $ver" --notes $Notiz
if ($LASTEXITCODE -ne 0) { throw "gh release create fehlgeschlagen" }
Write-Host "Release $tag angelegt. SHA256: $((Get-FileHash $exe -Algorithm SHA256).Hash)"
