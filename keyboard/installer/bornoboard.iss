; BornoBoard Windows Installer Script (Inno Setup 6 — Free & Open Source)
; Build locally or via GitHub Actions (.github/workflows/cargo.yml):
;   ISCC.exe /DAppVersion=0.1.8 /DSourceExe="C:\path\to\bornoboard.exe" /O"dist-release" keyboard\installer\bornoboard.iss

#ifndef AppVersion
  #define AppVersion "0.1.8"
#endif

#ifndef SourceExe
  #define SourceExe "..\target\x86_64-pc-windows-msvc\release\bornoboard.exe"
#endif

#define AppName "BornoBoard"
#define AppBanglaName "বর্ণবোর্ড"
#define AppPublisher "BornoBoard Contributors"
#define AppExeName "bornoboard.exe"

[Setup]
AppId={{7E4D3B6C-9D5F-4A1E-8C2F-4B6F726E6F42}}
AppName={#AppName}
AppVerName={#AppName} v{#AppVersion}
AppVersion={#AppVersion}
AppPublisher={#AppPublisher}
AppComments=Headless floating Bangla touch and mouse keyboard for Windows
DefaultDirName={autopf}\{#AppName}
DefaultGroupName={#AppName}
DisableProgramGroupPage=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
OutputBaseFilename={#AppName}-v{#AppVersion}-Setup
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
CloseApplications=yes
RestartApplications=no
UninstallDisplayIcon={app}\{#AppExeName}
UninstallDisplayName={#AppName} ({#AppBanglaName}) v{#AppVersion}

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"
Name: "startupicon"; Description: "Launch {#AppName} automatically when Windows starts"; GroupDescription: "Startup:"; Flags: unchecked

[Files]
Source: "{#SourceExe}"; DestDir: "{app}"; DestName: "{#AppExeName}"; Flags: ignoreversion
Source: "..\config\themes.json"; DestDir: "{app}\config"; Flags: ignoreversion skipifsourcedoesntexist
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion isreadme skipifsourcedoesntexist
Source: "..\..\theme.MD"; DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist

[Icons]
Name: "{autoprograms}\{#AppName}"; Filename: "{app}\{#AppExeName}"; Comment: "Floating Bangla Touch Keyboard"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#AppExeName}"; Tasks: desktopicon; Comment: "Floating Bangla Touch Keyboard"
Name: "{userstartup}\{#AppName}"; Filename: "{app}\{#AppExeName}"; Tasks: startupicon; Comment: "Start BornoBoard on login"

[Run]
Filename: "{app}\{#AppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(AppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent

[UninstallDelete]
Type: filesandordirs; Name: "{app}\config"
