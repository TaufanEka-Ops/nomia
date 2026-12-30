; Nomia ERP — Windows 64-bit Pure GUI Wizard Installer (Inno Setup 6)
; Zero PowerShell `irm`, Zero Docker Desktop, Zero manual PostgreSQL installation.
; Bundles:
;   - Nomia Desktop (Tauri v2 WebView2)
;   - Nomia Server (countimo-server.exe + specs/) [Optional: PC Server role]
;   - Stripped Portable PostgreSQL 16 (isolated service on 127.0.0.1:5439) [Optional: PC Server role]

#define MyAppName "Nomia ERP"
#define MyAppVersion "0.1.0"
#define MyAppPublisher "Nomia"
#define MyAppExeName "countimo-desktop.exe"

[Setup]
AppId={{8E5F2A10-4D3B-4B9E-9F6A-2C1B8D4E7A90}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
DefaultDirName={autopf}\Nomia
DefaultGroupName=Nomia ERP
ArchitecturesInstallIn64BitMode=x64compatible
ArchitecturesAllowed=x64compatible
OutputDir=..\..\dist\windows
OutputBaseFilename=Nomia-Setup-{#MyAppVersion}-x64
SetupIconFile=..\..\apps\desktop\src-tauri\icons\icon.ico
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
PrivilegesRequired=admin
UninstallDisplayIcon={app}\desktop\{#MyAppExeName}

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Types]
Name: "full"; Description: "PC Server + Aplikasi Desktop (Kantor / Kasir Utama)"
Name: "client"; Description: "PC Klien Saja (Staf / Kasir Tambahan — Terhubung ke Server LAN)"

[Components]
Name: "desktop"; Description: "Nomia Desktop (Aplikasi Antarmuka)"; Types: full client; Flags: fixed
Name: "server"; Description: "Nomia Server + Database PostgreSQL 16 Terisolasi (Port 5439)"; Types: full
Name: "lanfirewall"; Description: "Buka Akses Jaringan Kantor / LAN (Aturan Windows Firewall Port 8443)"; Types: full

[Files]
Source: "..\..\apps\desktop\src-tauri\target\release\{#MyAppExeName}"; DestDir: "{app}\desktop"; Components: desktop; Flags: ignoreversion
Source: "..\..\target\release\countimo-server.exe"; DestDir: "{app}\server"; Components: server; Flags: ignoreversion
Source: "..\..\specs\*"; DestDir: "{app}\server\specs"; Components: server; Flags: ignoreversion recursesubdirs createallsubdirs
; Place stripped official EDB PostgreSQL 16 Windows x64 binaries under packaging\windows\vendor\pgsql\ before compiling
Source: "vendor\pgsql\*"; DestDir: "{app}\pgsql"; Components: server; Flags: ignoreversion recursesubdirs createallsubdirs skipifsourcedoesntexist

[Icons]
Name: "{group}\Nomia ERP"; Filename: "{app}\desktop\{#MyAppExeName}"
Name: "{autodesktop}\Nomia ERP"; Filename: "{app}\desktop\{#MyAppExeName}"; Tasks: desktopicon
Name: "{group}\Uninstall Nomia ERP"; Filename: "{uninstallexe}"

[Tasks]
Name: "desktopicon"; Description: "Buat pintasan di Desktop"; GroupDescription: "Pintasan:"

[Run]
; Configure isolated PostgreSQL 16 cluster on port 5439 (no conflict with existing PG 5432)
Filename: "{app}\pgsql\bin\initdb.exe"; Parameters: "-D ""{commonappdata}\Nomia\pgdata"" -U nomia --encoding=UTF8 --locale=C -A trust"; Components: server; Flags: runhidden waituntilterminated; Check: NeedsPgInit
Filename: "{app}\pgsql\bin\pg_ctl.exe"; Parameters: "register -N NomiaPostgres -D ""{commonappdata}\Nomia\pgdata"" -o ""-p 5439 -c shared_buffers=64MB -c work_mem=4MB -c max_connections=25"""; Components: server; Flags: runhidden waituntilterminated; Check: IsPgsqlPresent
Filename: "sc.exe"; Parameters: "start NomiaPostgres"; Components: server; Flags: runhidden waituntilterminated; Check: IsPgsqlPresent
Filename: "{app}\pgsql\bin\createdb.exe"; Parameters: "-h 127.0.0.1 -p 5439 -U nomia nomia"; Components: server; Flags: runhidden waituntilterminated; Check: IsPgsqlPresent
; Allow LAN access only when user checks the LAN component in the GUI wizard
Filename: "netsh.exe"; Parameters: "advfirewall firewall add rule name=""Nomia ERP Server (LAN 8443)"" dir=in action=allow protocol=TCP localport=8443 profile=private"; Components: lanfirewall; Flags: runhidden waituntilterminated
; Run database migrations cleanly without black terminal windows
Filename: "cmd.exe"; Parameters: "/c set ""COUNTIMO_CONFIG={commonappdata}\Nomia\nomia.env"" && ""{app}\server\countimo-server.exe"" migrate"; Components: server; Flags: runhidden waituntilterminated; Check: IsPgsqlPresent
; Launch Nomia Desktop after installation
Filename: "{app}\desktop\{#MyAppExeName}"; Description: "Jalankan Nomia ERP sekarang"; Flags: nowait postinstall skipifsilent

[UninstallRun]
Filename: "netsh.exe"; Parameters: "advfirewall firewall delete rule name=""Nomia ERP Server (LAN 8443)"""; Flags: runhidden
Filename: "sc.exe"; Parameters: "stop NomiaPostgres"; Flags: runhidden
Filename: "{app}\pgsql\bin\pg_ctl.exe"; Parameters: "unregister -N NomiaPostgres"; Flags: runhidden; Check: IsPgsqlPresent

[Code]
function IsPgsqlPresent(): Boolean;
begin
  Result := FileExists(ExpandConstant('{app}\pgsql\bin\initdb.exe'));
end;

function NeedsPgInit(): Boolean;
begin
  Result := IsPgsqlPresent() and (not FileExists(ExpandConstant('{commonappdata}\Nomia\pgdata\PG_VERSION')));
end;

procedure CurStepChanged(CurStep: TSetupStep);
var
  EnvFile, BindAddr: String;
begin
  if (CurStep = ssPostInstall) and WizardIsComponentSelected('server') then
  begin
    ForceDirectories(ExpandConstant('{commonappdata}\Nomia\backups'));
    ForceDirectories(ExpandConstant('{commonappdata}\Nomia\logs'));
    if WizardIsComponentSelected('lanfirewall') then
      BindAddr := '0.0.0.0:8443'
    else
      BindAddr := '127.0.0.1:8443';

    EnvFile := ExpandConstant('{commonappdata}\Nomia\nomia.env');
    if not FileExists(EnvFile) then
      SaveStringToFile(
        EnvFile,
        'DATABASE_URL=postgres://nomia@127.0.0.1:5439/nomia' + #13#10 +
        'COUNTIMO_BIND_ADDR=' + BindAddr + #13#10 +
        'COUNTIMO_SPECS_DIR=' + ExpandConstant('{app}\server\specs') + #13#10 +
        'COUNTIMO_BACKUP_DIR=' + ExpandConstant('{commonappdata}\Nomia\backups') + #13#10 +
        'COUNTIMO_SETUP_TOKEN_FILE=' + ExpandConstant('{commonappdata}\Nomia\setup_token.txt') + #13#10 +
        'COUNTIMO_PG_DUMP_BIN=' + ExpandConstant('{app}\pgsql\bin\pg_dump.exe') + #13#10 +
        'COUNTIMO_PG_RESTORE_BIN=' + ExpandConstant('{app}\pgsql\bin\pg_restore.exe') + #13#10 +
        'COUNTIMO_BACKUP_BEFORE_MIGRATION=false' + #13#10,
        False
      );
  end;
end;
