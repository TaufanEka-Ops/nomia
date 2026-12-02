use std::cmp::Ordering;

use base64::Engine as _;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use chrono::{DateTime, Utc};
use countimo_types::{CountimoError, PreparedChallenge, SignedConfirmationApproval};
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use rand::rngs::OsRng;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Number, Value, json};
use sha2::{Digest, Sha256};

/// Default TTL in seconds for a server-issued `PreparedChallenge` (Decision 4A).
pub const CHALLENGE_TTL_SECONDS: i64 = 120;

fn cmp_utf16(a: &str, b: &str) -> Ordering {
    a.encode_utf16().cmp(b.encode_utf16())
}

fn canonical_number(n: &Number) -> String {
    if let Some(u) = n.as_u64() {
        return u.to_string();
    }
    if let Some(i) = n.as_i64() {
        return i.to_string();
    }
    if let Some(f) = n.as_f64() {
        if f == 0.0 {
            return "0".to_owned();
        }
        if f.is_finite() {
            return serde_json::to_string(&f).unwrap_or_else(|_| n.to_string());
        }
    }
    n.to_string()
}

/// Produces deterministic RFC 8785 canonical JSON string (UTF-16 key order, normalized numbers, no extra whitespace).
pub fn canonical_json_string(value: &Value) -> String {
    match value {
        Value::Null => "null".to_owned(),
        Value::Bool(b) => {
            if *b {
                "true".to_owned()
            } else {
                "false".to_owned()
            }
        }
        Value::Number(n) => canonical_number(n),
        Value::String(s) => serde_json::to_string(s).unwrap_or_else(|_| "\"\"".to_owned()),
        Value::Array(items) => {
            let parts: Vec<String> = items.iter().map(canonical_json_string).collect();
            format!("[{}]", parts.join(","))
        }
        Value::Object(map) => {
            let mut entries: Vec<(&str, &Value)> =
                map.iter().map(|(k, v)| (k.as_str(), v)).collect();
            entries.sort_by(|(a, _), (b, _)| cmp_utf16(a, b));
            let parts: Vec<String> = entries
                .into_iter()
                .map(|(k, v)| {
                    let key_json = serde_json::to_string(k).unwrap_or_else(|_| "\"\"".to_owned());
                    format!("{key_json}:{}", canonical_json_string(v))
                })
                .collect();
            format!("{{{}}}", parts.join(","))
        }
    }
}

/// Computes lowercase hex SHA-256 of the RFC 8785 canonical JSON representation.
pub fn canonical_payload_hash_hex(value: &Value) -> String {
    let canonical = canonical_json_string(value);
    let digest = Sha256::digest(canonical.as_bytes());
    hex::encode(digest)
}

/// Canonical byte message signed by both Server Ed25519 key and Desktop Device Ed25519 key.
pub fn challenge_signing_message(challenge_id: &str, canonical_payload_hash_hex: &str) -> Vec<u8> {
    format!("{challenge_id}:{canonical_payload_hash_hex}").into_bytes()
}

/// Signs arbitrary message bytes with an Ed25519 signing key and encodes signature as Base64.
pub fn sign_ed25519_b64(signing_key: &SigningKey, message: &[u8]) -> String {
    let signature = signing_key.sign(message);
    STANDARD.encode(signature.to_bytes())
}

/// Verifies a Base64-encoded Ed25519 signature against a Base64-encoded 32-byte public key.
pub fn verify_ed25519_b64(
    public_key_b64: &str,
    message: &[u8],
    signature_b64: &str,
) -> Result<(), CountimoError> {
    let pk_vec = STANDARD.decode(public_key_b64.trim()).map_err(|_| {
        CountimoError::Unauthorized("kunci publik Ed25519 tidak valid (base64)".to_owned())
    })?;
    let pk_bytes: [u8; 32] = pk_vec.try_into().map_err(|_| {
        CountimoError::Unauthorized("panjang kunci publik Ed25519 harus 32 byte".to_owned())
    })?;
    let verifying_key = VerifyingKey::from_bytes(&pk_bytes).map_err(|_| {
        CountimoError::Unauthorized("titik kurva kunci publik Ed25519 tidak valid".to_owned())
    })?;

    let sig_vec = STANDARD.decode(signature_b64.trim()).map_err(|_| {
        CountimoError::Forbidden("tanda tangan Ed25519 tidak valid (base64)".to_owned())
    })?;
    let sig_bytes: [u8; 64] = sig_vec.try_into().map_err(|_| {
        CountimoError::Forbidden("panjang tanda tangan Ed25519 harus 64 byte".to_owned())
    })?;
    let signature = Signature::from_bytes(&sig_bytes);

    verifying_key.verify(message, &signature).map_err(|_| {
        CountimoError::Forbidden("verifikasi tanda tangan Ed25519 gagal".to_owned())
    })
}

