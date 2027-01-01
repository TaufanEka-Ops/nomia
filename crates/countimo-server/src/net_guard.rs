//! Centralized outbound URL/IP validation to prevent SSRF across webhooks, MCP pings, and integrations.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::time::Duration;

use reqwest::{Client, Url, redirect::Policy};

use crate::error::ServerError;

/// Returns `true` only when the operator explicitly opts in to loopback outbound calls
/// (intended strictly for local automated tests or controlled single-host development).
pub fn allow_loopback_outbound() -> bool {
    std::env::var("COUNTIMO_ALLOW_LOOPBACK_OUTBOUND")
        .ok()
        .is_some_and(|v| v.trim() == "1" || v.trim().eq_ignore_ascii_case("true"))
}

fn is_blocked_ipv4(ip: Ipv4Addr, allow_loopback: bool) -> bool {
    let octets = ip.octets();
    if ip.is_loopback() {
        return !allow_loopback;
    }
    ip.is_private()
        || ip.is_link_local()
        || ip.is_multicast()
        || ip.is_broadcast()
        || ip.is_unspecified()
        || ip.is_documentation()
        // 0.0.0.0/8 ("this host on this network")
        || octets[0] == 0
        // 100.64.0.0/10 (Carrier-Grade NAT / Tailscale)
        || (octets[0] == 100 && (64..=127).contains(&octets[1]))
        // 198.18.0.0/15 (Benchmarking)
        || (octets[0] == 198 && (octets[1] == 18 || octets[1] == 19))
        // 240.0.0.0/4 (Reserved)
        || octets[0] >= 240
}

fn is_blocked_ipv6(ip: Ipv6Addr, allow_loopback: bool) -> bool {
    if let Some(v4) = ip.to_ipv4_mapped() {
        return is_blocked_ipv4(v4, allow_loopback);
    }
    if ip.is_loopback() {
        return !allow_loopback;
    }
    let seg0 = ip.segments()[0];
    let seg1 = ip.segments()[1];
    ip.is_unspecified()
        || ip.is_multicast()
        // fc00::/7 (Unique Local Address)
        || (seg0 & 0xfe00) == 0xfc00
        // fe80::/10 (Link-Local)
        || (seg0 & 0xffc0) == 0xfe80
        // fec0::/10 (Deprecated Site-Local)
        || (seg0 & 0xffc0) == 0xfec0
        // 64:ff9b::/96 & 64:ff9b:1::/48 (NAT64 transition)
        || (seg0 == 0x0064 && seg1 == 0xff9b)
        // 2002::/16 (6to4 transition)
        || seg0 == 0x2002
        // 2001::/32 (Teredo transition)
        || (seg0 == 0x2001 && seg1 == 0x0000)
        // 2001:db8::/32 (Documentation)
        || (seg0 == 0x2001 && seg1 == 0x0db8)
}

pub fn is_blocked_ip(ip: IpAddr, allow_loopback: bool) -> bool {
    match ip {
        IpAddr::V4(v4) => is_blocked_ipv4(v4, allow_loopback),
        IpAddr::V6(v6) => is_blocked_ipv6(v6, allow_loopback),
    }
}

/// Pure host/literal-IP validation (no DNS resolution), useful for fast unit tests.
pub fn validate_url_syntax(raw_url: &str, allow_loopback: bool) -> Result<Url, ServerError> {
    let trimmed = raw_url.trim();
    let parsed = Url::parse(trimmed)
        .map_err(|_| ServerError::Validation("URL keluar tidak valid".to_owned()))?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err(ServerError::Validation(
            "hanya skema http:// dan https:// yang diizinkan untuk permintaan keluar".to_owned(),
        ));
    }
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err(ServerError::Validation(
            "URL keluar tidak boleh memuat kredensial tertanam (user:pass@)".to_owned(),
        ));
    }
    let host = parsed
        .host_str()
        .ok_or_else(|| ServerError::Validation("host pada URL keluar wajib diisi".to_owned()))?;
    let host_lc = host.to_ascii_lowercase();
    let bare_host = host_lc
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .unwrap_or(&host_lc);

    if let Ok(ip) = bare_host.parse::<IpAddr>() {
        if is_blocked_ip(ip, allow_loopback) {
            return Err(ServerError::Forbidden(format!(
                "akses keluar ke alamat IP internal/terlarang ({ip}) diblokir (anti-SSRF)"
            )));
        }
        return Ok(parsed);
    }

    if bare_host == "localhost" || bare_host.ends_with(".localhost") {
        if !allow_loopback {
            return Err(ServerError::Forbidden(
                "akses keluar ke localhost diblokir (anti-SSRF)".to_owned(),
            ));
        }
        return Ok(parsed);
    }

    if bare_host.ends_with(".local")
        || bare_host.ends_with(".internal")
        || bare_host == "metadata.google.internal"
    {
        return Err(ServerError::Forbidden(
            "akses keluar ke domain internal/metadata diblokir (anti-SSRF)".to_owned(),
        ));
    }

    Ok(parsed)
}

