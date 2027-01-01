# Membangun paket desktop Windows (.msi/.exe NSIS) untuk Countimo.
# Jalankan di Windows (PowerShell) dengan Node/npm, Rust toolchain, dan Tauri CLI lokal.
# Opsional code-signing: set $env:COUNTIMO_WINDOWS_CERT_THUMBPRINT (SHA1 sertifikat)
# sebelum menjalankan skrip ini; tanpa itu build tetap berjalan tanpa tanda tangan.
param(
    [string]$Bundles = "msi,nsis"
)

$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent $PSScriptRoot
Set-Location $Root

Write-Host "==> Typecheck & tes frontend"
npm --prefix apps/desktop run typecheck
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
npm --prefix apps/desktop run test
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$TauriCmd = Join-Path $Root "apps\desktop\node_modules\.bin\tauri.cmd"
if (-not (Test-Path $TauriCmd)) {
    Write-Error "Tauri CLI lokal tidak ditemukan. Jalankan: npm --prefix apps/desktop install"
    exit 1
}

Write-Host "==> Build bundle desktop Windows: $Bundles"
if (-not $env:TAURI_SIGNING_PRIVATE_KEY) {
    $KeyPath = Join-Path $Root ".secrets\countimo-updater.key"
    if (Test-Path $KeyPath) {
        $env:TAURI_SIGNING_PRIVATE_KEY = $KeyPath
    } else {
        Write-Error "Kunci privat updater tidak ditemukan. Set TAURI_SIGNING_PRIVATE_KEY atau sediakan .secrets\countimo-updater.key"
        exit 1
    }
}
if (-not $env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD) {
    $PasswordPath = Join-Path $Root ".secrets\countimo-updater.key.password"
    if (Test-Path $PasswordPath) {
        $env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = (Get-Content -Raw $PasswordPath).Trim()
    }
}
$env:CARGO_NET_OFFLINE = "true"
$env:RUSTFLAGS = "--remap-path-prefix=$env:USERPROFILE=/build --remap-path-prefix=$Root=/nomia"
$ConfigArgs = @()
if ($env:COUNTIMO_WINDOWS_CERT_THUMBPRINT) {
    $SigningConfig = @{
        bundle = @{
            windows = @{
                certificateThumbprint = $env:COUNTIMO_WINDOWS_CERT_THUMBPRINT
                digestAlgorithm       = "sha256"
                timestampUrl          = "https://timestamp.digicert.com"
            }
        }
    } | ConvertTo-Json -Depth 5 -Compress
    $ConfigArgs = @("--config", $SigningConfig)
    Write-Host "==> Code-signing aktif (certificateThumbprint dari COUNTIMO_WINDOWS_CERT_THUMBPRINT)"
} else {
    Write-Host "==> PERINGATAN: COUNTIMO_WINDOWS_CERT_THUMBPRINT tidak diset; installer akan tanpa tanda tangan digital."
}

Push-Location (Join-Path $Root "apps\desktop")
try {
    & $TauriCmd build --bundles $Bundles @ConfigArgs
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
} finally {
    Pop-Location
}

$OutDir = Join-Path $Root "dist\windows"
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
$BundleDir = Join-Path $Root "apps\desktop\src-tauri\target\release\bundle"
$Found = @()
foreach ($bundle in ($Bundles -split ",")) {
    switch ($bundle.Trim().ToLowerInvariant()) {
        "msi" {
            $Found += Get-ChildItem -Path (Join-Path $BundleDir "msi") -Filter *.msi -ErrorAction SilentlyContinue
            $Found += Get-ChildItem -Path (Join-Path $BundleDir "msi") -File -ErrorAction SilentlyContinue | Where-Object { $_.Extension -in ".zip", ".sig" }
        }
        "nsis" {
            $Found += Get-ChildItem -Path (Join-Path $BundleDir "nsis") -Filter *-setup.exe -ErrorAction SilentlyContinue
            $Found += Get-ChildItem -Path (Join-Path $BundleDir "nsis") -File -ErrorAction SilentlyContinue | Where-Object { $_.Extension -in ".zip", ".sig" }
        }
    }
}
if ($Found.Count -eq 0) {
    Write-Error "Tidak ada artefak Windows yang dihasilkan untuk bundle: $Bundles"
    exit 1
}
foreach ($artifact in $Found) {
    $dest = Join-Path $OutDir $artifact.Name
    Copy-Item -Force $artifact.FullName $dest
    $hash = (Get-FileHash -Algorithm SHA256 $dest).Hash.ToLowerInvariant()
    "$hash  $($artifact.Name)" | Set-Content -Encoding ascii "$dest.sha256"
    Write-Host "==> Artefak: $dest"
    Write-Host "==> Checksum: $dest.sha256"
}
