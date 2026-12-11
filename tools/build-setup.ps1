# Builds the setup (dist\desktop-pets-vX.Y.Z-setup.exe) from the release
# build with Inno Setup. Installs Inno Setup with Chocolatey when it's
# missing, which is how CI gets it.
#
#   cargo build --release
#   pwsh tools/build-setup.ps1
param(
    [string]$Version = ""
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot

if (-not $Version) {
    $Version = (Select-String -Path (Join-Path $root "Cargo.toml") -Pattern '^version = "(.+)"' | Select-Object -First 1).Matches.Groups[1].Value
}

function Find-Iscc {
    foreach ($dir in @("${env:ProgramFiles(x86)}", "$env:ProgramFiles", "$env:LOCALAPPDATA\Programs")) {
        if (-not $dir) { continue }
        $found = Get-ChildItem -Path $dir -Filter "Inno Setup*" -Directory -ErrorAction SilentlyContinue |
            Sort-Object Name -Descending |
            ForEach-Object { Join-Path $_.FullName "ISCC.exe" } |
            Where-Object { Test-Path $_ } |
            Select-Object -First 1
        if ($found) { return $found }
    }
    return $null
}

$iscc = Find-Iscc
if (-not $iscc) {
    Write-Host "Inno Setup not found; installing it with Chocolatey"
    choco install innosetup -y --no-progress | Out-Host
    $iscc = Find-Iscc
}
if (-not $iscc) { throw "Couldn't find ISCC.exe" }
Write-Host "Using $iscc ($((Get-Item $iscc).VersionInfo.ProductVersion))"

& $iscc "/DAppVersion=$Version" (Join-Path $root "installer\desktop-pets.iss") | Out-Host
if ($LASTEXITCODE -ne 0) { throw "ISCC failed with exit code $LASTEXITCODE" }

$setup = Join-Path $root "dist\desktop-pets-v$Version-setup.exe"
if (-not (Test-Path $setup)) { throw "ISCC didn't write $setup" }
Write-Host "Built $setup ($([math]::Round((Get-Item $setup).Length / 1KB)) KB)"
