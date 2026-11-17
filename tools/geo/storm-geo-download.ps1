<#
.SYNOPSIS
  STORM lot P2.1: download the geographic sources of the Baltic theatre (study E8).

.DESCRIPTION
  Downloads, into a working folder OUTSIDE pCloud:
    - Copernicus DEM GLO-90 tiles for the whole theatre (lon 9..31 E, lat 53..66 N);
    - Copernicus DEM GLO-30 tiles for the MVP combat zone (lon 17..29 E, lat 53..60 N);
    - EMODnet Bathymetry mean depth (DTM, 1/16 arc minute) by 2 x 2 degree blocks (WCS);
    - the Protomaps vector basemap extract: zoom <= 14 on the theatre, zoom 15 on the combat zone
      (two files, both loaded by the application;
       go-pmtiles CLI downloaded from its GitHub releases).
  Nothing else is installed. The script can be re-run: files already present are skipped.
  Sea tiles do not exist in Copernicus DEM (404): this is expected and logged as such.

.PARAMETER Root
  Working folder (default D:\STORM-geo\sources). Must not be inside pCloud.

.EXAMPLE
  powershell -ExecutionPolicy Bypass -File storm-geo-download.ps1
  powershell -ExecutionPolicy Bypass -File storm-geo-download.ps1 -Root E:\geo\sources
#>
param(
  [string]$Root = "D:\STORM-geo\sources",
  [switch]$SkipVector
)

$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"   # makes Invoke-WebRequest much faster
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

if ($Root -match "pCloud|^P:\\") { throw "Choose a folder outside pCloud (lesson R-O4): $Root" }
$dirs = @("dem30", "dem90", "bathy", "vector", "tools")
foreach ($d in $dirs) { New-Item -ItemType Directory -Force -Path (Join-Path $Root $d) | Out-Null }
$log = Join-Path $Root "download.log"
function Log($m) { $line = "{0}  {1}" -f (Get-Date -Format "yyyy-MM-dd HH:mm:ss"), $m; Write-Host $line; Add-Content -Path $log -Value $line }

function Get-File($url, $dest, [int]$minBytes = 1) {
  if ((Test-Path $dest) -and ((Get-Item $dest).Length -ge $minBytes)) { return "skip" }
  for ($try = 1; $try -le 3; $try++) {
    try {
      Invoke-WebRequest -Uri $url -OutFile "$dest.part" -UseBasicParsing -TimeoutSec 600
      Move-Item -Force "$dest.part" $dest
      return "ok"
    } catch {
      $code = $null
      if ($_.Exception.Response) { $code = [int]$_.Exception.Response.StatusCode }
      if (Test-Path "$dest.part") { Remove-Item -Force "$dest.part" }
      if ($code -eq 404 -or $code -eq 403) { return "absent" }   # sea tile / missing tile
      if ($try -eq 3) { Log "ERROR $url : $($_.Exception.Message)"; return "error" }
      Start-Sleep -Seconds (5 * $try)
    }
  }
}

function Tile-Name($res, $lat, $lon) {
  $ns = if ($lat -ge 0) { "N{0:D2}" -f $lat } else { "S{0:D2}" -f (-$lat) }
  $ew = if ($lon -ge 0) { "E{0:D3}" -f $lon } else { "W{0:D3}" -f (-$lon) }
  "Copernicus_DSM_COG_{0}_{1}_00_{2}_00_DEM" -f $res, $ns, $ew
}

function Get-Dem($label, $bucket, $res, $folder, $lat0, $lat1, $lon0, $lon1) {
  $stats = @{ ok = 0; skip = 0; absent = 0; error = 0 }
  for ($lat = $lat0; $lat -le $lat1; $lat++) {
    for ($lon = $lon0; $lon -le $lon1; $lon++) {
      $n = Tile-Name $res $lat $lon
      $r = Get-File "https://$bucket.s3.amazonaws.com/$n/$n.tif" (Join-Path $Root "$folder\$n.tif") 1000
      $stats[$r]++
    }
  }
  Log ("{0}: {1} downloaded, {2} already present, {3} absent (sea), {4} errors" -f $label, $stats.ok, $stats.skip, $stats.absent, $stats.error)
  return $stats.error
}

