# Takes screenshots of the real app for the Microsoft Store listing.
param([string]$Exe = "target\release\desktop-pets.exe", [string]$OutDir = "store-shots")

$ErrorActionPreference = "Continue"
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
$Exe = (Resolve-Path $Exe).Path
Add-Type -AssemblyName System.Windows.Forms, System.Drawing

Add-Type @"
using System;
using System.Text;
using System.Collections.Generic;
using System.Runtime.InteropServices;
public static class W {
  [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
  public struct DEVMODE {
    [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 32)] public string dmDeviceName;
    public short dmSpecVersion; public short dmDriverVersion; public short dmSize; public short dmDriverExtra;
    public int dmFields; public int dmPositionX; public int dmPositionY; public int dmDisplayOrientation; public int dmDisplayFixedOutput;
    public short dmColor; public short dmDuplex; public short dmYResolution; public short dmTTOption; public short dmCollate;
    [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 32)] public string dmFormName;
    public short dmLogPixels; public int dmBitsPerPel; public int dmPelsWidth; public int dmPelsHeight;
    public int dmDisplayFlags; public int dmDisplayFrequency; public int dmICMMethod; public int dmICMIntent;
    public int dmMediaType; public int dmDitherType; public int dmReserved1; public int dmReserved2;
    public int dmPanningWidth; public int dmPanningHeight;
  }
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern bool EnumDisplaySettings(string dev, int mode, ref DEVMODE dm);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int ChangeDisplaySettings(ref DEVMODE dm, int flags);
  public static string Modes() {
    var sb = new StringBuilder(); var dm = new DEVMODE(); dm.dmSize = (short)Marshal.SizeOf(typeof(DEVMODE));
    for (int i = 0; EnumDisplaySettings(null, i, ref dm); i++) sb.Append(dm.dmPelsWidth + "x" + dm.dmPelsHeight + "@" + dm.dmBitsPerPel + " ");
    return sb.ToString();
  }
  public static int SetRes(int w, int h) {
    var dm = new DEVMODE(); dm.dmSize = (short)Marshal.SizeOf(typeof(DEVMODE));
    EnumDisplaySettings(null, -1, ref dm);
    dm.dmPelsWidth = w; dm.dmPelsHeight = h; dm.dmFields = 0x80000 | 0x100000;
    return ChangeDisplaySettings(ref dm, 1);
  }
  public delegate bool EnumProc(IntPtr h, IntPtr l);
  [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc f, IntPtr l);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
  [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr h, out RECT r);
  public static RECT[] Find(string cls) {
    var list = new List<RECT>();
    EnumWindows((h, l) => {
      var sb = new StringBuilder(256); GetClassName(h, sb, 256);
      RECT r;
      if (sb.ToString() == cls && IsWindowVisible(h) && GetWindowRect(h, out r) && r.R - r.L > 4) list.Add(r);
      return true;
    }, IntPtr.Zero);
    return list.ToArray();
  }
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] public static extern void mouse_event(int f, int dx, int dy, int d, IntPtr e);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern bool SystemParametersInfo(int a, int b, string c, int d);
  [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h, IntPtr after, int x, int y, int cx, int cy, int f);
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll")] static extern bool PostMessage(IntPtr h, int m, IntPtr w, IntPtr l);
  public static string CloseTitled(string[] parts) {
    var sb2 = new StringBuilder();
    EnumWindows((h, l) => {
      if (!IsWindowVisible(h)) return true;
      var t = new StringBuilder(256); GetWindowText(h, t, 256); var s = t.ToString();
      foreach (var p in parts) if (s.Contains(p)) { PostMessage(h, 0x10, IntPtr.Zero, IntPtr.Zero); sb2.Append(s + "; "); }
      return true;
    }, IntPtr.Zero);
    return sb2.ToString();
  }
  public static int MoveTitled(string title, int x, int y) {
    int n = 0;
    EnumWindows((h, l) => {
      if (!IsWindowVisible(h)) return true;
      var t = new StringBuilder(256); GetWindowText(h, t, 256);
      var c = new StringBuilder(256); GetClassName(h, c, 256);
      if (t.ToString() == title && c.ToString() != "DesktopPetsPet") { SetWindowPos(h, IntPtr.Zero, x, y, 0, 0, 0x1 | 0x4); n++; }
      return true;
    }, IntPtr.Zero);
    return n;
  }
  public static string Titles() {
    var sb2 = new StringBuilder();
    EnumWindows((h, l) => {
      if (!IsWindowVisible(h)) return true;
      var t = new StringBuilder(256); GetWindowText(h, t, 256);
      if (t.Length > 0) sb2.Append(t.ToString() + " | ");
      return true;
    }, IntPtr.Zero);
    return sb2.ToString();
  }
}
"@

