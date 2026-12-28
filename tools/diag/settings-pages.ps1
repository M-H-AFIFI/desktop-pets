# Opens Settings and sits on each page in turn, to find which one brings the
# app down. Windows keeps a dump of any crash, and cdb prints where it was.
param([string]$Exe = "target\release\desktop-pets.exe")
$ErrorActionPreference = "Continue"
$Exe = (Resolve-Path $Exe).Path
$dumps = "C:\dumps"
New-Item -ItemType Directory -Force -Path $dumps | Out-Null
$key = "HKLM:\SOFTWARE\Microsoft\Windows\Windows Error Reporting\LocalDumps\desktop-pets.exe"
New-Item -Force -Path $key | Out-Null
New-ItemProperty -Force -Path $key -Name DumpFolder -PropertyType ExpandString -Value $dumps | Out-Null
New-ItemProperty -Force -Path $key -Name DumpType -PropertyType DWord -Value 2 | Out-Null

$data = Join-Path $env:APPDATA "desktop-pets"
if (Test-Path $data) { Remove-Item -Recurse -Force $data }

function Alive($label) {
    if ($script:proc.HasExited) { Write-Host "GONE after: $label (exit $($script:proc.ExitCode))"; return $false }
    Write-Host "alive: $label"; return $true
}

$script:proc = Start-Process -FilePath $Exe -PassThru
Start-Sleep -Seconds 10
$ok = Alive "start"
if ($ok) {
    Start-Process -FilePath $Exe -Wait
    Start-Sleep -Seconds 12
    $ok = Alive "settings, first page"
}
$sh = New-Object -ComObject WScript.Shell
foreach ($n in 1..7) {
    if (-not $ok) { break }
    $null = $sh.AppActivate("Taskbar Companions"); Start-Sleep -Milliseconds 400
    $sh.SendKeys("{TAB}")
    Start-Sleep -Seconds 12
    $ok = Alive "after $n tabs"
}
if ($ok) { Start-Sleep -Seconds 30; $ok = Alive "30 s more" }
if ($ok) { Stop-Process -Id $script:proc.Id -Force }

Start-Sleep -Seconds 5
$dump = Get-ChildItem $dumps -Filter *.dmp -ErrorAction SilentlyContinue | Select-Object -First 1
if ($dump) {
    $cdb = Get-ChildItem "C:\Program Files (x86)\Windows Kits\10\Debuggers\x64\cdb.exe" -ErrorAction SilentlyContinue | Select-Object -First 1
    if (-not $cdb) { $cdb = Get-ChildItem -Recurse -Filter cdb.exe "C:\Program Files (x86)\Windows Kits" -ErrorAction SilentlyContinue | Where-Object FullName -like "*x64*" | Select-Object -First 1 }
    Write-Host "dump: $($dump.FullName)  cdb: $($cdb.FullName)"
    $sym = (Resolve-Path "target\release").Path
    & $cdb.FullName -z $dump.FullName -y "$sym;srv*C:\symcache*https://msdl.microsoft.com/download/symbols" -c ".ecxr; kn 40; .echo ----; ~*kn 12; q" | Write-Host
}
