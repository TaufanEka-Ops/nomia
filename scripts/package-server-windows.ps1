# Membangun installer Windows (NSIS) untuk Countimo Server.
# Jalankan di Windows (PowerShell) dengan Rust toolchain + NSIS (makensis.exe di PATH).
# Penggunaan: scripts\package-server-windows.ps1 [-SkipBuild]
param(
    [switch]$SkipBuild
)

$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent $PSScriptRoot
Set-Location $Root

$cargoContent = Get-Content -Path (Join-Path $Root "Cargo.toml") -Raw
if ($cargoContent -notmatch '(?m)^version = "([^"]+)"') {
    Write-Error "Gagal membaca versi workspace dari Cargo.toml"
    exit 1
}
$Version = $Matches[1]

if (-not $SkipBuild) {
    Write-Host "==> Build release countimo-server (offline)"
    cargo build --offline --release -p countimo-server
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}

$Binary = Join-Path $Root "target\release\countimo-server.exe"
if (-not (Test-Path $Binary)) {
    Write-Error "Binary release tidak ditemukan: $Binary"
    exit 1
}

$Makensis = $env:MAKENSIS
if (-not $Makensis) {
    $cmd = Get-Command makensis.exe -ErrorAction SilentlyContinue
    if ($cmd) { $Makensis = $cmd.Source }
}
if (-not $Makensis) {
    Write-Error "makensis.exe tidak ditemukan. Pasang NSIS (mis. choco install nsis) lalu jalankan ulang."
    exit 1
}

$OutDir = Join-Path $Root "dist\windows"
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
$OutFile = Join-Path $OutDir "countimo-server_${Version}_x64-setup.exe"
$Packaging = Join-Path $Root "packaging\windows"

& $Makensis "/DVERSION=$Version" "/DOUTFILE=$OutFile" "/DSOURCE_ROOT=$Root" "/DPACKAGING=$Packaging" (Join-Path $Packaging "countimo-server.nsi")
if ($LASTEXITCODE -ne 0 -or -not (Test-Path $OutFile)) {
    Write-Error "Gagal membangun installer NSIS"
    exit 1
}
$hash = (Get-FileHash -Algorithm SHA256 $OutFile).Hash.ToLowerInvariant()
"$hash  $(Split-Path -Leaf $OutFile)" | Set-Content -Encoding ascii "$OutFile.sha256"
Write-Host "==> Paket dibuat: $OutFile"
Write-Host "==> Checksum: $OutFile.sha256"
