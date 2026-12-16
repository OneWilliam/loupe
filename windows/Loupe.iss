[Setup]
AppId=OneWilliam.Loupe
AppName=Loupe
AppVersion={#LoupeVersion}
AppPublisher=OneWilliam (unofficial Windows build)
AppPublisherURL=https://github.com/OneWilliam/loupe
AppUpdatesURL=https://github.com/OneWilliam/loupe/releases
DefaultDirName={localappdata}\Programs\Loupe
DefaultGroupName=Loupe
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
OutputDir=..\dist
OutputBaseFilename=Loupe-Setup-x64
UninstallDisplayIcon={app}\Loupe.exe
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
CloseApplications=yes

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "spanish"; MessagesFile: "compiler:Languages\Spanish.isl"

[Files]
Source: "..\dist\Loupe.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\dist\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\dist\WINDOWS.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\dist\SOURCE.txt"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Loupe"; Filename: "{app}\Loupe.exe"

[Run]
Filename: "{app}\Loupe.exe"; Description: "{cm:LaunchProgram,Loupe}"; Flags: nowait postinstall skipifsilent
