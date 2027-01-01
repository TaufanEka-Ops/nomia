# Wizard setup Nomia Server untuk Windows.
# Dipanggil otomatis oleh installer NSIS setelah berkas disalin, atau manual:
#   powershell -ExecutionPolicy Bypass -File setup-wizard.ps1 -InstallDir "C:\Program Files\Countimo Server"
param(
    [string]$InstallDir = $PSScriptRoot,
    [string]$ConfigPath = "",
    [string]$DataDir = "",
    [switch]$SkipServiceStart
)

$ErrorActionPreference = "Stop"
$ServiceName = "CountimoServer"

function Assert-Admin {
    $identity = [Security.Principal.WindowsIdentity]::GetCurrent()
    $principal = New-Object Security.Principal.WindowsPrincipal($identity)
    if (-not $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
        throw "Jalankan wizard ini sebagai Administrator."
    }
}

function Read-Secret([string]$Prompt) {
    $secure = Read-Host $Prompt -AsSecureString
    $ptr = [Runtime.InteropServices.Marshal]::SecureStringToBSTR($secure)
    try {
        return [Runtime.InteropServices.Marshal]::PtrToStringAuto($ptr)
    } finally {
        [Runtime.InteropServices.Marshal]::ZeroFreeBSTR($ptr)
    }
}

function Get-EnvValue([string]$Path, [string]$Key) {
    if (-not (Test-Path $Path)) { return $null }
    foreach ($line in Get-Content -Path $Path) {
        if ($line -match "^\s*$([regex]::Escape($Key))=(.*)$") {
            return $Matches[1].Trim()
        }
    }
    return $null
}

function Set-EnvValue([string]$Path, [string]$Key, [string]$Value) {
    $lines = @()
    if (Test-Path $Path) { $lines = @(Get-Content -Path $Path) }
    $found = $false
    $out = New-Object System.Collections.Generic.List[string]
    foreach ($line in $lines) {
        if ($line -match "^\s*#?\s*$([regex]::Escape($Key))=") {
            if (-not $found) {
                $out.Add("$Key=$Value")
                $found = $true
            }
        } else {
            $out.Add($line)
        }
    }
    if (-not $found) { $out.Add("$Key=$Value") }
    Set-Content -Path $Path -Value $out -Encoding ascii
}

function New-RandomHex([int]$Bytes = 24) {
    $buffer = New-Object byte[] $Bytes
    $rng = [System.Security.Cryptography.RandomNumberGenerator]::Create()
    try {
        $rng.GetBytes($buffer)
    } finally {
        $rng.Dispose()
    }
    return -join ($buffer | ForEach-Object { $_.ToString("x2") })
}

function Find-Psql {
    $cmd = Get-Command psql.exe -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }
    foreach ($root in @($env:ProgramFiles, ${env:ProgramFiles(x86)})) {
        if (-not $root) { continue }
        $pgRoot = Join-Path $root "PostgreSQL"
        if (Test-Path $pgRoot) {
            $candidates = Get-ChildItem $pgRoot -Directory | Sort-Object Name -Descending
            foreach ($dir in $candidates) {
                $path = Join-Path $dir.FullName "bin\psql.exe"
                if (Test-Path $path) { return $path }
            }
        }
    }
    return $null
}

function Invoke-Psql([string]$Psql, [string]$User, [string]$Password, [string]$Database, [string]$Sql) {
    $oldPassword = $env:PGPASSWORD
    $oldPreference = $ErrorActionPreference
    try {
        $env:PGPASSWORD = $Password
        $ErrorActionPreference = "Continue"
        $out = & $Psql -h 127.0.0.1 -p 5432 -U $User -d $Database -v ON_ERROR_STOP=1 -tAc $Sql 2>&1
        if ($LASTEXITCODE -ne 0) {
            throw "psql gagal: $out"
        }
        return ($out | Out-String).Trim()
    } finally {
        $ErrorActionPreference = $oldPreference
        if ($null -eq $oldPassword) {
            Remove-Item Env:PGPASSWORD -ErrorAction SilentlyContinue
        } else {
            $env:PGPASSWORD = $oldPassword
        }
    }
}