/// Signs `(challenge_id || payload_hash_hex)` for a `PreparedChallenge` or `SignedConfirmationApproval`.
pub fn sign_challenge_payload(
    signing_key: &SigningKey,
    challenge_id: &str,
    canonical_payload_hash_hex: &str,
) -> String {
    let msg = challenge_signing_message(challenge_id, canonical_payload_hash_hex);
    sign_ed25519_b64(signing_key, &msg)
}

/// Verifies the server Ed25519 signature on a `PreparedChallenge`.
pub fn verify_prepared_challenge_server_signature(
    server_public_key_b64: &str,
    challenge: &PreparedChallenge,
) -> Result<(), CountimoError> {
    let msg = challenge_signing_message(
        &challenge.challenge_id,
        &challenge.canonical_payload_hash_hex,
    );
    verify_ed25519_b64(server_public_key_b64, &msg, &challenge.server_signature_b64)
}

/// Verifies dual Ed25519 signatures (Server + Desktop Device), challenge ID/hash equality, and TTL.
pub fn verify_dual_confirmation_approval(
    server_public_key_b64: &str,
    device_public_key_b64: &str,
    challenge: &PreparedChallenge,
    approval: &SignedConfirmationApproval,
    now: DateTime<Utc>,
) -> Result<(), CountimoError> {
    if challenge.challenge_id != approval.challenge_id {
        return Err(CountimoError::Forbidden(
            "challenge_id persetujuan tidak cocok dengan tantangan server".to_owned(),
        ));
    }
    if challenge.canonical_payload_hash_hex != approval.canonical_payload_hash_hex {
        return Err(CountimoError::Forbidden(
            "hash payload kanonik berubah setelah pratinjau (indikasi TOCTOU)".to_owned(),
        ));
    }
    if now > challenge.expires_at {
        return Err(CountimoError::ValidationFailed(
            "token konfirmasi sudah kedaluwarsa (melebihi TTL 120 detik)".to_owned(),
        ));
    }

    verify_prepared_challenge_server_signature(server_public_key_b64, challenge)?;

    let msg = challenge_signing_message(
        &approval.challenge_id,
        &approval.canonical_payload_hash_hex,
    );
    verify_ed25519_b64(device_public_key_b64, &msg, &approval.device_signature_b64)
}

/// Ed25519 keypair wrapper for server challenge signing and EdDSA JWT issuance/verification.
#[derive(Clone)]
pub struct Ed25519KeyPair {
    key_id: String,
    signing_key: SigningKey,
}

impl Ed25519KeyPair {
    pub fn generate(key_id: impl Into<String>) -> Self {
        Self {
            key_id: key_id.into(),
            signing_key: SigningKey::generate(&mut OsRng),
        }
    }

    pub fn from_seed_bytes(key_id: impl Into<String>, seed: [u8; 32]) -> Self {
        Self {
            key_id: key_id.into(),
            signing_key: SigningKey::from_bytes(&seed),
        }
    }

    pub fn from_seed_hex(key_id: impl Into<String>, hex_seed: &str) -> Result<Self, CountimoError> {
        let raw = hex::decode(hex_seed.trim()).map_err(|_| {
            CountimoError::ValidationFailed("seed hex Ed25519 tidak valid".to_owned())
        })?;
        let seed: [u8; 32] = raw.try_into().map_err(|_| {
            CountimoError::ValidationFailed("panjang seed Ed25519 harus 32 byte".to_owned())
        })?;
        Ok(Self::from_seed_bytes(key_id, seed))
    }

    pub fn key_id(&self) -> &str {
        &self.key_id
    }

    pub fn public_key_b64(&self) -> String {
        STANDARD.encode(self.signing_key.verifying_key().to_bytes())
    }

