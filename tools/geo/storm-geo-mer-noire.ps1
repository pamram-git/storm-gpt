<#
.SYNOPSIS
  STORM lot P10.99: download and prepare the geographic data of the Black Sea theatre.

.DESCRIPTION
  Same chain as the Baltic (lots P2 and P3), for the theatre "mer-noire" of tools\geo\theatres.py:
    theatre      lon 26..42 E, lat 40..49 N (Black Sea, Bosporus, Sea of Azov and their coasts)
    combat zone  lon 28..38 E, lat 43..48 N (Constanta to Novorossiysk, Odesa, Crimea, Kherson,
                 Zaporizhzhia): relief at 30 m, bare earth and land cover for ground vehicles.

  1. Download, into <Root>\sources-mer-noire (kept apart from the Baltic sources):
     - Copernicus DEM GLO-90 (theatre) and GLO-30 (combat zone)          -> dem90\, dem30\
     - EMODnet Bathymetry mean depth, 2 x 2 degree blocks                  -> bathy\
     - ESA WorldCover 2021 (CC BY 4.0), 3 x 3 degree tiles                 -> worldcover\
     - FABDEM V1-2 (CC BY-NC-SA 4.0), combat-zone tiles of two archives    -> fabdem\
     - Copernicus Marine Black Sea reanalysis BLKSEA_MULTIYEAR_PHY_007_004,
       monthly temperature and salinity, two files per year                -> ocean\
       (your Copernicus Marine account, already used for the Baltic)
     - Protomaps vector map of the theatre, zoom <= 14 -> <Root>\sources\vector\mer-noire-z14-<date>.pmtiles
  2. Build (Python with rasterio, h5py, pmtiles, as for the Baltic; then storm.exe):
     - merged land and sea relief          -> <Root>\mer-noire\
     - engine relief grids                 -> <Root>\terrain\  (next to the Baltic cells)
     - bare earth and land cover           -> <Root>\bare\, <Root>\landcover\
     - map tiles                           -> <Root>\display\mer-noire-elevation.pmtiles, mer-noire-landcover.pmtiles
     - ocean climatology                   -> <Root>\ocean\black-sea-sound.stoc
     - precomputed sonar tables            -> <Root>\ocean\black-sea-sound.stl

  Everything can be re-run: what is already there is skipped. Log in <Root>\mer-noire.log.
  Expected: about 10 GB of sources (3 GB of vector map, 4 GB of FABDEM archives that can be
  deleted afterwards) and 2 to 3 GB of prepared data; several hours, mostly the build.

.PARAMETER Root
  Geographic data folder of STORM (default D:\STORM-geo). Must not be inside pCloud.
.PARAMETER Storm
  storm.exe used for the sonar tables (default C:\STORM-build\storm\target\release\storm.exe).
.PARAMETER Python
  Python command (default python).
.PARAMETER Skip
  Parts to skip: any of dem, bathy, worldcover, fabdem, ocean, vector, build, tables.

.EXAMPLE
  powershell -ExecutionPolicy Bypass -File tools\geo\storm-geo-mer-noire.ps1
  powershell -ExecutionPolicy Bypass -File tools\geo\storm-geo-mer-noire.ps1 -Skip vector,tables
#>
param(
  [string]$Root = "D:\STORM-geo",
  [string]$Storm = "C:\STORM-build\storm\target\release\storm.exe",
  [string]$Python = "python",
  [int]$FirstYear = 2014,
  [int]$LastYear = 2023,
  [string[]]$Skip = @()
)

$ErrorActionPreference = "Stop"
$Skip = @($Skip | ForEach-Object { $_ -split "," } | ForEach-Object { $_.Trim().ToLower() })
$ProgressPreference = "SilentlyContinue"
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
Add-Type -AssemblyName System.IO.Compression.FileSystem

