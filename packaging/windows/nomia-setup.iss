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
Name: "lanfirewall"; Description: "Buka Akses Jaringan Kantor / LAN (Port 8443 — pasang di jaringan privat / reverse proxy TLS)"; Types: custom

[Files]
Source: "..\..\apps\desktop\src-tauri\target\release\{#MyAppExeName}"; DestDir: "{app}\desktop"; Components: desktop; Flags: ignoreversion
Source: "..\..\target\release\countimo-server.exe"; DestDir: "{app}\server"; Components: server; Flags: ignoreversion
Source: "CountimoService.exe"; DestDir: "{app}\server"; Components: server; Flags: ignoreversion
Source: "..\..\dist\specs.bundle.gz"; DestDir: "{app}\server"; Components: server; Flags: ignoreversion
Source: "..\..\dist\specs.bundle.gz.sha256"; DestDir: "{app}\server"; Components: server; Flags: ignoreversion
Source: "..\..\dist\specs.bundle.gz.sig"; DestDir: "{app}\server"; Components: server; Flags: ignoreversion skipifsourcedoesntexist
; Place stripped official EDB PostgreSQL 16 Windows x64 binaries under packaging\windows\vendor\pgsql\ before compiling
Source: "vendor\pgsql\*"; DestDir: "{app}\pgsql"; Components: server; Flags: ignoreversion recursesubdirs createallsubdirs skipifsourcedoesntexist

[Icons]
Name: "{group}\Nomia ERP"; Filename: "{app}\desktop\{#MyAppExeName}"
Name: "{group}\Kode Aktivasi Server"; Filename: "{commonappdata}\Nomia\setup\setup_token.txt"; Components: server
Name: "{autodesktop}\Nomia ERP"; Filename: "{app}\desktop\{#MyAppExeName}"; Tasks: desktopicon
Name: "{group}\Uninstall Nomia ERP"; Filename: "{uninstallexe}"

[Tasks]
Name: "desktopicon"; Description: "Buat pintasan di Desktop"; GroupDescription: "Pintasan:"

