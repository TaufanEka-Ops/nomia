use serde::{Deserialize, Serialize};

use crate::CountimoError;

/// Validated lowercase snake_case DocType slug (`^[a-z][a-z0-9_]*$`, max 55 chars).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct DoctypeSlug(String);

impl DoctypeSlug {
    pub fn parse(raw: &str) -> Result<Self, CountimoError> {
        if raw.is_empty() || raw.len() > 55 {
            return Err(CountimoError::InvalidIdentifier(format!(
                "panjang slug harus 1..=55 karakter: {raw:?}"
            )));
        }
        let mut bytes = raw.bytes();
        let Some(first) = bytes.next() else {
            return Err(CountimoError::InvalidIdentifier("slug kosong".to_owned()));
        };
        if !first.is_ascii_lowercase() {
            return Err(CountimoError::InvalidIdentifier(format!(
                "slug harus diawali huruf kecil ASCII: {raw:?}"
            )));
        }
        if !bytes.all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_') {
            return Err(CountimoError::InvalidIdentifier(format!(
                "slug hanya boleh berisi [a-z0-9_]: {raw:?}"
            )));
        }
        Ok(Self(raw.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Physical PostgreSQL table name (`doc_<slug>`).
    pub fn table_name(&self) -> String {
        format!("doc_{}", self.0)
    }
}

impl TryFrom<String> for DoctypeSlug {
    type Error = CountimoError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::parse(&value)
    }
}

impl From<DoctypeSlug> for String {
    fn from(value: DoctypeSlug) -> Self {
        value.0
    }
}