if ($Root -match "pCloud|^P:\\") { throw "Choose a folder outside pCloud (lesson R-O4): $Root" }
$Src = Join-Path $Root "sources-mer-noire"
$Tools = Join-Path $Root "sources\tools"         # pmtiles and Copernicus tools of the Baltic, reused
foreach ($d in @("dem30", "dem90", "bathy", "worldcover", "fabdem", "ocean", "downloads")) { New-Item -ItemType Directory -Force -Path (Join-Path $Src $d) | Out-Null }
foreach ($d in @("sources\vector", "sources\tools", "display", "ocean")) { New-Item -ItemType Directory -Force -Path (Join-Path $Root $d) | Out-Null }
$Here = Split-Path -Parent $MyInvocation.MyCommand.Path
$log = Join-Path $Root "mer-noire.log"
function Log($m) { $line = "{0}  {1}" -f (Get-Date -Format "yyyy-MM-dd HH:mm:ss"), $m; Write-Host $line; Add-Content -Path $log -Value $line }

function Get-File($url, $dest, [int64]$minBytes = 1) {
  if ((Test-Path $dest) -and ((Get-Item $dest).Length -ge $minBytes)) { return "skip" }
  for ($try = 1; $try -le 3; $try++) {
    try {
      Invoke-WebRequest -Uri $url -OutFile "$dest.part" -UseBasicParsing -TimeoutSec 3600
      Move-Item -Force "$dest.part" $dest
      return "ok"
    } catch {
      $code = $null
      if ($_.Exception.Response) { $code = [int]$_.Exception.Response.StatusCode }
      if (Test-Path "$dest.part") { Remove-Item -Force "$dest.part" }
      if ($code -eq 404 -or $code -eq 403) { return "absent" }   # sea tile / missing tile
      if ($try -eq 3) { Log "ERROR $url : $($_.Exception.Message)"; return "error" }
      Start-Sleep -Seconds (10 * $try)
    }
  }
}

function Tile-Name($res, $lat, $lon) {
  "Copernicus_DSM_COG_{0}_N{1:D2}_00_E{2:D3}_00_DEM" -f $res, $lat, $lon
}

function Get-Dem($label, $bucket, $res, $folder, $lat0, $lat1, $lon0, $lon1) {
  $stats = @{ ok = 0; skip = 0; absent = 0; error = 0 }
  for ($lat = $lat0; $lat -le $lat1; $lat++) {
    for ($lon = $lon0; $lon -le $lon1; $lon++) {
      $n = Tile-Name $res $lat $lon
      $r = Get-File "https://$bucket.s3.amazonaws.com/$n/$n.tif" (Join-Path $Src "$folder\$n.tif") 1000
      $stats[$r]++
    }
  }
  Log ("{0}: {1} downloaded, {2} already present, {3} absent (sea), {4} errors" -f $label, $stats.ok, $stats.skip, $stats.absent, $stats.error)
  return $stats.error
}

# Runs a native command; Windows PowerShell must not stop on what it writes on stderr.
function Run($label, [scriptblock]$cmd) {
  Log "$label ..."
  $ErrorActionPreference = "Continue"
  & $cmd 2>&1 | ForEach-Object { "$_" } | ForEach-Object { Write-Host "  $_"; Add-Content -Path $log -Value "  $_" }
  $code = $LASTEXITCODE
  $ErrorActionPreference = "Stop"
  if ($code -ne 0) { Log "ERROR: $label (exit code $code)"; return 1 }
  Log "$label : done"
  return 0
}

Log "STORM mer-noire -> $Root"
$errors = 0

# 1. Relief: GLO-90 on the theatre, GLO-30 on the combat zone.
if ($Skip -notcontains "dem") {
  $errors += Get-Dem "GLO-90 theatre" "copernicus-dem-90m" 30 "dem90" 40 48 26 41
  $errors += Get-Dem "GLO-30 combat zone" "copernicus-dem-30m" 10 "dem30" 43 47 28 37
}

