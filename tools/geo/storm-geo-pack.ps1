<#
.SYNOPSIS
  STORM lot P13.3: builds the geographic data pack that the application needs, and nothing else.

.DESCRIPTION
  Copies from the working geographic folder (default D:\STORM-geo) only the files the
  application and the engine read at run time, into <Out>\geo. That folder goes next to
  storm-app.exe (the application looks for "geo" beside its executable before D:\STORM-geo).

  Kept (what the code reads):
    - terrain\L*, bare\L*, landcover\L*      terrain cells of the engine (line of sight, mobility)
    - roads\*.bin (not test-*)               road network of the engine
    - ocean\*.stoc, ocean\*.stl              ocean climatologies and precomputed sonar tables
    - sources\vector\<theatre>-z14-*.pmtiles latest map of each theatre
    - sources\vector\europe-z*-*.pmtiles     latest coarse map of Europe
    - display\<theatre>-elevation.pmtiles, display\<theatre>-landcover.pmtiles
  Left out: sources (DEM, bathymetry, OSM downloads), combat-z15 map (not loaded by the
  application), intermediate grids (baltique\, mer-noire\), work and partial files (*.work*,
  *.part, sqlite), logs, checks, samples, tools.

  The source folder is only read. The pack is written outside pCloud. A summary of the sizes
  (source, pack, gain) is printed at the end and written to <Out>\geo-pack.txt.

.PARAMETER Source
  Working geographic folder (default D:\STORM-geo).
.PARAMETER Out
  Output folder (default C:\STORM-build\geo-pack); the pack goes into <Out>\geo.
.PARAMETER Zip
  Also writes <Out>\storm-geo-<date>.zip (store only: the files are already compressed).

.EXAMPLE
  powershell -ExecutionPolicy Bypass -File tools\geo\storm-geo-pack.ps1
  powershell -ExecutionPolicy Bypass -File tools\geo\storm-geo-pack.ps1 -Zip
#>
param(
  [string]$Source = "D:\STORM-geo",
  [string]$Out = "C:\STORM-build\geo-pack",
  [switch]$Zip
)

$ErrorActionPreference = "Stop"
if ($Out -match "pCloud|^P:\\") { throw "Choose an output folder outside pCloud: $Out" }
if (-not (Test-Path $Source)) { throw "Geographic folder not found: $Source" }
$dest = Join-Path $Out "geo"
New-Item -ItemType Directory -Force -Path $dest | Out-Null
$dest = (Resolve-Path $dest).Path   # absolute: the clean-up below compares full paths

$files = New-Object System.Collections.Generic.List[System.IO.FileInfo]
function Add-Files($rel, $filter, [scriptblock]$keep = { $true }) {
  $dir = Join-Path $Source $rel
  if (-not (Test-Path $dir)) { Write-Host "  (absent : $rel)" -ForegroundColor DarkGray; return }
  Get-ChildItem -Path $dir -Filter $filter -File | Where-Object $keep | ForEach-Object { $files.Add($_) }
}
# Latest file of a family (names end with -<yyyymmdd>.pmtiles).
function Latest($list) { $list | Sort-Object Name -Descending | Select-Object -First 1 }

# Engine terrain: every level folder L0, L1, L2... of the three grids.
foreach ($grid in @("terrain", "bare", "landcover")) {
  $g = Join-Path $Source $grid
  if (Test-Path $g) {
    Get-ChildItem -Path $g -Directory | Where-Object { $_.Name -match '^L\d+$' } | ForEach-Object { Add-Files "$grid\$($_.Name)" "*" }
  }
}
Add-Files "roads" "*.bin" { $_.Name -notlike "test-*" }
Add-Files "ocean" "*.stoc"
Add-Files "ocean" "*.stl"

