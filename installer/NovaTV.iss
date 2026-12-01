#define MyAppName "NovaTV"
#define MyAppVersion "0.5.0"
[Setup]
AppId={{40DF8748-0B13-44D9-8FC0-CB7F04B4A52B}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
DefaultDirName={localappdata}\Programs\NovaTV
DefaultGroupName=NovaTV
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
OutputDir=..\dist
OutputBaseFilename=NovaTV-Preview-Setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
UninstallDisplayIcon={app}\novatv.exe

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; Flags: unchecked
Name: "autostart"; Description: "Start NovaTV when this Windows user signs in"; Flags: unchecked

[Files]
Source: "..\target\release\novatv.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\NovaTV"; Filename: "{app}\novatv.exe"
Name: "{autodesktop}\NovaTV"; Filename: "{app}\novatv.exe"; Tasks: desktopicon
Name: "{userstartup}\NovaTV"; Filename: "{app}\novatv.exe"; Tasks: autostart

[Run]
Filename: "{app}\novatv.exe"; Description: "Launch NovaTV"; Flags: nowait postinstall skipifsilent unchecked
