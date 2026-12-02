use std::collections::BTreeMap;

use serde_json::Value;
use sha2::{Digest, Sha256};

/// Produces deterministic RFC 8785-style canonical JSON string (lexicographically sorted object keys, no extra whitespace).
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
        Value::Number(n) => n.to_string(),
        Value::String(s) => serde_json::to_string(s).unwrap_or_else(|_| "\"\"".to_owned()),
        Value::Array(items) => {
            let parts: Vec<String> = items.iter().map(canonical_json_string).collect();
            format!("[{}]", parts.join(","))
        }
        Value::Object(map) => {
            let sorted: BTreeMap<&str, &Value> =
                map.iter().map(|(k, v)| (k.as_str(), v)).collect();
            let parts: Vec<String> = sorted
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

/// Computes lowercase hex SHA-256 of the canonical JSON representation.
pub fn canonical_payload_hash_hex(value: &Value) -> String {
    let canonical = canonical_json_string(value);
    let digest = Sha256::digest(canonical.as_bytes());
    hex::encode(digest)
}
