//! Sub-Milestone 1A: Desktop Ed25519 Device Key & OS Keyring Tauri commands.

#[cfg(test)]
use std::collections::BTreeMap;
use std::sync::Arc;
#[cfg(test)]
use std::sync::Mutex;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as B64_STD;
use ed25519_dalek::{Signer, SigningKey, VerifyingKey};
use rand::RngCore;
use rand::rngs::OsRng;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use zeroize::Zeroizing;

pub const KEYRING_SERVICE: &str = "id.countimo.desktop.device_key";
pub const KEYRING_ACCOUNT: &str = "primary_ed25519_v1";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DeviceKeyDescriptor {
    pub device_id: String,
    pub public_key_ed25519_b64: String,
    pub fingerprint_sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SignedDeviceChallenge {
    pub device_id: String,
    pub public_key_ed25519_b64: String,
    pub signature_b64: String,
}

/// Seam abstracting OS Keyring storage so unit tests never mutate the developer's real keyring.
pub trait DeviceKeyAdapter: Send + Sync {
    fn load_secret_hex(&self, account: &str) -> Result<Option<Zeroizing<String>>, String>;
    fn save_secret_hex(&self, account: &str, secret_hex: &str) -> Result<(), String>;
}

impl<T: DeviceKeyAdapter + ?Sized> DeviceKeyAdapter for Arc<T> {
    fn load_secret_hex(&self, account: &str) -> Result<Option<Zeroizing<String>>, String> {
        (**self).load_secret_hex(account)
    }

    fn save_secret_hex(&self, account: &str, secret_hex: &str) -> Result<(), String> {
        (**self).save_secret_hex(account, secret_hex)
    }
}

#[derive(Debug, Default, Clone)]
pub struct KeyringDeviceKeyAdapter;

impl DeviceKeyAdapter for KeyringDeviceKeyAdapter {
    fn load_secret_hex(&self, account: &str) -> Result<Option<Zeroizing<String>>, String> {
        let entry = keyring::Entry::new(KEYRING_SERVICE, account)
            .map_err(|e| format!("gagal membuka OS Keyring: {e}"))?;
        match entry.get_password() {
            Ok(secret) => Ok(Some(Zeroizing::new(secret))),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(format!("gagal membaca Device Key dari OS Keyring: {e}")),
        }
    }

    fn save_secret_hex(&self, account: &str, secret_hex: &str) -> Result<(), String> {
        let entry = keyring::Entry::new(KEYRING_SERVICE, account)
            .map_err(|e| format!("gagal membuka OS Keyring: {e}"))?;
        entry
            .set_password(secret_hex)
            .map_err(|e| format!("gagal menyimpan Device Key ke OS Keyring: {e}"))
    }
}

#[cfg(test)]
#[derive(Debug, Default)]
pub struct InMemoryDeviceKeyAdapter {
    entries: Mutex<BTreeMap<String, Zeroizing<String>>>,
}

#[cfg(test)]
impl DeviceKeyAdapter for InMemoryDeviceKeyAdapter {
    fn load_secret_hex(&self, account: &str) -> Result<Option<Zeroizing<String>>, String> {
        let guard = self
            .entries
            .lock()
            .map_err(|_| "in-memory keyring lock poisoned".to_owned())?;
        Ok(guard.get(account).cloned())
    }

    fn save_secret_hex(&self, account: &str, secret_hex: &str) -> Result<(), String> {
        let mut guard = self
            .entries
            .lock()
            .map_err(|_| "in-memory keyring lock poisoned".to_owned())?;
        guard.insert(account.to_owned(), Zeroizing::new(secret_hex.to_owned()));
        Ok(())
    }
}

pub struct DeviceKeyManager<A: DeviceKeyAdapter> {
    adapter: A,
}

impl<A: DeviceKeyAdapter> DeviceKeyManager<A> {
    pub fn new(adapter: A) -> Self {
        Self { adapter }
    }

    fn load_or_generate_signing_key(&self, profile: Option<&str>) -> Result<SigningKey, String> {
        let account = profile
            .filter(|s| !s.trim().is_empty())
            .map(|p| format!("{KEYRING_ACCOUNT}:{p}"))
            .unwrap_or_else(|| KEYRING_ACCOUNT.to_owned());

        if let Some(hex_str) = self.adapter.load_secret_hex(&account)? {
            let bytes = Zeroizing::new(
                hex::decode(hex_str.trim())
                    .map_err(|e| format!("format hex Device Key rusak: {e}"))?,
            );
            let arr: [u8; 32] = bytes
                .as_slice()
                .try_into()
                .map_err(|_| "panjang seed Ed25519 di OS Keyring harus 32 byte".to_owned())?;
            return Ok(SigningKey::from_bytes(&arr));
        }

        let mut seed = Zeroizing::new([0u8; 32]);
        OsRng.fill_bytes(&mut *seed);
        let sk = SigningKey::from_bytes(&seed);
        let encoded = Zeroizing::new(hex::encode(sk.to_bytes()));
        self.adapter.save_secret_hex(&account, &encoded)?;
        Ok(sk)
    }

    pub fn get_or_create_descriptor(
        &self,
        profile: Option<&str>,
    ) -> Result<DeviceKeyDescriptor, String> {
        let sk = self.load_or_generate_signing_key(profile)?;
        Ok(descriptor_from_verifying_key(&sk.verifying_key()))
    }

    pub fn sign_challenge(
        &self,
        profile: Option<&str>,
        challenge: &str,
    ) -> Result<SignedDeviceChallenge, String> {
        let trimmed = challenge.trim();
        if !trimmed.starts_with("nomia-login:") && !trimmed.starts_with("nomia-register:") {
            return Err(
                "challenge Device Key ditolak: hanya prefix nomia-login: atau nomia-register: yang diizinkan (domain separation)"
                    .to_owned(),
            );
        }
        self.sign_bytes(profile, trimmed.as_bytes())
    }

    pub fn sign_bytes(
        &self,
        profile: Option<&str>,
        message: &[u8],
    ) -> Result<SignedDeviceChallenge, String> {
        let sk = self.load_or_generate_signing_key(profile)?;
        let desc = descriptor_from_verifying_key(&sk.verifying_key());
        let sig = sk.sign(message);
        Ok(SignedDeviceChallenge {
            device_id: desc.device_id,
            public_key_ed25519_b64: desc.public_key_ed25519_b64,
            signature_b64: B64_STD.encode(sig.to_bytes()),
        })
    }
}

fn descriptor_from_verifying_key(vk: &VerifyingKey) -> DeviceKeyDescriptor {
    let pk_bytes = vk.as_bytes();
    let fp = sha256_hex(pk_bytes);
    DeviceKeyDescriptor {
        device_id: format!("desktop-{}", &fp[..16]),
        public_key_ed25519_b64: B64_STD.encode(pk_bytes),
        fingerprint_sha256: fp,
    }
}

/// SHA-256 digest in lowercase hex for Ed25519 key fingerprinting (`sha2` crate).
fn sha256_hex(data: &[u8]) -> String {
    hex::encode(Sha256::digest(data))
}

#[tauri::command]
pub fn get_or_create_device_key(profile: Option<String>) -> Result<DeviceKeyDescriptor, String> {
    DeviceKeyManager::new(KeyringDeviceKeyAdapter).get_or_create_descriptor(profile.as_deref())
}

#[tauri::command]
pub fn sign_device_challenge(
    challenge: String,
    profile: Option<String>,
) -> Result<SignedDeviceChallenge, String> {
    DeviceKeyManager::new(KeyringDeviceKeyAdapter).sign_challenge(profile.as_deref(), &challenge)
}

#[cfg(test)]
mod tests {
    use ed25519_dalek::{Signature, Verifier};

    use super::*;

    #[test]
    fn device_key_manager_persists_in_adapter_and_signs_verifiable_challenge() {
        let mgr = DeviceKeyManager::new(InMemoryDeviceKeyAdapter::default());
        let first = mgr.get_or_create_descriptor(Some("default")).unwrap();
        let second = mgr.get_or_create_descriptor(Some("default")).unwrap();
        assert_eq!(first, second);
        assert_eq!(first.fingerprint_sha256.len(), 64);

        let signed = mgr
            .sign_challenge(Some("default"), "nomia-login:nonce-abc123")
            .unwrap();
        // Domain separation: AI confirmation payload MUST be rejected by auth challenge signer
        assert!(
            mgr.sign_challenge(Some("default"), "nomia-ai-confirm:123:deadbeef")
                .is_err()
        );
        assert!(
            mgr.sign_challenge(Some("default"), "123:deadbeef")
                .is_err()
        );
        let pk_bytes: [u8; 32] = B64_STD
            .decode(signed.public_key_ed25519_b64)
            .unwrap()
            .try_into()
            .unwrap();
        let sig_bytes: [u8; 64] = B64_STD
            .decode(signed.signature_b64)
            .unwrap()
            .try_into()
            .unwrap();
        let vk = VerifyingKey::from_bytes(&pk_bytes).unwrap();
        let sig = Signature::from_bytes(&sig_bytes);
        vk.verify(b"nomia-login:nonce-abc123", &sig).unwrap();
    }
}
