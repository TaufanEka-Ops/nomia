use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::json;
use tokio::net::TcpStream;
use tokio::process::Command;

use crate::error::ServerError;

pub type ProbeFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NetworkMode {
    LocalOnly,
    Lan,
    CloudflaredTunnel,
    Tailscale,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TunnelDetectionStatus {
    pub cloudflared_available: bool,
    pub cloudflared_version: Option<String>,
    pub tailscale_available: bool,
    pub tailscale_version: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkProfileRequest {
    pub mode: NetworkMode,
    pub bind_port: u16,
    pub public_hostname: Option<String>,
    pub tls_enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkProfileConfig {
    pub profile_id: String,
    pub mode: NetworkMode,
    pub bind_host: String,
    pub bind_port: u16,
    pub tunnel_provider: Option<String>,
    pub public_hostname: Option<String>,
    pub tls_enabled: bool,
    pub desktop_api_base_url: String,
    pub generated_config_text: String,
    pub security_note_id: String,
    pub config_json: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkProbeResult {
    pub target: String,
    pub reachable: bool,
    pub latency_ms: u64,
    pub detail: String,
}

/// Seam for OS CLI tunnel binary detection (`cloudflared`, `tailscale`) & TCP probes.
pub trait NetworkProbeRunner: Send + Sync {
    fn run_version_cmd<'a>(
        &'a self,
        bin: &'a str,
        args: &'a [&'a str],
    ) -> ProbeFuture<'a, Option<String>>;

    fn probe_tcp<'a>(&'a self, host: &'a str, port: u16) -> ProbeFuture<'a, NetworkProbeResult>;
}

#[derive(Debug, Default, Clone)]
pub struct SystemNetworkProbeRunner;

impl NetworkProbeRunner for SystemNetworkProbeRunner {
    fn run_version_cmd<'a>(
        &'a self,
        bin: &'a str,
        args: &'a [&'a str],
    ) -> ProbeFuture<'a, Option<String>> {
        Box::pin(async move {
            let output = Command::new(bin).args(args).output().await.ok()?;
            if !output.status.success() {
                return None;
            }
            let txt = String::from_utf8_lossy(&output.stdout).trim().to_owned();
            if txt.is_empty() {
                let err_txt = String::from_utf8_lossy(&output.stderr).trim().to_owned();
                Some(err_txt.lines().next().unwrap_or("installed").to_owned())
            } else {
                Some(txt.lines().next().unwrap_or("installed").to_owned())
            }
        })
    }

    fn probe_tcp<'a>(&'a self, host: &'a str, port: u16) -> ProbeFuture<'a, NetworkProbeResult> {
        Box::pin(async move {
            let target = format!("{host}:{port}");
            let start = Instant::now();
            match tokio::time::timeout(Duration::from_secs(2), TcpStream::connect(&target)).await {
                Ok(Ok(_stream)) => NetworkProbeResult {
                    target,
                    reachable: true,
                    latency_ms: start.elapsed().as_millis() as u64,
                    detail: "koneksi TCP berhasil".to_owned(),
                },
                Ok(Err(e)) => NetworkProbeResult {
                    target,
                    reachable: false,
                    latency_ms: start.elapsed().as_millis() as u64,
                    detail: format!("gagal terhubung: {e}"),
                },
                Err(_) => NetworkProbeResult {
                    target,
                    reachable: false,
                    latency_ms: start.elapsed().as_millis() as u64,
                    detail: "koneksi TCP timeout (2s)".to_owned(),
                },
            }
        })
    }
}

/// Sub-Milestone 1A: LAN / Online Tunnel connection profile wizard (`cloudflared` & `tailscale`).
#[derive(Clone)]
pub struct NetworkProfileWizard {
    runner: Arc<dyn NetworkProbeRunner>,
}

impl Default for NetworkProfileWizard {
    fn default() -> Self {
        Self::new(Arc::new(SystemNetworkProbeRunner))
    }
}

impl std::fmt::Debug for NetworkProfileWizard {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NetworkProfileWizard").finish()
    }
}

impl NetworkProfileWizard {
    pub fn new(runner: Arc<dyn NetworkProbeRunner>) -> Self {
        Self { runner }
    }

    pub async fn detect_tunnels(&self) -> TunnelDetectionStatus {
        let cf = self.runner.run_version_cmd("cloudflared", &["--version"]).await;
        let ts = self.runner.run_version_cmd("tailscale", &["version"]).await;
        TunnelDetectionStatus {
            cloudflared_available: cf.is_some(),
            cloudflared_version: cf,
            tailscale_available: ts.is_some(),
            tailscale_version: ts,
        }
    }

