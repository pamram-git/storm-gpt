<#
.SYNOPSIS
  Rebuilds STORM on Windows in one go: engine, command line, interface, application.

.DESCRIPTION
  Steps, stopping at the first error:
    1. git pull (skipped with -NoPull)
    2. cargo build --release                 (storm.exe, storm-tools.exe)
    3. npm install (when dependencies change), npm run build   (interface)
    4. cargo build --release -p storm-app    (storm-app.exe, with the fresh interface)
    5. prints the version of what was built
  Options:
    -Check    : also runs the reference bench and the demo, and compares their fingerprints
    -Archive  : copies the three executables to STORM\versions\v<version>\ on pCloud
    -NoPull   : builds the local copy as it is

.EXAMPLE
  .\build.cmd
  .\build.cmd -Check
  .\build.cmd -Check -Archive
#>
param(
  [switch]$Check,
  [switch]$Archive,
  [switch]$NoPull
)

$ErrorActionPreference = 'Stop'
$Root = $PSScriptRoot
$Base = 'P:\Mes projets\claude\STORM\database\storm-base-dbs-format10.bin'
$Versions = 'P:\Mes projets\claude\STORM\versions'
# Expected fingerprints (see the lot fiches); update when a lot changes them on purpose.
$BenchHash = '212722c3450212c3'
$DemoHash = '43c29a775aa87fe6'

function Step($text) { Write-Host ''; Write-Host "=== $text" -ForegroundColor Cyan }
function Run($exe, [string[]]$arguments) {
  & $exe @arguments
  if ($LASTEXITCODE -ne 0) { throw "Échec : $exe $($arguments -join ' ') (code $LASTEXITCODE)" }
}

$start = Get-Date
Set-Location $Root
# rustc crashed on this PC on the application crate (0xc0000005, 0xc0000409): a larger stack
# for the compiler threads (256 MiB) avoids running out of it on Tauri's generated code.
if (-not $env:RUST_MIN_STACK -or [int64]$env:RUST_MIN_STACK -lt 268435456) { $env:RUST_MIN_STACK = '268435456' }
try {
  # On a tag or a given commit (detached HEAD, e.g. to rebuild an archived version) there is
  # no branch to pull: the local copy is built as it is.
  $branch = (& git symbolic-ref --quiet --short HEAD 2>$null)
  if (-not $NoPull -and -not $branch) {
    Write-Host "`n=== Pas de branche (version $(& git describe --tags --always 2>$null)) : compilation de la copie locale sans git pull" -ForegroundColor Yellow
    $NoPull = $true
  }
  if (-not $NoPull) {
    Step 'Mise à jour du code (git pull)'
    Run git @('pull', '--ff-only')
  }

  Step 'Moteur et ligne de commande (cargo build --release)'
  Run cargo @('build', '--release')

  Step 'Interface (npm)'
  Push-Location (Join-Path $Root 'app\ui')
  try {
    # Install when a dependency listed in package.json is missing from node_modules
    # (a date test is not enough: git pull does not always make the lock file newer).
    $deps = (Get-Content 'package.json' -Raw | ConvertFrom-Json).dependencies.PSObject.Properties.Name
    $missing = @($deps | Where-Object { -not (Test-Path (Join-Path 'node_modules' (Join-Path $_ 'package.json'))) })
    if ($missing.Count -gt 0) {
      Write-Host ('Dépendances manquantes : ' + ($missing -join ', '))
      Run npm.cmd @('install', '--no-audit', '--no-fund')
    }
    Run npm.cmd @('run', 'build')
  } finally { Pop-Location }

  Step 'Application (cargo build --release -p storm-app)'
  # Windows locks a running executable: the build could not replace it.
  if (Get-Process -Name 'storm-app' -ErrorAction SilentlyContinue) {
    throw "L'application STORM est ouverte : ferme-la, puis relance .\build.cmd -NoPull (le reste est déjà compilé)."
  }
  # One more attempt if rustc itself crashes (seen on this PC; the second run usually passes).
  & cargo build --release -p storm-app
  if ($LASTEXITCODE -ne 0) {
    Write-Host 'Nouvel essai de compilation de l''application…' -ForegroundColor Yellow
    Run cargo @('build', '--release', '-p', 'storm-app', '-j', '1')
  }

  $bin = Join-Path $Root 'target\release'
  $version = (& (Join-Path $bin 'storm.exe') version)
  Step "Version construite : $version"

  $ok = $true
  if ($Check) {
    Step 'Banc de référence (storm bench 2000 600)'
    $out = & (Join-Path $bin 'storm.exe') bench 2000 600
    $out | Write-Host
    if (($out -join "`n") -match "hash=$BenchHash") { Write-Host "Banc : empreinte attendue ($BenchHash)" -ForegroundColor Green }
    else { Write-Host "Banc : EMPREINTE DIFFÉRENTE (attendue $BenchHash)" -ForegroundColor Red; $ok = $false }

    if (Test-Path $Base) {
      Step 'Démonstration (storm demo, 2000 unités, 30 min)'
      $out = & (Join-Path $bin 'storm.exe') demo $Base 2000 30
      $out | Write-Host
      $text = $out -join "`n"
      if ($text -match "fingerprint $DemoHash" -and $text -match 'identical bit for bit') {
        Write-Host "Démonstration : empreinte attendue ($DemoHash), continu = reprise = replay" -ForegroundColor Green
      } else { Write-Host "Démonstration : EMPREINTE DIFFÉRENTE (attendue $DemoHash)" -ForegroundColor Red; $ok = $false }
    } else { Write-Host "Base introuvable, démonstration sautée : $Base" -ForegroundColor Yellow }
  }

  if ($Archive) {
    if (-not $ok) { throw 'Archivage refusé : un contrôle a échoué.' }
    if ($version -match '\+modif') { throw 'Archivage refusé : la copie locale contient des modifications non validées.' }
    if ($version -notmatch 'v(\d+\.\d+\.\d+)') { throw "Version illisible : $version" }
    $number = $Matches[1]
    $dest = Join-Path $Versions "v$number"
    Step "Archivage des exécutables dans $dest"
    New-Item -ItemType Directory -Force -Path $dest | Out-Null
    foreach ($exe in 'storm-app.exe', 'storm.exe', 'storm-tools.exe') {
      Copy-Item (Join-Path $bin $exe) $dest -Force
      Write-Host "  $exe"
    }
  }

  $min = [math]::Round(((Get-Date) - $start).TotalMinutes, 1)
  Write-Host ''
  if ($ok) { Write-Host "TERMINÉ en $min min — $version" -ForegroundColor Green }
  else { Write-Host "TERMINÉ en $min min avec des écarts d'empreinte — envoie la sortie à Claude" -ForegroundColor Red; exit 1 }
} catch {
  Write-Host ''
  Write-Host "ARRÊT : $($_.Exception.Message)" -ForegroundColor Red
  exit 1
}