    pub fn sign_challenge(&self, challenge_id: &str, canonical_payload_hash_hex: &str) -> String {
        sign_challenge_payload(&self.signing_key, challenge_id, canonical_payload_hash_hex)
    }

    pub fn sign_jwt<T: Serialize>(&self, claims: &T) -> Result<String, CountimoError> {
        let header_json = serde_json::to_vec(&json!({
            "alg": "EdDSA",
            "typ": "JWT",
            "kid": self.key_id,
        }))
        .map_err(|e| CountimoError::ValidationFailed(format!("gagal encode header JWT: {e}")))?;
        let payload_json = serde_json::to_vec(claims).map_err(|e| {
            CountimoError::ValidationFailed(format!("gagal encode klaim JWT: {e}"))
        })?;

        let signing_input = format!(
            "{}.{}",
            URL_SAFE_NO_PAD.encode(header_json),
            URL_SAFE_NO_PAD.encode(payload_json)
        );
        let sig = self.signing_key.sign(signing_input.as_bytes());
        Ok(format!(
            "{signing_input}.{}",
            URL_SAFE_NO_PAD.encode(sig.to_bytes())
        ))
    }
}

/// Verifies an EdDSA (`Ed25519`) JWT and checks `exp` if present in the claims JSON object.
pub fn verify_ed25519_jwt<T: DeserializeOwned>(
    public_key_b64: &str,
    token: &str,
    now_unix: i64,
) -> Result<T, CountimoError> {
    let parts: Vec<&str> = token.trim().split('.').collect();
    if parts.len() != 3 {
        return Err(CountimoError::Unauthorized(
            "format token JWT tidak valid".to_owned(),
        ));
    }

    let header_bytes = URL_SAFE_NO_PAD.decode(parts[0]).map_err(|_| {
        CountimoError::Unauthorized("header JWT tidak valid (base64url)".to_owned())
    })?;
    let header_val: Value = serde_json::from_slice(&header_bytes)
        .map_err(|_| CountimoError::Unauthorized("header JWT bukan JSON valid".to_owned()))?;
    if header_val["alg"].as_str() != Some("EdDSA") {
        return Err(CountimoError::Unauthorized(
            "algoritma JWT harus EdDSA".to_owned(),
        ));
    }

    let pk_vec = STANDARD.decode(public_key_b64.trim()).map_err(|_| {
        CountimoError::Unauthorized("kunci publik JWT tidak valid".to_owned())
    })?;
    let pk_bytes: [u8; 32] = pk_vec.try_into().map_err(|_| {
        CountimoError::Unauthorized("panjang kunci publik JWT harus 32 byte".to_owned())
    })?;
    let verifying_key = VerifyingKey::from_bytes(&pk_bytes).map_err(|_| {
        CountimoError::Unauthorized("kunci publik Ed25519 JWT rusak".to_owned())
    })?;

    let sig_vec = URL_SAFE_NO_PAD.decode(parts[2]).map_err(|_| {
        CountimoError::Unauthorized("tanda tangan JWT tidak valid (base64url)".to_owned())
    })?;
    let sig_bytes: [u8; 64] = sig_vec.try_into().map_err(|_| {
        CountimoError::Unauthorized("panjang tanda tangan JWT harus 64 byte".to_owned())
    })?;
    let signature = Signature::from_bytes(&sig_bytes);

    let signing_input = format!("{}.{}", parts[0], parts[1]);
    verifying_key
        .verify(signing_input.as_bytes(), &signature)
        .map_err(|_| CountimoError::Unauthorized("tanda tangan token JWT tidak sah".to_owned()))?;

    let payload_bytes = URL_SAFE_NO_PAD.decode(parts[1]).map_err(|_| {
        CountimoError::Unauthorized("payload JWT tidak valid (base64url)".to_owned())
    })?;
    let payload_val: Value = serde_json::from_slice(&payload_bytes)
        .map_err(|_| CountimoError::Unauthorized("payload JWT bukan JSON valid".to_owned()))?;

    if let Some(exp) = payload_val.get("exp").and_then(Value::as_i64)
        && now_unix >= exp
    {
        return Err(CountimoError::Unauthorized(
            "sesi token JWT sudah kedaluwarsa".to_owned(),
        ));
    }

    serde_json::from_value(payload_val).map_err(|e| {
        CountimoError::Unauthorized(format!("klaim principal JWT tidak lengkap: {e}"))
    })
}

