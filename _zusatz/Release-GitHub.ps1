# Release-GitHub.ps1 - baut knipsy.exe (mit Icon) und legt ein GitHub-Release an, das das Autoupdate findet
# Version: 1.2 (02.12.2026 13:53)
# Changelog:
# 02.12.2026 13:53 - Pruefung "Release gibt es schon" bricht bei stderr von gh nicht mehr ab
# 02.12.2026 13:50 - umbenannt in Knipsy (knipsy.exe, knipsy.ico, Repo ChrisK79/knipsy)
# 02.12.2026 13:49 - angelegt (noch nie gelaufen: Repo ChrisK79/knipsy existiert noch nicht)
#
# Voraussetzung: Repo github.com/ChrisK79/knipsy OEFFENTLICH (Autoupdate laedt ohne Anmeldung), gh angemeldet.
# Version kommt aus src\main.rs (pub const VERSION) -> Tag v<VERSION>, Asset knipsy.exe.
param([string]$Notiz = "")
$ErrorActionPreference = "Stop"
Write-Host "Release-GitHub Version 1.2"
$wurzel = Split-Path $PSScriptRoot -Parent
Set-Location $wurzel
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
$ver = (Select-String -Path "src\main.rs" -Pattern 'pub const VERSION: &str = "([0-9.]+)"').Matches[0].Groups[1].Value
$tag = "v$ver"
Write-Host "Version $ver -> Tag $tag"
$ErrorActionPreference = "Continue"; gh release view $tag --repo ChrisK79/knipsy *> $null; $gibt = ($LASTEXITCODE -eq 0); $ErrorActionPreference = "Stop"
if ($gibt) { throw "Release $tag gibt es schon - VERSION in src\main.rs hochzaehlen" }
cargo build --release
if ($LASTEXITCODE -ne 0) { throw "cargo build fehlgeschlagen" }
& "$PSScriptRoot\Setze-ExeIcon.ps1"
Copy-Item "target\release\knipsy.exe" "knipsy.exe" -Force
if (-not $Notiz) { $Notiz = "Knipsy $ver" }
gh release create $tag "knipsy.exe" --repo ChrisK79/knipsy --title "Knipsy $ver" --notes $Notiz
if ($LASTEXITCODE -ne 0) { throw "gh release create fehlgeschlagen" }
Write-Host "Release $tag angelegt. SHA256: $((Get-FileHash knipsy.exe -Algorithm SHA256).Hash)"
