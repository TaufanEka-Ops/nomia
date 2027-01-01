# Multi-stage Dockerfile for Nomia Server (Rust/Axum + PostgreSQL 16 client)
FROM rust:1.85-bookworm AS builder
WORKDIR /build

COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
COPY migrations ./migrations
COPY specs ./specs

RUN cargo build --release --bin countimo-server \
    && cargo run --release --bin countimo-codegen -- --specs-dir specs bundle --out-file /build/specs.bundle.gz

FROM debian:bookworm-slim AS runtime
RUN apt-get update && apt-get install -y --no-install-recommends \
      ca-certificates \
      postgresql-client \
      curl \
    && rm -rf /var/lib/apt/lists/* \
    && groupadd --system nomia \
    && useradd --system --gid nomia --home /var/lib/nomia --create-home nomia

WORKDIR /opt/nomia
COPY --from=builder /build/target/release/countimo-server /usr/local/bin/countimo-server
COPY --from=builder /build/specs.bundle.gz* /opt/nomia/
RUN mkdir -p /var/lib/nomia/backups /etc/nomia && chown -R nomia:nomia /var/lib/nomia /opt/nomia /etc/nomia

USER nomia
ENV COUNTIMO_BIND=0.0.0.0:8443 \
    COUNTIMO_SPECS_DIR=/opt/nomia/specs.bundle.gz \
    COUNTIMO_BACKUP_DIR=/var/lib/nomia/backups \
    COUNTIMO_SETUP_TOKEN_FILE=/var/lib/nomia/setup_token.txt

EXPOSE 8443
HEALTHCHECK --interval=15s --timeout=5s --retries=5 \
  CMD curl -fsS http://127.0.0.1:8443/api/v0/health || exit 1

CMD ["countimo-server", "serve"]