/// Validates an outbound URL including DNS resolution to block private, loopback, link-local,
/// metadata, and reserved destination IPs.
pub async fn validate_outbound_url(
    raw_url: &str,
    allow_loopback: bool,
) -> Result<Url, ServerError> {
    let parsed = validate_url_syntax(raw_url, allow_loopback)?;
    let host = parsed
        .host_str()
        .ok_or_else(|| ServerError::Validation("host pada URL keluar wajib diisi".to_owned()))?;
    let bare_host = host
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .unwrap_or(host);
    if bare_host.parse::<IpAddr>().is_ok() {
        return Ok(parsed);
    }
    let port = parsed.port_or_known_default().unwrap_or(443);
    let addrs = tokio::net::lookup_host((bare_host, port))
        .await
        .map_err(|_| ServerError::Validation("gagal me-resolve hostname URL keluar".to_owned()))?;
    let mut saw_any = false;
    for addr in addrs {
        saw_any = true;
        if is_blocked_ip(addr.ip(), allow_loopback) {
            return Err(ServerError::Forbidden(format!(
                "hostname URL keluar mengarah ke alamat IP internal/terlarang ({}) (anti-SSRF)",
                addr.ip()
            )));
        }
    }
    if !saw_any {
        return Err(ServerError::Validation(
            "hostname URL keluar tidak menghasilkan alamat IP".to_owned(),
        ));
    }
    Ok(parsed)
}

/// Builds a hardened `reqwest::Client` that refuses redirects (preventing 302 SSRF bypasses)
/// and enforces an explicit request timeout.
pub fn build_safe_http_client(timeout: Duration) -> Result<Client, ServerError> {
    Client::builder()
        .timeout(timeout)
        .redirect(Policy::none())
        .build()
        .map_err(|err| ServerError::Internal(format!("gagal membuat klien HTTP aman: {err}")))
}

/// Validates an outbound URL via DNS once, rejects blocked IPs, and pins the resolved
/// `SocketAddr` inside the returned `reqwest::Client` to prevent DNS-rebinding TOCTOU attacks.
pub async fn build_pinned_http_client(
    raw_url: &str,
    allow_loopback: bool,
    timeout: Duration,
) -> Result<(Client, Url), ServerError> {
    let parsed = validate_url_syntax(raw_url, allow_loopback)?;
    let host = parsed
        .host_str()
        .ok_or_else(|| ServerError::Validation("host pada URL keluar wajib diisi".to_owned()))?;
    let bare_host = host
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .unwrap_or(host);
    let port = parsed.port_or_known_default().unwrap_or(443);

    if bare_host.parse::<IpAddr>().is_ok() {
        let client = build_safe_http_client(timeout)?;
        return Ok((client, parsed));
    }

    let addrs = tokio::net::lookup_host((bare_host, port))
        .await
        .map_err(|_| ServerError::Validation("gagal me-resolve hostname URL keluar".to_owned()))?;
    let mut pinned: Option<SocketAddr> = None;
    for addr in addrs {
        if is_blocked_ip(addr.ip(), allow_loopback) {
            return Err(ServerError::Forbidden(format!(
                "hostname URL keluar mengarah ke alamat IP internal/terlarang ({}) (anti-SSRF)",
                addr.ip()
            )));
        }
        if pinned.is_none() {
            pinned = Some(addr);
        }
    }
    let Some(pinned_addr) = pinned else {
        return Err(ServerError::Validation(
            "hostname URL keluar tidak menghasilkan alamat IP".to_owned(),
        ));
    };
    let client = Client::builder()
        .timeout(timeout)
        .redirect(Policy::none())
        .resolve(bare_host, pinned_addr)
        .build()
        .map_err(|err| ServerError::Internal(format!("gagal membuat klien HTTP aman: {err}")))?;
    Ok((client, parsed))
}

/// Reads an HTTP response body up to `max_bytes` chunks to avoid unbounded memory exhaustion.
pub async fn read_bounded_bytes(
    mut response: reqwest::Response,
    max_bytes: usize,
) -> Result<Vec<u8>, ServerError> {
    let mut buf = Vec::with_capacity(max_bytes.min(16 * 1024));
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|_| ServerError::Validation("gagal membaca body respons keluar".to_owned()))?
    {
        let remaining = max_bytes.saturating_sub(buf.len());
        if remaining == 0 {
            break;
        }
        let take = chunk.len().min(remaining);
        buf.extend_from_slice(&chunk[..take]);
        if buf.len() >= max_bytes {
            break;
        }
    }
    Ok(buf)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_ssrf_schemes_loopback_private_metadata_and_ipv4_mapped() {
        let blocked = [
            "file:///etc/passwd",
            "ftp://example.com/file",
            "http://user:pass@example.com/",
            "http://127.0.0.1:8443/api/v0/health",
            "http://127.0.0.2/",
            "http://[::1]:8443/",
            "http://[::ffff:127.0.0.1]:8443/",
            "http://localhost:8443/",
            "http://169.254.169.254/latest/meta-data/",
            "http://metadata.google.internal/",
            "http://10.0.0.1/admin",
            "http://172.16.5.4/",
            "http://192.168.1.1/",
            "http://100.64.0.1/",
            "http://0.0.0.0:8443/",
            "http://printer.local/",
            "http://service.internal/",
            "http://[::ffff:169.254.169.254]/",
            "http://[fe80::1]/",
            "http://[fc00::1]/",
            "http://[fec0::1]/",
            "http://[64:ff9b::127.0.0.1]/",
            "http://[2002:7f00:1::]/",
            "http://[2001:0::1]/",
            "http://[2001:db8::1]/",
        ];
        for url in blocked {
            assert!(
                validate_url_syntax(url, false).is_err(),
                "expected blocked SSRF URL: {url}"
            );
        }

        assert!(validate_url_syntax("https://93.184.216.34/webhook", false).is_ok());
        assert!(validate_url_syntax("https://hooks.example.com/nomia", false).is_ok());
        assert!(validate_url_syntax("http://127.0.0.1:9999/hook", true).is_ok());
        assert!(validate_url_syntax("http://169.254.169.254/", true).is_err());
    }
}
