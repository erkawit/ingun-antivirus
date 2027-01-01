; Inno Setup script. Build with: iscc /DVersion=0.1.0 windows.iss
;
; Double-clicked, it unpacks the app to a temporary folder and starts it with --setup. The app then shows the
; installer (src/setup.rs) and runs this program again with /VERYSILENT for the actual work. Silent installs skip
; the screens, and /CLASSIC=1 shows Inno Setup's own.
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
; The language of Windows, without a question.
ShowLanguageDialog=no

[Languages]
; The first one is for all other languages of Windows.
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "th"; MessagesFile: "compiler:Languages\Thai.isl"

[CustomMessages]
th.ScanWith=สแกนด้วย IngUn Antivirus
en.ScanWith=Scan with IngUn Antivirus
th.ScanDrive=สแกนไดรฟ์นี้เลยด้วย IngUn Antivirus
en.ScanDrive=Scan now with IngUn Antivirus
th.ScanNow=สแกนเครื่องนี้เลยด้วย IngUn Antivirus
en.ScanNow=Scan now with IngUn Antivirus

[Files]
Source: "..\..\stage\IngUnAntivirus.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\IngUn Antivirus"; Filename: "{app}\IngUnAntivirus.exe"
Name: "{autodesktop}\IngUn Antivirus"; Filename: "{app}\IngUnAntivirus.exe"; Tasks: desktopicon

[Tasks]
Name: desktopicon; Description: "{cm:CreateDesktopIcon}"

