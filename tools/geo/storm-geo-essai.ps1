<#
.SYNOPSIS
  STORM lot P13.3: tries the reduced geographic packs in the application, then goes back.

.DESCRIPTION
  Three modes:
    z12     builds (first time) the pack with the theatre maps reduced to zoom 12, and makes the
            application use it;
    z13     the same at zoom 13;
    actuel  the application uses D:\STORM-geo again, exactly as before.

  How: the application looks for a folder "geo" next to storm-app.exe before D:\STORM-geo (which it
  finds through %USERPROFILE%\.storm\paths.toml, written by build.ps1); STORM_GEO and a folder chosen in
  Options › Folders come before both.
  The script builds each pack once with storm-geo-pack.ps1 (copy of the useful files from
  D:\STORM-geo, maps reduced with pmtiles.exe) into C:\STORM-build\geo-pack\z12 or \z13, then puts
  next to each storm-app.exe a "geo" link (directory junction) to the chosen pack. A link takes
  no space and is instantaneous, so switching between z12, z13 and actuel copies nothing again.
  "actuel" removes the link only, never the pack nor D:\STORM-geo.

  storm-app.exe places handled: the installed application (%LOCALAPPDATA%\STORM) and the build
  folder (C:\STORM-build\storm\target\release), when they exist. Close STORM before switching.

.PARAMETER Mode
  z12, z13 or actuel.
.PARAMETER Rebuild
  Builds the pack again even if it exists (after a change in D:\STORM-geo).

.EXAMPLE
  powershell -ExecutionPolicy Bypass -File tools\geo\storm-geo-essai.ps1 z12
  powershell -ExecutionPolicy Bypass -File tools\geo\storm-geo-essai.ps1 z13
  powershell -ExecutionPolicy Bypass -File tools\geo\storm-geo-essai.ps1 actuel
#>
param(
  [Parameter(Mandatory = $true, Position = 0)][ValidateSet('z12', 'z13', 'actuel')][string]$Mode,
  [string]$Source = "D:\STORM-geo",
  [string]$Packs = "C:\STORM-build\geo-pack",
  [switch]$Rebuild
)
$ErrorActionPreference = "Stop"

if (Get-Process -Name 'storm-app' -ErrorAction SilentlyContinue) { throw "STORM est ouvert : ferme-le avant de changer de données géographiques." }
if ($env:STORM_GEO) {
  Write-Host "Attention : la variable STORM_GEO ($env:STORM_GEO) est définie ; elle passe avant le dossier geo." -ForegroundColor Yellow
}
$options = Join-Path $env:USERPROFILE 'Documents\STORM\options.toml'
if ((Test-Path $options) -and ((Get-Content $options -Raw) -match '(?m)^\s*geo_dir\s*=')) {
  Write-Host "Attention : un dossier géographique est choisi dans Options › Dossiers ($options) ; il passe avant le dossier geo." -ForegroundColor Yellow
}

# Where storm-app.exe lives.
$apps = @((Join-Path $env:LOCALAPPDATA 'STORM'), 'C:\STORM-build\storm\target\release') |
  Where-Object { (Test-Path (Join-Path $_ 'storm-app.exe')) -or (Test-Path (Join-Path $_ 'STORM.exe')) }
if (-not $apps) { throw "storm-app.exe introuvable dans $env:LOCALAPPDATA\STORM ni dans C:\STORM-build\storm\target\release." }

function Remove-GeoLink($dir) {
  $geo = Join-Path $dir 'geo'
  $item = Get-Item $geo -Force -ErrorAction SilentlyContinue
  if (-not $item) { return }
  if ($item.Attributes -band [IO.FileAttributes]::ReparsePoint) {
    # rmdir removes the junction itself; Remove-Item could empty the pack it points to.
    cmd /c rmdir "$geo" | Out-Null
    if (Test-Path $geo) { throw "Impossible de retirer le lien $geo" }
    Write-Host "  lien retiré : $geo"
  } else {
    throw "$geo est un vrai dossier (pas un lien de ce script) : je n'y touche pas. Renomme-le ou supprime-le toi-même."
  }
}

if ($Mode -eq 'actuel') {
  foreach ($a in $apps) { Remove-GeoLink $a }
  Write-Host "STORM utilise de nouveau $Source (données actuelles, cartes au zoom 14)." -ForegroundColor Green
  return
}

# Build the pack once (or again with -Rebuild).
$zoom = [int]$Mode.Substring(1)
$out = Join-Path $Packs $Mode
$packGeo = Join-Path $out 'geo'
$pack = Join-Path $PSScriptRoot 'storm-geo-pack.ps1'
if ($Rebuild -or -not (Test-Path (Join-Path $out 'geo-pack.txt'))) {
  Write-Host "Construction du pack $Mode dans $out (première fois : copie de plusieurs Go)..." -ForegroundColor Cyan
  & $pack -Source $Source -Out $out -MaxZoom $zoom
} else {
  Write-Host "Pack $Mode déjà construit : $out (-Rebuild pour le refaire)"
}
Get-Content (Join-Path $out 'geo-pack.txt') | ForEach-Object { Write-Host "  $_" }

foreach ($a in $apps) {
  Remove-GeoLink $a
  $geo = Join-Path $a 'geo'
  cmd /c mklink /J "$geo" "$packGeo" | Out-Null
  if (-not (Test-Path (Join-Path $geo 'sources'))) { throw "Lien non créé : $geo" }
  Write-Host "  lien créé : $geo -> $packGeo"
}
Write-Host "STORM utilisera le pack $Mode au prochain lancement. Retour à l'existant : storm-geo-essai.ps1 actuel" -ForegroundColor Green