    pub fn generate_profile(
        &self,
        req: NetworkProfileRequest,
    ) -> Result<NetworkProfileConfig, ServerError> {
        if req.bind_port == 0 {
            return Err(ServerError::Validation(
                "port server tidak boleh 0".to_owned(),
            ));
        }
        let port = req.bind_port;
        let hostname = req
            .public_hostname
            .clone()
            .filter(|h| !h.trim().is_empty());

        let (profile_id, bind_host, tunnel_provider, desktop_url, generated_config_text) =
            match req.mode {
                NetworkMode::LocalOnly => (
                    "local_only".to_owned(),
                    "127.0.0.1".to_owned(),
                    None,
                    format!("http://127.0.0.1:{port}"),
                    format!("COUNTIMO_BIND=127.0.0.1:{port}\n# Hanya PC Server lokal"),
                ),
                NetworkMode::Lan => {
                    let lan_host = hostname.clone().unwrap_or_else(|| "192.168.1.10".to_owned());
                    let scheme = if req.tls_enabled { "https" } else { "http" };
                    (
                        "lan".to_owned(),
                        "0.0.0.0".to_owned(),
                        None,
                        format!("{scheme}://{lan_host}:{port}"),
                        format!(
                            "COUNTIMO_BIND=0.0.0.0:{port}\n# Buka firewall TCP/{port} hanya untuk subnet LAN kantor"
                        ),
                    )
                }
                NetworkMode::CloudflaredTunnel => {
                    let host = hostname.clone().ok_or_else(|| {
                        ServerError::Validation(
                            "public_hostname wajib diisi untuk mode Cloudflared Tunnel".to_owned(),
                        )
                    })?;
                    let yaml = format!(
                        "tunnel: countimo-umkm\ningress:\n  - hostname: {host}\n    service: http://127.0.0.1:{port}\n  - service: http_status:404\n"
                    );
                    (
                        "cloudflared".to_owned(),
                        "127.0.0.1".to_owned(),
                        Some("cloudflared".to_owned()),
                        format!("https://{host}"),
                        yaml,
                    )
                }
                NetworkMode::Tailscale => {
                    let host = hostname
                        .clone()
                        .unwrap_or_else(|| "countimo-server.tailnet.ts.net".to_owned());
                    let cmd = format!(
                        "tailscale serve --bg https / http://127.0.0.1:{port}\n# URL Klien Desktop: https://{host}"
                    );
                    (
                        "tailscale".to_owned(),
                        "127.0.0.1".to_owned(),
                        Some("tailscale".to_owned()),
                        format!("https://{host}"),
                        cmd,
                    )
                }
            };

        let security_note_id = "Login Admin Server (Tier 0) tetap terkunci eksklusif di loopback 127.0.0.1/::1 dan otomatis menolak permintaan yang membawa header proxy (X-Forwarded-For / Forwarded / CF-Connecting-IP).".to_owned();

        let config_json = json!({
            "profile_id": profile_id,
            "mode": req.mode,
            "bind_host": bind_host,
            "bind_port": port,
            "tunnel_provider": tunnel_provider,
            "public_hostname": hostname,
            "tls_enabled": req.tls_enabled,
            "desktop_api_base_url": desktop_url,
            "generated_config_text": generated_config_text,
        });

        Ok(NetworkProfileConfig {
            profile_id,
            mode: req.mode,
            bind_host,
            bind_port: port,
            tunnel_provider,
            public_hostname: hostname,
            tls_enabled: req.tls_enabled,
            desktop_api_base_url: desktop_url,
            generated_config_text,
            security_note_id,
            config_json,
        })
    }

    pub async fn probe_endpoint(&self, host: &str, port: u16) -> NetworkProbeResult {
        self.runner.probe_tcp(host, port).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeProbeRunner {
        has_cloudflared: bool,
        has_tailscale: bool,
    }

    impl NetworkProbeRunner for FakeProbeRunner {
        fn run_version_cmd<'a>(
            &'a self,
            bin: &'a str,
            _args: &'a [&'a str],
        ) -> ProbeFuture<'a, Option<String>> {
            Box::pin(async move {
                match bin {
                    "cloudflared" if self.has_cloudflared => Some("cloudflared version 2026.1.0".into()),
                    "tailscale" if self.has_tailscale => Some("1.80.0".into()),
                    _ => None,
                }
            })
        }

        fn probe_tcp<'a>(&'a self, host: &'a str, port: u16) -> ProbeFuture<'a, NetworkProbeResult> {
            Box::pin(async move {
                NetworkProbeResult {
                    target: format!("{host}:{port}"),
                    reachable: true,
                    latency_ms: 2,
                    detail: "simulasi OK".into(),
                }
            })
        }
    }

    #[tokio::test]
    async fn network_wizard_detects_tunnels_and_generates_cloudflared_config() {
        let wizard = NetworkProfileWizard::new(Arc::new(FakeProbeRunner {
            has_cloudflared: true,
            has_tailscale: false,
        }));

        let status = wizard.detect_tunnels().await;
        assert!(status.cloudflared_available);
        assert!(!status.tailscale_available);

        let cfg = wizard
            .generate_profile(NetworkProfileRequest {
                mode: NetworkMode::CloudflaredTunnel,
                bind_port: 8443,
                public_hostname: Some("erp.toko-maju.id".into()),
                tls_enabled: true,
            })
            .expect("generate cloudflared profile");

        assert_eq!(cfg.bind_host, "127.0.0.1");
        assert!(cfg.generated_config_text.contains("erp.toko-maju.id"));
        assert!(cfg.generated_config_text.contains("http://127.0.0.1:8443"));

        let probe = wizard.probe_endpoint("127.0.0.1", 8443).await;
        assert!(probe.reachable);
    }
}
