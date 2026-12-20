#ifndef AppVersion
  #error AppVersion must be supplied
#endif

[Setup]
AppId=StudyBloom.Desktop
AppName=Study Bloom
AppVersion={#AppVersion}
DefaultDirName={localappdata}\Programs\Study Bloom
DefaultGroupName=Study Bloom
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=..\dist
OutputBaseFilename=Study-Bloom-Windows-x64-Setup
SetupIconFile=..\assets\study-bloom.ico
UninstallDisplayIcon={app}\study-bloom.ico
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
CloseApplications=yes

[Files]
Source: "..\target\x86_64-pc-windows-msvc\release\study-bloom.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\assets\study-bloom.ico"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\Study Bloom"; Filename: "{app}\study-bloom.exe"; IconFilename: "{app}\study-bloom.ico"
Name: "{autodesktop}\Study Bloom"; Filename: "{app}\study-bloom.exe"; IconFilename: "{app}\study-bloom.ico"; Tasks: desktopicon

[Tasks]
Name: "desktopicon"; Description: "Vytvoriť odkaz na pracovnej ploche"; GroupDescription: "Odkazy:"

[Run]
Filename: "{app}\study-bloom.exe"; Description: "Spustiť Study Bloom"; Flags: nowait postinstall skipifsilent