function Provision-Database([string]$ConfigPath) {
    $current = Get-EnvValue $ConfigPath "DATABASE_URL"
    if ($current -and $current -notmatch "ganti_password_anda") {
        Write-Host "Konfigurasi database sudah ada."
        $answer = Read-Host "Gunakan konfigurasi database yang ada? (Y/n)"
        if ($answer -notmatch "^[nN]") { return $true }
    }

    $psql = Find-Psql
    if (-not $psql) {
        Write-Host "PostgreSQL lokal tidak terdeteksi (psql.exe tidak ditemukan)."
        Write-Host "Pasang PostgreSQL 16 dari https://www.postgresql.org/download/windows/ lalu jalankan ulang wizard ini."
        $manual = Read-Host "Atau tempel DATABASE_URL manual (kosongkan untuk lewati)"
        if ($manual) {
            Set-EnvValue $ConfigPath "DATABASE_URL" $manual
            return $true
        }
        return $false
    }

    Write-Host "PostgreSQL terdeteksi: $psql"
    $pgUser = Read-Host "Username superuser PostgreSQL (default postgres)"
    if (-not $pgUser) { $pgUser = "postgres" }
    $pgPass = Read-Secret "Password superuser PostgreSQL"

    try {
        Invoke-Psql $psql $pgUser $pgPass "postgres" "SELECT 1" | Out-Null
    } catch {
        Write-Host "Koneksi ke PostgreSQL gagal: $_"
        Write-Host "Pastikan service PostgreSQL berjalan di 127.0.0.1:5432 dan password benar."
        return $false
    }

    $roleExists = Invoke-Psql $psql $pgUser $pgPass "postgres" "SELECT 1 FROM pg_roles WHERE rolname = 'countimo'"
    if ($roleExists -ne "1") {
        $dbPass = New-RandomHex 24
        Invoke-Psql $psql $pgUser $pgPass "postgres" "CREATE ROLE countimo LOGIN PASSWORD '$dbPass'" | Out-Null
        Write-Host "Role PostgreSQL 'countimo' dibuat dengan password acak."
    } else {
        $dbPass = Read-Secret "Role 'countimo' sudah ada. Masukkan password role tersebut"
        if (-not $dbPass) {
            Write-Host "Password role countimo kosong; isi DATABASE_URL manual di $ConfigPath."
            return $false
        }
    }

    $dbExists = Invoke-Psql $psql $pgUser $pgPass "postgres" "SELECT 1 FROM pg_database WHERE datname = 'countimo_dev'"
    if ($dbExists -ne "1") {
        Invoke-Psql $psql $pgUser $pgPass "postgres" "CREATE DATABASE countimo_dev OWNER countimo" | Out-Null
        Write-Host "Database 'countimo_dev' dibuat."
    }

    Set-EnvValue $ConfigPath "DATABASE_URL" "postgres://countimo:$dbPass@127.0.0.1:5432/countimo_dev"
    & icacls.exe $ConfigPath /inheritance:r /grant:r "SYSTEM:F" "Administrators:F" | Out-Null
    return $true
}

