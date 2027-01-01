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
  RUSTFLAGS="--remap-path-prefix=${HOME}=/build --remap-path-prefix=${ROOT_DIR}=/nomia" \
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
cargo run --offline -p countimo-codegen -- --specs-dir "$ROOT_DIR/specs" bundle --out-file "$STAGE/usr/lib/countimo/specs.bundle.gz"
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
Maintainer: Nomia <support@nomia.id>
Depends: postgresql, postgresql-client, ca-certificates
Description: Nomia Server - ERP Software for Your Business
 Server HTTP Axum + PostgreSQL 16 untuk aplikasi desktop Nomia.
 Menyediakan API metadata, akuntansi, stok, manufaktur, CoreTax, dan
 otomasi untuk berbagai skala bisnis.
EOF

cat > "$STAGE/DEBIAN/conffiles" <<'EOF'
/etc/countimo/countimo.env.example
EOF

cat > "$STAGE/DEBIAN/postinst" <<'EOF'
#!/bin/sh
set -e

countimo_created_env=no
ENV_FILE=/etc/countimo/countimo.env

if ! id -u countimo >/dev/null 2>&1; then
  adduser --system --group --home /var/lib/countimo --no-create-home \
    --gecos "Countimo Server" countimo
fi

install -d -o countimo -g countimo -m 0750 /var/lib/countimo
install -d -o countimo -g countimo -m 0750 /var/lib/countimo/backups
install -d -o countimo -g countimo -m 0750 /var/lib/countimo/logs
install -d -o root -g countimo -m 0750 /etc/countimo

if [ ! -f "$ENV_FILE" ]; then
  cp /etc/countimo/countimo.env.example "$ENV_FILE"
  master_key_hex="$(od -An -N32 -tx1 /dev/urandom | tr -d ' \n')"
  signing_key_hex="$(od -An -N32 -tx1 /dev/urandom | tr -d ' \n')"
  printf '\nCOUNTIMO_MASTER_KEY_HEX=%s\nCOUNTIMO_SERVER_SIGNING_KEY_HEX=%s\n' \
    "$master_key_hex" "$signing_key_hex" >> "$ENV_FILE"
  chown root:countimo "$ENV_FILE"
  chmod 0640 "$ENV_FILE"
  countimo_created_env=yes
fi

psql_as_postgres() {
  if command -v runuser >/dev/null 2>&1; then
    runuser -u postgres -- psql -v ON_ERROR_STOP=1 -tA -f -
  else
    su -s /bin/sh postgres -c "psql -v ON_ERROR_STOP=1 -tA -f -"
  fi
}

provision_local_database() {
  COUNTIMO_ROLE_CREATED=no
  COUNTIMO_DB_CREATED=no
  command -v psql >/dev/null 2>&1 || return 1
  id -u postgres >/dev/null 2>&1 || return 1
  if command -v systemctl >/dev/null 2>&1; then
    systemctl start postgresql.service >/dev/null 2>&1 || true
  fi
  printf 'SELECT 1;\n' | psql_as_postgres >/dev/null 2>&1 || return 1

  if [ "$(printf "SELECT 1 FROM pg_roles WHERE rolname = 'countimo';\n" | psql_as_postgres)" = "1" ]; then
    COUNTIMO_ROLE_CREATED=no
  else
    db_password="$(od -An -N16 -tx1 /dev/urandom | tr -d ' \n')"
    [ -n "$db_password" ] || return 1
    printf "CREATE ROLE countimo LOGIN PASSWORD '%s';\n" "$db_password" | psql_as_postgres >/dev/null || return 1
    COUNTIMO_ROLE_CREATED=yes
  fi

  if [ "$(printf "SELECT 1 FROM pg_database WHERE datname = 'countimo_dev';\n" | psql_as_postgres)" != "1" ]; then
    printf "CREATE DATABASE countimo_dev OWNER countimo;\n" | psql_as_postgres >/dev/null || return 1
    COUNTIMO_DB_CREATED=yes
  fi

  if [ "$COUNTIMO_ROLE_CREATED" = "yes" ]; then
    sed -i "s|^DATABASE_URL=.*|DATABASE_URL=postgres://countimo:${db_password}@127.0.0.1:5432/countimo_dev|" "$ENV_FILE" || return 1
    chown root:countimo "$ENV_FILE" || return 1
    chmod 0640 "$ENV_FILE" || return 1
  fi
  return 0
}

if [ "$countimo_created_env" = "yes" ]; then
  if provision_local_database; then
    if [ "$COUNTIMO_ROLE_CREATED" = "yes" ]; then
      echo "Nomia: role PostgreSQL 'countimo' dan database 'countimo_dev' disiapkan otomatis."
      echo "       DATABASE_URL di $ENV_FILE sudah diisi (password acak, berkas 0640 root:countimo)."
      if [ "$COUNTIMO_DB_CREATED" != "yes" ]; then
        echo "       Catatan: database 'countimo_dev' sudah ada sebelumnya dan tidak diubah."
      fi
    else
      echo "Nomia: role PostgreSQL 'countimo' sudah ada; database 'countimo_dev' dipastikan tersedia."
      echo "       Sesuaikan password pada DATABASE_URL di $ENV_FILE secara manual."
    fi
  else
    echo "Nomia: PostgreSQL lokal belum dapat disiapkan otomatis."
    echo "       Siapkan database manual lalu isi DATABASE_URL di $ENV_FILE."
  fi
fi

if command -v systemctl >/dev/null 2>&1; then
  systemctl daemon-reload || true
  systemctl enable countimo-server.service || true
fi

echo "Nomia Server terpasang. Langkah berikutnya:"
if [ "$countimo_created_env" = "yes" ] && [ "${COUNTIMO_ROLE_CREATED:-no}" = "yes" ]; then
  echo "  1. Periksa $ENV_FILE (DATABASE_URL sudah terisi otomatis)."
else
  echo "  1. Siapkan PostgreSQL dan isi DATABASE_URL di $ENV_FILE."
  echo "     sudo -u postgres createuser --pwprompt countimo"
  echo "     sudo -u postgres createdb -O countimo countimo_dev"
fi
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
- `/usr/lib/countimo/specs.bundle.gz` (826 DocType)
- `/lib/systemd/system/countimo-server.service`
- `/etc/countimo/countimo.env.example`

## Instalasi

1. Pasang paket:
   `sudo apt install ./countimo-server_<versi>_<arsitektur>.deb`
   Saat instalasi, bila PostgreSQL lokal terpasang dan dapat dihubungi,
   `postinst` otomatis membuat role `countimo`, database `countimo_dev`,
   dan mengisi `DATABASE_URL` di `/etc/countimo/countimo.env` dengan password acak.
2. Bila PostgreSQL lokal belum tersedia atau belum berjalan, siapkan manual:
   `sudo -u postgres createuser --pwprompt countimo`
   `sudo -u postgres createdb -O countimo countimo_dev`
   lalu isi `DATABASE_URL=postgres://countimo:<password>@127.0.0.1:5432/countimo_dev`
   di `/etc/countimo/countimo.env`.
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
