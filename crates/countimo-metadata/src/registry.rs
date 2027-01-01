use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::io::{Read, Write};
use std::path::Path;

use countimo_types::DoctypeSlug;
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use flate2::Compression;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use serde::de::DeserializeOwned;
use sha2::{Digest, Sha256};

use crate::error::MetadataError;
use crate::glossary::{GlossaryFile, GlossaryTerm};
use crate::spec::{
    DoctypeIndex, DoctypeSpec, SidebarSpec, SidebarsFile, WorkspaceSpec, WorkspacesFile,
};

#[derive(Debug, Clone)]
pub struct MetadataRegistry {
    doctypes: BTreeMap<String, DoctypeSpec>,
    by_name: BTreeMap<String, String>,
    glossary: BTreeMap<String, GlossaryTerm>,
    glossary_file: GlossaryFile,
    sidebars: Vec<SidebarSpec>,
    workspaces: Vec<WorkspaceSpec>,
}

#[derive(serde::Deserialize)]
#[serde(untagged)]
enum SidebarsPayload {
    Wrapped(SidebarsFile),
    List(Vec<SidebarSpec>),
}

#[derive(serde::Deserialize)]
#[serde(untagged)]
enum WorkspacesPayload {
    Wrapped(WorkspacesFile),
    List(Vec<WorkspaceSpec>),
}

fn load_json<T: DeserializeOwned>(path: &Path) -> Result<T, MetadataError> {
    let raw = fs::read_to_string(path).map_err(|source| MetadataError::Io {
        path: path.display().to_string(),
        source,
    })?;
    serde_json::from_str(&raw).map_err(|source| MetadataError::Json {
        path: path.display().to_string(),
        source,
    })
}

impl MetadataRegistry {
    pub fn load_from_dir(specs_dir: &Path) -> Result<Self, MetadataError> {
        let glossary_path = specs_dir.join("i18n/glossary_id.json");
        let glossary_file: GlossaryFile = load_json(&glossary_path)?;
        let mut glossary = BTreeMap::new();
        for term in &glossary_file.terms {
            if glossary
                .insert(term.glossary_key.clone(), term.clone())
                .is_some()
            {
                return Err(MetadataError::InvalidSpec(format!(
                    "duplikasi glossary_key: {}",
                    term.glossary_key
                )));
            }
        }

        let index_path = specs_dir.join("doctypes/index.json");
        let index: DoctypeIndex = load_json(&index_path)?;
        if index.count != index.doctypes.len() {
            return Err(MetadataError::InvalidSpec(format!(
                "index.count ({}) tidak cocok dengan jumlah entri ({})",
                index.count,
                index.doctypes.len()
            )));
        }

        let mut doctypes = BTreeMap::new();
        let mut by_name = BTreeMap::new();

        for entry in &index.doctypes {
            let slug = DoctypeSlug::parse(&entry.slug)
                .map_err(|err| MetadataError::InvalidSpec(err.to_string()))?;
            let spec_path = specs_dir.join(format!("doctypes/{}.json", slug.as_str()));
            let spec: DoctypeSpec = load_json(&spec_path)?;

            if spec.slug != entry.slug || spec.name != entry.name {
                return Err(MetadataError::InvalidSpec(format!(
                    "ketidakcocokan slug/name pada {}",
                    spec_path.display()
                )));
            }

            if let Some(ref gkey) = spec.glossary_key
                && !glossary.contains_key(gkey)
            {
                return Err(MetadataError::InvalidSpec(format!(
                    "glossary_key tidak dikenal pada {}: {gkey}",
                    spec.slug
                )));
            }

            let mut seen_fields = HashSet::with_capacity(spec.fields.len());
            for field in &spec.fields {
                if !seen_fields.insert(field.fieldname.as_str()) {
                    return Err(MetadataError::InvalidSpec(format!(
                        "duplikasi fieldname {} pada {}",
                        field.fieldname, spec.slug
                    )));
                }
                if let Some(ref gkey) = field.glossary_key
                    && !glossary.contains_key(gkey)
                {
                    return Err(MetadataError::InvalidSpec(format!(
                        "glossary_key tidak dikenal pada {}.{}: {gkey}",
                        spec.slug, field.fieldname
                    )));
                }
            }

            by_name.insert(spec.name.clone(), spec.slug.clone());
            doctypes.insert(spec.slug.clone(), spec);
        }

        let sidebars_path = specs_dir.join("navigation/sidebars.json");
        let sidebars = if sidebars_path.exists() {
            match load_json::<SidebarsPayload>(&sidebars_path)? {
                SidebarsPayload::Wrapped(file) => file.sidebars,
                SidebarsPayload::List(list) => list,
            }
        } else {
            Vec::new()
        };

        let workspaces_path = specs_dir.join("navigation/workspaces.json");
        let workspaces = if workspaces_path.exists() {
            match load_json::<WorkspacesPayload>(&workspaces_path)? {
                WorkspacesPayload::Wrapped(file) => file.workspaces,
                WorkspacesPayload::List(list) => list,
            }
        } else {
            Vec::new()
        };

        Ok(Self {
            doctypes,
            by_name,
            glossary,
            glossary_file,
            sidebars,
            workspaces,
        })
    }

