[Setup]
AppId={{BD6C402D-113C-4CB8-99A5-F27C4F1A297D}
AppName=NovaTV TV Account Setup
AppVersion=0.6.3
CreateAppDir=no
Uninstallable=no
PrivilegesRequired=admin
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
DisableProgramGroupPage=yes
OutputDir=..\dist
OutputBaseFilename=NovaTV-TVAccount-Setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
[Files]
Source: "..\target\release\novatv.exe"; DestDir: "{tmp}"; Flags: deleteafterinstall
Source: "Setup-TVAccount.ps1"; DestDir: "{tmp}"; Flags: deleteafterinstall
[Code]
procedure CurStepChanged(CurStep: TSetupStep);
var
  ResultCode: Integer;
  Params: String;
begin
  if CurStep = ssPostInstall then
  begin
    Params := '-NoProfile -STA -ExecutionPolicy RemoteSigned -File "' +
      ExpandConstant('{tmp}\Setup-TVAccount.ps1') + '" -Executable "' +
      ExpandConstant('{tmp}\novatv.exe') + '" -Gui';
    if not Exec(ExpandConstant('{sys}\WindowsPowerShell\v1.0\powershell.exe'),
      Params, ExpandConstant('{tmp}'), SW_HIDE, ewWaitUntilTerminated, ResultCode) then
      MsgBox('Could not launch TV account setup. No success is assumed.', mbError, MB_OK)
    else if ResultCode = 0 then
      MsgBox('TV account setup completed. Sign out and choose the TV or TV2 account selected during setup.', mbInformation, MB_OK)
    else if ResultCode = 2 then
      MsgBox('TV account setup cancelled.', mbInformation, MB_OK)
    else
      MsgBox('TV account setup failed. Account changes are rolled back where possible. See %LOCALAPPDATA%\NovaTV-account-setup.log for details.', mbError, MB_OK);
  end;
end;
