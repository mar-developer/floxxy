; Build against the staging folder, before the desktop test build replaces
; the executable. The version comes from the staged program's PE resource.
[Setup]
AppId=Floxxy
AppName=Floxxy
AppVersion={#AppVersion}
AppPublisher=reymar.app
AppPublisherURL=https://floxxy.reymar.app
AppMutex=Local\Floxxy.Desktop
DefaultDirName={localappdata}\Programs\Floxxy
DisableDirPage=yes
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
SetupIconFile=..\art\icon\windows\Floxxy.ico
UninstallDisplayIcon={app}\Floxxy.exe
OutputDir=..\target\installer
OutputBaseFilename=Floxxy-Setup-x64
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
UsePreviousTasks=no

[Tasks]
Name: startup; Description: "Start with Windows"; Check: OwnStartup
Name: startup; Description: "Start with Windows"; Flags: unchecked; Check: not OwnStartup

[Files]
Source: "..\target\pc\Floxxy.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\target\pc\*.wav"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE-ART.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\target\notices\*"; DestDir: "{app}\Notices"; Flags: ignoreversion recursesubdirs

[Icons]
Name: "{userprograms}\Floxxy"; Filename: "{app}\Floxxy.exe"; WorkingDir: "{app}"

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "Floxxy"; ValueData: """{app}\Floxxy.exe"""; Tasks: startup

[Run]
Filename: "{app}\Floxxy.exe"; Description: "Open Floxxy"; Flags: postinstall nowait skipifsilent

[UninstallDelete]
Type: files; Name: "{localappdata}\Floxxy\settings.txt"
Type: files; Name: "{localappdata}\Floxxy\settings.tmp"
Type: dirifempty; Name: "{localappdata}\Floxxy"

[Code]
// The tray can enable startup long after setup. Only remove a command
// pointing at this copy, leaving another installation's command alone.
const
  RunKey = 'Software\Microsoft\Windows\CurrentVersion\Run';

function OwnStartup: Boolean;
var
  Command: String;
begin
  Result := RegQueryStringValue(HKCU, RunKey, 'Floxxy', Command) and
    (CompareText(Command, ExpandConstant('"{app}\Floxxy.exe"')) = 0);
end;

procedure RemoveOwnStartup;
begin
  if OwnStartup then
    RegDeleteValue(HKCU, RunKey, 'Floxxy');
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if (CurStep = ssPostInstall) and not WizardIsTaskSelected('startup') then
    RemoveOwnStartup;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usUninstall then
    RemoveOwnStartup;
end;
