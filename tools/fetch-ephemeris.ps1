# Downloads the Swiss Ephemeris data files that Jhora Studio needs into the folder "ephe" of the repo.
#
# Why these files: JHora 8.0 ships the Swiss Ephemeris files that are built on NASA JPL DE431.
# The same files are in the official Swiss Ephemeris repository (commit ad0935c2, 2023-09-20).
# The newer DE441 files (2026) give different Moon positions for old dates. So we use DE431.
#
# Usage (PowerShell 7):  ./tools/fetch-ephemeris.ps1
# The files are about 93 MB. They are not in git (see .gitignore).

$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'

$commit = 'ad0935c2'
$base = "https://raw.githubusercontent.com/aloistr/swisseph/$commit/ephe"
$target = Join-Path $PSScriptRoot '..\ephe'
New-Item -ItemType Directory -Force $target | Out-Null

# Planets (sepl) and Moon (semo), AD ("_") and BC ("m"), 600-year files from 13200 BC to 16800 AD.
$names = @()
foreach ($kind in 'sepl', 'semo') {
    foreach ($century in 0..162) {
        if ($century % 6 -ne 0) { continue }
        $names += '{0}_{1:D2}.se1' -f $kind, $century
        if ($century -gt 0 -and $century -le 132) { $names += '{0}m{1:D2}.se1' -f $kind, $century }
    }
}

$done = 0
foreach ($name in $names) {
    $file = Join-Path $target $name
    if (-not (Test-Path $file)) {
        Invoke-WebRequest -Uri "$base/$name" -OutFile $file -UseBasicParsing
    }
    $done++
}

# The star file. JHora uses the Spica data of the 2006 star catalogue of the Swiss Ephemeris.
Copy-Item (Join-Path $PSScriptRoot '..\crates\jhora-engine\data\sefstars.txt') (Join-Path $target 'sefstars.txt') -Force

Write-Output "Done: $done data files and the star file are in $((Resolve-Path $target).Path)."
