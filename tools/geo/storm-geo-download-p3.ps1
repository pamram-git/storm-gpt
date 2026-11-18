<#
.SYNOPSIS
  STORM lot P3: download the land cover, bare-earth relief and Baltic ocean sources.

.DESCRIPTION
  Into the same working folder as lot P2 (outside pCloud):
    - ESA WorldCover 2021 v200 (10 m land cover, CC BY 4.0), 3 x 3 degree tiles over the combat
      zone (lon 15..30 E, lat 51..60 N) -> worldcover\
    - FABDEM V1-2 (bare-earth Copernicus DEM, CC BY-NC-SA 4.0), only the 1 x 1 degree tiles of
      the combat zone (lon 17..29 E, lat 53..60 N), extracted from the 10 x 10 degree archives
      -> fabdem\
    - Copernicus Marine Baltic Sea reanalysis, monthly means of temperature and salinity
      (cmems_mod_bal_phy_my_P1M-m), one file per year -> ocean\
      Needs a free Copernicus Marine account: the script asks you to log in once, in this window
      (your user name and password are typed by you and stored by the Copernicus tool only).
  Re-runnable: what is already there is skipped. Log in download-p3.log.

.PARAMETER Root
  Working folder (default D:\STORM-geo\sources, as in lot P2). Must not be inside pCloud.
.PARAMETER FirstYear / LastYear
  Years of the ocean climatology (default 2014..2023: ten years, a few GB).
.PARAMETER Skip
  Parts to skip: any of worldcover, fabdem, ocean.

.EXAMPLE
  powershell -ExecutionPolicy Bypass -File storm-geo-download-p3.ps1
  powershell -ExecutionPolicy Bypass -File storm-geo-download-p3.ps1 -Skip ocean
#>
param(
  [string]$Root = "D:\STORM-geo\sources",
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
foreach ($d in @("worldcover", "fabdem", "ocean", "tools", "downloads")) { New-Item -ItemType Directory -Force -Path (Join-Path $Root $d) | Out-Null }
$log = Join-Path $Root "download-p3.log"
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
      if ($code -eq 404 -or $code -eq 403) { return "absent" }
      if ($try -eq 3) { Log "ERROR $url : $($_.Exception.Message)"; return "error" }
      Start-Sleep -Seconds (10 * $try)
    }
  }
}

Log "STORM P3 sources -> $Root"
$errors = 0

# 1. ESA WorldCover: 3 x 3 degree tiles named after their south-west corner (multiples of 3).
if ($Skip -notcontains "worldcover") {
  $s = @{ ok = 0; skip = 0; absent = 0; error = 0 }
  foreach ($lat in 51, 54, 57) {
    foreach ($lon in 15, 18, 21, 24, 27) {
      $name = "ESA_WorldCover_10m_2021_v200_N{0:D2}E{1:D3}_Map.tif" -f $lat, $lon
      $r = Get-File "https://esa-worldcover.s3.eu-central-1.amazonaws.com/v200/2021/map/$name" (Join-Path $Root "worldcover\$name") 100000
      $s[$r]++
    }
  }
  Log ("WorldCover: {0} downloaded, {1} already present, {2} absent (sea), {3} errors" -f $s.ok, $s.skip, $s.absent, $s.error)
  $errors += $s.error
}

# 2. FABDEM V1-2: 10 x 10 degree archives; only the combat-zone 1 x 1 degree tiles are kept.
if ($Skip -notcontains "fabdem") {
  foreach ($zip in "N50E010-N60E020_FABDEM_V1-2.zip", "N50E020-N60E030_FABDEM_V1-2.zip") {
    $dest = Join-Path $Root "downloads\$zip"
    $r = Get-File "https://data.bris.ac.uk/datasets/s5hqmjcdj8yo2ibzi9b4ew3sn/$zip" $dest 1000000
    Log "FABDEM archive $zip : $r"
    if ($r -eq "error" -or $r -eq "absent") { $errors++; continue }
    $kept = 0
    $z = [System.IO.Compression.ZipFile]::OpenRead($dest)
    try {
      foreach ($e in $z.Entries) {
        if ($e.Name -match "^N(\d\d)E(\d\d\d)_FABDEM_V1-2\.tif$") {
          $la = [int]$Matches[1]; $lo = [int]$Matches[2]
          if ($la -ge 53 -and $la -le 59 -and $lo -ge 17 -and $lo -le 28) {
            $out = Join-Path $Root "fabdem\$($e.Name)"
            if (-not (Test-Path $out)) { [System.IO.Compression.ZipFileExtensions]::ExtractToFile($e, $out) }
            $kept++
          }
        }
      }
    } finally { $z.Dispose() }
    Log "FABDEM $zip : $kept combat-zone tiles in fabdem\ (the archive can be deleted afterwards)"
  }
}

