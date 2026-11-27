# STORM — intégration des photos choisies dans storm-dbs, en une fois (sur le PC de P).
# 1. met à jour storm et storm-dbs (git pull) ;
# 2. télécharge les candidates de la liste candidats-*.json la plus récente (ou -Liste) ;
# 3. vérifie Python et Pillow (installe Pillow au besoin) ;
# 4. convertit les choix donnés (clé=rang) : 16:9, 480 × 270 en WebP, bloc [image] dans la fiche ;
# 5. régénère les crédits et le tableau de bord de storm-dbs si storm-tools.exe est compilé ;
# 6. commit et push de storm-dbs (sauf -NoPush).
#
# Usage (PowerShell, depuis C:\STORM-build\storm) :
#   .\tools\images\storm-images-integrer.ps1 dbs:surface:kormoran-ii=0
#   .\tools\images\storm-images-integrer.ps1 -Liste .\tools\images\candidats-2026-11-27.json dbs:surface:kormoran-ii=0 -NoPush
param(
    # Position 0 : sans elle, PowerShell donnait le premier choix à -Liste (paramètre positionnel).
    [Parameter(Position = 0, ValueFromRemainingArguments = $true)][string[]]$Choix,
    [string]$Liste = "",
    [switch]$NoPush
)
# "Continue" : sous Windows PowerShell 5.1, avec "Stop", tout message d'un programme sur sa sortie
# d'erreur (Python, pip, git) arrêtait le script ; chaque étape vérifie $LASTEXITCODE à la place.
$ErrorActionPreference = "Continue"
$ici = Split-Path -Parent $MyInvocation.MyCommand.Path
$storm = (Resolve-Path (Join-Path $ici "..\..")).Path
$dbs = Join-Path (Split-Path -Parent $storm) "storm-dbs"
function Etape($t) { Write-Host ""; Write-Host "== $t" -ForegroundColor Cyan }

if (-not $Choix -or $Choix.Count -eq 0) { throw "Indiquer au moins un choix clé=rang, par exemple dbs:surface:kormoran-ii=0" }
if (-not (Test-Path (Join-Path $dbs ".git"))) { throw "storm-dbs introuvable à côté de storm : $dbs (lancer d'abord .\build.cmd, qui le clone)" }

Etape "Mise à jour de storm et storm-dbs"
git -C $storm pull --ff-only
if ($LASTEXITCODE -ne 0) { throw "git pull de storm en échec" }
git -C $dbs pull --ff-only
if ($LASTEXITCODE -ne 0) { throw "git pull de storm-dbs en échec" }

if (-not $Liste) { $Liste = (Get-ChildItem -Path $ici -Filter "candidats-*.json" | Sort-Object Name | Select-Object -Last 1).FullName }
if (-not $Liste -or -not (Test-Path $Liste)) { throw "Liste de candidats introuvable." }
Write-Host "Liste : $Liste"

Etape "Téléchargement des candidates"
& (Join-Path $ici "storm-images-telecharger.ps1") -Liste $Liste

Etape "Python et Pillow"
$py = $null
foreach ($c in @("py", "python", "python3")) { if (Get-Command $c -ErrorAction SilentlyContinue) { $py = $c; break } }
if (-not $py) { throw "Python introuvable (installer Python 3 depuis python.org, case « Add to PATH »)" }
$pyArgs = @(); if ($py -eq "py") { $pyArgs = @("-3") }
& $py @pyArgs -c "import PIL" 2>&1 | Out-Null
if ($LASTEXITCODE -ne 0) {
    Write-Host "Installation de Pillow…"
    & $py @pyArgs -m pip install --user pillow
    if ($LASTEXITCODE -ne 0) { throw "Installation de Pillow en échec" }
}

Etape "Conversion"
$dossier = Join-Path $ici "images-candidats"
& $py @pyArgs (Join-Path $ici "storm-images-convertir.py") $dbs $Liste $dossier @Choix
if ($LASTEXITCODE -ne 0) { throw "Conversion en échec" }

$tools = Join-Path $storm "target\release\storm-tools.exe"
# storm-tools à jour avec le dépôt (ses contrôles évoluent avec les règles de P).
if (Get-Command cargo -ErrorAction SilentlyContinue) {
    Etape "Compilation de storm-tools"
    Push-Location $storm
    cargo build --release -p storm-tools
    $code = $LASTEXITCODE
    Pop-Location
    if ($code -ne 0) { throw "Compilation de storm-tools en échec" }
}
if (Test-Path $tools) {
    Etape "Contrôle et rapports de storm-dbs"
    & $tools dbs-check $dbs | Out-Null
    if ($LASTEXITCODE -ne 0) { throw "storm-tools dbs-check signale des erreurs" }
    & $tools dbs-credits $dbs (Join-Path $dbs "reports\credits.md")
    & $tools dbs-dashboard $dbs (Join-Path $dbs "reports\dashboard.html")
} else { Write-Host "storm-tools.exe absent (compiler avec .\build.cmd) : rapports non régénérés." -ForegroundColor Yellow }

Etape "Commit de storm-dbs"
git -C $dbs add -A
git -C $dbs diff --cached --quiet
if ($LASTEXITCODE -eq 0) { Write-Host "Rien à valider." ; exit 0 }
$cles = ($Choix | ForEach-Object { ($_ -split '=')[0] }) -join ", "
git -C $dbs commit -m "Photos: $cles (Wikimedia Commons, free licence)"
if ($LASTEXITCODE -ne 0) { throw "git commit en échec" }
if ($NoPush) { Write-Host "Commit fait, push non demandé (-NoPush)." -ForegroundColor Yellow; exit 0 }
git -C $dbs push
if ($LASTEXITCODE -ne 0) { throw "git push en échec" }
Write-Host ""
Write-Host "Terminé : photos intégrées et poussées sur pamram-git/storm-dbs." -ForegroundColor Green
Write-Host "Pour les voir dans l'application : .\build.cmd (réexporte les photos à côté des exécutables)."
