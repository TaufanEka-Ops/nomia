//! Safe `{{placeholder}}` resolver and field catalog for customizable documents.
//!
//! Strictly lookup-based (no expression evaluation, no script execution).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::format::{format_rupiah, parse_hex_color};
use crate::types::PrintDocument;

/// Metadata describing one insertable dynamic field token in the Format Designer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TemplateFieldSpec {
    pub key: String,
    pub label: String,
    pub category: String,
    pub example: String,
}

/// Key/value context used to substitute `{{token}}` placeholders safely.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TemplateContext {
    pub values: BTreeMap<String, String>,
}

impl TemplateContext {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set(&mut self, key: impl Into<String>, value: impl Into<String>) {
        self.values.insert(key.into(), value.into());
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.values.get(key).map(String::as_str)
    }

    /// Builds a default context strictly from `PrintDocument` fields.
    pub fn from_document(doc: &PrintDocument) -> Self {
        let mut ctx = Self::new();
        ctx.set("doc.title", &doc.meta.title);
        ctx.set("doc.no", &doc.meta.document_no);
        ctx.set(
            "doc.date",
            doc.meta
                .date
                .map(|d| d.format("%d-%m-%Y").to_string())
                .unwrap_or_default(),
        );
        ctx.set("doc.notes", doc.meta.notes.join(" | "));
        ctx.set("doc.subtotal", format_rupiah(doc.subtotal));
        ctx.set("doc.discount", format_rupiah(doc.discount));
        ctx.set("doc.tax", format_rupiah(doc.tax));
        ctx.set("doc.total", format_rupiah(doc.total));
        ctx.set("party.label", &doc.meta.party_label);
        ctx.set("party.name", &doc.meta.party_name);
        ctx.set("customer.name", &doc.meta.party_name);
        ctx.set("supplier.name", &doc.meta.party_name);
        ctx
    }

    /// Merges non-empty extra key/value pairs into this context (overriding defaults).
    pub fn extend_from(&mut self, entries: impl IntoIterator<Item = (String, String)>) {
        for (key, value) in entries {
            self.values.insert(key, value);
        }
    }
}

/// Replaces known `{{key}}` tokens with values from `ctx`.
/// Unknown tokens remain untouched so template typos stay visible in previews.
/// Performs a single pass so substituted values are never re-evaluated recursively.
pub fn resolve_placeholders(input: &str, ctx: &TemplateContext) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(start) = rest.find("{{") {
        out.push_str(&rest[..start]);
        let after_open = &rest[start + 2..];
        let Some(end) = after_open.find("}}") else {
            out.push_str("{{");
            rest = after_open;
            continue;
        };
        let raw_key = after_open[..end].trim();
        if let Some(value) = ctx.get(raw_key) {
            out.push_str(value);
        } else {
            out.push_str("{{");
            out.push_str(&after_open[..end]);
            out.push_str("}}");
        }
        rest = &after_open[end + 2..];
    }
    out.push_str(rest);
    out
}

/// Validates an optional `#RRGGBB` hex color string.
pub fn validate_optional_hex(hex: Option<&str>, field_label: &str) -> Result<(), String> {
    if let Some(value) = hex
        && !value.trim().is_empty()
        && parse_hex_color(value).is_none()
    {
        return Err(format!("{field_label} '{value}' bukan #RRGGBB"));
    }
    Ok(())
}

/// Returns the built-in catalog of B2B dynamic placeholders available across documents.
pub fn standard_field_catalog() -> Vec<TemplateFieldSpec> {
    let entries: &[(&str, &str, &str, &str)] = &[
        // Dokumen
        ("doc.title", "Judul Dokumen", "Dokumen", "Faktur Penjualan"),
        ("doc.no", "Nomor Dokumen", "Dokumen", "INV-2026-0001"),
        ("doc.date", "Tanggal Dokumen", "Dokumen", "24-12-2026"),
        ("doc.due_date", "Jatuh Tempo", "Dokumen", "23-01-2027"),
        ("doc.po_no", "No. PO Pelanggan", "Dokumen", "PO-B2B-0088"),
        ("doc.terms", "Syarat Pembayaran", "Dokumen", "NET 30"),
        ("doc.status", "Status Dokumen", "Dokumen", "TERBIT"),
        (
            "doc.notes",
            "Catatan Dokumen",
            "Dokumen",
            "Barang diterima baik",
        ),
        // Pihak (Pelanggan / Pemasok)
        ("party.label", "Label Pihak", "Pihak", "Pelanggan"),
        (
            "party.name",
            "Nama Pelanggan / Pemasok",
            "Pihak",
            "CV Nusantara Abadi",
        ),
        (
            "party.address",
            "Alamat Pihak",
            "Pihak",
            "Jl. Sudirman No. 45, Jakarta",
        ),
        ("party.phone", "Telepon Pihak", "Pihak", "021-555-0192"),
        (
            "party.email",
            "Email Pihak",
            "Pihak",
            "finance@nusantara.co.id",
        ),
        ("party.npwp", "NPWP Pihak", "Pihak", "01.234.567.8-012.000"),
        (
            "customer.name",
            "Nama Pelanggan",
            "Pihak",
            "CV Nusantara Abadi",
        ),
        ("supplier.name", "Nama Pemasok", "Pihak", "PT Sumber Bahan"),
        // Perusahaan
        (
            "company.name",
            "Nama Perusahaan",
            "Perusahaan",
            "PT Maju Bersama Sejahtera",
        ),
        ("company.abbr", "Singkatan Perusahaan", "Perusahaan", "MBS"),
        (
            "company.address",
            "Alamat Perusahaan",
            "Perusahaan",
            "Jl. Gatot Subroto Kav. 18, Jakarta",
        ),
        (
            "company.phone",
            "Telepon Perusahaan",
            "Perusahaan",
            "021-888-0100",
        ),
        (
            "company.email",
            "Email Perusahaan",
            "Perusahaan",
            "info@majubersama.co.id",
        ),
        (
            "company.website",
            "Website Perusahaan",
            "Perusahaan",
            "https://majubersama.co.id",
        ),
        (
            "company.npwp",
            "NPWP Perusahaan",
            "Perusahaan",
            "02.345.678.9-056.000",
        ),
        // Pengguna
        (
            "user.name",
            "Nama User Pencetak",
            "Pengguna",
            "Budi Santoso",
        ),
        (
            "user.email",
            "Email User Pencetak",
            "Pengguna",
            "budi@majubersama.co.id",
        ),
        // Keuangan
        ("doc.subtotal", "Subtotal", "Keuangan", "Rp 1.000.000"),
        ("doc.discount", "Diskon", "Keuangan", "Rp 0"),
        ("doc.tax", "Pajak (PPN)", "Keuangan", "Rp 110.000"),
        ("doc.total", "Grand Total", "Keuangan", "Rp 1.110.000"),
    ];
    entries
        .iter()
        .map(|(key, label, category, example)| TemplateFieldSpec {
            key: (*key).to_owned(),
            label: (*label).to_owned(),
            category: (*category).to_owned(),
            example: (*example).to_owned(),
        })
        .collect()
}
