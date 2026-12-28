# Runs the new 1.8.0 features on a real Windows desktop: the new pets, dress
# up through the Settings page, the dancing list, a coding hook, and then
# leaves everything running for a few minutes. Checks the app is still up
# after every step and reads the settings file back, so each click can be
# seen to have done what it should.
param([string]$Exe = "target\release\desktop-pets.exe", [int]$Minutes = 4)
$ErrorActionPreference = "Continue"
$Exe = (Resolve-Path $Exe).Path
$out = "walkthrough"
New-Item -ItemType Directory -Force -Path $out, "C:\dumps" | Out-Null
$key = "HKLM:\SOFTWARE\Microsoft\Windows\Windows Error Reporting\LocalDumps\desktop-pets.exe"
New-Item -Force -Path $key | Out-Null
New-ItemProperty -Force -Path $key -Name DumpFolder -PropertyType ExpandString -Value "C:\dumps" | Out-Null
New-ItemProperty -Force -Path $key -Name DumpType -PropertyType DWord -Value 2 | Out-Null
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class U {
  [StructLayout(LayoutKind.Sequential)] public struct POINT { public int X, Y; }
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr FindWindow(string cls, string title);
  [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr h, ref POINT p);
  [DllImport("user32.dll")] public static extern uint GetDpiForWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h, IntPtr after, int x, int y, int cx, int cy, int f);
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] public static extern void mouse_event(int f, int dx, int dy, int d, IntPtr e);
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
  [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h, int msg, IntPtr w, IntPtr l);
}
"@
$script:failed = @()
function Shot($name) {
    $b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
    $bmp = New-Object System.Drawing.Bitmap $b.Width, $b.Height
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    try { $g.CopyFromScreen($b.Location, [System.Drawing.Point]::Empty, $b.Size); $bmp.Save((Join-Path $out "$name.png")) } catch {} finally { $g.Dispose(); $bmp.Dispose() }
}
function Up($label) {
    if ($script:proc.HasExited) { Write-Host "FAIL: app gone after: $label (exit $($script:proc.ExitCode))"; $script:failed += $label; return $false }
    Write-Host "ok: $label"; return $true
}
function Check($label, $pattern) {
    $cfg = Get-Content (Join-Path $env:APPDATA "desktop-pets\config.ini") -Raw
    if ($cfg -match $pattern) { Write-Host "ok: $label" } else { Write-Host "FAIL: $label (no '$pattern' in config.ini)"; $script:failed += $label }
}
$sh = New-Object -ComObject WScript.Shell
function Settings { [U]::FindWindow("DesktopPetsSettings", [NullString]::Value) }
# a click at x, y in the Settings window's own units (96 dpi)
function Click($x, $y) {
    $h = Settings
    [U]::SetForegroundWindow($h) | Out-Null
    $k = [U]::GetDpiForWindow($h) / 96.0
    $p = New-Object U+POINT; $p.X = [int]($x * $k); $p.Y = [int]($y * $k)
    [U]::ClientToScreen($h, [ref]$p) | Out-Null
    if ($h -eq [IntPtr]::Zero -or $k -eq 0) { Write-Host "no Settings window to click" }
    [U]::SetCursorPos($p.X, $p.Y) | Out-Null; Start-Sleep -Milliseconds 150
    [U]::mouse_event(2, 0, 0, 0, [IntPtr]::Zero); Start-Sleep -Milliseconds 60; [U]::mouse_event(4, 0, 0, 0, [IntPtr]::Zero)
    Start-Sleep -Milliseconds 900
}
function Key($k) { [U]::SetForegroundWindow((Settings)) | Out-Null; $sh.SendKeys($k); Start-Sleep -Milliseconds 700 }

# the new pets come out, with Onyx first in the list so it's on the Dress up page
$data = Join-Path $env:APPDATA "desktop-pets"
if (Test-Path $data) { Remove-Item -Recurse -Force $data }
New-Item -ItemType Directory -Force -Path $data | Out-Null
@"
pets = onyx, comet, yuzu, taro, pickle, fudge, sunny
size = 4
theme = light
check_for_updates = false
pet_sounds = true
sound_volume = quiet
join_in_with_apps = true
coat.taro = snow
outfit.sunny = flower rose
"@ | Set-Content -Encoding utf8 (Join-Path $data "config.ini")
"seen_version = 1.8.0`n" | Set-Content -Encoding utf8 (Join-Path $data "state.ini")

$script:proc = Start-Process -FilePath $Exe -PassThru
Start-Sleep -Seconds 15
Up "seven pets out, two dressed up from config.ini" | Out-Null
Shot "01-pets"

Start-Process -FilePath $Exe -Wait; Start-Sleep -Seconds 3
[U]::SetWindowPos((Settings), [IntPtr]::Zero, 80, 60, 0, 0, 0x1 -bor 0x4) | Out-Null
$h = Settings; $o = New-Object U+POINT; [U]::ClientToScreen($h, [ref]$o) | Out-Null
Write-Host "Settings window $h at $($o.X),$($o.Y), dpi $([U]::GetDpiForWindow($h))"
Up "Settings open on Pets" | Out-Null; Shot "02-settings-pets"
Key "{TAB}"; Start-Sleep -Seconds 5
Up "Dress up page, five seconds in" | Out-Null; Shot "03-dress-up"

