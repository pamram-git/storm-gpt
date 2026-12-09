<#
.SYNOPSIS
  STORM lot P11.1: download the public orbital elements (TLE) of the storm-dbs satellites.

.DESCRIPTION
  Reads the [tle] block of every satellite file of storm-dbs (platforms\space\*.toml):
    group = "gps-ops"                 a CelesTrak group (the whole constellation)
    names = ["CSO-1", "COSMOS 2503"]  object names (CelesTrak name search, one request each)
    catnr = [43866, 47305]            NORAD catalogue numbers (one request each)
  and asks CelesTrak's public GP service (https://celestrak.org) for the elements in the
  three-line TLE format. Rocket bodies and debris (R/B, DEB) are left out.
  Every kind present is asked (group, names and catnr together), each satellite kept once by its
  catalogue number. Developer tool: it feeds storm-dbs orbits\<date>\ (storm-tools dbs-orbits);
  players download their orbits from the application (Options > Space), which asks the same
  queries.
  A satellite without public elements (KH-11) has an empty [tle] block: its orbit is built later
  from its perigee, apogee and inclination (lot P11.2).

  Output, outside pCloud, one dated folder per run:
    <Out>\tle-YYYYMMDD\<key>.tle    elements of one storm-dbs satellite
    <Out>\tle-YYYYMMDD\all.tle      every element, once
    <Out>\tle-YYYYMMDD\manifest.csv key, request, number of objects received
  Log in <Out>\tle-YYYYMMDD\download.log. One request per second at most (CelesTrak asks
  users not to hammer the service); a run takes about a minute. Re-run it on the date you want
  the elements for: STORM propagates the elements nearest to the scenario date.

.PARAMETER Dbs
  storm-dbs checkout (default: next to this storm checkout, ..\..\..\storm-dbs).
.PARAMETER Out
  Output folder (default D:\STORM-geo\space). Must not be inside pCloud.

.EXAMPLE
  powershell -ExecutionPolicy Bypass -File tools\space\storm-tle-telecharger.ps1
  powershell -ExecutionPolicy Bypass -File tools\space\storm-tle-telecharger.ps1 -Out E:\STORM-geo\space
#>
param(
  [string]$Dbs = "",
  [string]$Out = "D:\STORM-geo\space"
)
$ErrorActionPreference = "Continue"
$ici = Split-Path -Parent $MyInvocation.MyCommand.Path
if (-not $Dbs) { $Dbs = Join-Path (Split-Path -Parent (Resolve-Path (Join-Path $ici "..\..")).Path) "storm-dbs" }
$dir = Join-Path $Dbs "platforms\space"
if (-not (Test-Path $dir)) { throw "Satellite files not found: $dir (git pull storm-dbs first)" }
if ($Out -match "pCloud|P:\\") { throw "The output folder must not be inside pCloud: $Out" }

$day = Get-Date -Format "yyyyMMdd"
$dest = Join-Path $Out "tle-$day"
New-Item -ItemType Directory -Force -Path $dest | Out-Null
$log = Join-Path $dest "download.log"
function Log($t) { $l = "$(Get-Date -Format 'HH:mm:ss') $t"; Write-Host $l; Add-Content -Path $log -Value $l -Encoding UTF8 }
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

# [tle] block of a satellite file: group, names (simple line parser, enough for these files).
function Read-Tle($path) {
  $in = $false; $group = $null; $names = @(); $catnr = @()
  foreach ($line in Get-Content -Path $path -Encoding UTF8) {
    if ($line -match '^\s*\[(.+)\]\s*$') { $in = ($Matches[1] -eq 'tle'); continue }
    if (-not $in) { continue }
    if ($line -match '^\s*group\s*=\s*"([^"]+)"') { $group = $Matches[1] }
    if ($line -match '^\s*names\s*=\s*\[(.*)\]') { $names = [regex]::Matches($Matches[1], '"([^"]+)"') | ForEach-Object { $_.Groups[1].Value } }
    if ($line -match '^\s*catnr\s*=\s*\[(.*)\]') { $catnr = [regex]::Matches($Matches[1], '\d+') | ForEach-Object { $_.Value } }
  }
  return @{ group = $group; names = @($names); catnr = @($catnr) }
}

