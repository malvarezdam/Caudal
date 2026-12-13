; Instalador de Caudal para Windows (Inno Setup 6).
; Uso, desde la raiz del repositorio, despues de `cargo build --release -p caudal-native --bin caudal`:
;   ISCC.exe /DAppVersion=0.9.0 packaging\caudal.iss
; El instalador queda en target\installer\.

#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif

[Setup]
; AppId identifica la app para actualizar y desinstalar: no cambiarlo nunca.
AppId={{B0156677-566F-45D0-AA22-452E7A5D75FF}
AppName=Caudal
AppVersion={#AppVersion}
AppVerName=Caudal {#AppVersion}
AppPublisher=Caudal
DefaultDirName={autopf}\Caudal
DefaultGroupName=Caudal
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=..\target\installer
OutputBaseFilename=Caudal-{#AppVersion}-windows-x64
SetupIconFile=..\apps\native\assets\icon.ico
UninstallDisplayIcon={app}\caudal.exe
Compression=lzma2
SolidCompression=yes
WizardStyle=modern

[Languages]
Name: "spanish"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "..\target\release\caudal.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Caudal"; Filename: "{app}\caudal.exe"
Name: "{autodesktop}\Caudal"; Filename: "{app}\caudal.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\caudal.exe"; Description: "{cm:LaunchProgram,Caudal}"; Flags: nowait postinstall skipifsilent
