<#
.SYNOPSIS
  Rebuilds STORM on Windows in one go: engine, command line, interface, application.

.DESCRIPTION
  Steps, stopping at the first error:
    1. git pull (skipped with -NoPull)
    2. cargo build --release                 (storm.exe, storm-tools.exe)
    3. npm install (when dependencies change), npm run build   (interface)
    4. cargo build --release -p storm-app    (storm-app.exe, with the fresh interface)
    5. storm-dbs cloned beside storm (first time) or updated, then storm-tools dbs-images
                                             (photos and credits next to the executables)
    6. prints the version of what was built
  Options:
    -Check    : also runs the reference bench, the demo and the thirteen built-in scenarios (5 min), one with space on,
                and compares their fingerprints with the container's
    -Archive  : copies the three executables to STORM\versions\v<version>\ on pCloud
                (and the installer, when built with -Installer)
    -Installer: also builds the Windows installer (NSIS, per user, lot P13.3) with signed updates:
                Tauri's command line is installed once (cargo install tauri-cli); the update key
                is created once in %USERPROFILE%\.storm\ and never leaves this PC; the address
                where updates will be published is read from %USERPROFILE%\.storm\update-url.txt
                (a placeholder until there is one)
    -NoPull   : builds the local copy as it is

.EXAMPLE
  .\build.cmd
  .\build.cmd -Check
  .\build.cmd -Check -Archive
  .\build.cmd -Check -Installer -Archive
#>
param(
  [switch]$Check,
  [switch]$Archive,
  [switch]$Installer,
  [switch]$NoPull
)

