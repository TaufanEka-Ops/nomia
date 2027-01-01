//! Security HTTP middleware: response security headers and per-IP sliding-window auth rate limiting.

use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::Json;
use axum::extract::{ConnectInfo, Request, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use serde_json::json;

const DEFAULT_AUTH_RATE_LIMIT_PER_MIN: usize = 30;
const WINDOW_DURATION: Duration = Duration::from_secs(60);

/// Zero-dependency per-IP sliding-window rate limiter for authentication endpoints.
#[derive(Debug)]
pub struct AuthRateLimiter {
    max_per_window: usize,
    buckets: Mutex<HashMap<IpAddr, Vec<Instant>>>,
}

impl AuthRateLimiter {
    pub fn new(max_per_window: usize) -> Self {
        Self {
            max_per_window,
            buckets: Mutex::new(HashMap::new()),
        }
    }

    pub fn from_env() -> Self {
        let max_per_min = std::env::var("COUNTIMO_AUTH_RATE_LIMIT_PER_MIN")
            .ok()
            .and_then(|v| v.trim().parse::<usize>().ok())
            .unwrap_or(DEFAULT_AUTH_RATE_LIMIT_PER_MIN);
        Self::new(max_per_min)
    }

    /// Returns `Ok(())` if allowed, or `Err(retry_after_secs)` if the IP exceeded the window limit.
    pub fn check_and_record(&self, ip: IpAddr, now: Instant) -> Result<(), u64> {
        if self.max_per_window == 0 {
            return Ok(());
        }
        let mut buckets = self.buckets.lock().unwrap_or_else(|e| e.into_inner());
        let cutoff = now.checked_sub(WINDOW_DURATION).unwrap_or(now);

        // Opportunistic cleanup when the table grows to prevent unbounded memory growth.
        if buckets.len() > 2048 {
            buckets.retain(|_, hits| {
                hits.retain(|t| *t >= cutoff);
                !hits.is_empty()
            });
        }

        let hits = buckets.entry(ip).or_default();
        hits.retain(|t| *t >= cutoff);
        if hits.len() >= self.max_per_window {
            let oldest = hits.first().copied().unwrap_or(now);
            let elapsed = now.saturating_duration_since(oldest);
            let retry_after = WINDOW_DURATION.saturating_sub(elapsed).as_secs().max(1);
            return Err(retry_after);
        }
        hits.push(now);
        Ok(())
    }
}

fn is_rate_limited_auth_path(path: &str) -> bool {
    matches!(
        path,
        "/api/v1/auth/login"
            | "/api/v1/auth/register"
            | "/api/v1/auth/refresh"
            | "/api/v1/auth/challenge"
            | "/api/v1/auth/bootstrap"
            | "/api/v1/auth/bootstrap/totp-enroll"
            | "/api/v1/auth/totp/enroll"
            | "/api/v1/auth/totp/verify"
            | "/api/v1/auth/totp/disable"
            | "/api/v1/auth/security-pin"
            | "/api/v1/auth/devices/register"
            | "/api/v1/ai/tools/execute"
    ) || path.starts_with("/api/v1/admin/")
}

pub async fn auth_rate_limit_middleware(
    State(limiter): State<Arc<AuthRateLimiter>>,
    req: Request,
    next: Next,
) -> Response {
    if is_rate_limited_auth_path(req.uri().path()) {
        let ip = req
            .extensions()
            .get::<ConnectInfo<SocketAddr>>()
            .map(|ConnectInfo(addr)| addr.ip())
            .unwrap_or(IpAddr::from([127, 0, 0, 1]));
        if let Err(retry_after) = limiter.check_and_record(ip, Instant::now()) {
            let mut resp = (
                StatusCode::TOO_MANY_REQUESTS,
                Json(json!({
                    "code": "TOO_MANY_REQUESTS",
                    "error": "terlalu banyak percobaan autentikasi dari alamat IP ini; coba lagi sebentar",
                    "retry_after_secs": retry_after,
                })),
            )
                .into_response();
            if let Ok(val) = HeaderValue::from_str(&retry_after.to_string()) {
                resp.headers_mut().insert(header::RETRY_AFTER, val);
            }
            return resp;
        }
    }
    next.run(req).await
}

/// Enforces read-only mode on mutating ERP routes when the server license expired past its grace period.
/// Auth and Admin endpoints stay accessible so operators can inspect, export data, or renew licenses.
pub async fn license_read_only_middleware(
    State(read_only): State<Arc<AtomicBool>>,
    req: Request,
    next: Next,
) -> Response {
    if read_only.load(Ordering::Relaxed)
        && matches!(
            *req.method(),
            axum::http::Method::POST | axum::http::Method::PUT | axum::http::Method::DELETE
        )
    {
        let path = req.uri().path();
        let is_erp_mutation = path.starts_with("/api/v1/docs/")
            || path.starts_with("/api/v1/trees/")
            || path == "/api/v1/ai/tools/execute"
            || path == "/api/v1/bulk-update";
        if is_erp_mutation {
            return (
                StatusCode::FORBIDDEN,
                Json(json!({
                    "code": "LICENSE_EXPIRED",
                    "error": "lisensi Nomia telah melewati masa tenggang (mode baca-saja); hubungi administrator untuk perpanjangan",
                })),
            )
                .into_response();
        }
    }
    next.run(req).await
}

/// Applies strict security headers to all API HTTP responses.
pub async fn security_headers_middleware(req: Request, next: Next) -> Response {
    let is_api = req.uri().path().starts_with("/api/");
    let is_https = req
        .headers()
        .get("x-forwarded-proto")
        .and_then(|v| v.to_str().ok())
        .is_some_and(|p| p.eq_ignore_ascii_case("https"))
        || req.uri().scheme_str() == Some("https");
    let mut resp = next.run(req).await;
    let headers = resp.headers_mut();
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
    headers.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    if is_api {
        headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    }
    if is_https {
        headers.insert(
            header::STRICT_TRANSPORT_SECURITY,
            HeaderValue::from_static("max-age=31536000; includeSubDomains"),
        );
    }
    resp
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rate_limiter_blocks_burst_and_recovers_after_window() {
        let limiter = AuthRateLimiter::new(3);
        let ip = IpAddr::from([203, 0, 113, 10]);
        let other_ip = IpAddr::from([203, 0, 113, 11]);
        let t0 = Instant::now();

        assert!(limiter.check_and_record(ip, t0).is_ok());
        assert!(limiter.check_and_record(ip, t0).is_ok());
        assert!(limiter.check_and_record(ip, t0).is_ok());
        assert!(limiter.check_and_record(ip, t0).is_err());
        assert!(limiter.check_and_record(other_ip, t0).is_ok());

        let after_window = t0 + WINDOW_DURATION + Duration::from_secs(1);
        assert!(limiter.check_and_record(ip, after_window).is_ok());
    }
}