# 2. Bathymetry: EMODnet DTM mean depth (it covers the Black Sea and the Sea of Azov).
if ($Skip -notcontains "bathy") {
  $res = "0.00104166666667"
  $b = @{ ok = 0; skip = 0; absent = 0; error = 0 }
  for ($lat = 40; $lat -lt 49; $lat += 2) {
    for ($lon = 26; $lon -lt 42; $lon += 2) {
      $lat2 = [Math]::Min($lat + 2, 49); $lon2 = [Math]::Min($lon + 2, 42)
      $url = "https://ows.emodnet-bathymetry.eu/wcs?service=wcs&version=1.0.0&request=getcoverage&coverage=emodnet:mean&crs=EPSG:4326" +
             "&BBOX=$lon,$lat,$lon2,$lat2&format=image/tiff&interpolation=nearest&resx=$res&resy=$res"
      $r = Get-File $url (Join-Path $Src ("bathy\emodnet_mean_N{0}_E{1:D3}.tif" -f $lat, $lon)) 10000
      $b[$r]++
    }
  }
  Log ("EMODnet bathymetry: {0} downloaded, {1} already present, {2} absent, {3} errors" -f $b.ok, $b.skip, $b.absent, $b.error)
  $errors += $b.error
}

# 3. ESA WorldCover: 3 x 3 degree tiles named after their south-west corner (multiples of 3).
if ($Skip -notcontains "worldcover") {
  $s = @{ ok = 0; skip = 0; absent = 0; error = 0 }
  foreach ($lat in 42, 45) {
    foreach ($lon in 27, 30, 33, 36) {
      $name = "ESA_WorldCover_10m_2021_v200_N{0:D2}E{1:D3}_Map.tif" -f $lat, $lon
      $r = Get-File "https://esa-worldcover.s3.eu-central-1.amazonaws.com/v200/2021/map/$name" (Join-Path $Src "worldcover\$name") 100000
      $s[$r]++
    }
  }
  Log ("WorldCover: {0} downloaded, {1} already present, {2} absent (sea), {3} errors" -f $s.ok, $s.skip, $s.absent, $s.error)
  $errors += $s.error
}

# 4. FABDEM V1-2: 10 x 10 degree archives; only the combat-zone 1 x 1 degree tiles are kept.
if ($Skip -notcontains "fabdem") {
  foreach ($zip in "N40E020-N50E030_FABDEM_V1-2.zip", "N40E030-N50E040_FABDEM_V1-2.zip") {
    $dest = Join-Path $Src "downloads\$zip"
    $r = Get-File "https://data.bris.ac.uk/datasets/s5hqmjcdj8yo2ibzi9b4ew3sn/$zip" $dest 1000000
    Log "FABDEM archive $zip : $r"
    if ($r -eq "error" -or $r -eq "absent") { $errors++; continue }
    $kept = 0
    $z = [System.IO.Compression.ZipFile]::OpenRead($dest)
    try {
      foreach ($e in $z.Entries) {
        if ($e.Name -match "^N(\d\d)E(\d\d\d)_FABDEM_V1-2\.tif$") {
          $la = [int]$Matches[1]; $lo = [int]$Matches[2]
          if ($la -ge 43 -and $la -le 47 -and $lo -ge 28 -and $lo -le 37) {
            $out = Join-Path $Src "fabdem\$($e.Name)"
            if (-not (Test-Path $out)) { [System.IO.Compression.ZipFileExtensions]::ExtractToFile($e, $out) }
            $kept++
          }
        }
      }
    } finally { $z.Dispose() }
    Log "FABDEM $zip : $kept combat-zone tiles in fabdem\ (the archive can be deleted afterwards)"
  }
}