# 3. Copernicus Marine Baltic reanalysis, monthly temperature and salinity, one file per year.
if ($Skip -notcontains "ocean") {
  $cm = Join-Path $Root "tools\copernicusmarine.exe"
  if (-not (Test-Path $cm)) {
    # Fixed version: the newest GitHub release does not always carry the Windows binary.
    $url = "https://github.com/mercator-ocean/copernicus-marine-toolbox/releases/download/v2.5.1/copernicusmarine.exe"
    $r = Get-File $url $cm 1000000
    if ($r -ne "ok" -and $r -ne "skip") { throw "Copernicus Marine Toolbox: download failed ($url)" }
    Log "Copernicus Marine Toolbox v2.5.1 installed in tools\"
  }
  # The one-file toolbox unpacks itself in %TEMP% and may lose its CA bundle there (seen on P's PC:
  # "Could not find a suitable TLS CA certificate bundle"). Give it the Mozilla bundle explicitly.
  $ca = Join-Path $Root "tools\cacert.pem"
  $r = Get-File "https://curl.se/ca/cacert.pem" $ca 100000
  if ($r -ne "ok" -and $r -ne "skip") { throw "CA bundle: download failed" }
  $env:COPERNICUSMARINE_SET_SSL_CERTIFICATE_PATH = $ca
  $env:REQUESTS_CA_BUNDLE = $ca
  $env:SSL_CERT_FILE = $ca
  # The toolbox writes its information messages on stderr: Windows PowerShell would treat them as
  # errors under "Stop", so native calls run with "Continue" and are judged on their exit code only.
  $ErrorActionPreference = "Continue"
  & $cm login --check-credentials-valid *> $null
  if ($LASTEXITCODE -ne 0) {
    Write-Host ""
    Write-Host "Copernicus Marine: please log in with your Copernicus Marine account (asked once)."
    & $cm login
    if ($LASTEXITCODE -ne 0) { Log "ERROR: Copernicus Marine login failed"; $errors++ }
  } else { Log "Copernicus Marine: already logged in" }
  for ($y = $FirstYear; $y -le $LastYear; $y++) {
    $file = "bal_phy_my_P1M_TS_$y.nc"
    if (Test-Path (Join-Path $Root "ocean\$file")) { continue }
    & $cm subset --dataset-id cmems_mod_bal_phy_my_P1M-m --variable thetao --variable so `
      --start-datetime "$y-01-01T00:00:00" --end-datetime "$y-12-31T23:59:59" `
      --output-directory (Join-Path $Root "ocean") --output-filename $file --disable-progress-bar 2>&1 |
      ForEach-Object { "$_" } | Select-Object -Last 3 | ForEach-Object { Write-Host "  $_" }
    if ($LASTEXITCODE -ne 0) { Log "ERROR: ocean $y"; $errors++ } else { Log "ocean $y : $file" }
  }
  $ErrorActionPreference = "Stop"
}

$sum = Get-ChildItem -Recurse -File (Join-Path $Root "worldcover"), (Join-Path $Root "fabdem"), (Join-Path $Root "ocean") | Measure-Object -Property Length -Sum
Log ("Done: {0} files, {1:N1} GB, {2} errors. Tell Claude when finished." -f $sum.Count, ($sum.Sum / 1GB), $errors)
