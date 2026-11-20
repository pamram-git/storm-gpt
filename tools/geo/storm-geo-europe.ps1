<#
.SYNOPSIS
  STORM lot P9: download a coarse vector map of all of Europe, drawn under the detailed
  theatre map so that the map has no hole when the view goes beyond the theatre.

.DESCRIPTION
  Extracts, from the latest Protomaps daily build, the area lon -12..50 E, lat 34..72 N
  (the whole area the map can show) up to zoom 8 (country, region and town detail; roads
  down to main roads). Written to <Root>\vector\europe-z8-<build>.pmtiles, next to the
  detailed theatre extract; the application loads it by itself.
  A dry run first prints the size, then the extract runs (a few hundred MB expected).
  The script can be re-run: a file already present is skipped.

.EXAMPLE
  powershell -ExecutionPolicy Bypass -File tools\geo\storm-geo-europe.ps1
#>
param(
  [string]$Root = "D:\STORM-geo\sources",
  [int]$MaxZoom = 8
)

$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

if ($Root -match "pCloud|^P:\\") { throw "Choose a folder outside pCloud: $Root" }
foreach ($d in @("vector", "tools")) { New-Item -ItemType Directory -Force -Path (Join-Path $Root $d) | Out-Null }
$log = Join-Path $Root "download.log"
function Log($m) { $line = "{0}  {1}" -f (Get-Date -Format "yyyy-MM-dd HH:mm:ss"), $m; Write-Host $line; Add-Content -Path $log -Value $line }

# go-pmtiles command line (already installed by storm-geo-download.ps1, else fetched here).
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
if (-not $build) { throw "No Protomaps daily build found in the last 8 days" }

$src = "https://build.protomaps.com/$build.pmtiles"
$dest = Join-Path $Root "vector\europe-z$MaxZoom-$build.pmtiles"
$bbox = "--bbox=-12,34,50,72"
if (Test-Path $dest) { Log "Already present: $dest"; exit 0 }

Log "Protomaps build $build : Europe up to zoom $MaxZoom (dry run, size estimate)"
& $exe extract $src $dest $bbox "--maxzoom=$MaxZoom" --dry-run
Log "Extract to $dest"
& $exe extract $src $dest $bbox "--maxzoom=$MaxZoom"
if ($LASTEXITCODE) { Log "ERROR: pmtiles extract failed ($LASTEXITCODE)"; exit 1 }
Log ("Done: {0:N0} MB. Restart storm-app: the map uses it by itself." -f ((Get-Item $dest).Length / 1MB))