[Registry]
; The entries in the menus of files, folders, drives and the desktop.
Root: HKA; Subkey: "Software\Classes\*\shell\IngUnAntivirus"; ValueType: string; ValueData: "{cm:ScanWith}"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\*\shell\IngUnAntivirus"; ValueType: string; ValueName: "Icon"; ValueData: "{app}\IngUnAntivirus.exe,0"
Root: HKA; Subkey: "Software\Classes\*\shell\IngUnAntivirus\command"; ValueType: string; ValueData: """{app}\IngUnAntivirus.exe"" ""%1"""
Root: HKA; Subkey: "Software\Classes\Directory\shell\IngUnAntivirus"; ValueType: string; ValueData: "{cm:ScanWith}"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\Directory\shell\IngUnAntivirus"; ValueType: string; ValueName: "Icon"; ValueData: "{app}\IngUnAntivirus.exe,0"
Root: HKA; Subkey: "Software\Classes\Directory\shell\IngUnAntivirus\command"; ValueType: string; ValueData: """{app}\IngUnAntivirus.exe"" ""%1"""
; A drive comes as "E:\", where the backslash would swallow the quote. "E:\\." is the same place without that.
Root: HKA; Subkey: "Software\Classes\Drive\shell\IngUnAntivirus"; ValueType: string; ValueData: "{cm:ScanDrive}"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\Drive\shell\IngUnAntivirus"; ValueType: string; ValueName: "Icon"; ValueData: "{app}\IngUnAntivirus.exe,0"
Root: HKA; Subkey: "Software\Classes\Drive\shell\IngUnAntivirus\command"; ValueType: string; ValueData: """{app}\IngUnAntivirus.exe"" ""%1\."""
Root: HKA; Subkey: "Software\Classes\DesktopBackground\shell\IngUnAntivirus"; ValueType: string; ValueData: "{cm:ScanNow}"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\DesktopBackground\shell\IngUnAntivirus"; ValueType: string; ValueName: "Icon"; ValueData: "{app}\IngUnAntivirus.exe,0"
Root: HKA; Subkey: "Software\Classes\DesktopBackground\shell\IngUnAntivirus\command"; ValueType: string; ValueData: """{app}\IngUnAntivirus.exe"" --page=scan --quick"

[Run]
; Whoever installs for everyone has the rights already. Otherwise the app's own screens ask for them (src/helper.rs).
Filename: "{app}\IngUnAntivirus.exe"; Parameters: "--install-helper"; Flags: runhidden; Check: IsAdminInstallMode
Filename: "{app}\IngUnAntivirus.exe"; Description: "{cm:LaunchProgram,IngUn Antivirus}"; Flags: nowait postinstall skipifsilent
Filename: "{app}\IngUnAntivirus.exe"; Flags: nowait; Check: IsUpdate

[UninstallRun]
; Windows asks for the rights, but only if the helper is there.
Filename: "{app}\IngUnAntivirus.exe"; Parameters: "--remove-helper"; Flags: runhidden; RunOnceId: "Helper"
Filename: "{app}\IngUnAntivirus.exe"; Parameters: "--quit"; RunOnceId: "Quit"
Filename: "{sys}\taskkill.exe"; Parameters: "/F /IM IngUnAntivirus.exe"; Flags: runhidden; RunOnceId: "End"

[UninstallDelete]
; Quarantine and settings stay, in case the user wants a file back.
Type: files; Name: "{localappdata}\IngUn Antivirus\app.json"
Type: filesandordirs; Name: "{localappdata}\IngUn Antivirus\defs"
Type: filesandordirs; Name: "{localappdata}\IngUn Antivirus\web"

[Code]
const
  UninstallKey = 'Software\Microsoft\Windows\CurrentVersion\Uninstall\IngUn Antivirus_is1';

var
  LastPercent: Integer;

function InitializeSetup: Boolean;
var
  Ui, Dir, Old, All, Auto: String;
  Code: Integer;
begin
  Result := True;
  LastPercent := -1;
  if WizardSilent or (ExpandConstant('{param:classic|0}') = '1') then
    Exit;
  Dir := ExpandConstant('{autopf}\IngUn Antivirus');
  Old := '0';
  All := '0';
  if RegQueryStringValue(HKCU, UninstallKey, 'InstallLocation', Dir) then
    Old := '1'
  else if RegQueryStringValue(HKLM, UninstallKey, 'InstallLocation', Dir) then
  begin
    Old := '1';
    All := '1';
  end;
  { The app's own update: no press needed. }
  Auto := '';
  if ExpandConstant('{param:auto|0}') = '1' then
    Auto := ' --auto';
  try
    ExtractTemporaryFile('IngUnAntivirus.exe');
    { Under its own name, because the app is ended by name before it is replaced. }
    Ui := ExpandConstant('{tmp}\IngUnSetup.exe');
    if RenameFile(ExpandConstant('{tmp}\IngUnAntivirus.exe'), Ui) and
       Exec(Ui, '--setup "--exe=' + ExpandConstant('{srcexe}') + '" "--dir=' + RemoveBackslashUnlessRoot(Dir) + '" --old=' + Old + ' --all=' + All + Auto,
         ExpandConstant('{src}'), SW_SHOW, ewWaitUntilTerminated, Code) and (Code = 0) then
      Result := False;
  except
    Log('Own screens failed: ' + GetExceptionMessage);
  end;
  { If the screens could not run, Inno Setup's own take over. }
end;

procedure CurInstallProgressChanged(CurProgress, MaxProgress: Integer);
var
  Name: String;
  Percent: Integer;
begin
  Name := ExpandConstant('{param:progressfile|}');
  if (Name = '') or (MaxProgress <= 0) then
    Exit;
  Percent := Round(CurProgress * 100.0 / MaxProgress);
  if Percent <> LastPercent then
  begin
    LastPercent := Percent;
    SaveStringToFile(Name, IntToStr(Percent), False);
  end;
end;

procedure CurStepChanged(CurStep: TSetupStep);
var
  Name: String;
begin
  Name := ExpandConstant('{param:progressfile|}');
  if (CurStep = ssPostInstall) and (Name <> '') then
    SaveStringsToUTF8FileWithoutBOM(Name + '.dir', [ExpandConstant('{app}')], False);
end;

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

{ Versions before 0.3.2 needed the C runtime of Visual Studio. Where it is missing, such a copy cannot start, and asked to
  quit it would only make Windows show "VCRUNTIME140_1.dll was not found". It cannot be running either. }
function CannotStart(App: String): Boolean;
var
  VersionMS, VersionLS: Cardinal;
begin
  Result := False;
  if FileExists(ExpandConstant('{sys}\vcruntime140_1.dll')) then
    Exit;
  if GetVersionNumbers(App, VersionMS, VersionLS) then
    Result := (VersionMS < 3) or ((VersionMS = 3) and (VersionLS < $20000))
  else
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
    if not CannotStart(App) then
      Exec(App, '--quit', '', SW_HIDE, ewWaitUntilTerminated, Code);
    Sleep(1000);
    Exec(ExpandConstant('{sys}\taskkill.exe'), '/F /IM IngUnAntivirus.exe', '', SW_HIDE, ewWaitUntilTerminated, Code);
    Sleep(500);
  end;
  Result := '';
end;