# 5. Copernicus Marine Black Sea reanalysis: temperature and salinity, monthly, one file each per year.
if ($Skip -notcontains "ocean") {
  $cm = Join-Path $Tools "copernicusmarine.exe"
  if (-not (Test-Path $cm)) {
    $url = "https://github.com/mercator-ocean/copernicus-marine-toolbox/releases/download/v2.5.1/copernicusmarine.exe"
    $r = Get-File $url $cm 1000000
    if ($r -ne "ok" -and $r -ne "skip") { throw "Copernicus Marine Toolbox: download failed ($url)" }
    Log "Copernicus Marine Toolbox v2.5.1 installed in $Tools"
  }
  $ca = Join-Path $Tools "cacert.pem"
  $r = Get-File "https://curl.se/ca/cacert.pem" $ca 100000
  if ($r -ne "ok" -and $r -ne "skip") { throw "CA bundle: download failed" }
  $env:COPERNICUSMARINE_SET_SSL_CERTIFICATE_PATH = $ca
  $env:REQUESTS_CA_BUNDLE = $ca
  $env:SSL_CERT_FILE = $ca
  $ErrorActionPreference = "Continue"
  & $cm login --check-credentials-valid *> $null
  if ($LASTEXITCODE -ne 0) {
    Write-Host ""
    Write-Host "Copernicus Marine: please log in with your Copernicus Marine account (asked once)."
    & $cm login
    if ($LASTEXITCODE -ne 0) { Log "ERROR: Copernicus Marine login failed"; $errors++ }
  } else { Log "Copernicus Marine: already logged in" }
  for ($y = $FirstYear; $y -le $LastYear; $y++) {
    # Dataset ids of the product: "temp" for temperature, "sal" for salinity (files keep tem / sal).
    foreach ($v in @(@("tem", "thetao", "temp"), @("sal", "so", "sal"))) {
      $file = "blk_$($v[0])_my_P1M_$y.nc"
      if (Test-Path (Join-Path $Src "ocean\$file")) { continue }
      & $cm subset --dataset-id "cmems_mod_blk_phy-$($v[2])_my_2.5km_P1M-m" --variable $v[1] `
        --start-datetime "$y-01-01T00:00:00" --end-datetime "$y-12-31T23:59:59" `
        --output-directory (Join-Path $Src "ocean") --output-filename $file --disable-progress-bar 2>&1 |
        ForEach-Object { "$_" } | Select-Object -Last 3 | ForEach-Object { Write-Host "  $_" }
      if ($LASTEXITCODE -ne 0) { Log "ERROR: ocean $file"; $errors++ } else { Log "ocean $y : $file" }
    }
  }
  $ErrorActionPreference = "Stop"
}

# 6. Vector map: Protomaps daily planet, theatre extract up to zoom 14.
if ($Skip -notcontains "vector") {
  $exe = Join-Path $Tools "pmtiles.exe"
  if (-not (Test-Path $exe)) {
    $rel = Invoke-RestMethod -Uri "https://api.github.com/repos/protomaps/go-pmtiles/releases/latest" -UseBasicParsing
    $asset = $rel.assets | Where-Object { $_.name -match "Windows_x86_64\.zip$" } | Select-Object -First 1
    if (-not $asset) { throw "pmtiles Windows release not found" }
    $zip = Join-Path $Tools "pmtiles.zip"
    Invoke-WebRequest -Uri $asset.browser_download_url -OutFile $zip -UseBasicParsing
    Expand-Archive -Force $zip $Tools
    Log "pmtiles CLI $($rel.tag_name) installed in $Tools"
  }
  $have = Get-ChildItem (Join-Path $Root "sources\vector") -Filter "mer-noire-z14-*.pmtiles" -ErrorAction SilentlyContinue
  if ($have) { Log "Vector map already present: $($have[-1].Name)" }
  else {
    $build = $null
    for ($d = 0; $d -le 8 -and -not $build; $d++) {
      $name = (Get-Date).AddDays(-$d).ToString("yyyyMMdd")
      try { Invoke-WebRequest -Method Head -Uri "https://build.protomaps.com/$name.pmtiles" -UseBasicParsing -TimeoutSec 60 | Out-Null; $build = $name } catch { }
    }
    if (-not $build) { Log "ERROR: no Protomaps daily build found in the last 8 days"; $errors++ }
    else {
      # Written under another name, then renamed: an interrupted extract is never taken as done.
      $dest = Join-Path $Root "sources\vector\mer-noire-z14-$build.pmtiles"
      $part = "$dest.part"
      if (Test-Path $part) { Remove-Item -Force $part }
      $e = Run "Protomaps $build, theatre extract" { & $exe extract "https://build.protomaps.com/$build.pmtiles" $part --bbox=26,40,42,49 --maxzoom=14 }
      if ($e -eq 0) { Move-Item -Force $part $dest } else { $errors += $e }
    }
  }
}

