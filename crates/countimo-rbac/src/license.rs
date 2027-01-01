//! Offline-first Ed25519 signed commercial license verification (`nomia.lic`).

use chrono::{DateTime, Utc};
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use serde::{Deserialize, Serialize};

use crate::RbacError;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LicensePayload {
    pub org_name: String,
    pub max_companies: u32,
    pub max_active_devices: u32,
    #[serde(default)]
    pub enabled_modules: Vec<String>,
    pub expires_at: DateTime<Utc>,
    #[serde(default = "default_grace_days")]
    pub grace_days: u32,
}

fn default_grace_days() -> u32 {
    14
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LicenseEnvelope {
    /// Canonical JSON bytes (UTF-8 string) of [`LicensePayload`] covered by `signature_hex`.
    pub payload_json: String,
    /// Hex-encoded 64-byte Ed25519 signature over `payload_json.as_bytes()`.
    pub signature_hex: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LicenseStatus {
    Valid,
    GracePeriod { days_remaining: i64 },
    Expired,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifiedLicense {
    pub payload: LicensePayload,
    pub status: LicenseStatus,
}

impl VerifiedLicense {
    /// Returns `true` when the license expired beyond its grace period (enforce read-only mode).
    pub fn is_read_only(&self) -> bool {
        self.status == LicenseStatus::Expired
    }

    pub fn check_company_quota(&self, active_companies: u32) -> Result<(), RbacError> {
        if active_companies >= self.payload.max_companies {
            return Err(RbacError::Forbidden(format!(
                "batas maksimum perusahaan ({}) pada lisensi '{}' telah tercapai",
                self.payload.max_companies, self.payload.org_name
            )));
        }
        Ok(())
    }

    pub fn check_device_quota(&self, active_devices: u32) -> Result<(), RbacError> {
        if active_devices >= self.payload.max_active_devices {
            return Err(RbacError::Forbidden(format!(
                "batas maksimum perangkat aktif ({}) pada lisensi '{}' telah tercapai",
                self.payload.max_active_devices, self.payload.org_name
            )));
        }
        Ok(())
    }
}

/// Returns the vendor verifying key embedded at compile time (preferred in production),
/// falling back to the runtime env var only when no embedded key was compiled in.
pub fn resolve_license_verifying_key_hex(runtime_env: Option<&str>) -> Option<String> {
    if let Some(embedded) = option_env!("NOMIA_EMBEDDED_LICENSE_PUBKEY_HEX")
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        return Some(embedded.to_owned());
    }
    runtime_env
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

pub fn sign_license_payload(
    payload: &LicensePayload,
    signing_key: &SigningKey,
) -> Result<LicenseEnvelope, RbacError> {
    let payload_json = serde_json::to_string(payload)
        .map_err(|e| RbacError::Validation(format!("gagal serialisasi lisensi: {e}")))?;
    let sig = signing_key.sign(payload_json.as_bytes());
    Ok(LicenseEnvelope {
        payload_json,
        signature_hex: hex::encode(sig.to_bytes()),
    })
}

pub fn verify_license_json(
    raw_json: &str,
    pubkey_hex: &str,
    now: DateTime<Utc>,
) -> Result<VerifiedLicense, RbacError> {
    let pk_bytes = hex::decode(pubkey_hex.trim()).map_err(|_| {
        RbacError::Validation("COUNTIMO_LICENSE_PUBLIC_KEY_HEX bukan hex valid".to_owned())
    })?;
    let pk_arr: [u8; 32] = pk_bytes.try_into().map_err(|_| {
        RbacError::Validation(
            "COUNTIMO_LICENSE_PUBLIC_KEY_HEX wajib tepat 32 byte (64 karakter hex)".to_owned(),
        )
    })?;
    let verifying_key = VerifyingKey::from_bytes(&pk_arr).map_err(|_| {
        RbacError::Validation("kunci publik Ed25519 lisensi tidak valid".to_owned())
    })?;

    let envelope: LicenseEnvelope = serde_json::from_str(raw_json).map_err(|_| {
        RbacError::Validation("format berkas lisensi nomia.lic tidak valid".to_owned())
    })?;

    let sig_bytes = hex::decode(envelope.signature_hex.trim())
        .map_err(|_| RbacError::Unauthorized("tanda tangan lisensi bukan hex valid".to_owned()))?;
    let sig_arr: [u8; 64] = sig_bytes.try_into().map_err(|_| {
        RbacError::Unauthorized("panjang tanda tangan Ed25519 lisensi tidak valid".to_owned())
    })?;
    let sig = Signature::from_bytes(&sig_arr);

    verifying_key
        .verify(envelope.payload_json.as_bytes(), &sig)
        .map_err(|_| {
            RbacError::Unauthorized(
                "verifikasi tanda tangan Ed25519 lisensi gagal (berkas dimodifikasi)".to_owned(),
            )
        })?;

    let payload: LicensePayload = serde_json::from_str(&envelope.payload_json)
        .map_err(|_| RbacError::Validation("isi payload lisensi tidak valid".to_owned()))?;

    let status = if now <= payload.expires_at {
        LicenseStatus::Valid
    } else {
        let grace_end = payload.expires_at + chrono::Duration::days(i64::from(payload.grace_days));
        if now <= grace_end {
            let days_remaining = (grace_end - now).num_days().max(0);
            LicenseStatus::GracePeriod { days_remaining }
        } else {
            LicenseStatus::Expired
        }
    };

    Ok(VerifiedLicense { payload, status })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ed25519_license_verifies_grace_period_expiry_and_rejects_tampering() {
        let sk = SigningKey::from_bytes(&[0x33u8; 32]);
        let pk_hex = hex::encode(sk.verifying_key().to_bytes());
        let base_time = DateTime::parse_from_rfc3339("2026-12-01T00:00:00Z")
            .unwrap()
            .with_timezone(&Utc);
        let payload = LicensePayload {
            org_name: "PT Contoh UMKM".to_owned(),
            max_companies: 2,
            max_active_devices: 10,
            enabled_modules: vec!["Accounting".to_owned(), "Selling".to_owned()],
            expires_at: base_time + chrono::Duration::days(30),
            grace_days: 14,
        };
        let env = sign_license_payload(&payload, &sk).unwrap();
        let raw = serde_json::to_string(&env).unwrap();

        let valid = verify_license_json(&raw, &pk_hex, base_time).unwrap();
        assert_eq!(valid.status, LicenseStatus::Valid);
        assert_eq!(valid.payload.max_active_devices, 10);

        // Within grace period
        let grace_now = payload.expires_at + chrono::Duration::days(5);
        let grace = verify_license_json(&raw, &pk_hex, grace_now).unwrap();
        assert!(matches!(grace.status, LicenseStatus::GracePeriod { .. }));

        // Past grace period
        let expired_now = payload.expires_at + chrono::Duration::days(20);
        let expired = verify_license_json(&raw, &pk_hex, expired_now).unwrap();
        assert_eq!(expired.status, LicenseStatus::Expired);

        // Tamper 1 field -> MUST fail
        let mut tampered_env = env.clone();
        tampered_env.payload_json = tampered_env
            .payload_json
            .replace("\"max_active_devices\":10", "\"max_active_devices\":999");
        let tampered_raw = serde_json::to_string(&tampered_env).unwrap();
        assert!(verify_license_json(&tampered_raw, &pk_hex, base_time).is_err());
    }
}