function Tidy { $c = [W]::CloseTitled(@("System Properties", "Virtual Memory", "Performance Options")); if ($c) { Write-Host "closed: $c"; Start-Sleep -Milliseconds 600 } }
function Shot($name) {
    Tidy
    $b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
    $bmp = New-Object System.Drawing.Bitmap $b.Width, $b.Height
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    try {
        $g.CopyFromScreen($b.Location, [System.Drawing.Point]::Empty, $b.Size)
        # the Store wants 1366x768 or bigger; the bottom-left corner keeps
        # the taskbar and leaves out the test-mode text on the right
        $crop = New-Object System.Drawing.Rectangle 0, ($b.Height - 768), 1366, 768
        $cut = $bmp.Clone($crop, $bmp.PixelFormat)
        $cut.Save((Join-Path $OutDir "$name.png"), [System.Drawing.Imaging.ImageFormat]::Png)
        $cut.Dispose()
        Write-Host "shot $name $($b.Width)x$($b.Height)"
    } catch { Write-Host "No screenshot ($name): $_" } finally { $g.Dispose(); $bmp.Dispose() }
}
function Pets { [W]::Find("DesktopPetsPet") }
function Body($r) { @([int](($r.L + $r.R) / 2), [int]($r.B - ($r.B - $r.T) * 0.3)) }
function Click($x, $y, $right = $false) {
    [W]::SetCursorPos($x, $y) | Out-Null; Start-Sleep -Milliseconds 120
    if ($right) { [W]::mouse_event(8, 0, 0, 0, [IntPtr]::Zero); Start-Sleep -Milliseconds 60; [W]::mouse_event(0x10, 0, 0, 0, [IntPtr]::Zero) }
    else { [W]::mouse_event(2, 0, 0, 0, [IntPtr]::Zero); Start-Sleep -Milliseconds 60; [W]::mouse_event(4, 0, 0, 0, [IntPtr]::Zero) }
}
$sh = New-Object -ComObject WScript.Shell
function Keys($k) { $sh.SendKeys($k); Start-Sleep -Milliseconds 350 }
function Menu {
    $p = Pets
    if (-not $p) { Write-Host "no pets for menu"; return $false }
    $pick = $p | Where-Object { (($_.L + $_.R) / 2) -gt 200 -and (($_.L + $_.R) / 2) -lt 900 } | Select-Object -First 1
    if (-not $pick) { $pick = $p | Sort-Object { $_.L } | Select-Object -First 1 }
    $xy = Body $pick; Click $xy[0] $xy[1] $true; Start-Sleep -Milliseconds 900; return $true
}
function Hook($event) {
    $si = New-Object System.Diagnostics.ProcessStartInfo
    $si.FileName = $Exe; $si.Arguments = "hook claude $event"
    $si.UseShellExecute = $false; $si.RedirectStandardInput = $true; $si.RedirectStandardOutput = $true
    $p = [System.Diagnostics.Process]::Start($si)
    $p.StandardInput.Write("{`"session_id`":`"store`",`"hook_event_name`":`"$event`"}"); $p.StandardInput.Close()
    if (-not $p.WaitForExit(5000)) { $p.Kill() }
}
function Scene($name, [scriptblock]$body) {
    Write-Host "== $name"
    try { & $body } catch { Write-Host "scene $name failed: $_" }
}

# the screen
Write-Host "Modes: $([W]::Modes())"
Write-Host "Windows: $([W]::Titles())"
Tidy
Get-Process SystemPropertiesAdvanced, SystemPropertiesPerformance -ErrorAction SilentlyContinue | Stop-Process -Force
$rc = [W]::SetRes(1600, 900); Write-Host "SetRes 1600x900 -> $rc"
Start-Sleep -Seconds 3
$wall = (Resolve-Path "tools\store\wall.png").Path
Set-ItemProperty "HKCU:\Control Panel\Desktop" WallpaperStyle 10
Set-ItemProperty "HKCU:\Control Panel\Desktop" TileWallpaper 0
[W]::SystemParametersInfo(20, 0, $wall, 3) | Out-Null
Set-ItemProperty "HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced" HideIcons 1 -ErrorAction SilentlyContinue
Stop-Process -Name explorer -Force -ErrorAction SilentlyContinue
Start-Sleep -Seconds 4
if (-not (Get-Process explorer -ErrorAction SilentlyContinue)) { Start-Process explorer.exe; Start-Sleep -Seconds 6 }
(New-Object -ComObject Shell.Application).MinimizeAll()
Start-Sleep -Seconds 2
Shot "00-desktop"

# settings and state
$data = Join-Path $env:APPDATA "desktop-pets"
if (Test-Path $data) { Remove-Item -Recurse -Force $data }
New-Item -ItemType Directory -Force -Path $data | Out-Null
function Config($theme) {
@"
pets = rio, onyx, taro, pickle, yuzu, sunny, fudge
size = 6
dance_to = picked
dance_apps = spotify, msedge
coat.onyx = snow
coat.rio = lime
outfit.rio = cap sky
outfit.taro = beanie honey
pattern.pickle = spots
outfit.sunny = flower rose
outfit.fudge = bow lilac
screen = main
theme = $theme
hide_in_fullscreen = true
break_reminder = 0
click_through = false
check_for_updates = false
pet_sounds = true
sound_volume = quiet
"@ | Set-Content -Encoding utf8 (Join-Path $data "config.ini")
}
Config "system"
"seen_version = 1.8.0`n" | Set-Content -Encoding utf8 (Join-Path $data "state.ini")

$proc = Start-Process -FilePath $Exe -PassThru
Start-Sleep -Seconds 18
Write-Host "pet windows: $((Pets | ForEach-Object { "$($_.L),$($_.T)-$($_.R),$($_.B)" }) -join ' ')"
Shot "01-desk-a"
Start-Sleep -Seconds 10
Shot "02-desk-b"

Scene "click" {
    foreach ($r in (Pets | Select-Object -First 3)) { $xy = Body $r; Click $xy[0] $xy[1]; Start-Sleep -Milliseconds 250 }
    [W]::SetCursorPos(1500, 200) | Out-Null
    Start-Sleep -Milliseconds 700; Shot "03-click-a"
    Start-Sleep -Milliseconds 1200; Shot "04-click-b"
}
Scene "menu and treat" {
    if (Menu) { Shot "05-menu"; Keys "g"; [W]::SetCursorPos(1500, 200) | Out-Null
        Start-Sleep -Milliseconds 900; Shot "06-treat-a"; Start-Sleep -Seconds 2; Shot "07-treat-b" }
}
Start-Sleep -Seconds 3
Scene "pets submenu" {
    if (Menu) { Keys "p"; Keys "{RIGHT}"; Start-Sleep -Milliseconds 600; Shot "08-menu-pets"; Keys "{ESC}"; Keys "{ESC}"; Keys "{ESC}" }
}
Start-Sleep -Seconds 2
Scene "play time" {
    if (Menu) { Keys "p"; Keys "p"; Start-Sleep -Milliseconds 300; Shot "09-menu-play"; Keys "{ENTER}"; [W]::SetCursorPos(1500, 200) | Out-Null
        foreach ($n in "a", "b", "c", "d", "e") { Start-Sleep -Milliseconds 1500; Shot "10-play-$n" } }
}
Start-Sleep -Seconds 4
Scene "drag" {
    $r = (Pets)[1]; $xy = Body $r
    [W]::SetCursorPos($xy[0], $xy[1]) | Out-Null; Start-Sleep -Milliseconds 150
    [W]::mouse_event(2, 0, 0, 0, [IntPtr]::Zero)
    for ($i = 1; $i -le 25; $i++) { [W]::SetCursorPos($xy[0] + $i * 4, $xy[1] - $i * 16) | Out-Null; [W]::mouse_event(1, 0, 0, 0, [IntPtr]::Zero); Start-Sleep -Milliseconds 40 }
    Start-Sleep -Milliseconds 500; Shot "11-drag-a"
    [W]::mouse_event(4, 0, 0, 0, [IntPtr]::Zero)
    Start-Sleep -Milliseconds 250; Shot "12-drop-a"
    Start-Sleep -Milliseconds 400; Shot "12-drop-b"
    Start-Sleep -Milliseconds 1200; Shot "12-drop-c"
}
Scene "window" {
    $txt = Join-Path $env:TEMP "notes.txt"
    "Today`r`n`r`n- finish the store listing`r`n- reply to Omar`r`n- water the plants`r`n- 25 minutes of focus, then a walk" | Set-Content $txt
    $np = Start-Process notepad.exe $txt -PassThru
    Start-Sleep -Seconds 4
    $np.Refresh()
    if ($np.MainWindowHandle -ne [IntPtr]::Zero) { [W]::SetWindowPos($np.MainWindowHandle, [IntPtr]::Zero, 150, 330, 820, 430, 0x40) | Out-Null }
    else { $h = (Get-Process notepad | Where-Object MainWindowHandle -ne 0 | Select-Object -First 1).MainWindowHandle; if ($h) { [W]::SetWindowPos($h, [IntPtr]::Zero, 150, 330, 820, 430, 0x40) | Out-Null } }
    foreach ($n in 1..8) { Start-Sleep -Seconds 8; Shot ("13-window-{0:d2}" -f $n) }
    Hook "UserPromptSubmit"
    Start-Sleep -Seconds 6; Shot "14-work-a"
    Start-Sleep -Seconds 6; Shot "14-work-b"
    Hook "Stop"
    Start-Sleep -Seconds 2; Shot "15-done-a"
    Start-Sleep -Seconds 3; Shot "15-done-b"
    Get-Process notepad -ErrorAction SilentlyContinue | Stop-Process -Force
}
Start-Sleep -Seconds 3
Scene "focus" {
    if (Menu) { Keys "f"; [W]::SetCursorPos(1500, 200) | Out-Null
        Start-Sleep -Seconds 3; Shot "16-focus-a"; Start-Sleep -Seconds 8; Shot "16-focus-b"
        if (Menu) { Shot "16-focus-menu"; Keys "{ESC}"; Keys "{ESC}" } }
}
Scene "idle" {
    foreach ($n in 1..10) {
        [W]::SetCursorPos(1450 + ($n % 2) * 60, 150 + $n * 10) | Out-Null
        Start-Sleep -Seconds 9; Shot ("17-idle-{0:d2}" -f $n) }
}
Scene "settings light" {
    Start-Process -FilePath $Exe -Wait
    Start-Sleep -Seconds 2; Write-Host "moved: $([W]::MoveTitled('Taskbar Companions', 230, 150))"
    Start-Sleep -Seconds 1; Shot "20-set-pets"
    foreach ($page in "dressup", "coding", "activities", "general", "about") {
        $null = $sh.AppActivate("Taskbar Companions"); Start-Sleep -Milliseconds 400
        $sh.SendKeys("{TAB}"); Start-Sleep -Seconds 2; Shot "21-set-$page"
    }
}
Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue
Start-Sleep -Seconds 2

Scene "settings dark and what's new" {
    Config "dark"
    "seen_version = 1.7.1`n" | Set-Content -Encoding utf8 (Join-Path $data "state.ini")
    $script:proc2 = Start-Process -FilePath $Exe -PassThru
    Start-Sleep -Seconds 8; Write-Host "moved: $([W]::MoveTitled('Taskbar Companions', 230, 150))"
    Start-Sleep -Seconds 1; Shot "30-new-dark"
    Start-Sleep -Seconds 3; Shot "30-new-dark-b"
    foreach ($page in "a", "b", "c", "d", "e", "f") {
        $null = $sh.AppActivate("Taskbar Companions"); Start-Sleep -Milliseconds 400
        $sh.SendKeys("{TAB}"); Start-Sleep -Seconds 2; Shot "31-dark-$page"
    }
    Stop-Process -Id $script:proc2.Id -Force -ErrorAction SilentlyContinue
}
Get-ChildItem $OutDir | ForEach-Object { Write-Host "$($_.Name) $($_.Length)" }
