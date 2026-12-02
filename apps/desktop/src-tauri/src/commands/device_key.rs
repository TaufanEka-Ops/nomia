//! Sub-Milestone 1A: Desktop Ed25519 Device Key & OS Keyring Tauri commands.

#[cfg(test)]
use std::collections::BTreeMap;
#[cfg(test)]
use std::sync::Mutex;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as B64_STD;
use ed25519_dalek::{Signer, SigningKey, VerifyingKey};
use rand::RngCore;
use rand::rngs::OsRng;
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

const KEYRING_SERVICE: &str = "id.countimo.desktop.device_key";
const KEYRING_ACCOUNT: &str = "primary_ed25519_v1";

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
        let sk = self.load_or_generate_signing_key(profile)?;
        let desc = descriptor_from_verifying_key(&sk.verifying_key());
        let sig = sk.sign(challenge.as_bytes());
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

/// FIPS 180-4 SHA-256 digest in lowercase hex for Ed25519 key fingerprinting.
fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let bit_len = (data.len() as u64) * 8;
    let mut padded = data.to_vec();
    padded.push(0x80);
    while (padded.len() % 64) != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in padded.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }

    let mut out = [0u8; 32];
    for (i, word) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    hex::encode(out)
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
            .sign_challenge(Some("default"), "countimo-login:admin:desktop")
            .unwrap();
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
        vk.verify(b"countimo-login:admin:desktop", &sig).unwrap();
    }
}
