use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GlossaryTerm {
    pub glossary_key: String,
    pub istilah_en: String,
    pub label_id: String,
    pub kategori: String,
    pub hint_awam: String,
    pub contoh_umkm: String,
    pub posisi_default: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GlossaryFile {
    pub version: String,
    pub total_terms: usize,
    pub terms: Vec<GlossaryTerm>,
}