[Run]
; Configure isolated PostgreSQL 16 cluster on port 5439 with SCRAM-SHA-256 auth (no passwordless trust)
Filename: "{app}\pgsql\bin\initdb.exe"; Parameters: "-D ""{commonappdata}\Nomia\pgdata"" -U nomia --encoding=UTF8 --locale=C --auth-local=scram-sha-256 --auth-host=scram-sha-256 --pwfile=""{commonappdata}\Nomia\.pginit.pw"""; Components: server; Flags: runhidden waituntilterminated; Check: NeedsPgInit
Filename: "cmd.exe"; Parameters: "/c if exist ""{commonappdata}\Nomia\.pginit.pw"" del /f /q ""{commonappdata}\Nomia\.pginit.pw"""; Components: server; Flags: runhidden waituntilterminated; Check: IsPgsqlPresent
Filename: "icacls.exe"; Parameters: """{commonappdata}\Nomia\pgdata"" /inheritance:r /grant:r ""SYSTEM:F"" ""Administrators:F"" /T"; Components: server; Flags: runhidden waituntilterminated; Check: IsPgsqlPresent
Filename: "{app}\pgsql\bin\pg_ctl.exe"; Parameters: "register -N NomiaPostgres -D ""{commonappdata}\Nomia\pgdata"" -o ""-p 5439 -c shared_buffers=64MB -c work_mem=4MB -c max_connections=25"""; Components: server; Flags: runhidden waituntilterminated; Check: IsPgsqlPresent
Filename: "sc.exe"; Parameters: "start NomiaPostgres"; Components: server; Flags: runhidden waituntilterminated; Check: IsPgsqlPresent
Filename: "cmd.exe"; Parameters: "/c set ""PGPASSFILE={commonappdata}\Nomia\.pgpass"" && ""{app}\pgsql\bin\createdb.exe"" -h 127.0.0.1 -p 5439 -U nomia nomia"; Components: server; Flags: runhidden waituntilterminated; Check: IsPgsqlPresent
Filename: "cmd.exe"; Parameters: "/c if exist ""{commonappdata}\Nomia\.pgpass"" del /f /q ""{commonappdata}\Nomia\.pgpass"""; Components: server; Flags: runhidden waituntilterminated; Check: IsPgsqlPresent
; Allow LAN access only when user checks the LAN component in the GUI wizard
Filename: "netsh.exe"; Parameters: "advfirewall firewall add rule name=""Nomia ERP Server (LAN 8443)"" dir=in action=allow protocol=TCP localport=8443 profile=private"; Components: lanfirewall; Flags: runhidden waituntilterminated
; Run database migrations cleanly without black terminal windows
Filename: "cmd.exe"; Parameters: "/c set ""COUNTIMO_CONFIG={commonappdata}\Nomia\nomia.env"" && ""{app}\server\countimo-server.exe"" migrate"; Components: server; Flags: runhidden waituntilterminated; Check: IsPgsqlPresent
; Register NomiaServer service using native SCM wrapper (CountimoService.exe) under virtual least-privilege account
Filename: "sc.exe"; Parameters: "stop NomiaServer"; Components: server; Flags: runhidden waituntilterminated
Filename: "sc.exe"; Parameters: "delete NomiaServer"; Components: server; Flags: runhidden waituntilterminated
Filename: "sc.exe"; Parameters: "create NomiaServer binPath= ""\""{app}\server\CountimoService.exe\"" --config \""{commonappdata}\Nomia\nomia.env\"""" start= auto obj= ""NT SERVICE\NomiaServer"""; Components: server; Flags: runhidden waituntilterminated
Filename: "sc.exe"; Parameters: "sidtype NomiaServer unrestricted"; Components: server; Flags: runhidden waituntilterminated
Filename: "icacls.exe"; Parameters: """{commonappdata}\Nomia\nomia.env"" /grant ""NT SERVICE\NomiaServer:R"""; Components: server; Flags: runhidden waituntilterminated
Filename: "icacls.exe"; Parameters: """{commonappdata}\Nomia\backups"" /grant ""NT SERVICE\NomiaServer:(OI)(CI)(M)"""; Components: server; Flags: runhidden waituntilterminated
Filename: "icacls.exe"; Parameters: """{commonappdata}\Nomia\logs"" /grant ""NT SERVICE\NomiaServer:(OI)(CI)(M)"""; Components: server; Flags: runhidden waituntilterminated
Filename: "icacls.exe"; Parameters: """{commonappdata}\Nomia\setup"" /grant ""NT SERVICE\NomiaServer:(OI)(CI)(M)"""; Components: server; Flags: runhidden waituntilterminated
Filename: "sc.exe"; Parameters: "start NomiaServer"; Components: server; Flags: runhidden waituntilterminated
; Launch Nomia Desktop after installation
Filename: "{app}\desktop\{#MyAppExeName}"; Description: "Jalankan Nomia ERP sekarang"; Flags: nowait postinstall skipifsilent

[UninstallRun]
Filename: "sc.exe"; Parameters: "stop NomiaServer"; Flags: runhidden waituntilterminated
Filename: "sc.exe"; Parameters: "delete NomiaServer"; Flags: runhidden waituntilterminated
Filename: "netsh.exe"; Parameters: "advfirewall firewall delete rule name=""Nomia ERP Server (LAN 8443)"""; Flags: runhidden
Filename: "sc.exe"; Parameters: "stop NomiaPostgres"; Flags: runhidden waituntilterminated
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

procedure GenerateRandomHexFile(const TargetFile: String; const ByteLen: Integer);
var
  ResultCode: Integer;
  PsCmd: String;
