#!/usr/bin/env bash
# Pemeriksaan gerbang otomatis kesiapan rilis Countimo.
# Penggunaan:
#   scripts/release-readiness.sh
# Untuk menjalankan tes workspace, sediakan DATABASE_URL PostgreSQL 16 (mis. docker compose -f compose.dev.yaml up -d):
#   DATABASE_URL=postgres://countimo:countimo_dev@127.0.0.1:5433/countimo_dev scripts/release-readiness.sh
set -uo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

FAILURES=0
SKIPS=0
ALLOW_SKIP=0
for arg in "$@"; do
  if [ "$arg" = "--allow-skip" ]; then
    ALLOW_SKIP=1
  fi
done
LOG_DIR="$(mktemp -d)"
trap 'rm -rf "$LOG_DIR"' EXIT

run_check() {
  local name="$1"
  shift
  echo "==> ${name}"
  if "$@" >"$LOG_DIR/check.log" 2>&1; then
    echo "    [LULUS] ${name}"
  else
    echo "    [GAGAL] ${name}"
    tail -n 25 "$LOG_DIR/check.log" | sed 's/^/      /'
    FAILURES=$((FAILURES + 1))
  fi
}

echo "=== Gerbang Otomatis Rilis Nomia ==="

echo "==> A1 Clean-room (erpnext-harvest, .secrets, backups tidak dilacak git)"
TRACKED_FORBIDDEN="$(git ls-files erpnext-harvest/ .secrets/ backups/ | wc -l | tr -d ' ')"
if [ "$TRACKED_FORBIDDEN" = "0" ]; then
  echo "    [LULUS] 0 berkas terlarang dilacak git"
else
  echo "    [GAGAL] ${TRACKED_FORBIDDEN} berkas terlarang (erpnext-harvest/.secrets/backups) dilacak git"
  FAILURES=$((FAILURES + 1))
fi

echo "==> S1 Anti-regresi konfigurasi keamanan (CSP, initdb, shell exec Tauri)"
SEC_PATTERN_HITS=0
if grep -rnE '"csp"[[:space:]]*:[[:space:]]*null' apps/desktop/src-tauri/tauri*.conf.json >/dev/null 2>&1; then
  echo "    [GAGAL] ditemukan \"csp\": null di konfigurasi Tauri"
  SEC_PATTERN_HITS=$((SEC_PATTERN_HITS + 1))
fi
if grep -rnE 'initdb[^#]*-A[[:space:]]+trust' packaging/ deploy/ >/dev/null 2>&1; then
  echo "    [GAGAL] ditemukan initdb -A trust di packaging/ atau deploy/"
  SEC_PATTERN_HITS=$((SEC_PATTERN_HITS + 1))
fi
if grep -rnE 'Command::new\("(sh|bash|cmd)"\)' apps/desktop/src-tauri/src/ >/dev/null 2>&1; then
  echo "    [GAGAL] ditemukan eksekusi shell Command::new(sh/bash/cmd) di Tauri commands"
  SEC_PATTERN_HITS=$((SEC_PATTERN_HITS + 1))
fi
if [ "$SEC_PATTERN_HITS" -eq 0 ]; then
  echo "    [LULUS] tidak ada regresi CSP/initdb/shell-exec Tauri"
else
  FAILURES=$((FAILURES + SEC_PATTERN_HITS))
fi

run_check "A2 Codegen check (826 DocType)" \
  cargo run --offline -p countimo-codegen -- --specs-dir specs --out-root . check
run_check "A3 cargo fmt --check" cargo fmt --all -- --check
run_check "A4 cargo clippy -D warnings" \
  cargo clippy --offline --workspace --all-targets -- -D warnings
run_check "A6 cargo check desktop Tauri (offline)" \
  cargo check --offline --locked --manifest-path apps/desktop/src-tauri/Cargo.toml
run_check "A7a npm typecheck" npm --prefix apps/desktop run typecheck
run_check "A7b npm test" npm --prefix apps/desktop run test
run_check "A7c npm build" npm --prefix apps/desktop run build

echo "==> S2 Dist hygiene (tanpa .map & dev key fallback)"
MAP_COUNT="$(find apps/desktop/dist -name '*.map' 2>/dev/null | wc -l | tr -d ' ')"
if [ "$MAP_COUNT" = "0" ] && ! grep -rqE 'countimo_dev_ed25519|getOrCreateBrowserDevKey' apps/desktop/dist/ 2>/dev/null; then
  echo "    [LULUS] dist bebas source map & dev key fallback"
else
  echo "    [GAGAL] ditemukan ${MAP_COUNT} file .map atau string dev key fallback di apps/desktop/dist/"
  FAILURES=$((FAILURES + 1))
fi

if command -v cargo-deny >/dev/null 2>&1; then
  run_check "S3a cargo deny workspace (licenses, bans, sources)" \
    cargo deny --offline check licenses bans sources
  run_check "S3b cargo deny desktop Tauri (licenses, bans, sources)" \
    cargo deny --manifest-path apps/desktop/src-tauri/Cargo.toml --config deny.toml --offline check licenses bans sources
else
  echo "==> S3 cargo deny"
  echo "    [SKIP] cargo-deny belum terpasang"
  SKIPS=$((SKIPS + 1))
fi

if [ -n "${DATABASE_URL:-}" ]; then
  run_check "A5 cargo test --workspace" cargo test --offline --workspace
else
  echo "==> A5 cargo test --workspace"
  echo "    [SKIP] DATABASE_URL belum diset (siapkan PostgreSQL 16 lalu ulangi)."
  SKIPS=$((SKIPS + 1))
fi

echo ""
echo "=== Ringkasan ==="
echo "Gagal : ${FAILURES}"
echo "Skip  : ${SKIPS}"
if [ "$FAILURES" -gt 0 ]; then
  echo "STATUS: BELUM SIAP RILIS (perbaiki kegagalan di atas)"
  exit 1
fi
if [ "$SKIPS" -gt 0 ] && [ "$ALLOW_SKIP" -eq 0 ]; then
  echo "STATUS: BELUM SIAP RILIS (ada ${SKIPS} gerbang di-skip; set DATABASE_URL atau gunakan --allow-skip)"
  exit 1
fi
echo "STATUS: GERBANG OTOMATIS LULUS"
