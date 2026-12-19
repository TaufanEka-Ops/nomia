#!/usr/bin/env bash
# Membangun paket desktop Linux (.deb/.AppImage) untuk Countimo.
# Prasyarat: Node/npm, Rust toolchain, WebKitGTK 4.1, dan Tauri CLI (cargo-tauri atau npx tauri).
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

BUNDLES="${COUNTIMO_BUNDLES:-deb,appimage}"

if command -v cargo-tauri >/dev/null 2>&1; then
  TAURI_CMD=(cargo tauri)
elif command -v tauri >/dev/null 2>&1; then
  TAURI_CMD=(tauri)
else
  echo "Tauri CLI tidak ditemukan." >&2
  echo "Pasang dengan: cargo install tauri-cli --locked (atau npm i -D @tauri-apps/cli)." >&2
  exit 1
fi

echo "==> Typecheck & tes frontend"
npm --prefix apps/desktop run typecheck
npm --prefix apps/desktop run test

echo "==> Build bundle desktop Linux: ${BUNDLES}"
(
  cd apps/desktop
  "${TAURI_CMD[@]}" build --bundles "${BUNDLES}"
)

echo "==> Artefak:"
find apps/desktop/src-tauri/target/release/bundle -maxdepth 3 -type f \
  \( -name '*.deb' -o -name '*.AppImage' -o -name '*.tar.gz' \) \
  -print 2>/dev/null || true