    pub fn doctypes(&self) -> impl Iterator<Item = &DoctypeSpec> {
        self.doctypes.values()
    }

    pub fn len(&self) -> usize {
        self.doctypes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.doctypes.is_empty()
    }

    pub fn get(&self, slug: &str) -> Option<&DoctypeSpec> {
        self.doctypes.get(slug)
    }

    pub fn get_by_name(&self, name: &str) -> Option<&DoctypeSpec> {
        self.by_name
            .get(name)
            .and_then(|slug| self.doctypes.get(slug))
    }

    pub fn glossary_file(&self) -> &GlossaryFile {
        &self.glossary_file
    }

    pub fn get_term(&self, key: &str) -> Option<&GlossaryTerm> {
        self.glossary.get(key)
    }

    pub fn sidebars(&self) -> &[SidebarSpec] {
        &self.sidebars
    }

    pub fn workspaces(&self) -> &[WorkspaceSpec] {
        &self.workspaces
    }

    /// Writes a compact gzip-compressed metadata bundle (`specs.bundle.gz`), its `.sha256` sidecar,
    /// and (when `signing_key_hex` is given) an Ed25519 `.sig` signature over the compressed bytes.
    pub fn save_signed_bundle(
        &self,
        bundle_path: &Path,
        signing_key_hex: Option<&str>,
    ) -> Result<String, MetadataError> {
        let payload = BundlePayload {
            doctypes: self.doctypes.values().cloned().collect(),
            glossary_file: self.glossary_file.clone(),
            sidebars: self.sidebars.clone(),
            workspaces: self.workspaces.clone(),
        };
        let raw_json = serde_json::to_vec(&payload).map_err(|source| MetadataError::Json {
            path: bundle_path.display().to_string(),
            source,
        })?;
        let mut encoder = GzEncoder::new(Vec::new(), Compression::best());
        encoder
            .write_all(&raw_json)
            .map_err(|source| MetadataError::Io {
                path: bundle_path.display().to_string(),
                source,
            })?;
        let gz_bytes = encoder.finish().map_err(|source| MetadataError::Io {
            path: bundle_path.display().to_string(),
            source,
        })?;

        if let Some(parent) = bundle_path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent).map_err(|source| MetadataError::Io {
                path: parent.display().to_string(),
                source,
            })?;
        }
        fs::write(bundle_path, &gz_bytes).map_err(|source| MetadataError::Io {
            path: bundle_path.display().to_string(),
            source,
        })?;

        let sha256_hex = hex::encode(Sha256::digest(&gz_bytes));
        let sha_path = bundle_path.with_extension("gz.sha256");
        fs::write(&sha_path, format!("{sha256_hex}\n")).map_err(|source| MetadataError::Io {
            path: sha_path.display().to_string(),
            source,
        })?;

        if let Some(sk_hex) = signing_key_hex.map(str::trim).filter(|s| !s.is_empty()) {
            let sk_bytes = hex::decode(sk_hex).map_err(|_| {
                MetadataError::InvalidSpec(
                    "COUNTIMO_SPECS_SIGNING_KEY_HEX bukan hex valid".to_owned(),
                )
            })?;
            let arr: [u8; 32] = sk_bytes.try_into().map_err(|_| {
                MetadataError::InvalidSpec(
                    "COUNTIMO_SPECS_SIGNING_KEY_HEX wajib tepat 32 byte (64 karakter hex)"
                        .to_owned(),
                )
            })?;
            let signing_key = SigningKey::from_bytes(&arr);
            let sig = signing_key.sign(&gz_bytes);
            let sig_path = bundle_path.with_extension("gz.sig");
            fs::write(&sig_path, format!("{}\n", hex::encode(sig.to_bytes()))).map_err(
                |source| MetadataError::Io {
                    path: sig_path.display().to_string(),
                    source,
                },
            )?;
        }

        Ok(sha256_hex)
    }

    /// Loads and cryptographically verifies a `specs.bundle.gz` archive.
    /// When `expected_pubkey_hex` is supplied, a valid Ed25519 `.sig` file is mandatory.
    pub fn load_from_bundle(
        bundle_path: &Path,
        expected_pubkey_hex: Option<&str>,
    ) -> Result<Self, MetadataError> {
        let gz_bytes = fs::read(bundle_path).map_err(|source| MetadataError::Io {
            path: bundle_path.display().to_string(),
            source,
        })?;

        if let Some(pk_hex) = expected_pubkey_hex.map(str::trim).filter(|s| !s.is_empty()) {
            let pk_bytes = hex::decode(pk_hex).map_err(|_| {
                MetadataError::InvalidSpec(
                    "COUNTIMO_SPECS_PUBLIC_KEY_HEX bukan hex valid".to_owned(),
                )
            })?;
            let pk_arr: [u8; 32] = pk_bytes.try_into().map_err(|_| {
                MetadataError::InvalidSpec(
                    "COUNTIMO_SPECS_PUBLIC_KEY_HEX wajib tepat 32 byte (64 karakter hex)"
                        .to_owned(),
                )
            })?;
            let verifying_key = VerifyingKey::from_bytes(&pk_arr).map_err(|_| {
                MetadataError::InvalidSpec("kunci publik Ed25519 specs tidak valid".to_owned())
            })?;
            let sig_path = bundle_path.with_extension("gz.sig");
            let sig_hex = fs::read_to_string(&sig_path).map_err(|_| {
                MetadataError::InvalidSpec(format!(
                    "berkas tanda tangan specs wajib tidak ditemukan: {}",
                    sig_path.display()
                ))
            })?;
            let sig_bytes = hex::decode(sig_hex.trim()).map_err(|_| {
                MetadataError::InvalidSpec(
                    "tanda tangan specs.bundle.gz.sig bukan hex valid".to_owned(),
                )
            })?;
            let sig_arr: [u8; 64] = sig_bytes.try_into().map_err(|_| {
                MetadataError::InvalidSpec(
                    "panjang tanda tangan Ed25519 specs tidak valid".to_owned(),
                )
            })?;
            let sig = Signature::from_bytes(&sig_arr);
            verifying_key.verify(&gz_bytes, &sig).map_err(|_| {
                MetadataError::InvalidSpec(
                    "verifikasi tanda tangan Ed25519 bundel specs gagal (terindikasi tampering)"
                        .to_owned(),
                )
            })?;
        }

        let sha_path = bundle_path.with_extension("gz.sha256");
        if sha_path.exists() {
            let expected_sha =
                fs::read_to_string(&sha_path).map_err(|source| MetadataError::Io {
                    path: sha_path.display().to_string(),
                    source,
                })?;
            let actual_sha = hex::encode(Sha256::digest(&gz_bytes));
            if !actual_sha.eq_ignore_ascii_case(expected_sha.trim()) {
                return Err(MetadataError::InvalidSpec(
                    "checksum SHA-256 bundel specs tidak cocok (terindikasi tampering)".to_owned(),
                ));
            }
        }

        let mut decoder = GzDecoder::new(gz_bytes.as_slice());
        let mut raw_json = Vec::new();
        decoder
            .read_to_end(&mut raw_json)
            .map_err(|source| MetadataError::Io {
                path: bundle_path.display().to_string(),
                source,
            })?;
        let payload: BundlePayload =
            serde_json::from_slice(&raw_json).map_err(|source| MetadataError::Json {
                path: bundle_path.display().to_string(),
                source,
            })?;

        let mut glossary = BTreeMap::new();
        for term in &payload.glossary_file.terms {
            glossary.insert(term.glossary_key.clone(), term.clone());
        }
        let mut doctypes = BTreeMap::new();
        let mut by_name = BTreeMap::new();
        for spec in payload.doctypes {
            by_name.insert(spec.name.clone(), spec.slug.clone());
            doctypes.insert(spec.slug.clone(), spec);
        }

        Ok(Self {
            doctypes,
            by_name,
            glossary,
            glossary_file: payload.glossary_file,
            sidebars: payload.sidebars,
            workspaces: payload.workspaces,
        })
    }

    /// Loads a signed `specs.bundle.gz` if `specs_path` is a `.gz` file or contains `specs.bundle.gz`,
    /// otherwise falls back to reading the raw `specs/` directory (dev/test mode).
    /// When compiled with `NOMIA_EMBEDDED_SPECS_PUBKEY_HEX`, the embedded verifying key ALWAYS
    /// takes precedence over any runtime env var to prevent local key substitution.
    pub fn load_auto(
        specs_path: &Path,
        expected_pubkey_hex: Option<&str>,
    ) -> Result<Self, MetadataError> {
        let embedded = option_env!("NOMIA_EMBEDDED_SPECS_PUBKEY_HEX")
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let effective_pk =
            embedded.or_else(|| expected_pubkey_hex.map(str::trim).filter(|s| !s.is_empty()));
        if specs_path.is_file() {
            return Self::load_from_bundle(specs_path, effective_pk);
        }
        let bundled = specs_path.join("specs.bundle.gz");
        if bundled.is_file() {
            return Self::load_from_bundle(&bundled, effective_pk);
        }
        if embedded.is_some() {
            return Err(MetadataError::InvalidSpec(
                "build produksi mewajibkan specs.bundle.gz bertanda tangan; folder JSON mentah ditolak"
                    .to_owned(),
            ));
        }
        Self::load_from_dir(specs_path)
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
struct BundlePayload {
    doctypes: Vec<DoctypeSpec>,
    glossary_file: GlossaryFile,
    sidebars: Vec<SidebarSpec>,
    workspaces: Vec<WorkspaceSpec>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signed_specs_bundle_verifies_and_rejects_tampering() {
        let specs_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../specs");
        let reg = MetadataRegistry::load_from_dir(&specs_dir).unwrap();
        let tmp_dir =
            std::env::temp_dir().join(format!("countimo_specs_bundle_test_{}", std::process::id()));
        let bundle_path = tmp_dir.join("specs.bundle.gz");

        let sk = SigningKey::from_bytes(&[0x5Au8; 32]);
        let sk_hex = hex::encode(sk.to_bytes());
        let pk_hex = hex::encode(sk.verifying_key().to_bytes());

        reg.save_signed_bundle(&bundle_path, Some(&sk_hex)).unwrap();
        let loaded = MetadataRegistry::load_from_bundle(&bundle_path, Some(&pk_hex)).unwrap();
        assert_eq!(loaded.len(), reg.len());

        // Flip 1 byte in bundle -> Ed25519 & SHA-256 verification MUST reject
        let mut tampered = fs::read(&bundle_path).unwrap();
        let mid = tampered.len() / 2;
        tampered[mid] ^= 0xFF;
        fs::write(&bundle_path, &tampered).unwrap();
        assert!(MetadataRegistry::load_from_bundle(&bundle_path, Some(&pk_hex)).is_err());

        let _ = fs::remove_dir_all(&tmp_dir);
    }
}
