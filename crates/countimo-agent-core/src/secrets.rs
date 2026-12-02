use std::collections::HashMap;
use std::sync::RwLock;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use countimo_types::CountimoError;
use ed25519_dalek::{Signer, SigningKey};
use rand::rngs::OsRng;

/// OS Keyring & Desktop Ed25519 Device Key seam (`MemorySecretStore` in unit tests).
pub trait SecretStore: Send + Sync {
    fn get_secret(&self, key: &str) -> Result<Option<String>, CountimoError>;
    fn set_secret(&self, key: &str, value: &str) -> Result<(), CountimoError>;
    fn delete_secret(&self, key: &str) -> Result<(), CountimoError>;
    fn get_or_create_device_public_key_b64(&self) -> Result<String, CountimoError>;
    fn sign_challenge(&self, challenge_id: &str, payload_hash_hex: &str) -> Result<String, CountimoError>;
}

/// Deterministic in-memory adapter for TDD `S1C-1` and unit tests.
pub struct MemorySecretStore {
    secrets: RwLock<HashMap<String, String>>,
    signing_key: SigningKey,
}

impl Default for MemorySecretStore {
    fn default() -> Self {
        Self::new()
    }
}

impl MemorySecretStore {
    pub fn new() -> Self {
        let signing_key = SigningKey::generate(&mut OsRng);
        Self {
            secrets: RwLock::new(HashMap::new()),
            signing_key,
        }
    }
}

impl SecretStore for MemorySecretStore {
    fn get_secret(&self, key: &str) -> Result<Option<String>, CountimoError> {
        let guard = self
            .secrets
            .read()
            .map_err(|_| CountimoError::ValidationFailed("secret store lock poisoned".to_owned()))?;
        Ok(guard.get(key).cloned())
    }

    fn set_secret(&self, key: &str, value: &str) -> Result<(), CountimoError> {
        let mut guard = self
            .secrets
            .write()
            .map_err(|_| CountimoError::ValidationFailed("secret store lock poisoned".to_owned()))?;
        guard.insert(key.to_owned(), value.to_owned());
        Ok(())
    }

    fn delete_secret(&self, key: &str) -> Result<(), CountimoError> {
        let mut guard = self
            .secrets
            .write()
            .map_err(|_| CountimoError::ValidationFailed("secret store lock poisoned".to_owned()))?;
        guard.remove(key);
        Ok(())
    }

    fn get_or_create_device_public_key_b64(&self) -> Result<String, CountimoError> {
        Ok(STANDARD.encode(self.signing_key.verifying_key().to_bytes()))
    }

    fn sign_challenge(
        &self,
        challenge_id: &str,
        payload_hash_hex: &str,
    ) -> Result<String, CountimoError> {
        let msg = format!("{challenge_id}:{payload_hash_hex}");
        let sig = self.signing_key.sign(msg.as_bytes());
        Ok(STANDARD.encode(sig.to_bytes()))
    }
}
