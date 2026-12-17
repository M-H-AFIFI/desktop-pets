# Builds the Microsoft Store package (dist\desktop-pets-vX.Y.Z-x64.msix)
# from the release build. The Store signs it when it's uploaded to Partner
# Center, so it's left unsigned here.
#
#   cargo build --release
#   pwsh tools/build-msix.ps1
#
# The package identity comes from installer\msix\identity.json, or from
# -Name and -Publisher, which win over the file. Partner Center shows the
# values on the app's Product identity page. Until they're filled in there's
# nothing to build: -SkipIfNoIdentity then just says so, which is what the
# release workflow does.
param(
    [string]$Version = "",
    [string]$Name = "",
    [string]$Publisher = "",
    [string]$PublisherDisplayName = "",
    [string]$Exe = "",
    [string]$Out = "",
    [switch]$SkipIfNoIdentity
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$msix = Join-Path $root "installer\msix"

if (-not $Version) {
    $Version = (Select-String -Path (Join-Path $root "Cargo.toml") -Pattern '^version = "(.+)"' | Select-Object -First 1).Matches.Groups[1].Value
}
if (-not $Exe) { $Exe = Join-Path $root "target\release\desktop-pets.exe" }
if (-not $Out) { $Out = Join-Path $root "dist\desktop-pets-v$Version-x64.msix" }

$identity = Get-Content (Join-Path $msix "identity.json") -Raw | ConvertFrom-Json
if (-not $Name) { $Name = $identity.name }
if (-not $Publisher) { $Publisher = $identity.publisher }
if (-not $PublisherDisplayName) { $PublisherDisplayName = $identity.publisherDisplayName }

if (-not $Name -or -not $Publisher) {
    $msg = "No package identity yet. Copy Package/Identity/Name and Package/Identity/Publisher from the app's Product identity page in Partner Center into installer/msix/identity.json."
    if ($SkipIfNoIdentity) {
        Write-Host "::notice::Skipped the Microsoft Store package. $msg"
        exit 0
    }
    throw $msg
}
if ($Publisher -notmatch '^CN=') { throw "Publisher should start with CN=, as Partner Center shows it. Got: $Publisher" }
if ($Name -notmatch '^[A-Za-z0-9.\-]{3,50}$') { throw "Name can only have letters, digits, dots and dashes. Got: $Name" }

# The Store wants four numbers and a 0 at the end
$parts = $Version.Split(".")
if ($parts.Count -ne 3) { throw "Version should look like 1.2.3. Got: $Version" }
$packageVersion = "$Version.0"

function Find-SdkTool([string]$tool) {
    $kits = Join-Path ${env:ProgramFiles(x86)} "Windows Kits\10\bin"
    $found = Get-ChildItem -Path $kits -Filter "10.*" -Directory -ErrorAction SilentlyContinue |
        Sort-Object { [version]$_.Name } -Descending |
        ForEach-Object { Join-Path $_.FullName "x64\$tool" } |
        Where-Object { Test-Path $_ } |
        Select-Object -First 1
    if (-not $found) { throw "Couldn't find $tool. It comes with the Windows 10/11 SDK." }
    return $found
}
$makeappx = Find-SdkTool "makeappx.exe"
$makepri = Find-SdkTool "makepri.exe"

# lay the package out in a clean folder
$layout = Join-Path $root "target\msix"
if (Test-Path $layout) { Remove-Item $layout -Recurse -Force }
New-Item -ItemType Directory -Path $layout | Out-Null
Copy-Item $Exe (Join-Path $layout "desktop-pets.exe")
Copy-Item (Join-Path $root "LICENSE") (Join-Path $layout "LICENSE.txt")
Copy-Item (Join-Path $msix "Assets") (Join-Path $layout "Assets") -Recurse

$esc = { param($s) [System.Security.SecurityElement]::Escape($s) }
$manifest = (Get-Content (Join-Path $msix "AppxManifest.xml") -Raw).
    Replace("{Name}", (& $esc $Name)).
    Replace("{Publisher}", (& $esc $Publisher)).
    Replace("{PublisherDisplayName}", (& $esc $PublisherDisplayName)).
    Replace("{Version}", $packageVersion)
if ($manifest -match '\{(Name|Publisher|PublisherDisplayName|Version)\}') { throw "AppxManifest.xml still has {$($Matches[1])} in it" }
[System.IO.File]::WriteAllText((Join-Path $layout "AppxManifest.xml"), $manifest, (New-Object System.Text.UTF8Encoding $false))

# resources.pri tells Windows which logo file fits which size and scale
$priconfig = Join-Path $root "target\priconfig.xml"
& $makepri createconfig /cf $priconfig /dq en-US /pv 10.0.0 /o | Out-Host
if ($LASTEXITCODE -ne 0) { throw "makepri createconfig failed with exit code $LASTEXITCODE" }
& $makepri new /pr $layout /cf $priconfig /mn (Join-Path $layout "AppxManifest.xml") /of (Join-Path $layout "resources.pri") /o | Out-Host
if ($LASTEXITCODE -ne 0) { throw "makepri failed with exit code $LASTEXITCODE" }

# makeappx checks the manifest against the schema while it packs
New-Item -ItemType Directory -Path (Split-Path -Parent $Out) -Force | Out-Null
& $makeappx pack /d $layout /p $Out /o | Out-Host
if ($LASTEXITCODE -ne 0) { throw "makeappx failed with exit code $LASTEXITCODE" }

Write-Host "Built $Out ($([math]::Round((Get-Item $Out).Length / 1KB)) KB) as $Name $packageVersion for $Publisher"
