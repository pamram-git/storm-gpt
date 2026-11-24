# STORM — téléchargement des photos candidates des plateformes (lot P10.107).
# Lit candidats-AAAA-MM-JJ.json (à côté du script) et télécharge chaque vignette de Wikimedia
# Commons (960 px de large au plus) dans le dossier images-candidats, à côté du script.
# Les fichiers déjà présents sont sautés : le script peut être relancé après une coupure.
# Usage (PowerShell) :  powershell -ExecutionPolicy Bypass -File .\storm-images-telecharger.ps1
param([string]$Liste = "")
$ErrorActionPreference = "Stop"
$ici = Split-Path -Parent $MyInvocation.MyCommand.Path
if (-not $Liste) { $Liste = (Get-ChildItem -Path $ici -Filter "candidats-*.json" | Sort-Object Name | Select-Object -Last 1).FullName }
if (-not $Liste -or -not (Test-Path $Liste)) { throw "Liste de candidats introuvable à côté du script." }
$dest = Join-Path $ici "images-candidats"
New-Item -ItemType Directory -Force -Path $dest | Out-Null
$ua = "STORM-dbs/0.1 (private non-commercial research; https://github.com/pamram-git)"
$items = Get-Content -Raw -Encoding UTF8 $Liste | ConvertFrom-Json
$n = 0; $ok = 0; $ko = 0
foreach ($it in $items) {
    $n++
    $f = Join-Path $dest $it.file
    if (Test-Path $f) { $ok++; continue }
    $fait = $false
    for ($essai = 1; $essai -le 5 -and -not $fait; $essai++) {
        try {
            Invoke-WebRequest -Uri $it.url -OutFile $f -UserAgent $ua -UseBasicParsing -TimeoutSec 60
            $fait = $true; $ok++
        } catch {
            if (Test-Path $f) { Remove-Item $f }
            $code = $_.Exception.Response.StatusCode.value__
            if ($code -eq 404) { break }
            Write-Host ("  {0} : erreur {1}, nouvel essai dans {2} s" -f $it.file, $code, 30 * $essai)
            Start-Sleep -Seconds (30 * $essai)
        }
    }
    if (-not $fait) { $ko++ }
    Write-Host ("[{0}/{1}] {2}" -f $n, $items.Count, $it.file)
    Start-Sleep -Seconds 2
}
Write-Host ("Terminé : {0} images présentes, {1} en échec, dans {2}" -f $ok, $ko, $dest)