function Configure-Network([string]$ConfigPath, [string]$DataDir) {
    Write-Host ""
    Write-Host "Pilih mode akses Nomia Server:"
    Write-Host "  1. Lokal saja (127.0.0.1:8443) - disarankan"
    Write-Host "  2. LAN kantor (0.0.0.0:8443)"
    Write-Host "  3. Tunnel Online cloudflared"
    Write-Host "  4. Tunnel Online Tailscale"
    $choice = Read-Host "Pilihan [1-4] (default 1)"
    switch ($choice) {
        "2" {
            Set-EnvValue $ConfigPath "COUNTIMO_BIND" "0.0.0.0:8443"
            Set-EnvValue $ConfigPath "COUNTIMO_BEHIND_TLS_PROXY" "true"
            Write-Host "PERINGATAN: Gunakan mode LAN hanya pada jaringan privat atau di belakang reverse proxy TLS."
            Write-Host "Buka firewall privat untuk LAN:"
            Write-Host "  New-NetFirewallRule -DisplayName 'Nomia Server (LAN)' -Direction Inbound -Protocol TCP -LocalPort 8443 -Action Allow -Profile Private"
        }
        "3" {
            $hostname = Read-Host "Nama host publik cloudflared (mis. erp.toko.id)"
            if (-not $hostname) { throw "Hostname wajib diisi untuk mode cloudflared." }
            Set-EnvValue $ConfigPath "COUNTIMO_BIND" "127.0.0.1:8443"
            $yaml = "tunnel: countimo-umkm`ningress:`n  - hostname: $hostname`n    service: http://127.0.0.1:8443`n  - service: http_status:404`n"
            $cfg = Join-Path $DataDir "cloudflared-countimo.yml"
            Set-Content -Path $cfg -Value $yaml -Encoding ascii
            $cf = Get-Command cloudflared.exe -ErrorAction SilentlyContinue
            if ($cf) {
                Write-Host "cloudflared terdeteksi: $($cf.Source)"
                Write-Host "Jalankan: cloudflared tunnel --config `"$cfg`" run"
            } else {
                Write-Host "cloudflared belum terpasang. Pasang dari https://developers.cloudflare.com/cloudflare-one/connections/connect-networks/downloads/"
                Write-Host "Konfigurasi tersimpan di: $cfg"
            }
        }
        "4" {
            $hostname = Read-Host "Nama host Tailscale (kosongkan untuk countimo-server.tailnet.ts.net)"
            if (-not $hostname) { $hostname = "countimo-server.tailnet.ts.net" }
            Set-EnvValue $ConfigPath "COUNTIMO_BIND" "127.0.0.1:8443"
            $txt = "tailscale serve --bg https / http://127.0.0.1:8443`n# URL Klien Desktop: https://$hostname"
            $cfg = Join-Path $DataDir "tailscale-command.txt"
            Set-Content -Path $cfg -Value $txt -Encoding ascii
            $ts = Get-Command tailscale.exe -ErrorAction SilentlyContinue
            if ($ts) {
                Write-Host "Jalankan: tailscale serve --bg https / http://127.0.0.1:8443"
            } else {
                Write-Host "Tailscale belum terpasang. Pasang dari https://tailscale.com/download/windows"
                Write-Host "Perintah tersimpan di: $cfg"
            }
        }
        default {
            Set-EnvValue $ConfigPath "COUNTIMO_BIND" "127.0.0.1:8443"
        }
    }
}

function Build-ServiceWrapper([string]$InstallDir) {
    $src = Join-Path $InstallDir "CountimoService.cs"
    $exe = Join-Path $InstallDir "CountimoService.exe"
    if (-not (Test-Path $src)) { throw "Berkas CountimoService.cs tidak ditemukan di $src" }
    $cscCandidates = @(
        (Join-Path $env:WINDIR "Microsoft.NET\Framework64\v4.0.30319\csc.exe"),
        (Join-Path $env:WINDIR "Microsoft.NET\Framework\v4.0.30319\csc.exe")
    )
    $csc = $cscCandidates | Where-Object { Test-Path $_ } | Select-Object -First 1
    if (-not $csc) { throw "csc.exe .NET Framework 4 tidak ditemukan untuk membangun Windows Service." }
    & $csc /nologo /target:exe /out:$exe /r:System.ServiceProcess.dll $src
    if ($LASTEXITCODE -ne 0 -or -not (Test-Path $exe)) {
        throw "Gagal membangun CountimoService.exe"
    }
}

function Install-Service([string]$InstallDir, [string]$ConfigPath, [string]$DataDir) {
    Build-ServiceWrapper $InstallDir
    $serviceExe = Join-Path $InstallDir "CountimoService.exe"
    $existing = Get-Service -Name $ServiceName -ErrorAction SilentlyContinue
    if ($existing) {
        if ($existing.Status -ne "Stopped") {
            Stop-Service -Name $ServiceName -Force -ErrorAction SilentlyContinue
            Start-Sleep -Seconds 2
        }
        & sc.exe delete $ServiceName | Out-Null
        Start-Sleep -Seconds 1
    }
    New-Service -Name $ServiceName -BinaryPathName "`"$serviceExe`" --config `"$ConfigPath`"" -DisplayName "Nomia Server (ERP Software for Your Business)" -StartupType Automatic | Out-Null
    & sc.exe sidtype $ServiceName unrestricted | Out-Null
    & sc.exe config $ServiceName obj= "NT SERVICE\$ServiceName" | Out-Null
    & icacls.exe $ConfigPath /grant "NT SERVICE\${ServiceName}:R" | Out-Null
    & icacls.exe (Join-Path $DataDir "backups") /grant "NT SERVICE\${ServiceName}:(OI)(CI)(M)" | Out-Null
    & icacls.exe (Join-Path $DataDir "logs") /grant "NT SERVICE\${ServiceName}:(OI)(CI)(M)" | Out-Null
    & icacls.exe (Join-Path $DataDir "setup") /grant "NT SERVICE\${ServiceName}:(OI)(CI)(M)" | Out-Null
    & sc.exe description $ServiceName "Server self-hosted Nomia — ERP Software for Your Business (Axum + PostgreSQL 16)." | Out-Null
    & sc.exe failure $ServiceName reset= 86400 actions= restart/5000/restart/5000/restart/5000 | Out-Null
}

function Invoke-Server([string]$Exe, [string]$ConfigPath, [string[]]$ServerArgs) {
    $old = $env:COUNTIMO_CONFIG
    try {
        $env:COUNTIMO_CONFIG = $ConfigPath
        & $Exe @ServerArgs
        return $LASTEXITCODE
    } finally {
        if ($null -eq $old) {
            Remove-Item Env:COUNTIMO_CONFIG -ErrorAction SilentlyContinue
        } else {
            $env:COUNTIMO_CONFIG = $old
        }
    }
}

Assert-Admin
if (-not $ConfigPath) {
    $ConfigPath = Join-Path (Join-Path $env:ProgramData "Countimo") "countimo.env"
}
if (-not $DataDir) { $DataDir = Split-Path -Parent $ConfigPath }
$serverExe = Join-Path $InstallDir "countimo-server.exe"
if (-not (Test-Path $serverExe)) { throw "countimo-server.exe tidak ditemukan di $InstallDir" }

Write-Host ""
Write-Host "=== Wizard Setup Nomia Server ==="
Write-Host "InstallDir : $InstallDir"
Write-Host "ConfigPath : $ConfigPath"
Write-Host "DataDir    : $DataDir"
Write-Host ""

New-Item -ItemType Directory -Force -Path $DataDir | Out-Null
New-Item -ItemType Directory -Force -Path (Join-Path $DataDir "backups") | Out-Null
New-Item -ItemType Directory -Force -Path (Join-Path $DataDir "logs") | Out-Null
New-Item -ItemType Directory -Force -Path (Join-Path $DataDir "setup") | Out-Null

if (-not (Test-Path $ConfigPath)) {
    $example = Join-Path $InstallDir "countimo.env.example"
    if (Test-Path $example) {
        Copy-Item -Force $example $ConfigPath
    } else {
        Set-Content -Path $ConfigPath -Value "RUST_LOG=info" -Encoding ascii
    }
    Set-EnvValue $ConfigPath "COUNTIMO_SPECS_DIR" (Join-Path $InstallDir "specs")
    Set-EnvValue $ConfigPath "COUNTIMO_BACKUP_DIR" (Join-Path $DataDir "backups")
    Set-EnvValue $ConfigPath "COUNTIMO_SETUP_TOKEN_FILE" (Join-Path (Join-Path $DataDir "setup") "setup_token.txt")
    & icacls.exe $ConfigPath /inheritance:r /grant:r "SYSTEM:F" "Administrators:F" | Out-Null
}

if (-not (Get-EnvValue $ConfigPath "COUNTIMO_MASTER_KEY_HEX")) {
    Set-EnvValue $ConfigPath "COUNTIMO_MASTER_KEY_HEX" (New-RandomHex 32)
}
if (-not (Get-EnvValue $ConfigPath "COUNTIMO_SERVER_SIGNING_KEY_HEX")) {
    Set-EnvValue $ConfigPath "COUNTIMO_SERVER_SIGNING_KEY_HEX" (New-RandomHex 32)
}

$dbReady = Provision-Database $ConfigPath
Configure-Network $ConfigPath $DataDir
Install-Service $InstallDir $ConfigPath $DataDir

if ($dbReady) {
    Write-Host ""
    Write-Host "==> Memeriksa lingkungan (doctor)"
    $doctorCode = Invoke-Server $serverExe $ConfigPath @("doctor")
    if ($doctorCode -ne 0) {
        Write-Host "doctor menemukan masalah; periksa keluaran di atas sebelum melanjutkan."
    } else {
        Write-Host "==> Menjalankan migrasi aman (backup otomatis bila perlu)"
        Invoke-Server $serverExe $ConfigPath @("migrate") | Out-Null
        $tokenFile = Join-Path (Join-Path $DataDir "setup") "setup_token.txt"
        Write-Host "==> Membuat One-Time Setup Token Admin Server"
        $bootstrapCode = Invoke-Server $serverExe $ConfigPath @("bootstrap", "--issue-token", "--token-file", $tokenFile)
        if ($bootstrapCode -eq 0 -and (Test-Path $tokenFile)) {
            Write-Host "Token tersimpan di: $tokenFile"
        } else {
            Write-Host "Token bootstrap tidak dibuat (kemungkinan Admin Server sudah dikunci lewat wizard desktop)."
        }
    }
}

if (-not $SkipServiceStart -and $dbReady) {
    try {
        Start-Service -Name $ServiceName
        Start-Sleep -Seconds 2
        $svc = Get-Service -Name $ServiceName
        Write-Host "Service $ServiceName status: $($svc.Status)"
    } catch {
        Write-Host "Gagal memulai service: $_"
    }
}

Write-Host ""
Write-Host "=== Selesai ==="
Write-Host "Langkah berikutnya:"
Write-Host "  1. Buka Nomia Desktop di PC server yang sama (koneksi loopback)."
Write-Host "  2. Pilih Setup Awal Admin Server, tempel token dari: $((Join-Path (Join-Path $DataDir 'setup') 'setup_token.txt'))"
Write-Host "  3. Isi username, password kuat, PIN Keamanan 6-Digit, dan simpan 8 recovery codes."
Write-Host "  4. Periksa server: & `"$serverExe`" doctor (dengan COUNTIMO_CONFIG=$ConfigPath)"
Read-Host "Tekan Enter untuk menutup wizard" | Out-Null
