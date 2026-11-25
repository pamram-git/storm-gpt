<#
.SYNOPSIS
  STORM lot P10.114: road network of the Black Sea theatre.

.DESCRIPTION
  Builds <Root>\roads\mer-noire.bin from the Protomaps vector map of the theatre already
  downloaded by storm-geo-mer-noire.ps1 (<Root>\sources\vector\mer-noire-z14-<date>.pmtiles),
  over the combat zone of tools\geo\theatres.py (lon 28..38 E, lat 43..48 N: Constanta to
  Novorossiysk, Odesa, Crimea, Kherson, Zaporizhzhia). Same extraction as the Baltic (lot P6.2):
  motorways to tracks, bridges kept, sections simplified at 5 m.

  STORM (0.0.64 or later) reads every roads\*.bin of the folder: roads.bin (the Baltic) first,
  then mer-noire.bin. The Baltic file is not touched.

  Then a test route Odesa -> Mykolaiv (about 110 km) is computed and logged.
  Log in <Root>\routes-mer-noire.log. Expected: a few minutes, 30 to 80 MB.

.PARAMETER Root
  Geographic data folder of STORM (default D:\STORM-geo). Must not be inside pCloud.
.PARAMETER Storm
  storm.exe 0.0.64 or later (default C:\STORM-build\storm\target\release\storm.exe).

.EXAMPLE
  powershell -ExecutionPolicy Bypass -File tools\geo\storm-geo-routes-mer-noire.ps1
#>
param(
  [string]$Root = "D:\STORM-geo",
  [string]$Storm = "C:\STORM-build\storm\target\release\storm.exe"
)

$ErrorActionPreference = "Stop"
if ($Root -match "pCloud|^P:\\") { throw "Choose a folder outside pCloud (lesson R-O4): $Root" }
$log = Join-Path $Root "routes-mer-noire.log"
# storm.exe writes its progress on stderr: under "Stop", Windows PowerShell 5 turns each such line
# into a terminating error. Native calls go through this wrapper, which relaxes it.
function Native([scriptblock]$cmd) {
  $old = $ErrorActionPreference; $ErrorActionPreference = "Continue"
  try { & $cmd 2>&1 | ForEach-Object { Log "  $($_.ToString())" } } finally { $ErrorActionPreference = $old }
}
function Log($m) { $line = "{0}  {1}" -f (Get-Date -Format "yyyy-MM-dd HH:mm:ss"), $m; Write-Host $line; Add-Content -Path $log -Value $line }

# 1. storm.exe recent enough (several road files are read from 0.0.64 on).
if (-not (Test-Path $Storm)) { Log "ERROR: storm.exe not found ($Storm). Build it first: cargo build --release"; exit 1 }
$ErrorActionPreference = "Continue"; $v = (& $Storm 2>&1 | Out-String); $ErrorActionPreference = "Stop"
if ($v -match "v0\.0\.(\d+)" -and [int]$Matches[1] -lt 64) {
  Log "ERROR: $Storm is too old ($($Matches[0])): git pull, then cargo build --release, then run this script again"
  exit 1
}
Log "storm.exe: $($v.Trim())"

# 2. Vector map of the theatre (from storm-geo-mer-noire.ps1).
$have = Get-ChildItem (Join-Path $Root "sources\vector") -Filter "mer-noire-z14-*.pmtiles" -ErrorAction SilentlyContinue | Sort-Object Name
if (-not $have) { Log "ERROR: no mer-noire-z14-*.pmtiles in $Root\sources\vector: run storm-geo-mer-noire.ps1 first (part 'vector')"; exit 1 }
$vector = $have[-1].FullName
Log "Vector map: $vector ($([math]::Round($have[-1].Length / 1GB, 2)) GB)"

# 3. Road network of the combat zone. Written under another name, then renamed: an interrupted
#    build is never taken for a finished one.
New-Item -ItemType Directory -Force -Path (Join-Path $Root "roads") | Out-Null
$dest = Join-Path $Root "roads\mer-noire.bin"
$part = Join-Path $Root "roads\mer-noire.part"
if (Test-Path $dest) { Log "Already there: $dest (delete it to build it again)" }
else {
  if (Test-Path $part) { Remove-Item -Force $part }
  $t0 = Get-Date
  Native { & $Storm roads-build $vector $part 28 43 38 48 }
  if ($LASTEXITCODE -ne 0 -or -not (Test-Path $part)) { Log "ERROR: roads-build failed (code $LASTEXITCODE)"; exit 1 }
  Move-Item -Force $part $dest
  Log ("Road network written: {0} ({1} MB, {2:N0} s)" -f $dest, [math]::Round((Get-Item $dest).Length / 1MB, 1), ((Get-Date) - $t0).TotalSeconds)
}

# 4. Test route: Odesa (46.48 N, 30.73 E) to Mykolaiv (46.97 N, 32.00 E), wheeled, 80 km/h.
Log "Test route Odesa -> Mykolaiv:"
Native { & $Storm roads $dest 46.48 30.73 46.97 32.00 wheeled 80 }

Log "Done. Tell Claude when finished (copy the end of $log)."
