<#
.SYNOPSIS
  STORM lot P13.3: builds the geographic data packs that the application needs, and nothing else.

.DESCRIPTION
  Copies from the working geographic folder (default D:\STORM-geo) only the files the
  application and the engine read at run time. The packs are defined in packs.json (decision of
  P of 30/11/2026, "one conflict, one pack"):
    socle              common base, always installed: coarse map of Europe;
    europe-nord        Northern Europe, NATO northern flank, western Russia (Baltic theatre);
    ukraine-mer-noire  Ukraine, Black Sea, Caucasus, southern Russia (Black Sea theatre);
    mediterranee       Mediterranean, Balkans, Levant (no prepared theatre yet).

  Kept (what the code reads):
    - terrain\L*, bare\L*, landcover\L*      engine terrain cells, by pack area (packs.json)
    - roads\*.bin                            road network of each theatre
    - ocean\<sea>-sound.stoc / .stl          climatology and sonar tables of each theatre's sea
                                             (closed seas: tables delivered; open ocean: computed
                                             on demand, decision of P of 30/11/2026)
    - sources\vector\<theatre>-z14-*.pmtiles latest map of each theatre, reduced to MaxZoom
    - sources\vector\europe-z*-*.pmtiles     coarse map of Europe (socle)
    - display\<theatre>-elevation.pmtiles, display\<theatre>-landcover.pmtiles
  Left out: sources (DEM, bathymetry, OSM downloads), combat-z15 map (not loaded by the
  application), intermediate grids, work and partial files, logs, checks, samples, tools.

  Default: one merged folder <Out>\geo with the chosen packs (to place next to storm-app.exe).
  -Split: one folder per pack, <Out>\packs\<id>\geo; all packs unzip into the same geo folder.
  The source folder is only read. A size summary per pack goes to <Out>\geo-pack.txt.

.PARAMETER Packs
  Pack ids (default: all). The socle is always added.
.PARAMETER MaxZoom
  Highest zoom kept in the theatre maps (default 12, decision of P of 30/11/2026: STORM does not
  play at street level; the application enlarges the last level beyond it). 14 keeps the maps as
  they are. The file keeps its name (the application finds the theatres by "-z14-" in the name and
  reads the real highest zoom from the file header). Reduced maps are made with pmtiles.exe into
  <Out>\work and reused while the source map does not change.
.PARAMETER Split
  One folder (and with -Zip one archive) per pack instead of one merged folder.
.PARAMETER Zip
  Also writes the archives (store only: the files are already compressed).

.EXAMPLE
  powershell -ExecutionPolicy Bypass -File tools\geo\storm-geo-pack.ps1
  powershell -ExecutionPolicy Bypass -File tools\geo\storm-geo-pack.ps1 -Split -Zip
  powershell -ExecutionPolicy Bypass -File tools\geo\storm-geo-pack.ps1 -Packs europe-nord
#>
param(
  [string]$Source = "D:\STORM-geo",
  [string]$Out = "C:\STORM-build\geo-pack",
  [string[]]$Packs = @(),
  [ValidateRange(8, 14)][int]$MaxZoom = 12,
  [switch]$Split,
  [switch]$Zip
)

