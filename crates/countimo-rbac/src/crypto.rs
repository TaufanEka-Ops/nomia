//! Authenticated encryption at rest (AES-256-GCM + HKDF-SHA256 via `ring`).
//!
//! Envelope format: `v1:<nonce_b64url>:<ciphertext_and_tag_b64url>`.
//! Each secret domain (`totp`, `doc_password`, `webhook_secret`) derives its own
//! 256-bit subkey via HKDF-SHA256 and binds the purpose as GCM AAD to prevent
//! cross-column ciphertext substitution.

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD as B64_URL;
use rand::RngCore;
use rand::rngs::OsRng;
use ring::aead::{AES_256_GCM, Aad, LessSafeKey, NONCE_LEN, Nonce, UnboundKey};
use ring::hkdf::{HKDF_SHA256, KeyType, Salt};
#[cfg(debug_assertions)]
use sha2::{Digest, Sha256};
use zeroize::Zeroizing;

use crate::RbacError;

pub const ENVELOPE_PREFIX: &str = "v1:";
pub const PURPOSE_TOTP: &str = "nomia:totp_secret:v1";
pub const PURPOSE_DOC_PASSWORD: &str = "nomia:doc_password:v1";
pub const PURPOSE_WEBHOOK_SECRET: &str = "nomia:webhook_secret:v1";

struct Aes256KeyType;

impl KeyType for Aes256KeyType {
    fn len(&self) -> usize {
        32
    }
}

#[derive(Clone)]
pub struct SecretCipher {
    master_key: Zeroizing<[u8; 32]>,
}

impl std::fmt::Debug for SecretCipher {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecretCipher")
            .field("master_key", &"[REDACTED]")
            .finish()
    }
}

impl SecretCipher {
    pub fn from_bytes(key: [u8; 32]) -> Self {
        Self {
            master_key: Zeroizing::new(key),
        }
    }

    pub fn from_hex(raw_hex: &str) -> Result<Self, RbacError> {
        let bytes = Zeroizing::new(hex::decode(raw_hex.trim()).map_err(|_| {
            RbacError::Validation("COUNTIMO_MASTER_KEY_HEX bukan hex valid".to_owned())
        })?);
        let arr: [u8; 32] = bytes.as_slice().try_into().map_err(|_| {
            RbacError::Validation(
                "COUNTIMO_MASTER_KEY_HEX wajib tepat 32 byte (64 karakter hex)".to_owned(),
            )
        })?;
        Ok(Self::from_bytes(arr))
    }

    /// Loads `COUNTIMO_MASTER_KEY_HEX` strictly:
    /// - Malformed hex always returns `Err` (never silently ignored).
    /// - In release builds (`not(debug_assertions)`), missing `COUNTIMO_MASTER_KEY_HEX` returns `Err`
    ///   (fail-fast) so persistent DB secrets are never encrypted with an ephemeral random key.
    /// - In debug builds, falls back to `COUNTIMO_SERVER_SIGNING_KEY_HEX`-derived or deterministic dev key.
    pub fn from_env_checked() -> Result<Self, RbacError> {
        if let Ok(raw) = std::env::var("COUNTIMO_MASTER_KEY_HEX") {
            let trimmed = raw.trim();
            if !trimmed.is_empty() {
                return Self::from_hex(trimmed);
            }
        }
        #[cfg(not(debug_assertions))]
        {
            Err(RbacError::Validation(
                "COUNTIMO_MASTER_KEY_HEX wajib diisi (64 karakter hex / 32 byte) pada build produksi"
                    .to_owned(),
            ))
        }
        #[cfg(debug_assertions)]
        {
            if let Ok(signing_hex) = std::env::var("COUNTIMO_SERVER_SIGNING_KEY_HEX")
                && !signing_hex.trim().is_empty()
            {
                let derived: [u8; 32] =
                    Sha256::digest(format!("nomia-master-fallback:{signing_hex}").as_bytes())
                        .into();
                return Ok(Self::from_bytes(derived));
            }
            let dev_key: [u8; 32] =
                Sha256::digest(b"nomia-dev-only-insecure-master-key-do-not-use-in-prod").into();
            Ok(Self::from_bytes(dev_key))
        }
    }

