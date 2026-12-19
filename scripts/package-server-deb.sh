#!/usr/bin/env bash
# Membangun paket .deb native Linux untuk Countimo Server.
# Penggunaan: scripts/package-server-deb.sh [--skip-build]
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

SKIP_BUILD=0
for arg in "$@"; do
  case "$arg" in
    --skip-build) SKIP_BUILD=1 ;;
    *) echo "Argumen tidak dikenal: $arg" >&2; exit 2 ;;
  esac
done

VERSION="$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)"
if [ -z "$VERSION" ]; then
  echo "Gagal membaca versi workspace dari Cargo.toml" >&2
  exit 1
fi

ARCH="$(dpkg --print-architecture)"
BINARY="$ROOT_DIR/target/release/countimo-server"
OUT_DIR="$ROOT_DIR/dist/linux"
STAGE="$ROOT_DIR/target/package/deb/countimo-server_${VERSION}_${ARCH}"

if [ "$SKIP_BUILD" -eq 0 ]; then
  echo "==> Build release countimo-server (offline)"
  cargo build --offline --release -p countimo-server
fi

if [ ! -x "$BINARY" ]; then
  echo "Binary release tidak ditemukan: $BINARY" >&2
  exit 1
fi

rm -rf "$STAGE"
mkdir -p "$STAGE/DEBIAN" \
  "$STAGE/usr/bin" \
  "$STAGE/usr/lib/countimo" \
  "$STAGE/etc/countimo" \
  "$STAGE/lib/systemd/system" \
  "$STAGE/usr/share/doc/countimo-server"

install -m 0755 "$BINARY" "$STAGE/usr/bin/countimo-server"
cp -a "$ROOT_DIR/specs" "$STAGE/usr/lib/countimo/specs"
install -m 0644 "$ROOT_DIR/packaging/linux/countimo-server.service" \
  "$STAGE/lib/systemd/system/countimo-server.service"
install -m 0640 "$ROOT_DIR/packaging/linux/countimo.env.example" \
  "$STAGE/etc/countimo/countimo.env.example"

cat > "$STAGE/DEBIAN/control" <<EOF
Package: countimo-server
Version: ${VERSION}
Section: erp
Priority: optional
Architecture: ${ARCH}
Maintainer: Countimo <support@countimo.id>
Depends: postgresql-client, ca-certificates
Recommends: postgresql
Description: Countimo Server - ERP Desktop UMKM Indonesia
 Server HTTP Axum + PostgreSQL 16 untuk aplikasi desktop Countimo.
 Menyediakan API metadata, akuntansi, stok, manufaktur, CoreTax, dan
 otomasi untuk UMKM Indonesia.
EOF

cat > "$STAGE/DEBIAN/conffiles" <<'EOF'
/etc/countimo/countimo.env.example
EOF

cat > "$STAGE/DEBIAN/postinst" <<'EOF'
#!/bin/sh
set -e

if ! id -u countimo >/dev/null 2>&1; then
  adduser --system --group --home /var/lib/countimo --no-create-home \
    --gecos "Countimo Server" countimo
fi

install -d -o countimo -g countimo -m 0750 /var/lib/countimo
install -d -o countimo -g countimo -m 0750 /var/lib/countimo/backups
install -d -o countimo -g countimo -m 0750 /var/lib/countimo/logs
install -d -o root -g countimo -m 0750 /etc/countimo

if [ ! -f /etc/countimo/countimo.env ]; then
  cp /etc/countimo/countimo.env.example /etc/countimo/countimo.env
  chown root:countimo /etc/countimo/countimo.env
  chmod 0640 /etc/countimo/countimo.env
  echo "Countimo: /etc/countimo/countimo.env dibuat dari contoh; sesuaikan DATABASE_URL."
fi

if command -v systemctl >/dev/null 2>&1; then
  systemctl daemon-reload || true
  systemctl enable countimo-server.service || true
fi

echo "Countimo Server terpasang. Langkah berikutnya:"
echo "  1. Edit /etc/countimo/countimo.env (DATABASE_URL)."
echo "  2. Jalankan: sudo -u countimo countimo-server doctor"
echo "  3. Jalankan migrasi aman: sudo -u countimo countimo-server migrate"
echo "  4. Bootstrap Tier 0: sudo -u countimo countimo-server bootstrap --issue-token"
echo "  5. Start service: sudo systemctl start countimo-server"
EOF
chmod 0755 "$STAGE/DEBIAN/postinst"

cat > "$STAGE/DEBIAN/prerm" <<'EOF'
#!/bin/sh
set -e
if [ "$1" = "remove" ] || [ "$1" = "deconfigure" ]; then
  if command -v systemctl >/dev/null 2>&1; then
    systemctl stop countimo-server.service || true
    systemctl disable countimo-server.service || true
  fi
fi
exit 0
EOF
chmod 0755 "$STAGE/DEBIAN/prerm"

cat > "$STAGE/DEBIAN/postrm" <<'EOF'
#!/bin/sh
set -e
if command -v systemctl >/dev/null 2>&1; then
  systemctl daemon-reload || true
fi
if [ "$1" = "purge" ]; then
  echo "Countimo: data di /var/lib/countimo dan /etc/countimo dipertahankan."
  echo "Hapus manual hanya jika Anda yakin backup sudah aman."
fi
exit 0
EOF
chmod 0755 "$STAGE/DEBIAN/postrm"

cat > "$STAGE/usr/share/doc/countimo-server/README-linux.md" <<'EOF'
# Countimo Server — Linux Native (.deb)

Paket ini memasang:

- `/usr/bin/countimo-server`
- `/usr/lib/countimo/specs` (826 DocType)
- `/lib/systemd/system/countimo-server.service`
- `/etc/countimo/countimo.env.example`

## Instalasi

1. Siapkan PostgreSQL 16 dan buat database/user (contoh):
   `createdb -O countimo countimo_dev`
2. Edit `/etc/countimo/countimo.env` dan isi `DATABASE_URL`.
3. Periksa lingkungan:
   `sudo -u countimo countimo-server doctor`
4. Jalankan migrasi (backup otomatis sebelum migrasi):
   `sudo -u countimo countimo-server migrate`
5. Bootstrap akun Tier 0 Admin Server:
   `sudo -u countimo countimo-server bootstrap --issue-token`
6. Aktifkan layanan:
   `sudo systemctl start countimo-server`
   `sudo systemctl status countimo-server`

## Backup & Restore

- Backup manual: `sudo -u countimo countimo-server backup --out /var/lib/countimo/backups`
- Restore: `sudo -u countimo countimo-server restore --file <dump> --sha256 <hex> --yes`

## Upgrade

Pasang paket `.deb` versi baru, lalu jalankan `countimo-server migrate` sebelum restart.
Bila ada migrasi tertunda, server otomatis membuat backup terlebih dahulu.
EOF

chmod 0644 "$STAGE/usr/share/doc/countimo-server/README-linux.md"

mkdir -p "$OUT_DIR"
DEB_FILE="$OUT_DIR/countimo-server_${VERSION}_${ARCH}.deb"
dpkg-deb --root-owner-group --build "$STAGE" "$DEB_FILE" >/dev/null
(
  cd "$OUT_DIR"
  sha256sum "$(basename "$DEB_FILE")" > "$(basename "$DEB_FILE").sha256"
)
echo "==> Paket dibuat: $DEB_FILE"
echo "==> Checksum: $DEB_FILE.sha256"
