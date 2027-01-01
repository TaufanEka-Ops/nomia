//! Runtime configuration for the self-hosted server (Linux native service + CLI).
//!
//! Precedence: process environment > `countimo.env` file > safe defaults.
//! The default file path is `/etc/countimo/countimo.env` when present; override it
//! with `COUNTIMO_CONFIG=/path/to/countimo.env`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::ServerError;

pub const DEFAULT_DATABASE_URL: &str =
    "postgres://countimo:countimo_dev@127.0.0.1:5433/countimo_dev";
pub const DEFAULT_BIND_ADDR: &str = "127.0.0.1:8443";
pub const DEFAULT_CONFIG_PATH: &str = "/etc/countimo/countimo.env";
pub const DEFAULT_SCHEDULER_INTERVAL_SECS: u64 = 60;

fn default_config_path() -> PathBuf {
    #[cfg(windows)]
    {
        let base = std::env::var("ProgramData")
            .ok()
            .filter(|value| !value.trim().is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(r"C:\ProgramData"));
        return base.join("Countimo").join("countimo.env");
    }
    #[cfg(not(windows))]
    {
        PathBuf::from(DEFAULT_CONFIG_PATH)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeConfig {
    pub config_file: Option<PathBuf>,
    pub database_url: String,
    pub specs_dir: PathBuf,
    pub bind_addr: String,
    pub backup_dir: PathBuf,
    pub scheduler_interval_secs: u64,
    pub setup_token_file: Option<PathBuf>,
    pub backup_before_migration: bool,
    pub behind_tls_proxy: bool,
}

fn validation(message: impl Into<String>) -> ServerError {
    ServerError::Validation(message.into())
}

/// Parses a simple `KEY=VALUE` env file (`#` comments, optional `export ` and quotes).
pub fn parse_env_file(content: &str) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    for raw_line in content.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let line = line.strip_prefix("export ").unwrap_or(line).trim();
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        if key.is_empty() {
            continue;
        }
        let mut value = value.trim().to_owned();
        if value.len() >= 2 {
            let bytes = value.as_bytes();
            let quoted = (bytes[0] == b'"' && bytes[value.len() - 1] == b'"')
                || (bytes[0] == b'\'' && bytes[value.len() - 1] == b'\'');
            if quoted {
                value = value[1..value.len() - 1].to_owned();
            }
        }
        map.insert(key.to_owned(), value);
    }
    map
}

fn parse_bool(value: &str) -> Result<bool, ServerError> {
    match value.trim().to_ascii_lowercase().as_str() {
        "1" | "true" | "yes" | "ya" => Ok(true),
        "0" | "false" | "no" | "tidak" => Ok(false),
        other => Err(validation(format!(
            "nilai boolean '{other}' tidak valid (gunakan true/false)"
        ))),
    }
}

impl RuntimeConfig {
    pub fn from_sources<E>(
        config_file: Option<PathBuf>,
        file_content: Option<&str>,
        env: E,
    ) -> Result<Self, ServerError>
    where
        E: Fn(&str) -> Option<String>,
    {
        let file_map = file_content.map(parse_env_file).unwrap_or_default();
        let get = |key: &str| -> Option<String> {
            env(key)
                .filter(|value| !value.trim().is_empty())
                .or_else(|| {
                    file_map
                        .get(key)
                        .filter(|value| !value.trim().is_empty())
                        .cloned()
                })
        };
        let database_url = get("DATABASE_URL").unwrap_or_else(|| DEFAULT_DATABASE_URL.to_owned());
        let specs_dir =
            PathBuf::from(get("COUNTIMO_SPECS_DIR").unwrap_or_else(|| "specs".to_owned()));
        let bind_addr = get("COUNTIMO_BIND").unwrap_or_else(|| DEFAULT_BIND_ADDR.to_owned());
        let backup_dir =
            PathBuf::from(get("COUNTIMO_BACKUP_DIR").unwrap_or_else(|| "backups".to_owned()));
        let scheduler_interval_secs = match get("COUNTIMO_SCHEDULER_INTERVAL_SECS") {
            Some(raw) => raw.trim().parse::<u64>().map_err(|_| {
                validation(format!(
                    "COUNTIMO_SCHEDULER_INTERVAL_SECS '{raw}' harus berupa angka >= 0"
                ))
            })?,
            None => DEFAULT_SCHEDULER_INTERVAL_SECS,
        };
        let setup_token_file = get("COUNTIMO_SETUP_TOKEN_FILE").map(PathBuf::from);
        let backup_before_migration = match get("COUNTIMO_BACKUP_BEFORE_MIGRATION") {
            Some(raw) => parse_bool(&raw)?,
            None => true,
        };
        let behind_tls_proxy = match get("COUNTIMO_BEHIND_TLS_PROXY") {
            Some(raw) => parse_bool(&raw)?,
            None => false,
        };
        Ok(Self {
            config_file,
            database_url,
            specs_dir,
            bind_addr,
            backup_dir,
            scheduler_interval_secs,
            setup_token_file,
            backup_before_migration,
            behind_tls_proxy,
        })
    }

