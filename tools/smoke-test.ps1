# Starts the release build, checks it stays up, pokes it the way Claude Code
# would, and records how much memory it uses. CI runs this on windows-latest;
# you can run it yourself too:
#
#   pwsh tools/smoke-test.ps1 -Exe target\release\desktop-pets.exe
#
# Writes ram.md (a small table) and, if -Screenshots is set, PNGs of the
# desktop with the pets and the Settings window open.
param(
    [string]$Exe = "target\release\desktop-pets.exe",
    [string]$OutDir = "smoke",
    [switch]$Screenshots
)

$ErrorActionPreference = "Stop"
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
$Exe = (Resolve-Path $Exe).Path

function Shot($name) {
    if (-not $Screenshots) { return }
    Add-Type -AssemblyName System.Windows.Forms, System.Drawing
    $b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
    $bmp = New-Object System.Drawing.Bitmap $b.Width, $b.Height
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    try {
        $g.CopyFromScreen($b.Location, [System.Drawing.Point]::Empty, $b.Size)
        $bmp.Save((Join-Path $OutDir "$name.png"), [System.Drawing.Imaging.ImageFormat]::Png)
    } catch {
        Write-Host "No screenshot ($name): $_"
    } finally {
        $g.Dispose(); $bmp.Dispose()
    }
}

function Sample($label) {
    $p = Get-Process -Id $script:proc.Id -ErrorAction SilentlyContinue
    if (-not $p -or $p.HasExited) {
        # a panic leaves its message here; Windows logs anything else
        $crash = Join-Path $env:APPDATA "desktop-pets\crash.txt"
        if (Test-Path $crash) { Get-Content $crash | Write-Host }
        Get-WinEvent -FilterHashtable @{ LogName = "Application"; Id = 1000 } -MaxEvents 3 -ErrorAction SilentlyContinue |
            Where-Object { $_.Message -like "*desktop-pets*" } | ForEach-Object { Write-Host $_.Message }
        throw "desktop-pets exited during: $label"
    }
    $p.Refresh()
    [pscustomobject]@{
        When       = $label
        WorkingSet = [math]::Round($p.WorkingSet64 / 1MB, 1)
        Private    = [math]::Round($p.PrivateMemorySize64 / 1MB, 1)
    }
}

$data = Join-Path $env:APPDATA "desktop-pets"
if (Test-Path $data) { Remove-Item -Recurse -Force $data }

$version = (& cmd /c "`"$Exe`" --version 2>&1 | more")
Write-Host "Version: $version"

# the very first start, with nothing on the PC yet
$script:proc = Start-Process -FilePath $Exe -PassThru
Start-Sleep -Seconds 8
$null = Sample "The first start"
Shot "first-run"
Stop-Process -Id $script:proc.Id
Start-Sleep -Seconds 1

# and any start after that, with the usual two pets. This is what gets measured
New-Item -ItemType Directory -Force -Path $data | Out-Null
"pets = mochi, bolt" | Set-Content (Join-Path $data "config.ini")
$seen = [regex]::Match("$version", "\d+\.\d+\.\d+").Value
"seen_version = $seen" | Set-Content (Join-Path $data "state.ini")
$script:proc = Start-Process -FilePath $Exe -PassThru
Start-Sleep -Seconds 20
$rows = @()
$rows += Sample "Idle, two pets out (20 s after start)"
Shot "pets"

# Runs the hook the way Claude Code does: JSON on a pipe, which is then closed.
function Hook($event) {
    $si = New-Object System.Diagnostics.ProcessStartInfo
    $si.FileName = (Resolve-Path $Exe).Path
    $si.Arguments = "hook claude $event"
    $si.UseShellExecute = $false
    $si.RedirectStandardInput = $true
    $si.RedirectStandardOutput = $true
    $p = [System.Diagnostics.Process]::Start($si)
    $p.StandardInput.Write("{`"session_id`":`"smoke`",`"hook_event_name`":`"$event`"}")
    $p.StandardInput.Close()
    if (-not $p.WaitForExit(5000)) { $p.Kill(); throw "hook $event didn't exit" }
}

Hook "UserPromptSubmit"
Start-Sleep -Seconds 8
$rows += Sample "Claude Code working"
Shot "working"

Hook "Stop"
Start-Sleep -Seconds 5

# a second copy asks the running one to show Settings, then exits
Start-Process -FilePath $Exe -Wait
Start-Sleep -Seconds 3
$rows += Sample "Settings window open"
Shot "settings"

# Ctrl+Tab goes to the next page, one picture each
if ($Screenshots) {
    $sh = New-Object -ComObject WScript.Shell
    foreach ($page in "dress-up", "diary", "habits", "sound", "around", "coding", "seasons", "general", "news", "about") {
        $null = $sh.AppActivate("Taskbar Companions")
        Start-Sleep -Milliseconds 400
        $sh.SendKeys("^{TAB}")
        Start-Sleep -Seconds 2
        Shot "settings-$page"
    }
}

Start-Sleep -Seconds 20
$rows += Sample "A minute later, Settings still open"

Stop-Process -Id $script:proc.Id
$rows | Format-Table -AutoSize | Out-String | Write-Host

$md = @("| When | Working set (MB) | Private bytes (MB) |", "| --- | ---: | ---: |")
foreach ($r in $rows) { $md += "| $($r.When) | $($r.WorkingSet) | $($r.Private) |" }
$md -join "`n" | Set-Content -Encoding utf8 (Join-Path $OutDir "ram.md")
if ($env:GITHUB_STEP_SUMMARY) {
    "### Memory`n" | Add-Content $env:GITHUB_STEP_SUMMARY
    $md -join "`n" | Add-Content $env:GITHUB_STEP_SUMMARY
}
