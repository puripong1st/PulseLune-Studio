#define AppVersion "1.0.0-rc.2"
#define Stage "..\dist\stage"

[Setup]
AppId={{9E7BB849-3D09-40F9-99D4-AD6BD7862B78}
AppName=PulseLune Studio
AppVersion={#AppVersion}
AppPublisher=PulseLune Studio
DefaultDirName={autopf}\PulseLune Studio
DefaultGroupName=PulseLune Studio
DisableProgramGroupPage=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
PrivilegesRequired=admin
SetupIconFile=..\assets\pulselune.ico
OutputDir=..\dist
OutputBaseFilename=PulseLune-Studio-{#AppVersion}-Setup
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
UninstallDisplayIcon={app}\pulselune.ico
CloseApplications=yes
RestartApplications=no

[Types]
Name: "gaming"; Description: "Gaming PC"
Name: "streaming"; Description: "Streaming PC with OBS Studio"
Name: "both"; Description: "Both roles / local testing"
Name: "custom"; Description: "Custom"; Flags: iscustom

[Components]
Name: "gaming"; Description: "PulseLune Sender for Gaming PC"; Types: both gaming custom
Name: "streaming"; Description: "PulseLune receivers for OBS Studio"; Types: both streaming custom

[Files]
Source: "..\assets\pulselune.ico"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\HANDOFF.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\GLOSSARY.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE-PulseLink.txt"; DestDir: "{app}\licenses"; Flags: ignoreversion
Source: "..\LICENSE-Moonlight.txt"; DestDir: "{app}\licenses"; Flags: ignoreversion
Source: "..\assets\LICENSE-Sarabun.txt"; DestDir: "{app}\licenses"; Flags: ignoreversion
Source: "{#Stage}\THIRD-PARTY-NOTICES.txt"; DestDir: "{app}\licenses"; Flags: ignoreversion
Source: "..\docs\pulselune-deck.md"; DestDir: "{app}\docs"; Flags: ignoreversion
Source: "..\docs\audio-and-capture.md"; DestDir: "{app}\docs"; Flags: ignoreversion
Source: "{#Stage}\sender\PulseLune-Sender.exe"; DestDir: "{app}"; Components: gaming; Flags: ignoreversion
Source: "{#Stage}\obs\pulselune-obs.dll"; DestDir: "{commonappdata}\obs-studio\plugins\pulselune-obs"; Components: streaming; Flags: ignoreversion

[InstallDelete]
Type: files; Name: "{commonappdata}\obs-studio\plugins\pulselune-obs\bin\64bit\pulselune-obs.dll"
Type: dirifempty; Name: "{commonappdata}\obs-studio\plugins\pulselune-obs\bin\64bit"
Type: dirifempty; Name: "{commonappdata}\obs-studio\plugins\pulselune-obs\bin"

[Icons]
Name: "{group}\PulseLune Quick Start"; Filename: "{app}\README.md"
Name: "{group}\PulseLune Sender"; Filename: "{app}\PulseLune-Sender.exe"; Components: gaming; IconFilename: "{app}\pulselune.ico"
Name: "{group}\Uninstall PulseLune Studio"; Filename: "{uninstallexe}"

[Registry]
Root: HKLM64; Subkey: "Software\PulseLune Studio"; ValueType: dword; ValueName: "ReceiversV3"; ValueData: 1; Components: streaming; Flags: uninsdeletevalue uninsdeletekeyifempty

[Run]
Filename: "{app}\PulseLune-Sender.exe"; Description: "Launch PulseLune Sender"; Components: gaming; Flags: nowait postinstall skipifsilent

[Code]
function OwnsLegacyModule: Boolean;
var
  Installed: Cardinal;
begin
  Installed := 0;
  RegQueryDWordValue(HKLM64, 'Software\PulseLune Studio', 'StreamingInstalled', Installed);
  Result := FileExists(ExpandConstant('{commonappdata}\obs-studio\plugins\pulselink-obs\bin\64bit\pulselink-obs.dll')) and (Installed = 1) and RegKeyExists(HKLM64, 'Software\Microsoft\Windows\CurrentVersion\Uninstall\{9E7BB849-3D09-40F9-99D4-AD6BD7862B78}_is1');
end;

