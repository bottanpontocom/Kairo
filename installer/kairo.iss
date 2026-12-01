#ifndef AppVersion
  #define AppVersion "0.1.0"
#endif

[Setup]
AppName=Kairo
AppVersion={#AppVersion}
DefaultDirName={autopf}\Kairo
DefaultGroupName=Kairo
OutputDir=Output
OutputBaseFilename=Kairo-Setup-{#AppVersion}
Compression=lzma
SolidCompression=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
PrivilegesRequired=lowest

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "..\target\release\kairo.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\Kairo"; Filename: "{app}\kairo.exe"
Name: "{autodesktop}\Kairo"; Filename: "{app}\kairo.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\kairo.exe"; Description: "{cm:LaunchProgram,Kairo}"; Flags: nowait postinstall skipifsilent