    /// Loads configuration from the explicit/default env file plus process environment.
    pub fn load() -> Result<Self, ServerError> {
        let explicit = std::env::var("COUNTIMO_CONFIG")
            .ok()
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty());
        let path = explicit
            .map(PathBuf::from)
            .unwrap_or_else(default_config_path);
        let (config_file, content) = if path.exists() {
            let content = std::fs::read_to_string(&path).map_err(|err| {
                ServerError::Validation(format!(
                    "gagal membaca berkas konfigurasi '{}': {err}",
                    path.display()
                ))
            })?;
            (Some(path), Some(content))
        } else if std::env::var("COUNTIMO_CONFIG").is_ok_and(|value| !value.trim().is_empty()) {
            return Err(ServerError::Validation(format!(
                "berkas konfigurasi COUNTIMO_CONFIG '{}' tidak ditemukan",
                path.display()
            )));
        } else {
            (None, None)
        };
        Self::from_sources(config_file, content.as_deref(), |key| {
            std::env::var(key).ok()
        })
    }

    /// Safe display of database connection info without the password.
    pub fn database_summary(&self) -> String {
        match crate::backup::parse_postgres_url(&self.database_url) {
            Ok(parsed) => format!(
                "host={} port={} db={} user={}",
                parsed.host.unwrap_or_else(|| "local".to_owned()),
                parsed
                    .port
                    .map(|p| p.to_string())
                    .unwrap_or_else(|| "5432".to_owned()),
                parsed.db_name.unwrap_or_else(|| "(default)".to_owned()),
                parsed.user.unwrap_or_else(|| "(default)".to_owned()),
            ),
            Err(_) => "(DATABASE_URL tidak valid)".to_owned(),
        }
    }

    pub fn config_file_display(&self) -> String {
        self.config_file
            .as_deref()
            .map(|path| path.display().to_string())
            .unwrap_or_else(|| "(hanya environment)".to_owned())
    }

    /// Rejects non-loopback plaintext HTTP binds unless `COUNTIMO_BEHIND_TLS_PROXY=true` is configured.
    pub fn validate_tls_binding(&self) -> Result<(), ServerError> {
        let host = if self.bind_addr.starts_with('[') {
            self.bind_addr
                .split(']')
                .next()
                .map(|s| s.trim_start_matches('['))
                .unwrap_or("")
        } else {
            self.bind_addr
                .rsplit_once(':')
                .map(|(h, _)| h)
                .unwrap_or(self.bind_addr.as_str())
        };
        let is_loopback = matches!(host, "127.0.0.1" | "::1" | "localhost");
        if !is_loopback && !self.behind_tls_proxy {
            return Err(validation(format!(
                "menolak bind plaintext non-loopback '{}' tanpa TLS; set COUNTIMO_BEHIND_TLS_PROXY=true bila berada di belakang reverse proxy / Cloudflared / Tailscale",
                self.bind_addr
            )));
        }
        Ok(())
    }
}

