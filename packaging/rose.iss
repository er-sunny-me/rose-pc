; Rose AI — Native Windows Installer (Inno Setup 6)
; Bundles: Rose.exe (Pure Rust UI) + Portable Python 3.11 + Backend + Wake Word Models + Skills + Chrome Extension
; Per-user install (NO admin required). User data stays safe in Desktop\Rose_AI_Workspace across updates.

#define MyAppName "Rose AI"
#define MyAppVersion "1.0.0"
#define MyAppPublisher "Rose PC Agent"
#define MyAppURL "https://github.com/er-sunny-me/rose-pc"
#define MyAppExeName "Rose.exe"
#define StagingDir "staging"

[Setup]
AppId={{8F5E3A21-6B4C-4D9E-9A7B-1C2D3E4F5A6B}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppURL}
AppUpdatesURL={#MyAppURL}/releases
DefaultDirName={localappdata}\Programs\Rose
DefaultGroupName={#MyAppName}
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
OutputDir=output
OutputBaseFilename=RoseSetup
SetupIconFile=..\rust-app\icons\rose.ico
UninstallDisplayIcon={app}\{#MyAppExeName}
Compression=lzma2/normal
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
CloseApplications=yes
RestartApplications=no

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"
Name: "startup"; Description: "Start Rose AI automatically when Windows starts"; GroupDescription: "Startup:"; Flags: unchecked

[Files]
Source: "{#StagingDir}\Rose.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StagingDir}\*.dll"; DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist
Source: "{#StagingDir}\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StagingDir}\NOTICE.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StagingDir}\backend\*"; DestDir: "{app}\backend"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "{#StagingDir}\chrome-extension\*"; DestDir: "{app}\chrome-extension"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{autoprograms}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\{#MyAppExeName}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\{#MyAppExeName}"; Tasks: desktopicon
Name: "{userstartup}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\{#MyAppExeName}"; Tasks: startup

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(MyAppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent

[UninstallDelete]
Type: filesandordirs; Name: "{app}\backend\src"
Type: filesandordirs; Name: "{app}\backend\python"
Type: files; Name: "{localappdata}\Rose\backend_stderr.log"

[Code]
procedure CurStepChanged(CurStep: TSetupStep);
var
  ResultCode: Integer;
begin
  if CurStep = ssInstall then
  begin
    // Stop any running Rose.exe before overwriting files
    Exec('taskkill.exe', '/F /IM Rose.exe', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
  end;
end;