# Maps: the latest z14 extract of each theatre, the latest Europe overview; never combat-z*.
$vec = Join-Path $Source "sources\vector"
$theatres = @()
if (Test-Path $vec) {
  $all = Get-ChildItem -Path $vec -Filter "*.pmtiles" -File
  $theatres = $all | Where-Object { $_.Name -match '^.+-z14-\d+\.pmtiles$' } | ForEach-Object { $_.Name -replace '-z14-\d+\.pmtiles$', '' } | Sort-Object -Unique
  foreach ($t in $theatres) { $files.Add((Latest ($all | Where-Object { $_.Name -like "$t-z14-*.pmtiles" }))) }
  $eu = Latest ($all | Where-Object { $_.Name -like "europe-z*.pmtiles" })
  if ($eu) { $files.Add($eu) }
}
foreach ($t in $theatres) {
  foreach ($kind in @("elevation", "landcover")) {
    $p = Join-Path $Source "display\$t-$kind.pmtiles"
    if (Test-Path $p) { $files.Add((Get-Item $p)) }
  }
}

# Copy (only what changed since a previous pack: same size and date are skipped).
$srcFull = (Resolve-Path $Source).Path.TrimEnd('\')
$copied = 0
foreach ($f in $files) {
  $rel = $f.FullName.Substring($srcFull.Length + 1)
  $target = Join-Path $dest $rel
  $t = Get-Item $target -ErrorAction SilentlyContinue
  if ($t -and $t.Length -eq $f.Length -and $t.LastWriteTimeUtc -eq $f.LastWriteTimeUtc) { continue }
  New-Item -ItemType Directory -Force -Path (Split-Path $target) | Out-Null
  Copy-Item -LiteralPath $f.FullName -Destination $target -Force
  $copied++
}
# Remove from the pack what is no longer selected (e.g. an older dated map).
$wanted = @{}
foreach ($f in $files) { $wanted[(Join-Path $dest $f.FullName.Substring($srcFull.Length + 1)).ToLowerInvariant()] = $true }
Get-ChildItem -Path $dest -Recurse -File | Where-Object { -not $wanted[$_.FullName.ToLowerInvariant()] } | Remove-Item -Force

# Summary by part.
$srcSize = (Get-ChildItem -Path $Source -Recurse -File -ErrorAction SilentlyContinue | Measure-Object Length -Sum).Sum
$packSize = ($files | Measure-Object Length -Sum).Sum
$lines = @()
$lines += "STORM geographic pack - $(Get-Date -Format 'yyyy-MM-dd HH:mm')"
$lines += "Source : $Source  ({0:N2} Go)" -f ($srcSize / 1GB)
$lines += "Pack   : $dest  ({0:N2} Go, {1} fichiers, {2} copiés)" -f ($packSize / 1GB), $files.Count, $copied
$lines += "Théâtres : $($theatres -join ', ')"
$lines += ""
$files | Group-Object { $_.FullName.Substring($srcFull.Length + 1).Split('\')[0] } | Sort-Object Name | ForEach-Object {
  $lines += "  {0,-12} {1,9:N1} Mo  {2,6} fichiers" -f $_.Name, (($_.Group | Measure-Object Length -Sum).Sum / 1MB), $_.Count
}
$lines | ForEach-Object { Write-Host $_ }
$lines | Set-Content -Encoding UTF8 (Join-Path $Out "geo-pack.txt")

if ($Zip) {
  # tar.exe (Windows 10 and later) writes Zip64, which Compress-Archive of PowerShell 5.1 does not
  # (files over 2 GB); --options zip:compression=store because PMTiles and cells are compressed.
  $zipFile = Join-Path $Out ("storm-geo-{0}.zip" -f (Get-Date -Format 'yyyy-MM-dd'))
  if (Test-Path $zipFile) { Remove-Item $zipFile -Force }
  Push-Location $Out
  try { & tar.exe -a -c -f $zipFile --options zip:compression=store geo; if ($LASTEXITCODE) { throw "tar failed ($LASTEXITCODE)" } }
  finally { Pop-Location }
  Write-Host ("Archive : {0} ({1:N2} Go)" -f $zipFile, ((Get-Item $zipFile).Length / 1GB))
}
Write-Host "Pour l'utiliser : copier le dossier geo à côté de storm-app.exe (dossier d'installation)." -ForegroundColor Cyan
