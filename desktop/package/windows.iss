; Inno Setup script. Build with: iscc /DVersion=0.1.0 windows.iss
[Setup]
; IngUn Browser finds the app by this name and by that of the program.
AppId=IngUn Antivirus
AppName=IngUn Antivirus
AppVersion={#Version}
AppPublisher=erkawit
AppPublisherURL=https://github.com/erkawit/ingun-antivirus
DefaultDirName={autopf}\IngUn Antivirus
DisableProgramGroupPage=yes
DisableDirPage=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=commandline
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
OutputDir=..\..\dist
OutputBaseFilename=IngUn-Antivirus-Setup-x64
WizardImageFile=..\..\assets\wizard.bmp
WizardSmallImageFile=..\..\assets\wizard-small.bmp
SetupIconFile=..\..\assets\icon.ico
UninstallDisplayIcon={app}\IngUnAntivirus.exe
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
; The app is ended below, because its guard has no window that could be asked.
CloseApplications=no

[Languages]
Name: "th"; MessagesFile: "compiler:Languages\Thai.isl"
Name: "en"; MessagesFile: "compiler:Default.isl"

[CustomMessages]
th.ScanWith=สแกนด้วย IngUn Antivirus
en.ScanWith=Scan with IngUn Antivirus

[Files]
Source: "..\..\stage\IngUnAntivirus.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\IngUn Antivirus"; Filename: "{app}\IngUnAntivirus.exe"
Name: "{autodesktop}\IngUn Antivirus"; Filename: "{app}\IngUnAntivirus.exe"; Tasks: desktopicon

[Tasks]
Name: desktopicon; Description: "{cm:CreateDesktopIcon}"

[Registry]
; The entry in the menu of files and folders.
Root: HKA; Subkey: "Software\Classes\*\shell\IngUnAntivirus"; ValueType: string; ValueData: "{cm:ScanWith}"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\*\shell\IngUnAntivirus"; ValueType: string; ValueName: "Icon"; ValueData: "{app}\IngUnAntivirus.exe,0"
Root: HKA; Subkey: "Software\Classes\*\shell\IngUnAntivirus\command"; ValueType: string; ValueData: """{app}\IngUnAntivirus.exe"" ""%1"""
Root: HKA; Subkey: "Software\Classes\Directory\shell\IngUnAntivirus"; ValueType: string; ValueData: "{cm:ScanWith}"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\Directory\shell\IngUnAntivirus"; ValueType: string; ValueName: "Icon"; ValueData: "{app}\IngUnAntivirus.exe,0"
Root: HKA; Subkey: "Software\Classes\Directory\shell\IngUnAntivirus\command"; ValueType: string; ValueData: """{app}\IngUnAntivirus.exe"" ""%1"""

[Run]
Filename: "{app}\IngUnAntivirus.exe"; Description: "{cm:LaunchProgram,IngUn Antivirus}"; Flags: nowait postinstall skipifsilent
Filename: "{app}\IngUnAntivirus.exe"; Flags: nowait; Check: IsUpdate

[UninstallRun]
Filename: "{app}\IngUnAntivirus.exe"; Parameters: "--quit"; RunOnceId: "Quit"
Filename: "{sys}\taskkill.exe"; Parameters: "/F /IM IngUnAntivirus.exe"; Flags: runhidden; RunOnceId: "End"

[UninstallDelete]
; Quarantine and settings stay, in case the user wants a file back.
Type: files; Name: "{localappdata}\IngUn Antivirus\app.json"
Type: filesandordirs; Name: "{localappdata}\IngUn Antivirus\defs"
Type: filesandordirs; Name: "{localappdata}\IngUn Antivirus\web"

[Code]
{ The app started this to put a new version in place, and wants to be opened again. }
function IsUpdate: Boolean;
var
  I: Integer;
begin
  Result := False;
  for I := 1 to ParamCount do
    if CompareText(ParamStr(I), '/UPDATE') = 0 then
      Result := True;
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  App: String;
  Code: Integer;
begin
  App := ExpandConstant('{app}\IngUnAntivirus.exe');
  if FileExists(App) then
  begin
    Exec(App, '--quit', '', SW_HIDE, ewWaitUntilTerminated, Code);
    Sleep(1000);
    Exec(ExpandConstant('{sys}\taskkill.exe'), '/F /IM IngUnAntivirus.exe', '', SW_HIDE, ewWaitUntilTerminated, Code);
    Sleep(500);
  end;
  Result := '';
end;
