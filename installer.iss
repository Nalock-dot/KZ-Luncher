; KZ-Luncher v2.3 — Inno Setup Windows Installer Script
; Compile with Inno Setup 6 (https://jrsoftware.org/isinfo.php): iscc installer.iss

#define MyAppName "KZ-Luncher"
#define MyAppVersion "2.3.10"
#define MyAppPublisher "K4ZOKU"
#define MyAppURL "https://k4zoku.com/"
#define MyAppExeName "KZ-Luncher.exe"

[Setup]
AppId={{9737E4EC-8701-4E43-A106-F8601B39ABD9}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL=https://discord.com/invite/K4ZOKU
DefaultDirName={localappdata}\Programs\{#MyAppName}
DefaultGroupName={#MyAppName}
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
OutputDir=dist
OutputBaseFilename=KZ-Luncher-Setup-v{#MyAppVersion}
SetupIconFile=frontend\assets\icon.ico
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
ChangesAssociations=yes

[Languages]
Name: "french"; MessagesFile: "compiler:Languages\French.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "Créer un raccourci sur le Bureau"; GroupDescription: "Raccourcis :"
Name: "mrpackassoc"; Description: "Associer les fichiers .mrpack (Modpacks Modrinth) à KZ-Luncher"; GroupDescription: "Intégration Windows :"

[Files]
Source: "rust-launcher\target\release\KZ-Luncher.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "rust-launcher\target\release\WebView2Loader.dll"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Registry]
Root: HKA; Subkey: "Software\Classes\.mrpack"; ValueType: string; ValueName: ""; ValueData: "KZLuncher.Mrpack"; Flags: uninsdeletevalue; Tasks: mrpackassoc
Root: HKA; Subkey: "Software\Classes\KZLuncher.Mrpack"; ValueType: string; ValueName: ""; ValueData: "Modpack Minecraft KZ-Luncher"; Flags: uninsdeletekey; Tasks: mrpackassoc
Root: HKA; Subkey: "Software\Classes\KZLuncher.Mrpack\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\{#MyAppExeName},0"; Tasks: mrpackassoc
Root: HKA; Subkey: "Software\Classes\KZLuncher.Mrpack\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: mrpackassoc

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "Lancer {#MyAppName}"; Flags: nowait postinstall skipifsilent
