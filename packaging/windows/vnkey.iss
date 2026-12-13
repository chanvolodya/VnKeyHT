#ifndef AppVersion
  #error AppVersion must be defined
#endif
#ifndef SourceExe
  #error SourceExe must be defined
#endif
#ifndef OutputBaseFilename
  #error OutputBaseFilename must be defined
#endif

[Setup]
AppId={{228CAC8C-9E32-4B0F-BAB8-91C41BD16A77}
AppName=VnKeyHT
AppVersion={#AppVersion}
DefaultDirName={autopf}\VnKeyHT
DefaultGroupName=VnKeyHT
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
SetupIconFile=..\..\apps\vnkey\assets\icons\vnkey.ico
UninstallDisplayIcon={app}\vnkey.exe
WizardStyle=modern
OutputBaseFilename={#OutputBaseFilename}
CloseApplications=force
CloseApplicationsFilter=vnkey.exe
RestartApplications=no

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[CustomMessages]
DesktopShortcut=Tạo lối tắt trên màn hình
StartWithWindows=Khởi động VnKeyHT cùng Windows
OpenGuide=Hướng dẫn sử dụng VnKeyHT
UninstallVnKeyHT=Gỡ cài đặt VnKeyHT
LaunchVnKeyHT=Chạy VnKeyHT

[Tasks]
Name: "desktopicon"; Description: "{cm:DesktopShortcut}"; Flags: unchecked
Name: "autostart"; Description: "{cm:StartWithWindows}"

[Files]
Source: "{#SourceExe}"; DestDir: "{app}"; DestName: "vnkey.exe"; Flags: ignoreversion; BeforeInstall: CloseVnKeyHT
Source: "..\..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\LICENSE-MIT"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\LICENSE-APACHE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\docs\HUONG_DAN_SU_DUNG.md"; DestDir: "{app}\docs"; Flags: ignoreversion
Source: "..\..\docs\images\*"; DestDir: "{app}\docs\images"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{group}\VnKeyHT"; Filename: "{app}\vnkey.exe"; WorkingDir: "{app}"
Name: "{group}\{cm:OpenGuide}"; Filename: "{app}\docs\HUONG_DAN_SU_DUNG.md"
Name: "{group}\{cm:UninstallVnKeyHT}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\VnKeyHT"; Filename: "{app}\vnkey.exe"; WorkingDir: "{app}"; Tasks: desktopicon

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "VnKeyHT"; ValueData: """{app}\vnkey.exe"" --tray"; Flags: uninsdeletevalue; Tasks: autostart
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: none; ValueName: "VnKeyHT"; Flags: deletevalue uninsdeletevalue; Tasks: not autostart
; Match auto-launch's enabled marker if Task Manager previously disabled the entry.
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run"; ValueType: binary; ValueName: "VnKeyHT"; ValueData: "02 00 00 00 00 00 00 00 00 00 00 00"; Flags: uninsdeletevalue; Tasks: autostart

[Run]
Filename: "{app}\vnkey.exe"; Description: "{cm:LaunchVnKeyHT}"; Flags: postinstall nowait skipifsilent

[Code]
procedure CloseVnKeyHT;
var
  ExitCode: Integer;
begin
  // taskkill finds any instance still running, including the portable version.
  if not Exec(ExpandConstant('{sys}\taskkill.exe'), '/IM vnkey.exe /F',
    '', SW_HIDE, ewWaitUntilTerminated, ExitCode) then
    Log(Format('Could not start taskkill (error %d).', [ExitCode]))
  else if (ExitCode <> 0) and (ExitCode <> 128) then
    Log(Format('taskkill failed (exit code %d).', [ExitCode]));
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usUninstall then
    CloseVnKeyHT;
end;
