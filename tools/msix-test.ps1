# Builds the Microsoft Store package with a stand-in identity, signs it with
# a throwaway certificate, installs it, and checks the app runs the way it
# should from inside a package. With -Wack it also runs the Windows App
# Certification Kit, the same checks the Store makes. CI runs this on
# windows-latest; it needs an admin prompt to run yourself:
#
#   cargo build --release
#   pwsh tools/msix-test.ps1 -Wack
#
# Nothing here goes to the Store. The package the Store gets is built by
# tools/build-msix.ps1 with the real identity, and the Store signs it.
param(
    [string]$Exe = "target\release\desktop-pets.exe",
    [string]$OutDir = "smoke",
    [switch]$Wack
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
$Exe = (Resolve-Path $Exe).Path

$name = "TaskbarCompanions.Test"
$publisher = "CN=Taskbar Companions Test"
$pkg = Join-Path $root "dist\msix-test.msix"
& (Join-Path $PSScriptRoot "build-msix.ps1") -Name $name -Publisher $publisher -PublisherDisplayName "Test" -Exe $Exe -Out $pkg

# a certificate for this run only, trusted so Windows will install the package
$cert = New-SelfSignedCertificate -Type Custom -Subject $publisher -KeyUsage DigitalSignature `
    -FriendlyName "Taskbar Companions test package" -CertStoreLocation Cert:\CurrentUser\My `
    -TextExtension @("2.5.29.37={text}1.3.6.1.5.5.7.3.3", "2.5.29.19={text}") -NotAfter (Get-Date).AddDays(1)
$pfx = Join-Path $root "target\msix-test.pfx"
$secret = ConvertTo-SecureString -String ([guid]::NewGuid().ToString()) -Force -AsPlainText
Export-PfxCertificate -Cert $cert -FilePath $pfx -Password $secret | Out-Null
$cer = Join-Path $root "target\msix-test.cer"
Export-Certificate -Cert $cert -FilePath $cer | Out-Null
Import-Certificate -FilePath $cer -CertStoreLocation Cert:\LocalMachine\TrustedPeople | Out-Null

$kits = Join-Path ${env:ProgramFiles(x86)} "Windows Kits\10\bin"
$signtool = Get-ChildItem -Path $kits -Filter "10.*" -Directory | Sort-Object { [version]$_.Name } -Descending |
    ForEach-Object { Join-Path $_.FullName "x64\signtool.exe" } | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $signtool) { throw "Couldn't find signtool.exe" }
$plain = [System.Net.NetworkCredential]::new("", $secret).Password
& $signtool sign /fd SHA256 /f $pfx /p $plain $pkg | Out-Host
if ($LASTEXITCODE -ne 0) { throw "signtool failed with exit code $LASTEXITCODE" }

function Remove-TestPackage {
    Get-Process desktop-pets -ErrorAction SilentlyContinue | Stop-Process -Force
    Get-AppxPackage -Name $name | Remove-AppxPackage
}

