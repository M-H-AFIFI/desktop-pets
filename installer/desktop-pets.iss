; Setup for Taskbar Companions, called Desktop Pets until 1.7.1. Built by
; the release workflow with Inno Setup 6:
;   ISCC /DAppVersion=1.3.0 installer\desktop-pets.iss
; It installs for the current user only, so it never asks for admin rights,
; and the app's own updates run it quietly over the top of an install.

#ifndef AppVersion
  #define AppVersion GetVersionNumbersString(AddBackslash(SourcePath) + "..\target\release\desktop-pets.exe")
#endif
#define AppName "Taskbar Companions"
#define AppExe "desktop-pets.exe"
#define AppUrl "https://github.com/M-H-AFIFI/desktop-pets"

[Setup]
; never change the AppId: it's how setup finds an existing install
AppId={{6C37DB4D-CD04-4213-ABAA-E64455982D93}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher=M.H. Afifi
AppPublisherURL={#AppUrl}
AppSupportURL={#AppUrl}/issues
AppUpdatesURL={#AppUrl}/releases
AppCopyright=Copyright (c) 2026 M.H. Afifi
VersionInfoVersion={#AppVersion}
VersionInfoProductName={#AppName}
VersionInfoDescription={#AppName} Setup
PrivilegesRequired=lowest
; an existing install keeps its folder, even one still called Desktop Pets
DefaultDirName={autopf}\{#AppName}
DisableProgramGroupPage=yes
DisableDirPage=auto
DisableReadyPage=no
LicenseFile=..\LICENSE
InfoBeforeFile=about.txt
SetupIconFile=..\assets\app.ico
UninstallDisplayIcon={app}\{#AppExe}
UninstallDisplayName={#AppName}
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
Compression=lzma2/max
SolidCompression=yes
OutputDir=..\dist
OutputBaseFilename=desktop-pets-v{#AppVersion}-setup
CloseApplications=no
RestartApplications=no

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Messages]
WelcomeLabel2=This will install [name/ver] on your computer.%n%nSmall pixel pets that live on top of your taskbar. They nap, wander, dance to your music and keep you company while you work.%n%nIf Taskbar Companions is open, setup closes it first and opens it again at the end.

[Tasks]
Name: "startup"; Description: "Start Taskbar Companions when I sign in to Windows"; GroupDescription: "When Windows starts:"
Name: "desktopicon"; Description: "Add a shortcut on the desktop"; GroupDescription: "Shortcuts:"; Flags: unchecked

[Files]
Source: "..\target\release\{#AppExe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion

[InstallDelete]
; the shortcuts from before the app was renamed; the new ones replace them
Type: files; Name: "{autoprograms}\Desktop Pets.lnk"
Type: files; Name: "{autodesktop}\Desktop Pets.lnk"

[Icons]
Name: "{autoprograms}\{#AppName}"; Filename: "{app}\{#AppExe}"; Comment: "Small pixel pets on your taskbar"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#AppExe}"; Comment: "Small pixel pets on your taskbar"; Tasks: desktopicon

[Registry]
; the same value the app's own "Start with Windows" switch writes
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "DesktopPets"; ValueData: """{app}\{#AppExe}"""; Tasks: startup; Flags: uninsdeletevalue

[Run]
Filename: "{app}\{#AppExe}"; Description: "Open Taskbar Companions now"; Flags: nowait postinstall skipifsilent
; an update from inside the app runs setup quietly, then the new version opens
Filename: "{app}\{#AppExe}"; Flags: nowait; Check: IsAppUpdate

[Code]
const
  HostClass = 'DesktopPetsHost';
  AppMutexName = 'Local\DesktopPets.Instance';
  RunKey = 'Software\Microsoft\Windows\CurrentVersion\Run';
  WM_CLOSE = $0010;

function IsAppUpdate: Boolean;
begin
  Result := ExpandConstant('{param:UPDATE|0}') = '1';
end;

{ Asks a running copy to close (it saves the pets' state first) and waits
  for it, for up to ten seconds. }
procedure CloseRunningApp;
var
  Wnd: HWND;
  Waited: Integer;
begin
  Wnd := FindWindowByClassName(HostClass);
  if Wnd <> 0 then
    PostMessage(Wnd, WM_CLOSE, 0, 0);
  Waited := 0;
  while CheckForMutexes(AppMutexName) and (Waited < 10000) do
  begin
    Sleep(250);
    Waited := Waited + 250;
  end;
end;

function InitializeSetup: Boolean;
begin
  CloseRunningApp;
  Result := True;
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  { "Start with Windows" left unticked turns it off, even if an older copy
    had turned it on }
  if (CurStep = ssPostInstall) and not WizardIsTaskSelected('startup') then
    RegDeleteValue(HKEY_CURRENT_USER, RunKey, 'DesktopPets');
end;

function InitializeUninstall: Boolean;
begin
  CloseRunningApp;
  Result := True;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  DataDir: String;
begin
  if CurUninstallStep = usUninstall then
    RegDeleteValue(HKEY_CURRENT_USER, RunKey, 'DesktopPets');
  if CurUninstallStep = usPostUninstall then
  begin
    DataDir := ExpandConstant('{userappdata}\desktop-pets');
    if DirExists(DataDir) and not UninstallSilent then
      if MsgBox('Also remove your Taskbar Companions settings and your pets'' happiness?' + #13#10#13#10 +
                'Choose No to keep them in case you install Taskbar Companions again.',
                mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDYES then
        DelTree(DataDir, True, True, True);
  end;
end;
