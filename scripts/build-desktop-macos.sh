#!/usr/bin/env bash
# Membangun DMG universal macOS (Apple Silicon + Intel) untuk Countimo Desktop.
# Prasyarat: macOS, Xcode Command Line Tools, Node/npm, Rust + target
# aarch64-apple-darwin & x86_64-apple-darwin, dan Tauri CLI lokal.
# Code-signing/notarization opsional via environment Apple standar Tauri:
#   APPLE_CERTIFICATE, APPLE_CERTIFICATE_PASSWORD, APPLE_SIGNING_IDENTITY,
#   APPLE_ID, APPLE_PASSWORD, APPLE_TEAM_ID.
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

if [ "$(uname -s)" != "Darwin" ]; then
  echo "Skrip ini harus dijalankan di macOS (DMG universal membutuhkan Xcode tools + lipo)." >&2
  exit 1
fi

TARGET="universal-apple-darwin"
BUNDLES="${COUNTIMO_MACOS_BUNDLES:-app,dmg}"
OUT_DIR="$ROOT_DIR/dist/macos"
BUNDLE_DIR="$ROOT_DIR/apps/desktop/src-tauri/target/${TARGET}/release/bundle"

if command -v rustup >/dev/null 2>&1; then
  INSTALLED_TARGETS="$(rustup target list --installed)"
  for t in aarch64-apple-darwin x86_64-apple-darwin; do
    if ! printf '%s\n' "$INSTALLED_TARGETS" | grep -qx "$t"; then
      echo "Target Rust $t belum terpasang. Jalankan: rustup target add $t" >&2
      exit 1
    fi
  done
fi

if [ -x "$ROOT_DIR/apps/desktop/node_modules/.bin/tauri" ]; then
  TAURI_CMD=("$ROOT_DIR/apps/desktop/node_modules/.bin/tauri")
elif command -v cargo-tauri >/dev/null 2>&1; then
  TAURI_CMD=(cargo tauri)
elif command -v tauri >/dev/null 2>&1; then
  TAURI_CMD=(tauri)
else
  echo "Tauri CLI tidak ditemukan." >&2
  echo "Jalankan: npm --prefix apps/desktop install" >&2
  exit 1
fi

echo "==> Typecheck & tes frontend"
npm --prefix apps/desktop run typecheck
npm --prefix apps/desktop run test

if [ -z "${APPLE_SIGNING_IDENTITY:-}" ] && [ -z "${APPLE_CERTIFICATE:-}" ]; then
  echo "==> PERINGATAN: variabel signing Apple belum diset; DMG dibuat tanpa tanda tangan/notarization." >&2
else
  echo "==> Code-signing/notarization macOS aktif dari environment Apple."
fi

# Auto-updater bertanda tangan: pakai env atau kunci lokal yang di-gitignore.
if [ -z "${TAURI_SIGNING_PRIVATE_KEY:-}" ]; then
  if [ -f "$ROOT_DIR/.secrets/countimo-updater.key" ]; then
    export TAURI_SIGNING_PRIVATE_KEY="$ROOT_DIR/.secrets/countimo-updater.key"
  else
    echo "Kunci privat updater tidak ditemukan. Set TAURI_SIGNING_PRIVATE_KEY atau sediakan .secrets/countimo-updater.key." >&2
    exit 1
  fi
fi
if [ -z "${TAURI_SIGNING_PRIVATE_KEY_PASSWORD:-}" ] && [ -f "$ROOT_DIR/.secrets/countimo-updater.key.password" ]; then
  export TAURI_SIGNING_PRIVATE_KEY_PASSWORD="$(cat "$ROOT_DIR/.secrets/countimo-updater.key.password")"
fi

echo "==> Build bundle desktop macOS universal: ${BUNDLES}"
(
  cd apps/desktop
  RUSTFLAGS="--remap-path-prefix=${HOME}=/build --remap-path-prefix=${ROOT_DIR}=/nomia" \
    CARGO_NET_OFFLINE=true "${TAURI_CMD[@]}" build --target "$TARGET" --bundles "$BUNDLES"
)

mkdir -p "$OUT_DIR"
shopt -s nullglob
FOUND=0
for artifact in "$BUNDLE_DIR/dmg/"*.dmg; do
  name="$(basename "$artifact")"
  cp -f "$artifact" "$OUT_DIR/$name"
  (cd "$OUT_DIR" && shasum -a 256 "$name" > "$name.sha256")
  echo "==> Artefak: $OUT_DIR/$name"
  echo "==> Checksum: $OUT_DIR/$name.sha256"
  FOUND=1
done
for artifact in "$BUNDLE_DIR/macos/"*.app.tar.gz "$BUNDLE_DIR/macos/"*.sig; do
  if [ -f "$artifact" ]; then
    name="$(basename "$artifact")"
    cp -f "$artifact" "$OUT_DIR/$name"
    (cd "$OUT_DIR" && shasum -a 256 "$name" > "$name.sha256")
    echo "==> Artefak updater: $OUT_DIR/$name"
  fi
done
if [ "$FOUND" -eq 0 ]; then
  echo "Tidak ada DMG yang dihasilkan di $BUNDLE_DIR/dmg" >&2
  exit 1
fi