try {
    Remove-TestPackage
    Add-AppxPackage -Path $pkg
    $installed = Get-AppxPackage -Name $name
    if (-not $installed) { throw "The package didn't install" }
    Write-Host "Installed $($installed.PackageFullName)"

    # open it the way the Start menu does
    Start-Process "shell:AppsFolder\$($installed.PackageFamilyName)!TaskbarCompanions"
    $proc = $null
    for ($i = 0; $i -lt 20 -and -not $proc; $i++) {
        Start-Sleep -Milliseconds 500
        $proc = Get-Process desktop-pets -ErrorAction SilentlyContinue | Select-Object -First 1
    }
    if (-not $proc) { throw "The app didn't start from the package" }
    Start-Sleep -Seconds 5
    if ($proc.HasExited) { throw "The app closed by itself after starting" }
    if ($proc.Path -notlike "*\WindowsApps\*") { throw "The running copy isn't the packaged one: $($proc.Path)" }
    Write-Host "Running from $($proc.Path)"

    # the command alias the coding tool hooks use
    $alias = Join-Path $env:LOCALAPPDATA "Microsoft\WindowsApps\desktop-pets.exe"
    if (-not (Test-Path $alias)) { throw "The desktop-pets.exe alias isn't there" }
    $version = (& cmd /c "`"$alias`" --version 2>&1 | more" | Out-String).Trim()
    Write-Host "Alias says: $version"
    $want = (Select-String -Path (Join-Path $root "Cargo.toml") -Pattern '^version = "(.+)"' | Select-Object -First 1).Matches.Groups[1].Value
    if ($version -notmatch [regex]::Escape($want)) { throw "desktop-pets.exe --version through the alias gave: $version" }
    $hooksFile = Join-Path $root "target\msix-hooks.txt"
    & cmd /c "`"$alias`" hooks > `"$hooksFile`" 2>&1"
    $hooks = Get-Content $hooksFile -Raw
    if ($hooks -notmatch "WindowsApps") { throw "The hook commands don't use the alias:`n$hooks" }

    # the way Claude Code runs a hook: JSON on a pipe, which is then closed
    foreach ($hookEvent in @("UserPromptSubmit", "Stop")) {
        $si = New-Object System.Diagnostics.ProcessStartInfo
        $si.FileName = $alias
        $si.Arguments = "hook claude $hookEvent"
        $si.UseShellExecute = $false
        $si.RedirectStandardInput = $true
        $si.RedirectStandardOutput = $true
        $p = [System.Diagnostics.Process]::Start($si)
        $p.StandardInput.Write("{`"session_id`":`"msix`",`"hook_event_name`":`"$hookEvent`"}")
        $p.StandardInput.Close()
        if (-not $p.WaitForExit(5000)) { $p.Kill(); throw "hook $hookEvent through the alias didn't exit" }
    }
    Start-Sleep -Seconds 1
    if ($proc.HasExited) { throw "The app closed after a hook" }

    "| Package | Result |`n| --- | --- |`n| Installs, starts and takes hooks through the alias | ok |" | Set-Content (Join-Path $OutDir "msix.md")
    Write-Host "The package installs, starts and takes hooks through the alias."
} finally {
    Remove-TestPackage
}

if ($Wack) {
    $appcert = Join-Path ${env:ProgramFiles(x86)} "Windows Kits\10\App Certification Kit\appcert.exe"
    if (-not (Test-Path $appcert)) {
        Write-Host "::warning::The Windows App Certification Kit isn't on this machine, so its checks didn't run."
    } else {
        $report = (Join-Path (Resolve-Path $OutDir).Path "wack.xml")
        & $appcert reset | Out-Host
        & $appcert test -appxpackagepath $pkg -reportoutputpath $report | Out-Host
        if (-not (Test-Path $report)) { throw "The certification kit didn't write a report" }
        [xml]$xml = Get-Content $report
        $overall = $xml.REPORT.OVERALL_RESULT
        foreach ($t in $xml.SelectNodes("//TEST")) {
            $result = $t.RESULT.'#cdata-section'
            if (-not $result) { $result = $t.RESULT }
            if ($result -and $result -ne "PASS") {
                # optional tests show up as warnings in the kit and don't
                # stop a Store submission
                if ($t.OPTIONAL -eq "TRUE") { $result = "WARNING (optional)" }
                Write-Host "$result  $($t.NAME)"
                foreach ($m in $t.SelectNodes(".//MESSAGE")) { Write-Host "    $($m.TEXT)" }
            }
        }
        Write-Host "Certification kit: $overall"
        "| Windows App Certification Kit | $overall |" | Add-Content (Join-Path $OutDir "msix.md")
        Get-AppxPackage -Name $name | Remove-AppxPackage
        if ($overall -eq "FAIL") { throw "The package failed the Windows App Certification Kit; see $report" }
    }
}

Remove-Item Cert:\LocalMachine\TrustedPeople\$($cert.Thumbprint) -ErrorAction SilentlyContinue
Remove-Item Cert:\CurrentUser\My\$($cert.Thumbprint) -ErrorAction SilentlyContinue