# where things are on the Dress up page (see draw_looks)
$rx = 500
Click (518 + 36) 234;               Check "coat: Snow" "coat\.onyx = snow"
Click ($rx + 4 + 71 + 35) 348;      Check "pattern: Spots" "pattern\.onyx = spots"
Click ($rx + 2 * 41 + 18) 432;      Check "wearing: Bow" "outfit\.onyx = bow"
Click ($rx + 4 + 11 + 9 * 30) 513;  Check "bow colour: Sky" "outfit\.onyx = bow sky"
Shot "04-dressed"
# read the colours across the switch, to see where it is drawn
function Row($y, $x0, $x1) {
    $h = Settings; $o = New-Object U+POINT; [U]::ClientToScreen($h, [ref]$o) | Out-Null
    $bmp = New-Object System.Drawing.Bitmap 1, 1; $g = [System.Drawing.Graphics]::FromImage($bmp); $line = @()
    for ($x = $x0; $x -le $x1; $x += 4) {
        $g.CopyFromScreen($o.X + $x, $o.Y + $y, 0, 0, (New-Object System.Drawing.Size 1, 1))
        $c = $bmp.GetPixel(0, 0); $line += ("{0:x2}{1:x2}{2:x2}" -f $c.R, $c.G, $c.B)
    }
    $g.Dispose(); $bmp.Dispose(); Write-Host "row $y from $x0 : $($line -join ' ')"
}
$r = New-Object U+RECT; [U]::GetClientRect((Settings), [ref]$r) | Out-Null
Write-Host "client $($r.R) x $($r.B)"
foreach ($yy in 540, 552, 566, 577, 588, 600, 612) { Row $yy 760 868 }
Click 826 577;                      Check "sits the dancing out" "dances\.onyx = false"
foreach ($yy in 566, 577, 588) { Row $yy 760 868 }
if (-not ((Get-Content (Join-Path $env:APPDATA "desktop-pets\config.ini") -Raw) -match "dances\.onyx")) {
    $l = [IntPtr](577 -shl 16 -bor 826)
    [U]::PostMessage((Settings), 0x201, [IntPtr]1, $l) | Out-Null; Start-Sleep -Milliseconds 80
    [U]::PostMessage((Settings), 0x202, [IntPtr]0, $l) | Out-Null; Start-Sleep -Milliseconds 900
    Check "sits the dancing out, posted click" "dances\.onyx = false"
}
Click ($rx + 180) 149; Start-Sleep -Milliseconds 300
$sh.SendKeys("{BACKSPACE 8}"); Start-Sleep -Milliseconds 300
$sh.SendKeys("Shadow"); Start-Sleep -Milliseconds 500; Shot "05-typing"
$sh.SendKeys("{ENTER}"); Start-Sleep -Seconds 1
Check "renamed to Shadow" "name\.onyx = Shadow"
Up "after dressing Onyx up" | Out-Null
Click 450 132; Start-Sleep -Seconds 2; Shot "06-next-pet"
Click ($rx + 4 * 41 + 18) 432;      Check "next pet gets a crown" "outfit\.\w+ = crown"
Click 367 446; Start-Sleep -Seconds 1
Up "back to how it was drawn" | Out-Null
foreach ($n in 1..8) { Click 450 132 }
Up "stepping through eight more pets" | Out-Null

Key "{TAB}"; Key "{TAB}"; Start-Sleep -Seconds 2; Shot "07-activities"
Click 776 163;                      Check "dance to picked apps" "dance_to = picked"
Start-Sleep -Seconds 6; Shot "08-activities-picked"
Up "Activities with the app list" | Out-Null
Click 650 163;                      Check "back to any sound" "dance_to = anything"

foreach ($n in 1..6) { Key "{TAB}"; Start-Sleep -Seconds 3 }
Up "every page" | Out-Null
Click 100 617; Start-Sleep -Seconds 5; Shot "09-whats-new"
Up "What's new" | Out-Null

function Hook($event) {
    $si = New-Object System.Diagnostics.ProcessStartInfo
    $si.FileName = $Exe; $si.Arguments = "hook claude $event"
    $si.UseShellExecute = $false; $si.RedirectStandardInput = $true; $si.RedirectStandardOutput = $true
    $p = [System.Diagnostics.Process]::Start($si)
    $p.StandardInput.Write("{`"session_id`":`"walk`",`"hook_event_name`":`"$event`"}"); $p.StandardInput.Close()
    $null = $p.WaitForExit(5000)
}
Hook "UserPromptSubmit"; Start-Sleep -Seconds 8; Shot "10-working"; Hook "Stop"
Up "coding hook" | Out-Null

$end = (Get-Date).AddMinutes($Minutes); $n = 0
while ((Get-Date) -lt $end) {
    Start-Sleep -Seconds 20; $n++
    if (-not (Up "still running, $($n * 20) s later")) { break }
    if ($n % 3 -eq 0) { Shot ("11-running-{0:d2}" -f $n) }
}
Write-Host "---- config.ini"
Get-Content (Join-Path $data "config.ini") | Where-Object { $_ -notmatch "^#" -and $_.Trim() } | Write-Host
if (Test-Path (Join-Path $data "crash.txt")) { Write-Host "---- crash.txt"; Get-Content (Join-Path $data "crash.txt") | Write-Host }
$dump = Get-ChildItem "C:\dumps" -Filter *.dmp -ErrorAction SilentlyContinue | Select-Object -First 1
if ($dump) {
    $cdb = "C:\Program Files (x86)\Windows Kits\10\Debuggers\x64\cdb.exe"
    & $cdb -z $dump.FullName -y "$((Resolve-Path 'target\release').Path)" -c ".ecxr; kn 25; q" | Select-Object -Last 40 | Write-Host
}
if (-not $script:proc.HasExited) { Stop-Process -Id $script:proc.Id -Force }
if ($script:failed.Count) { Write-Host "FAILED: $($script:failed -join '; ')"; exit 1 }
Write-Host "ALL PASSED"