$ErrorActionPreference = 'Stop'
$Root = $PSScriptRoot
# Rebuilt base (lot P10.8); the old format 10 base is no longer read since lot 130.
$Base = Join-Path $Root 'data\base\storm-base-osint.bin'
$Versions = 'P:\Mes projets\claude\STORM\versions'
# Expected fingerprints (see the lot fiches); update when a lot changes them on purpose.
# Lot P15 (30/11/2026): weather fronts in crepuscule, tempete and espace changed theirs and the space demo's.
# Lot P16.3 (01/12/2026): 16 British platforms and 7 munitions renumber the platform indices and shift the family
# averages of computed warhead and explosive fractions (Hellfire of the MQ-9A in tempete-baltique: 4.27 -> 4.16 kg).
# Lot P16.2 (01/12/2026): 38 French platforms added to the base renumber the platform indices serialised in every
# fingerprint (outputs identical line for line), and the rotorcraft fuel fraction moves the Dauphin's fuel in groupe-aeronaval.
$BenchHash = '212722c3450212c3'
$DemoHash = 'f9b977d5a36bfbfd'
# Built-in scenarios at 5 min of simulated time (storm scenario <base> <file> 5).
$ScenarioHashes = [ordered]@{
  'crepuscule-baltique' = '23393ceedda01a57'; 'espace-baltique' = 'fb896d1a6958590f'; 'frappe-antinavire' = '261e7e8f677c84b1'; 'frappe-mixte' = 'f2047be060505b2c'
  'groupe-aeronaval' = 'eec689d86603f24f'; 'ia-kaliningrad' = '1402cddc6c6782cc'; 'raid-baltique' = '83b9b6d0470d69bf'
  'raid-sebastopol' = 'dcca477ca7947ab1'; 'reseaux-baltique' = '86573133bd1efdfe'; 'suwalki-bataillon' = '38b98b9e6f07c014'
  'test-ia-contre-ia' = 'fc3943f93981765a'; 'tempete-baltique' = '2adb4ce1963a63d3'; 'crise-baltique' = '64b4810cc1847749'
}
# Same check with space switched on (lot P11.2, STORM_SPACE=1).
$SpaceHashes = [ordered]@{ 'crepuscule-baltique' = 'e1753a92cdb30372'; 'espace-baltique' = '8b6a957dfe8bbe6c'; 'tempete-baltique' = '7cd5eafeec83f843'; 'raid-sebastopol' = '6b22c1f461d90a0c' }
# Space intelligence (lot P11.4): a request of each side, 12 h of Suwałki (storm intel).
$IntelHash = '70c6cec81614c40c'
# GNSS jamming (lot P11.5.j): GBU-31 and GMLRS in and out of the Kaliningrad jamming, 8 seeds (storm gnss-demo).
$GnssHash = '6521731296fac79d'
# Satellite communications jamming (lot P11.6.i): MQ-9A and three Magura against a Tirada-2 (storm satcom-demo).
$SatcomHash = '67558ebb64d31788'
# Early warning of ballistic launches (lot P11.7): Iskander against a Patriot battery, 4 seeds (storm warning-demo).
$WarningHash = '091faf155dacf5c8'
# Counter-space (lot P11.8): Nudol, Peresvet and Tirada-2S against blue imaging requests, three rules (storm counterspace-demo).
$CounterHash = 'd7172efdef216bb5'
# End-of-lot demonstration of P11 (lot P11.10): scenario espace-baltique, space on and off (storm space-demo).
$SpaceDemoHash = 'ad2a12653dc056c0'
# End-of-lot demonstration of P12 (lot P12.8): scenario crise-baltique, 8 h, scripted blue against the AI (storm geo-demo).
$GeoDemoHash = 'dddeda124743709b'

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
    $before = (Get-FileHash $PSCommandPath).Hash
    Run git @('pull', '--ff-only')
    # PowerShell runs the copy of this script it read at the start: if the pull changed it
    # (new expected fingerprints, new steps), the new version is run instead (26/11/2026).
    if ((Get-FileHash $PSCommandPath).Hash -ne $before) {
      Write-Host 'build.ps1 a changé avec la mise à jour : relance avec la nouvelle version' -ForegroundColor Yellow
      $again = @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', $PSCommandPath, '-NoPull')
      if ($Check) { $again += '-Check' }
      if ($Archive) { $again += '-Archive' }
      if ($Installer) { $again += '-Installer' }
      & powershell @again
      exit $LASTEXITCODE
    }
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
  # Platform photos and their credits (unit card, About box): exported from storm-dbs, cloned
  # beside this repository, into an `images` folder next to the executables.
  $dbs = Join-Path (Split-Path $Root -Parent) 'storm-dbs'
  Step 'Photos des plateformes (dépôt storm-dbs, storm-tools dbs-images)'
  if (-not (Test-Path $dbs)) {
    # First build on this PC: the repository is cloned beside storm.
    Push-Location (Split-Path $Root -Parent)
    try { Run git @('clone', 'https://github.com/pamram-git/storm-dbs.git') } finally { Pop-Location }
  } elseif (-not $NoPull -and (Test-Path (Join-Path $dbs '.git'))) {
    Push-Location $dbs
    try { Run git @('pull', '--ff-only') } finally { Pop-Location }
  }
  if (Test-Path (Join-Path $dbs 'images')) {
    $img = Join-Path $bin 'images'
    # Exported again from scratch, so that a photo replaced or removed in storm-dbs does not linger.
    if (Test-Path $img) { Remove-Item $img -Recurse -Force }
    Run (Join-Path $bin 'storm-tools.exe') @('dbs-images', $dbs, $img)
  } else { Write-Host "Pas de dossier images dans $dbs : photos non exportées" -ForegroundColor Yellow }

  $version = (& (Join-Path $bin 'storm.exe') version)
  Step "Version construite : $version"

  # Lot P13.3: Windows installer (NSIS, per user) with signed updates.
  $setup = $null
  if ($Installer) {
    Step 'Installeur Windows (cargo tauri build, NSIS)'
    # Detected by its executable: under Windows PowerShell 5.1 with ErrorActionPreference Stop,
    # redirecting the error output of a missing cargo subcommand would stop the script.
    if (-not (Get-Command 'cargo-tauri' -ErrorAction SilentlyContinue)) {
      Write-Host "Première fois : installation de la ligne de commande Tauri (quelques minutes)" -ForegroundColor Yellow
      Run cargo @('install', 'tauri-cli', '--version', '^2', '--locked')
    }
    # Update key: created once on this PC, never copied elsewhere (the public half goes into the
    # installer build, the private half signs each installer).
    $keyDir = Join-Path $env:USERPROFILE '.storm'
    $key = Join-Path $keyDir 'updater.key'
    # The key has a password kept beside it (updater.pwd): Windows PowerShell cannot set an empty
    # environment variable (it deletes it), so an empty password made the signing step ask for one.
    # A key made earlier without password file is set aside (updater.key.sans-mdp) and replaced.
    $pwdFile = Join-Path $keyDir 'updater.pwd'
    if ((Test-Path $key) -and -not (Test-Path $pwdFile)) {
      Move-Item -Force $key "$key.sans-mdp"
      if (Test-Path "$key.pub") { Move-Item -Force "$key.pub" "$key.pub.sans-mdp" }
      Write-Host "Ancienne clé de mise à jour sans mot de passe mise de côté (updater.key.sans-mdp)." -ForegroundColor Yellow
    }
    if (-not (Test-Path $key)) {
      New-Item -ItemType Directory -Force -Path $keyDir | Out-Null
      $newPwd = [guid]::NewGuid().ToString('N')
      [IO.File]::WriteAllText($pwdFile, $newPwd)
      Run cargo @('tauri', 'signer', 'generate', '--ci', '--password', $newPwd, '--write-keys', $key)
      Write-Host "Clé de mise à jour créée : $key et son mot de passe $pwdFile (à sauvegarder ensemble, ne jamais les partager)" -ForegroundColor Yellow
    }
    $urlFile = Join-Path $keyDir 'update-url.txt'
    $url = if (Test-Path $urlFile) { (Get-Content $urlFile -Raw).Trim() } else { 'https://updates.invalid/storm/latest.json' }
    # -Encoding UTF8: Windows PowerShell 5.1 would read the file as ANSI and garble the dash.
    $installerConf = Get-Content (Join-Path $Root 'app\src-tauri\tauri.installer.json') -Raw -Encoding UTF8 | ConvertFrom-Json
    $installerConf.bundle | Add-Member -NotePropertyName createUpdaterArtifacts -NotePropertyValue $true -Force
    $installerConf | Add-Member -NotePropertyName plugins -NotePropertyValue ([pscustomobject]@{
      updater = [pscustomobject]@{ pubkey = (Get-Content "$key.pub" -Raw).Trim(); endpoints = @($url) } }) -Force
    $conf = Join-Path $Root 'target\tauri.installer.generated.json'
    $installerConf | ConvertTo-Json -Depth 8 | Set-Content -Encoding UTF8 $conf
    $env:TAURI_SIGNING_PRIVATE_KEY = (Get-Content $key -Raw).Trim()
    $env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = (Get-Content $pwdFile -Raw).Trim()
    Push-Location (Join-Path $Root 'app\src-tauri')
    try { Run cargo @('tauri', 'build', '--features', 'updater', '--config', $conf) } finally {
      Pop-Location
      Remove-Item Env:TAURI_SIGNING_PRIVATE_KEY -ErrorAction SilentlyContinue
    }
    $setup = Get-ChildItem (Join-Path $Root 'target\release\bundle\nsis') -Filter '*-setup.exe' | Sort-Object LastWriteTime | Select-Object -Last 1
    if ($setup) { Write-Host "  $($setup.FullName)" } else { throw "Installeur introuvable dans target\release\bundle\nsis" }
    if ($url -like '*updates.invalid*') { Write-Host "  Pas encore d'adresse de diffusion des mises à jour ($urlFile) : l'application installée dira « mise à jour impossible »." -ForegroundColor Yellow }
  }

  $ok = $true
  if ($Check) {
    Step 'Banc de référence (storm bench 2000 600)'
    $out = & (Join-Path $bin 'storm.exe') bench 2000 600
    $out | Write-Host
    if (($out -join "`n") -match "hash=$BenchHash") { Write-Host "Banc : empreinte attendue ($BenchHash)" -ForegroundColor Green }
    else { Write-Host "Banc : EMPREINTE DIFFÉRENTE (attendue $BenchHash)" -ForegroundColor Red; $ok = $false }

    Step 'Scénarios intégrés (5 min chacun)'
    foreach ($name in $ScenarioHashes.Keys) {
      $file = Join-Path $Root "data\scenarios\$name.toml"
      $text = (& (Join-Path $bin 'storm.exe') scenario $Base $file 5) -join "`n"
      $want = $ScenarioHashes[$name]
      if ($text -match "fingerprint $want") { Write-Host ("  {0,-22} {1}  ok" -f $name, $want) -ForegroundColor Green }
      else {
        $got = if ($text -match 'fingerprint ([0-9a-f]+)') { $Matches[1] } else { '?' }
        Write-Host ("  {0,-22} {1}  ÉCART (attendue {2})" -f $name, $got, $want) -ForegroundColor Red; $ok = $false
      }
    }

    Step 'Espace activé (5 min, STORM_SPACE=1)'
    $env:STORM_SPACE = '1'
    try {
      foreach ($name in $SpaceHashes.Keys) {
        $file = Join-Path $Root "data\scenarios\$name.toml"
        $text = (& (Join-Path $bin 'storm.exe') scenario $Base $file 5) -join "`n"
        $want = $SpaceHashes[$name]
        if ($text -match "fingerprint $want") { Write-Host ("  {0,-22} {1}  ok" -f $name, $want) -ForegroundColor Green }
        else {
          $got = if ($text -match 'fingerprint ([0-9a-f]+)') { $Matches[1] } else { '?' }
          Write-Host ("  {0,-22} {1}  ÉCART (attendue {2})" -f $name, $got, $want) -ForegroundColor Red; $ok = $false
        }
      }
    } finally { Remove-Item Env:STORM_SPACE -ErrorAction SilentlyContinue }

    Step 'Renseignement spatial (storm intel, Suwałki, 12 h)'
    $text = (& (Join-Path $bin 'storm.exe') intel $Base (Join-Path $Root 'data\scenarios\suwalki-bataillon.toml') 12 0) -join "`n"
    if ($text -match "fingerprint $IntelHash") { Write-Host ("  {0,-22} {1}  ok" -f 'suwalki-bataillon', $IntelHash) -ForegroundColor Green }
    else {
      $got = if ($text -match 'fingerprint ([0-9a-f]+)') { $Matches[1] } else { '?' }
      Write-Host ("  {0,-22} {1}  ÉCART (attendue {2})" -f 'suwalki-bataillon', $got, $IntelHash) -ForegroundColor Red; $ok = $false
    }

    Step 'Brouillage GNSS (storm gnss-demo, 8 tirages)'
    $text = (& (Join-Path $bin 'storm.exe') gnss-demo $Base 8) -join "`n"
    if ($text -match "fingerprint $GnssHash") { Write-Host ("  {0,-22} {1}  ok" -f 'gnss-demo', $GnssHash) -ForegroundColor Green }
    else {
      $got = if ($text -match 'fingerprint ([0-9a-f]+)') { $Matches[1] } else { '?' }
      Write-Host ("  {0,-22} {1}  ÉCART (attendue {2})" -f 'gnss-demo', $got, $GnssHash) -ForegroundColor Red; $ok = $false
    }

    Step 'Brouillage satellitaire (storm satcom-demo)'
    $text = (& (Join-Path $bin 'storm.exe') satcom-demo $Base) -join "`n"
    if ($text -match "fingerprint $SatcomHash") { Write-Host ("  {0,-22} {1}  ok" -f 'satcom-demo', $SatcomHash) -ForegroundColor Green }
    else {
      $got = if ($text -match 'fingerprint ([0-9a-f]+)') { $Matches[1] } else { '?' }
      Write-Host ("  {0,-22} {1}  ÉCART (attendue {2})" -f 'satcom-demo', $got, $SatcomHash) -ForegroundColor Red; $ok = $false
    }

    Step 'Alerte avancée (storm warning-demo, 4 tirages)'
    $text = (& (Join-Path $bin 'storm.exe') warning-demo $Base 4) -join "`n"
    if ($text -match "fingerprint $WarningHash") { Write-Host ("  {0,-22} {1}  ok" -f 'warning-demo', $WarningHash) -ForegroundColor Green }
    else {
      $got = if ($text -match 'fingerprint ([0-9a-f]+)') { $Matches[1] } else { '?' }
      Write-Host ("  {0,-22} {1}  ÉCART (attendue {2})" -f 'warning-demo', $got, $WarningHash) -ForegroundColor Red; $ok = $false
    }

    Step 'Contre-espace (storm counterspace-demo)'
    $text = (& (Join-Path $bin 'storm.exe') counterspace-demo $Base) -join "`n"
    if ($text -match "fingerprint $CounterHash") { Write-Host ("  {0,-22} {1}  ok" -f 'counterspace-demo', $CounterHash) -ForegroundColor Green }
    else {
      $got = if ($text -match 'fingerprint ([0-9a-f]+)') { $Matches[1] } else { '?' }
      Write-Host ("  {0,-22} {1}  ÉCART (attendue {2})" -f 'counterspace-demo', $got, $CounterHash) -ForegroundColor Red; $ok = $false
    }

    Step 'Démonstration espace (storm space-demo)'
    $text = (& (Join-Path $bin 'storm.exe') space-demo $Base (Join-Path $Root 'data\scenarios\espace-baltique.toml')) -join "`n"
    if ($text -match "fingerprint $SpaceDemoHash") { Write-Host ("  {0,-22} {1}  ok" -f 'space-demo', $SpaceDemoHash) -ForegroundColor Green }
    else {
      $got = if ($text -match 'fingerprint ([0-9a-f]+)') { $Matches[1] } else { '?' }
      Write-Host ("  {0,-22} {1}  ÉCART (attendue {2})" -f 'space-demo', $got, $SpaceDemoHash) -ForegroundColor Red; $ok = $false
    }

    Step 'Démonstration géopolitique (storm geo-demo)'
    $text = (& (Join-Path $bin 'storm.exe') geo-demo $Base (Join-Path $Root 'data\scenarios\crise-baltique.toml')) -join "`n"
    if ($text -match "fingerprint $GeoDemoHash") { Write-Host ("  {0,-22} {1}  ok" -f 'geo-demo', $GeoDemoHash) -ForegroundColor Green }
    else {
      $got = if ($text -match 'fingerprint ([0-9a-f]+)') { $Matches[1] } else { '?' }
      Write-Host ("  {0,-22} {1}  ÉCART (attendue {2})" -f 'geo-demo', $got, $GeoDemoHash) -ForegroundColor Red; $ok = $false
    }

    if (Test-Path $Base) {
      Step 'Démonstration (storm demo, 2000 unités, 30 min, environ 5 min de calcul)'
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
    if (Test-Path (Join-Path $bin 'images')) { Copy-Item (Join-Path $bin 'images') $dest -Recurse -Force; Write-Host '  images\' }
    if ($setup) {
      Copy-Item $setup.FullName $dest -Force; Write-Host "  $($setup.Name)"
      $sig = "$($setup.FullName).sig"
      if (Test-Path $sig) { Copy-Item $sig $dest -Force; Write-Host "  $($setup.Name).sig" }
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