pub fn ensure_writable_directory(path: &Path) -> Result<(), ServerError> {
    std::fs::create_dir_all(path).map_err(|err| {
        ServerError::Validation(format!(
            "direktori '{}' tidak dapat dibuat/diakses: {err}",
            path.display()
        ))
    })?;
    let probe = path.join(format!(".countimo-write-probe-{}", std::process::id()));
    std::fs::write(&probe, b"ok").map_err(|err| {
        ServerError::Validation(format!(
            "direktori '{}' tidak dapat ditulis: {err}",
            path.display()
        ))
    })?;
    let _ = std::fs::remove_file(probe);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_env_file_and_env_precedence() {
        let content = r#"
            # komentar
            DATABASE_URL=postgres://file/db
            export COUNTIMO_BIND="0.0.0.0:9443"
            COUNTIMO_BACKUP_DIR='/var/lib/countimo/backups'
            COUNTIMO_SCHEDULER_INTERVAL_SECS=15
            COUNTIMO_BACKUP_BEFORE_MIGRATION=false
        "#;
        let config = RuntimeConfig::from_sources(
            Some(PathBuf::from("/etc/countimo/countimo.env")),
            Some(content),
            |key| match key {
                "DATABASE_URL" => Some("postgres://env/db".to_owned()),
                _ => None,
            },
        )
        .unwrap();
        assert_eq!(config.database_url, "postgres://env/db");
        assert_eq!(config.bind_addr, "0.0.0.0:9443");
        assert_eq!(
            config.backup_dir,
            PathBuf::from("/var/lib/countimo/backups")
        );
        assert_eq!(config.scheduler_interval_secs, 15);
        assert!(!config.backup_before_migration);
        assert_eq!(config.config_file_display(), "/etc/countimo/countimo.env");
    }

    #[test]
    fn defaults_and_invalid_values_are_validated() {
        let config = RuntimeConfig::from_sources(None, None, |_| None).unwrap();
        assert_eq!(config.database_url, DEFAULT_DATABASE_URL);
        assert_eq!(config.bind_addr, DEFAULT_BIND_ADDR);
        assert_eq!(
            config.scheduler_interval_secs,
            DEFAULT_SCHEDULER_INTERVAL_SECS
        );
        assert!(config.backup_before_migration);

        let invalid = RuntimeConfig::from_sources(None, None, |key| {
            (key == "COUNTIMO_SCHEDULER_INTERVAL_SECS").then(|| "abc".to_owned())
        });
        assert!(invalid.is_err());

        let invalid_bool = RuntimeConfig::from_sources(None, None, |key| {
            (key == "COUNTIMO_BACKUP_BEFORE_MIGRATION").then(|| "mungkin".to_owned())
        });
        assert!(invalid_bool.is_err());
    }

    #[test]
    fn database_summary_hides_password() {
        let config = RuntimeConfig::from_sources(None, None, |_| None).unwrap();
        let summary = config.database_summary();
        assert!(summary.contains("db=countimo_dev"));
        assert!(!summary.contains("countimo_dev@"));
        assert!(!summary.contains("countimo_dev:"));
    }

    #[test]
    fn tls_binding_rejects_non_loopback_plaintext_without_proxy() {
        let loopback = RuntimeConfig::from_sources(None, None, |_| None).unwrap();
        assert!(loopback.validate_tls_binding().is_ok());

        let lan_plain = RuntimeConfig::from_sources(None, None, |k| {
            (k == "COUNTIMO_BIND").then(|| "0.0.0.0:8443".to_owned())
        })
        .unwrap();
        assert!(lan_plain.validate_tls_binding().is_err());

        let lan_proxy = RuntimeConfig::from_sources(None, None, |k| match k {
            "COUNTIMO_BIND" => Some("0.0.0.0:8443".to_owned()),
            "COUNTIMO_BEHIND_TLS_PROXY" => Some("true".to_owned()),
            _ => None,
        })
        .unwrap();
        assert!(lan_proxy.validate_tls_binding().is_ok());
    }
}
