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

echo "=== Gerbang Otomatis Rilis Countimo ==="

echo "==> A1 Clean-room (erpnext-harvest tidak dilacak git)"
TRACKED_HARVEST="$(git ls-files erpnext-harvest/ | wc -l | tr -d ' ')"
if [ "$TRACKED_HARVEST" = "0" ]; then
  echo "    [LULUS] 0 berkas erpnext-harvest dilacak"
else
  echo "    [GAGAL] ${TRACKED_HARVEST} berkas erpnext-harvest dilacak git"
  FAILURES=$((FAILURES + 1))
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