    /// Convenience wrapper over [`Self::from_env_checked`] for dev/test constructors.
    /// Production server startup MUST call [`Self::from_env_checked`] directly.
    pub fn from_env() -> Self {
        Self::from_env_checked().expect(
            "COUNTIMO_MASTER_KEY_HEX wajib dikonfigurasi dengan benar (64 karakter hex / 32 byte)",
        )
    }

    pub fn from_optional_hex(raw_hex: Option<&str>) -> Result<Self, RbacError> {
        match raw_hex.map(str::trim).filter(|s| !s.is_empty()) {
            Some(hex_str) => Self::from_hex(hex_str),
            None => Ok(Self::from_env()),
        }
    }

    pub fn is_encrypted(value: &str) -> bool {
        value.starts_with(ENVELOPE_PREFIX)
    }

    fn derive_subkey(&self, purpose: &str) -> Result<LessSafeKey, RbacError> {
        let salt = Salt::new(HKDF_SHA256, b"nomia-aead-hkdf-salt-v1");
        let prk = salt.extract(self.master_key.as_slice());
        let info = [purpose.as_bytes()];
        let okm = prk
            .expand(&info, Aes256KeyType)
            .map_err(|_| RbacError::Storage("HKDF expand gagal".to_owned()))?;
        let mut raw_key = Zeroizing::new([0u8; 32]);
        okm.fill(raw_key.as_mut())
            .map_err(|_| RbacError::Storage("HKDF fill gagal".to_owned()))?;
        let unbound = UnboundKey::new(&AES_256_GCM, raw_key.as_slice())
            .map_err(|_| RbacError::Storage("gagal inisialisasi AES-256-GCM".to_owned()))?;
        Ok(LessSafeKey::new(unbound))
    }

    pub fn encrypt(&self, purpose: &str, plaintext: &[u8]) -> Result<String, RbacError> {
        let key = self.derive_subkey(purpose)?;
        let mut nonce_bytes = [0u8; NONCE_LEN];
        OsRng.fill_bytes(&mut nonce_bytes);
        let nonce = Nonce::assume_unique_for_key(nonce_bytes);
        let mut buf = Zeroizing::new(plaintext.to_vec());
        key.seal_in_place_append_tag(nonce, Aad::from(purpose.as_bytes()), &mut *buf)
            .map_err(|_| RbacError::Storage("enkripsi AEAD gagal".to_owned()))?;
        Ok(format!(
            "{ENVELOPE_PREFIX}{}:{}",
            B64_URL.encode(nonce_bytes),
            B64_URL.encode(buf.as_slice())
        ))
    }

    pub fn encrypt_str(&self, purpose: &str, plaintext: &str) -> Result<String, RbacError> {
        self.encrypt(purpose, plaintext.as_bytes())
    }

