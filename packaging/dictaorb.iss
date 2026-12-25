; Optional Inno Setup 6 installer script for DictaOrb
; Compile with: iscc /DAppVersion=0.1.0 packaging\dictaorb.iss

#ifndef AppVersion
  #define AppVersion "0.1.0"
#endif

#define AppName "DictaOrb"
#define AppPublisher "Didar-Bahaden"
#define AppURL "https://github.com/Didar-Bahaden/dictaorb"
#define AppExeName "dictaorb.exe"
#define PortableDir "..\dist\dictaorb-v" + AppVersion + "-windows-x64-portable"

[Setup]
AppId={{9A3E5D12-84F1-4B8F-9E2A-4D7E21C6F801}
AppName={#AppName}
AppVersion={#AppVersion}
AppPublisher={#AppPublisher}
AppPublisherURL={#AppURL}
AppSupportURL={#AppURL}/issues
AppUpdatesURL={#AppURL}/releases
; Install under user profile so DictaOrb can write downloaded Whisper models without admin elevation
DefaultDirName={localappdata}\Programs\{#AppName}
PrivilegesRequired=lowest
DefaultGroupName={#AppName}
LicenseFile=..\LICENSE
SetupIconFile=..\assets\icon.ico
UninstallDisplayIcon={app}\{#AppExeName}
OutputDir=..\dist
OutputBaseFilename=DictaOrb-Setup-v{#AppVersion}-x64
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "{#PortableDir}\dictaorb.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#PortableDir}\run.bat"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#PortableDir}\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#PortableDir}\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#PortableDir}\assets\*"; DestDir: "{app}\assets"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "{#PortableDir}\engine\*"; DestDir: "{app}\engine"; Flags: ignoreversion recursesubdirs createallsubdirs

[Dirs]
Name: "{app}\models"

[Icons]
Name: "{group}\{#AppName}"; Filename: "{app}\{#AppExeName}"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#AppExeName}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#AppExeName}"; Description: "Launch {#AppName}"; Flags: nowait postinstall skipifsilent