Log "STORM geographic sources -> $Root"
$errors = 0

# 1. Relief: GLO-90 on the whole theatre, GLO-30 on the combat zone (decision of P, 17/11/2026).
$errors += Get-Dem "GLO-90 theatre" "copernicus-dem-90m" 30 "dem90" 53 65 9 30
$errors += Get-Dem "GLO-30 combat zone" "copernicus-dem-30m" 10 "dem30" 53 59 17 28

# 2. Bathymetry: EMODnet DTM mean depth, WCS 1.0.0, 2 x 2 degree blocks at 1/16 arc minute.
$res = "0.00104166666667"
$b = @{ ok = 0; skip = 0; absent = 0; error = 0 }
for ($lat = 53; $lat -lt 66; $lat += 2) {
  for ($lon = 9; $lon -lt 31; $lon += 2) {
    $lat2 = [Math]::Min($lat + 2, 66); $lon2 = [Math]::Min($lon + 2, 31)
    $url = "https://ows.emodnet-bathymetry.eu/wcs?service=wcs&version=1.0.0&request=getcoverage&coverage=emodnet:mean&crs=EPSG:4326" +
           "&BBOX=$lon,$lat,$lon2,$lat2&format=image/tiff&interpolation=nearest&resx=$res&resy=$res"
    $r = Get-File $url (Join-Path $Root ("bathy\emodnet_mean_N{0}_E{1:D3}.tif" -f $lat, $lon)) 10000
    $b[$r]++
  }
}
Log ("EMODnet bathymetry: {0} downloaded, {1} already present, {2} absent, {3} errors" -f $b.ok, $b.skip, $b.absent, $b.error)
$errors += $b.error

# 3. Vector basemap: Protomaps daily planet, extracted by bounding box with the pmtiles CLI.
if (-not $SkipVector) {
  $exe = Join-Path $Root "tools\pmtiles.exe"
  if (-not (Test-Path $exe)) {
    $rel = Invoke-RestMethod -Uri "https://api.github.com/repos/protomaps/go-pmtiles/releases/latest" -UseBasicParsing
    $asset = $rel.assets | Where-Object { $_.name -match "Windows_x86_64\.zip$" } | Select-Object -First 1
    if (-not $asset) { throw "pmtiles Windows release not found" }
    $zip = Join-Path $Root "tools\pmtiles.zip"
    Invoke-WebRequest -Uri $asset.browser_download_url -OutFile $zip -UseBasicParsing
    Expand-Archive -Force $zip (Join-Path $Root "tools")
    Log "pmtiles CLI $($rel.tag_name) installed in tools\"
  }
  # Most recent daily build (the bucket keeps the last week).
  $build = $null
  for ($d = 0; $d -le 8 -and -not $build; $d++) {
    $name = (Get-Date).AddDays(-$d).ToString("yyyyMMdd")
    try { Invoke-WebRequest -Method Head -Uri "https://build.protomaps.com/$name.pmtiles" -UseBasicParsing -TimeoutSec 60 | Out-Null; $build = $name } catch { }
  }
  if (-not $build) { Log "ERROR: no Protomaps daily build found in the last 8 days"; $errors++ }
  else {
    Log "Protomaps build $build"
    $src = "https://build.protomaps.com/$build.pmtiles"
    $theatre = Join-Path $Root "vector\baltique-z14-$build.pmtiles"
    $combat = Join-Path $Root "vector\combat-z15-$build.pmtiles"
    if (-not (Test-Path $theatre)) { & $exe extract $src $theatre --bbox=9,53,31,66 --maxzoom=14; if ($LASTEXITCODE) { $errors++ } }
    if (-not (Test-Path $combat)) { & $exe extract $src $combat --bbox=17,53,29,60 --maxzoom=15; if ($LASTEXITCODE) { $errors++ } }
  }
}

# Summary
$sum = Get-ChildItem -Recurse -File $Root | Where-Object { $_.Extension -ne ".part" } | Measure-Object -Property Length -Sum
Log ("Done: {0} files, {1:N1} GB, {2} errors. Tell Claude when finished." -f $sum.Count, ($sum.Sum / 1GB), $errors)