    pub fn decrypt(&self, purpose: &str, envelope: &str) -> Result<Zeroizing<Vec<u8>>, RbacError> {
        let rest = envelope.strip_prefix(ENVELOPE_PREFIX).ok_or_else(|| {
            RbacError::Validation("format secret terenkripsi tidak valid".to_owned())
        })?;
        let (nonce_b64, ct_b64) = rest.split_once(':').ok_or_else(|| {
            RbacError::Validation("struktur envelope AEAD tidak valid".to_owned())
        })?;
        let nonce_raw = B64_URL
            .decode(nonce_b64)
            .map_err(|_| RbacError::Validation("nonce AEAD tidak valid".to_owned()))?;
        let nonce_arr: [u8; NONCE_LEN] = nonce_raw
            .try_into()
            .map_err(|_| RbacError::Validation("panjang nonce AEAD tidak valid".to_owned()))?;
        let mut ct = Zeroizing::new(
            B64_URL
                .decode(ct_b64)
                .map_err(|_| RbacError::Validation("ciphertext AEAD tidak valid".to_owned()))?,
        );
        let key = self.derive_subkey(purpose)?;
        let nonce = Nonce::assume_unique_for_key(nonce_arr);
        let plain = key
            .open_in_place(nonce, Aad::from(purpose.as_bytes()), ct.as_mut())
            .map_err(|_| {
                RbacError::Unauthorized(
                    "dekripsi secret AEAD gagal (kunci salah atau data dimodifikasi)".to_owned(),
                )
            })?;
        Ok(Zeroizing::new(plain.to_vec()))
    }

    /// Decrypts a `v1:` envelope, or returns legacy plaintext bytes if not yet re-encrypted.
    /// All new writes MUST always use [`Self::encrypt`] / [`Self::encrypt_str`].
    pub fn decrypt_or_legacy(
        &self,
        purpose: &str,
        stored: &str,
    ) -> Result<Zeroizing<String>, RbacError> {
        if Self::is_encrypted(stored) {
            let bytes = self.decrypt(purpose, stored)?;
            let text = String::from_utf8(bytes.to_vec()).map_err(|_| {
                RbacError::Validation("hasil dekripsi bukan UTF-8 valid".to_owned())
            })?;
            Ok(Zeroizing::new(text))
        } else {
            Ok(Zeroizing::new(stored.to_owned()))
        }
    }

    pub fn decrypt_bytes_or_legacy(
        &self,
        purpose: &str,
        stored: &[u8],
    ) -> Result<Zeroizing<Vec<u8>>, RbacError> {
        if let Ok(as_str) = std::str::from_utf8(stored)
            && Self::is_encrypted(as_str)
        {
            return self.decrypt(purpose, as_str);
        }
        Ok(Zeroizing::new(stored.to_vec()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aead_round_trip_and_aad_and_tamper_detection() {
        let cipher = SecretCipher::from_bytes([0x42u8; 32]);
        let enc1 = cipher
            .encrypt_str(PURPOSE_TOTP, "JBSWY3DPEHPK3PXP")
            .unwrap();
        let enc2 = cipher
            .encrypt_str(PURPOSE_TOTP, "JBSWY3DPEHPK3PXP")
            .unwrap();
        assert!(SecretCipher::is_encrypted(&enc1));
        assert_ne!(enc1, enc2, "random nonce must produce distinct ciphertexts");
        assert!(!enc1.contains("JBSWY3DPEHPK3PXP"));

        let dec = cipher.decrypt_or_legacy(PURPOSE_TOTP, &enc1).unwrap();
        assert_eq!(dec.as_str(), "JBSWY3DPEHPK3PXP");

        // Cross-purpose AAD mismatch must fail
        assert!(cipher.decrypt(PURPOSE_DOC_PASSWORD, &enc1).is_err());

        // Wrong master key must fail
        let other = SecretCipher::from_bytes([0x99u8; 32]);
        assert!(other.decrypt(PURPOSE_TOTP, &enc1).is_err());

        // Tampered ciphertext must fail
        let mut tampered = enc1.clone().into_bytes();
        let last = tampered.len() - 1;
        tampered[last] = if tampered[last] == b'A' { b'B' } else { b'A' };
        let tampered_str = String::from_utf8(tampered).unwrap();
        assert!(cipher.decrypt(PURPOSE_TOTP, &tampered_str).is_err());

        // Legacy plaintext fallback for migration reads
        let legacy = cipher
            .decrypt_or_legacy(PURPOSE_TOTP, "LEGACY_SECRET")
            .unwrap();
        assert_eq!(legacy.as_str(), "LEGACY_SECRET");
    }
}