begin
  PsCmd := '-NoProfile -NonInteractive -Command "$b = New-Object byte[] ' + IntToStr(ByteLen) +
    '; [System.Security.Cryptography.RandomNumberGenerator]::Create().GetBytes($b)' +
    '; [IO.File]::WriteAllText(''' + TargetFile + ''', (-join ($b | ForEach-Object { $_.ToString(''x2'') })))"';
  Exec('powershell.exe', PsCmd, '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
end;

function ReadTrimmedFile(const Path: String): String;
var
  Content: AnsiString;
begin
  Result := '';
  if LoadStringFromFile(Path, Content) then
    Result := Trim(String(Content));
end;

procedure LockFileAcl(const Path: String);
var
  ResultCode: Integer;
begin
  Exec('icacls.exe', '"' + Path + '" /inheritance:r /grant:r "SYSTEM:F" "Administrators:F"', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
end;

procedure CurStepChanged(CurStep: TSetupStep);
var
  EnvFile, BindAddr, BehindTls, KeyFile, MasterKeyFile, PgPassFile, PwFile: String;
  DbPass, SigningKey, MasterKey: String;
begin
  if (CurStep = ssInstall) and WizardIsComponentSelected('server') then
  begin
    ForceDirectories(ExpandConstant('{commonappdata}\Nomia'));
    ForceDirectories(ExpandConstant('{commonappdata}\Nomia\backups'));
    ForceDirectories(ExpandConstant('{commonappdata}\Nomia\logs'));
    ForceDirectories(ExpandConstant('{commonappdata}\Nomia\setup'));
    LockFileAcl(ExpandConstant('{commonappdata}\Nomia\backups'));
    LockFileAcl(ExpandConstant('{commonappdata}\Nomia\logs'));
    LockFileAcl(ExpandConstant('{commonappdata}\Nomia\setup'));

    PwFile := ExpandConstant('{commonappdata}\Nomia\.pginit.pw');
    PgPassFile := ExpandConstant('{commonappdata}\Nomia\.pgpass');
    GenerateRandomHexFile(PwFile, 24);
    LockFileAcl(PwFile);
    DbPass := ReadTrimmedFile(PwFile);
    if DbPass <> '' then
    begin
      SaveStringToFile(PgPassFile, '127.0.0.1:5439:*:nomia:' + DbPass + #13#10, False);
      LockFileAcl(PgPassFile);
    end;

    // Write nomia.env here WITHOUT deleting .pginit.pw; [Run] deletes .pginit.pw AFTER initdb.exe succeeds.
    if WizardIsComponentSelected('lanfirewall') then
    begin
      BindAddr := '0.0.0.0:8443';
      // Enabled only when user explicitly checks the LAN component in the GUI wizard.
      // Pair with a TLS reverse proxy / Cloudflared / Tailscale for untrusted networks.
      BehindTls := 'true';
    end
    else
    begin
      BindAddr := '127.0.0.1:8443';
      BehindTls := 'false';
    end;

    EnvFile := ExpandConstant('{commonappdata}\Nomia\nomia.env');
    if not FileExists(EnvFile) then
    begin
      KeyFile := ExpandConstant('{commonappdata}\Nomia\.signing.hex');
      MasterKeyFile := ExpandConstant('{commonappdata}\Nomia\.master.hex');
      GenerateRandomHexFile(KeyFile, 32);
      GenerateRandomHexFile(MasterKeyFile, 32);
      SigningKey := ReadTrimmedFile(KeyFile);
      MasterKey := ReadTrimmedFile(MasterKeyFile);
      DeleteFile(KeyFile);
      DeleteFile(MasterKeyFile);

      SaveStringToFile(
        EnvFile,
        'DATABASE_URL=postgres://nomia:' + DbPass + '@127.0.0.1:5439/nomia' + #13#10 +
        'COUNTIMO_BIND=' + BindAddr + #13#10 +
        'COUNTIMO_BEHIND_TLS_PROXY=' + BehindTls + #13#10 +
        'COUNTIMO_SPECS_DIR=' + ExpandConstant('{app}\server\specs.bundle.gz') + #13#10 +
        'COUNTIMO_BACKUP_DIR=' + ExpandConstant('{commonappdata}\Nomia\backups') + #13#10 +
        'COUNTIMO_SETUP_TOKEN_FILE=' + ExpandConstant('{commonappdata}\Nomia\setup\setup_token.txt') + #13#10 +
        'COUNTIMO_SERVER_SIGNING_KEY_HEX=' + SigningKey + #13#10 +
        'COUNTIMO_MASTER_KEY_HEX=' + MasterKey + #13#10 +
        'COUNTIMO_PG_DUMP_BIN=' + ExpandConstant('{app}\pgsql\bin\pg_dump.exe') + #13#10 +
        'COUNTIMO_PG_RESTORE_BIN=' + ExpandConstant('{app}\pgsql\bin\pg_restore.exe') + #13#10 +
        'COUNTIMO_BACKUP_BEFORE_MIGRATION=true' + #13#10,
        False
      );
      LockFileAcl(EnvFile);
    end;
  end;
end;
