#!/usr/bin/env bash
# Membangun paket desktop Linux (.deb/.AppImage) untuk Countimo.
# Prasyarat: Node/npm, Rust toolchain, WebKitGTK 4.1, dan Tauri CLI
# (devDependency lokal @tauri-apps/cli, cargo-tauri, atau tauri di PATH).
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

BUNDLES="${COUNTIMO_BUNDLES:-deb,appimage}"
OUT_DIR="$ROOT_DIR/dist/linux"
BUNDLE_DIR="$ROOT_DIR/apps/desktop/src-tauri/target/release/bundle"

if [ -x "$ROOT_DIR/apps/desktop/node_modules/.bin/tauri" ]; then
  TAURI_CMD=("$ROOT_DIR/apps/desktop/node_modules/.bin/tauri")
elif command -v cargo-tauri >/dev/null 2>&1; then
  TAURI_CMD=(cargo tauri)
elif command -v tauri >/dev/null 2>&1; then
  TAURI_CMD=(tauri)
else
  echo "Tauri CLI tidak ditemukan." >&2
  echo "Jalankan: npm --prefix apps/desktop install" >&2
  echo "atau pasang: cargo install tauri-cli --locked" >&2
  exit 1
fi

echo "==> Typecheck & tes frontend"
npm --prefix apps/desktop run typecheck
npm --prefix apps/desktop run test

echo "==> Build bundle desktop Linux: ${BUNDLES}"
(
  cd apps/desktop
  CARGO_NET_OFFLINE=true "${TAURI_CMD[@]}" build --bundles "${BUNDLES}"
)

mkdir -p "$OUT_DIR"
shopt -s nullglob
FOUND=0
for bundle in ${BUNDLES//,/ }; do
  case "$bundle" in
    deb) PATTERN=("$BUNDLE_DIR/deb/"*.deb) ;;
    appimage) PATTERN=("$BUNDLE_DIR/appimage/"*.AppImage) ;;
    *) continue ;;
  esac
  for artifact in "${PATTERN[@]}"; do
    name="$(basename "$artifact")"
    cp -f "$artifact" "$OUT_DIR/$name"
    (cd "$OUT_DIR" && sha256sum "$name" > "$name.sha256")
    echo "==> Artefak: $OUT_DIR/$name"
    echo "==> Checksum: $OUT_DIR/$name.sha256"
    FOUND=1
  done
done
if [ "$FOUND" -eq 0 ]; then
  echo "Tidak ada artefak yang dihasilkan untuk bundle: ${BUNDLES}" >&2
  exit 1
fi
