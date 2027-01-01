#ifndef AppVersion
  #define AppVersion "1.0.1"
#endif

[Setup]
AppId={{8D6B8B7C-4F62-4C2B-9A41-9A2D28E5C101}
AppName=openbro
AppVersion={#AppVersion}
AppPublisher=Prathamapra
AppPublisherURL=https://github.com/Prathamapra/openbro
AppSupportURL=https://github.com/Prathamapra/openbro/issues
DefaultDirName={autopf}\openbro
DefaultGroupName=openbro
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
OutputDir=..\..\release-artifacts
OutputBaseFilename=openbro-{#AppVersion}-windows-x64-setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
DisableProgramGroupPage=yes
UninstallDisplayIcon={app}\openbro.exe

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "..\..\openbro-{#AppVersion}-windows-x64-portable\openbro.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\openbro-{#AppVersion}-windows-x64-portable\openbro_core.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\openbro-{#AppVersion}-windows-x64-portable\openbro-logo.png"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\openbro-{#AppVersion}-windows-x64-portable\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\openbro-{#AppVersion}-windows-x64-portable\LICENSE"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\openbro"; Filename: "{app}\openbro.exe"
Name: "{autodesktop}\openbro"; Filename: "{app}\openbro.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\openbro.exe"; Description: "{cm:LaunchProgram,openbro}"; Flags: nowait postinstall skipifsilent