# 7. Build: the same Python tools as the Baltic, with the theatre "mer-noire".
if ($Skip -notcontains "build") {
  # The Python of the Baltic build (lots P2, P3) must have these modules.
  $ErrorActionPreference = "Continue"
  & $Python -c "import rasterio, numpy, h5py, PIL, pmtiles" 2>$null
  $ok = ($LASTEXITCODE -eq 0)
  $ErrorActionPreference = "Stop"
  if (-not $ok) {
    Log "ERROR: '$Python' lacks rasterio, numpy, h5py, Pillow or pmtiles. Give the Python used for the Baltic with -Python, or install them: $Python -m pip install rasterio numpy h5py pillow pmtiles"
    exit 1
  }
  if ($errors) { Log "Downloads had $errors errors: run the script again before the build (nothing is downloaded twice)."; exit 1 }
  $prep = Join-Path $Root "mer-noire"
  $steps = @(
    @("Relief, land and sea merged", { & $Python (Join-Path $Here "prepare_theatre.py") $Src $prep --theatre mer-noire }),
    @("Engine relief grids", { & $Python (Join-Path $Here "build_engine_grids.py") $prep (Join-Path $Root "terrain") --checkpoints checkpoints-mer-noire.csv }),
    @("Bare earth and land cover", { & $Python (Join-Path $Here "build_land_grids.py") $Src $Root }),
    @("Relief map tiles", { & $Python (Join-Path $Here "build_display_tiles.py") $prep (Join-Path $Root "display\mer-noire-elevation.pmtiles") }),
    @("Land-cover map tiles", { & $Python (Join-Path $Here "build_cover_tiles.py") $Src (Join-Path $Root "display\mer-noire-landcover.pmtiles") }),
    @("Ocean climatology", { & $Python (Join-Path $Here "build_ocean_grid.py") (Join-Path $Src "ocean") (Join-Path $Root "ocean\black-sea-sound.stoc") --sea black-sea })
  )
  foreach ($s in $steps) {
    $e = Run $s[0] $s[1]
    if ($e) { $errors += $e; Log "Stopped: run the script again with -Skip dem,bathy,worldcover,fabdem,ocean,vector to resume the build."; break }
  }
}

# 8. Sonar tables of the whole Black Sea, the four seasons, immersions down to 500 m (lot M15,
#    point 2.21: the Type 209 of the base operates down to 500 m; deeper paths are computed during
#    the simulation, with the same values). Existing tables are kept: only the missing ones are computed.
if ($Skip -notcontains "tables" -and -not $errors) {
  if (-not (Test-Path $Storm)) { Log "storm.exe not found ($Storm): sonar tables skipped (they are computed during the simulation instead)" }
  else {
    # Several seas need storm.exe 0.0.41 or later (lot P10.99): an older one only knows the Baltic.
    $v = (& $Storm 2>&1 | Out-String)
    if ($v -match "v0\.0\.(\d+)" -and [int]$Matches[1] -lt 41) {
      Log "ERROR: $Storm is too old ($($Matches[0])): rebuild it (cargo build --release), then run the script again with -Skip dem,bathy,worldcover,fabdem,ocean,vector,build"
      $errors += 1
    }
    else { $errors += Run "Sonar tables" { & $Storm tl-build $Root all 40.5 27.3 47.0 42.0 500 } }
  }
}

Log ("Done, {0} errors. Tell Claude when finished (copy the end of {1})." -f $errors, $log)