# One CelesTrak request; returns a list of objects (Name, L1, L2). A list, never a bare array:
# PowerShell would otherwise unroll the three lines of a set into separate strings.
function Get-Gp($query) {
  $out = New-Object System.Collections.Generic.List[object]
  $url = "https://celestrak.org/NORAD/elements/gp.php?$query&FORMAT=tle"
  Start-Sleep -Milliseconds 1100
  try {
    $r = Invoke-WebRequest -Uri $url -UseBasicParsing -TimeoutSec 60 -UserAgent "STORM-tle/1.0 (personal simulation project)"
    $text = [string]$r.Content
  } catch {
    $code = $null; try { $code = [int]$_.Exception.Response.StatusCode } catch {}
    if ($code -eq 404) { Log "  nothing for $query (404)" } else { Log "  ERROR $url : $($_.Exception.Message)" }
    return ,$out
  }
  if ($text -match 'No GP data found' -or -not $text.Trim()) { Log "  nothing for $query"; return ,$out }
  $lines = @($text -split "`r?`n" | Where-Object { $_.Trim() })
  for ($i = 0; $i + 2 -le $lines.Count - 1; $i += 3) {
    $name = $lines[$i].Trim()
    if ($name -match 'R/B|DEB') { continue }
    $out.Add([pscustomobject]@{ Name = $name; L1 = $lines[$i + 1].Trim(); L2 = $lines[$i + 2].Trim() })
  }
  return ,$out
}

Log "storm-dbs: $Dbs"
Log "output:    $dest"
$all = [ordered]@{}
$manifest = @("key;request;objects")
foreach ($f in Get-ChildItem -Path $dir -Filter "*.toml" | Sort-Object Name) {
  $key = $f.BaseName
  $t = Read-Tle $f.FullName
  $sets = New-Object System.Collections.Generic.List[object]
  # Every kind of query present is asked (group, then each name, then each number), as the
  # application's downloader does; a satellite returned twice is kept once (catalogue number).
  $seen = @{}
  $queries = @()
  if ($t.group) { $queries += ,@("group $($t.group)", ("GROUP=" + [uri]::EscapeDataString($t.group)), "GROUP=$($t.group)") }
  foreach ($n in $t.names) { $queries += ,@("name $n", ("NAME=" + [uri]::EscapeDataString($n)), "NAME=$n") }
  foreach ($n in $t.catnr) { $queries += ,@("NORAD $n", ("CATNR=" + $n), "CATNR=$n") }
  if ($queries.Count -eq 0) {
    Log "$key : no public elements (orbit built from its perigee, apogee and inclination)"
    $manifest += "$key;-;0"
    continue
  }
  foreach ($q in $queries) {
    Log "$key : $($q[0])"
    $got = Get-Gp $q[1]
    foreach ($g in $got) {
      $num = $g.L1.Substring(2, 5)
      if (-not $seen.ContainsKey($num)) { $seen[$num] = $true; $sets.Add($g) }
    }
    $manifest += "$key;$($q[2]);$($got.Count)"
  }
  $body = New-Object System.Collections.Generic.List[string]
  foreach ($s in $sets) {
    $body.Add($s.Name); $body.Add($s.L1); $body.Add($s.L2)
    $all[$s.L1.Substring(2, 5)] = $s
  }
  Set-Content -Path (Join-Path $dest "$key.tle") -Value $body -Encoding ASCII
  Log "  $($sets.Count) object(s)"
}
$allBody = New-Object System.Collections.Generic.List[string]
foreach ($s in $all.Values) { $allBody.Add($s.Name); $allBody.Add($s.L1); $allBody.Add($s.L2) }
Set-Content -Path (Join-Path $dest "all.tle") -Value $allBody -Encoding ASCII
Set-Content -Path (Join-Path $dest "manifest.csv") -Value $manifest -Encoding UTF8
Log "done: $($all.Count) distinct objects in $dest\all.tle"
Log "Send manifest.csv to Claude (or copy the folder): satellites with 0 objects need another name in storm-dbs."