$ErrorActionPreference = "Stop"
if ($Out -match "pCloud|^P:\\") { throw "Choose an output folder outside pCloud: $Out" }
if (-not (Test-Path $Source)) { throw "Geographic folder not found: $Source" }
New-Item -ItemType Directory -Force -Path $Out | Out-Null
$Out = (Resolve-Path $Out).Path
$srcFull = (Resolve-Path $Source).Path.TrimEnd('\')

# -Encoding UTF8: Windows PowerShell 5.1 would read the accented names as ANSI.
$def = Get-Content (Join-Path $PSScriptRoot 'packs.json') -Raw -Encoding UTF8 | ConvertFrom-Json
# With powershell -File, "-Packs a,b" arrives as one string "a,b": split it (10/12/2026).
$Packs = @($Packs | ForEach-Object { $_ -split ',' } | ForEach-Object { $_.Trim() } | Where-Object { $_ })
$known = @($def.packs | ForEach-Object { $_.id })
foreach ($p in $Packs) { if ($known -notcontains $p) { throw "Pack inconnu : $p (connus : $($known -join ', '))" } }
$chosen = @($def.packs | Where-Object { $_.always -or $Packs.Count -eq 0 -or $Packs -contains $_.id })

function In-Boxes([double]$lat, [double]$lon, $boxes) {
  foreach ($b in $boxes) { if ($lon -ge $b[0] -and $lon -lt $b[1] -and $lat -ge $b[2] -and $lat -lt $b[3]) { return $true } }
  return $false
}
# South-west corner of a terrain cell from its name (N53_E020.ster, S12_W070.ster).
function Cell-Corner([string]$name) {
  if ($name -notmatch '^([NS])(\d+)_([EW])(\d+)\.ster$') { return $null }
  $lat = [int]$Matches[2]; if ($Matches[1] -eq 'S') { $lat = -$lat }
  $lon = [int]$Matches[4]; if ($Matches[3] -eq 'W') { $lon = -$lon }
  return @($lat, $lon)
}
# Latest file of a family (names end with -<yyyymmdd>.pmtiles).
function Latest($list) { $list | Sort-Object Name -Descending | Select-Object -First 1 }

# Theatre map, reduced to MaxZoom when asked (pmtiles extract keeps the bounds and metadata).
function Map-File([System.IO.FileInfo]$f) {
  if ($MaxZoom -ge 14) { return $f }
  $rel = $f.FullName.Substring($srcFull.Length + 1)
  $exe = Join-Path $Source "sources\tools\pmtiles.exe"
  if (-not (Test-Path $exe)) { throw "pmtiles.exe introuvable : $exe" }
  $red = Join-Path $Out "work\z$MaxZoom\$rel"
  $r = Get-Item $red -ErrorAction SilentlyContinue
  if (-not $r -or $r.LastWriteTimeUtc -lt $f.LastWriteTimeUtc) {
    New-Item -ItemType Directory -Force -Path (Split-Path $red) | Out-Null
    Write-Host "Carte $($f.Name) : réduction au zoom $MaxZoom..." -ForegroundColor Cyan
    & $exe extract $f.FullName $red "--maxzoom=$MaxZoom" | Out-Host
    if ($LASTEXITCODE) { throw "pmtiles extract a échoué ($LASTEXITCODE) pour $($f.Name)" }
    $r = Get-Item $red
  }
  return $r
}
function Entry($f, [string]$rel) {
  if (-not $rel) { $rel = $f.FullName.Substring($srcFull.Length + 1) }
  [pscustomobject]@{ File = $f; Rel = $rel }
}

# Terrain cells of the three grids, listed once.
$cells = New-Object System.Collections.Generic.List[object]
foreach ($grid in @("terrain", "bare", "landcover")) {
  $g = Join-Path $Source $grid
  if (-not (Test-Path $g)) { continue }
  foreach ($lvl in (Get-ChildItem -Path $g -Directory | Where-Object { $_.Name -match '^L\d+$' })) {
    foreach ($f in (Get-ChildItem -Path $lvl.FullName -Filter "*.ster" -File)) {
      $c = Cell-Corner $f.Name
      if ($c) { $cells.Add([pscustomobject]@{ File = $f; Lat = $c[0]; Lon = $c[1] }) }
    }
  }
}
$vecDir = Join-Path $Source "sources\vector"
$maps = if (Test-Path $vecDir) { @(Get-ChildItem -Path $vecDir -Filter "*.pmtiles" -File) } else { @() }

# Files of each pack.
$content = [ordered]@{}
$placed = @{}
foreach ($p in $chosen) {
  $list = New-Object System.Collections.Generic.List[object]
  foreach ($pattern in @($p.files)) {
    if (-not $pattern) { continue }
    $leaf = Split-Path $pattern -Leaf
    $f = Latest ($maps | Where-Object { $_.Name -like $leaf })
    if ($f) { $list.Add((Entry $f)) }
  }
  $boxes = New-Object System.Collections.Generic.List[object]
  foreach ($z in @($p.zones)) { if ($z) { foreach ($b in $z.boxes) { $boxes.Add(@($b)) } } }
  foreach ($t in @($p.theatres)) {
    if (-not $t) { continue }
    $boxes.Add(@($t.extent))
    $m = Latest ($maps | Where-Object { $_.Name -like "$($t.name)-z14-*.pmtiles" })
    if ($m) { $list.Add((Entry (Map-File $m) $m.FullName.Substring($srcFull.Length + 1))) }
    else { Write-Host "  (pas de carte pour le théâtre $($t.name))" -ForegroundColor DarkGray }
    foreach ($kind in @("elevation", "landcover")) {
      $d = Join-Path $Source "display\$($t.name)-$kind.pmtiles"
      if (Test-Path $d) { $list.Add((Entry (Get-Item $d))) }
    }
    foreach ($r in @($t.roads)) { $rf = Join-Path $Source "roads\$r"; if (Test-Path $rf) { $list.Add((Entry (Get-Item $rf))) } }
    foreach ($s in @($t.seas)) {
      foreach ($ext in @("stoc", "stl")) { $of = Join-Path $Source "ocean\$s-sound.$ext"; if (Test-Path $of) { $list.Add((Entry (Get-Item $of))) } }
    }
  }
  if ($boxes.Count) {
    foreach ($c in $cells) {
      if (In-Boxes $c.Lat $c.Lon $boxes) { $list.Add((Entry $c.File)); $placed[$c.File.FullName] = $true }
    }
  }
  $content[$p.id] = $list
}
$orphans = @($cells | Where-Object { -not $placed[$_.File.FullName] })
if ($orphans.Count -and $Packs.Count -eq 0) {
  Write-Host ("Attention : {0} cellules de terrain hors de tout pack (ex. {1})" -f $orphans.Count, $orphans[0].File.Name) -ForegroundColor Yellow
}

# Copy into a geo folder (only what changed: same size and date are skipped), then remove from it
# what is no longer selected.
function Fill-Geo([string]$dest, $entries, [string[]]$ids) {
  New-Item -ItemType Directory -Force -Path $dest | Out-Null
  $dest = (Resolve-Path $dest).Path
  $wanted = @{}; $copied = 0
  # Manifest of each pack (geo\packs\<id>.json): read by the application to list, install and
  # remove packs. UTF-8 without BOM (the JSON reader of the application refuses a BOM).
  New-Item -ItemType Directory -Force -Path (Join-Path $dest 'packs') | Out-Null
  foreach ($id in $ids) {
    $p = $def.packs | Where-Object { $_.id -eq $id }
    $e = $content[$id]
    $man = [ordered]@{ id = $id; name = $p.name; name_en = $p.name_en; date = $stamp; max_zoom = $MaxZoom
      bytes = [int64](Size $e); files = @($e | ForEach-Object { $_.Rel.Replace('\', '/') } | Sort-Object -Unique) }
    $mf = Join-Path $dest "packs\$id.json"
    [IO.File]::WriteAllText($mf, ($man | ConvertTo-Json -Depth 4), (New-Object Text.UTF8Encoding $false))
    $wanted[$mf.ToLowerInvariant()] = $true
  }
  foreach ($e in $entries) {
    $target = Join-Path $dest $e.Rel
    $key = $target.ToLowerInvariant()
    if ($wanted[$key]) { continue }
    $wanted[$key] = $true
    $t = Get-Item $target -ErrorAction SilentlyContinue
    if ($t -and $t.Length -eq $e.File.Length -and $t.LastWriteTimeUtc -eq $e.File.LastWriteTimeUtc) { continue }
    New-Item -ItemType Directory -Force -Path (Split-Path $target) | Out-Null
    Copy-Item -LiteralPath $e.File.FullName -Destination $target -Force
    $copied++
  }
  Get-ChildItem -Path $dest -Recurse -File | Where-Object { -not $wanted[$_.FullName.ToLowerInvariant()] } | Remove-Item -Force
  return $copied
}
function Zip-Geo([string]$folder, [string]$zipFile) {
  # tar.exe (Windows 10 and later) writes Zip64, which Compress-Archive of PowerShell 5.1 does not
  # (files over 2 GB); store only because PMTiles and cells are already compressed.
  if (Test-Path $zipFile) { Remove-Item $zipFile -Force }
  Push-Location $folder
  try { & tar.exe -a -c -f $zipFile --options zip:compression=store geo; if ($LASTEXITCODE) { throw "tar a échoué ($LASTEXITCODE)" } }
  finally { Pop-Location }
  Write-Host ("Archive : {0} ({1:N2} Go)" -f $zipFile, ((Get-Item $zipFile).Length / 1GB))
}
function Size($entries) { [double](($entries | ForEach-Object { $_.File.Length } | Measure-Object -Sum).Sum) }

$stamp = Get-Date -Format 'yyyy-MM-dd'
$lines = @("STORM geographic packs - $(Get-Date -Format 'yyyy-MM-dd HH:mm') - cartes jusqu'au zoom $MaxZoom", "Source : $Source", "")
foreach ($id in $content.Keys) {
  $p = $def.packs | Where-Object { $_.id -eq $id }
  $e = $content[$id]
  $lines += "{0,-18} {1,-45} {2,7:N2} Go  {3,6} fichiers" -f $id, $p.name, ((Size $e) / 1GB), $e.Count
  $e | Group-Object { $_.Rel.Split('\')[0] } | Sort-Object Name | ForEach-Object {
    $lines += "    {0,-12} {1,9:N1} Mo  {2,6} fichiers" -f $_.Name, ((Size $_.Group) / 1MB), $_.Count
  }
}
if ($Split) {
  foreach ($id in $content.Keys) {
    $folder = Join-Path $Out "packs\$id"
    $n = Fill-Geo (Join-Path $folder 'geo') $content[$id] @($id)
    $lines += "Pack $id : $folder\geo ($n copiés)"
    if ($Zip) { Zip-Geo $folder (Join-Path $Out "storm-geo-$id-$stamp.zip") }
  }
} else {
  $all = New-Object System.Collections.Generic.List[object]
  foreach ($id in $content.Keys) { foreach ($x in $content[$id]) { $all.Add($x) } }
  $n = Fill-Geo (Join-Path $Out 'geo') $all @($content.Keys)
  $lines += ""; $lines += "Dossier fusionné : $Out\geo ($n copiés)"
  if ($Zip) { Zip-Geo $Out (Join-Path $Out "storm-geo-$stamp.zip") }
}
$lines | ForEach-Object { Write-Host $_ }
$lines | Set-Content -Encoding UTF8 (Join-Path $Out "geo-pack.txt")
Write-Host "Pour l'utiliser : le dossier geo va à côté de storm-app.exe ; les packs se décompressent tous dans ce même dossier." -ForegroundColor Cyan
