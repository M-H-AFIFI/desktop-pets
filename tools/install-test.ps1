# Runs the setup the way people and the app's own updates do, on a CI runner
# or a spare Windows account, and checks what it leaves behind:
#
#   1. a normal quiet install with "Start with Windows"
#   2. an update the way the app runs it, over a running copy, with
#      "Start with Windows" turned off
#   3. a quiet uninstall
#
#   pwsh tools/install-test.ps1 -Setup dist\desktop-pets-v1.2.0-setup.exe
#
# It installs into a folder of its own and removes everything at the end,
# but it does touch your Run key and Start menu while it runs.
param(
    [Parameter(Mandatory = $true)][string]$Setup,
    [string]$Dir = (Join-Path ([System.IO.Path]::GetTempPath()) "desktop-pets-install-test")
)

$ErrorActionPreference = "Stop"
$Setup = (Resolve-Path $Setup).Path
$exe = Join-Path $Dir "desktop-pets.exe"
$runKey = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run"
$startMenu = Join-Path ([Environment]::GetFolderPath("Programs")) "Taskbar Companions.lnk"
# the shortcut from before the app was renamed, which an update clears away
$oldStartMenu = Join-Path ([Environment]::GetFolderPath("Programs")) "Desktop Pets.lnk"

function Check($ok, $what) {
    if (-not $ok) { throw "FAILED: $what" }
    Write-Host "ok: $what"
}

# Waits for setup itself, not for the app it opens at the end.
function Run-Setup([string[]]$Arguments) {
    $p = [System.Diagnostics.Process]::Start($Setup, ($Arguments -join " "))
    if (-not $p.WaitForExit(180000)) { throw "setup didn't finish: $Arguments" }
    if ($p.ExitCode -ne 0) { throw "setup exited with $($p.ExitCode): $Arguments" }
}

function Wait-Until([scriptblock]$Test, [int]$Seconds = 20) {
    for ($i = 0; $i -lt $Seconds * 4; $i++) {
        if (& $Test) { return $true }
        Start-Sleep -Milliseconds 250
    }
    return $false
}

function Running {
    @(Get-Process -Name desktop-pets -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $exe })
}

function Run-Value {
    (Get-ItemProperty -Path $runKey -Name DesktopPets -ErrorAction SilentlyContinue).DesktopPets
}

Get-Process -Name desktop-pets -ErrorAction SilentlyContinue | Stop-Process -Force
Start-Sleep -Milliseconds 500

# 1. install
Run-Setup @("/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/SP-", "/DIR=`"$Dir`"", "/TASKS=`"startup`"")
Check (Test-Path $exe) "the app is installed"
Check (Test-Path (Join-Path $Dir "unins000.exe")) "the uninstaller is installed"
Check (Test-Path $startMenu) "the Start menu shortcut is there"
Check ((Run-Value) -eq "`"$exe`"") "Start with Windows points at the installed app"
Check ((Running).Count -eq 0) "a quiet install doesn't open the app"

# 2. update over a running copy
Start-Process -FilePath $exe | Out-Null
Start-Sleep -Seconds 3
Check ((Running).Count -eq 1) "the installed app runs"
$before = (Running)[0].Id
Set-Content -Path $oldStartMenu -Value ""
Run-Setup @("/SILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/SP-", "/UPDATE=1", "/MERGETASKS=`"!startup`"")
Check (Wait-Until { (Running).Count -eq 1 -and (Running)[0].Id -ne $before }) "the update closes the old copy and opens the new one"
Check ($null -eq (Run-Value)) "turning Start with Windows off in the update removes it"
Check (Test-Path $startMenu) "the Start menu shortcut stays"
Check (-not (Test-Path $oldStartMenu)) "the shortcut with the old name is gone"

# 3. uninstall, with the app still open. The uninstaller hands over to a
# copy of itself and returns at once, so wait for the files to go.
$uninstaller = Join-Path $Dir "unins000.exe"
[System.Diagnostics.Process]::Start($uninstaller, "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART").WaitForExit()
Check (Wait-Until { -not (Test-Path $exe) } 60) "the uninstaller removes the app"
Check ((Running).Count -eq 0) "the uninstaller closes the app first"
Check (-not (Test-Path $startMenu)) "the Start menu shortcut is gone"
Check ($null -eq (Run-Value)) "nothing is left under the Run key"
Write-Host "Install, update and uninstall all work."
