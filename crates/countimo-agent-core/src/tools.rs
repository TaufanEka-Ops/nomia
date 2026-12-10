use countimo_types::{AiMode, AuthPrincipal, FlowToolInfo, FlowToolRiskClass};
use serde_json::{Value, json};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StaticFlowToolDef {
    pub id: &'static str,
    pub legacy_id: &'static str,
    pub requires_confirmation: bool,
    pub risk_class: FlowToolRiskClass,
    pub phase1_live: bool,
    pub tier0_only: bool,
    pub description_id: &'static str,
}

impl StaticFlowToolDef {
    pub fn to_info(&self) -> FlowToolInfo {
        FlowToolInfo {
            id: self.id.to_owned(),
            legacy_id: self.legacy_id.to_owned(),
            requires_confirmation: self.requires_confirmation,
            risk_class: self.risk_class,
            phase1_live: self.phase1_live,
            tier0_only: self.tier0_only,
            description_id: self.description_id.to_owned(),
        }
    }

    pub fn parameter_schema(&self) -> Value {
        match self.id {
            "panggil_aksi_domain" => json!({
                "type": "object",
                "properties": {
                    "method": { "type": "string" },
                    "args": { "type": "object" }
                },
                "required": ["method"]
            }),
            "buat_dokumen_draf" => json!({
                "type": "object",
                "properties": {
                    "doctype": { "type": "string" },
                    "records": { "type": "array", "items": { "type": "object" } }
                },
                "required": ["doctype", "records"]
            }),
            "hapus_dokumen_draf" => json!({
                "type": "object",
                "properties": {
                    "doctype": { "type": "string" },
                    "names": { "type": "array", "items": { "type": "string" } }
                },
                "required": ["doctype", "names"]
            }),
            "eksekusi_kalkulasi_terbatas" => json!({
                "type": "object",
                "properties": {
                    "operation": { "type": "string", "enum": ["sum", "ppn_11", "dpp_nilai_lain"] },
                    "values": { "type": "array", "items": { "type": "string" } }
                },
                "required": ["operation", "values"]
            }),
            "minta_kredensial_aman" => json!({
                "type": "object",
                "properties": {
                    "secret_key": { "type": "string" },
                    "label_id": { "type": "string" }
                },
                "required": ["secret_key", "label_id"]
            }),
            "jalankan_aksi_dokumen" => json!({
                "type": "object",
                "properties": {
                    "doctype": { "type": "string" },
                    "names": { "type": "array", "items": { "type": "string" } },
                    "action": { "type": "string", "enum": ["submit", "cancel", "amend", "rename", "workflow"] },
                    "new_name": { "type": "string" }
                },
                "required": ["doctype", "names", "action"]
            }),
            "ubah_dokumen_draf" => json!({
                "type": "object",
                "properties": {
                    "doctype": { "type": "string" },
                    "names": { "type": "array", "items": { "type": "string" } },
                    "fields": { "type": "object" }
                },
                "required": ["doctype", "names", "fields"]
            }),
            "ambil_halaman_web" => json!({
                "type": "object",
                "properties": {
                    "url": { "type": "string" }
                },
                "required": ["url"]
            }),
            "deskripsi_entitas" => json!({
                "type": "object",
                "properties": {
                    "doctype": { "type": "string" },
                    "name": { "type": "string" },
                    "parent_doctype": { "type": "string" }
                },
                "required": ["doctype"]
            }),
            "deskripsi_aksi_domain" => json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string" },
                    "method": { "type": "string" },
                    "doctype": { "type": "string" }
                }
            }),
            "cari_aksi_domain" => json!({
                "type": "object",
                "properties": {
                    "query": { "type": "string" }
                },
                "required": ["query"]
            }),
            "cari_entitas" => json!({
                "type": "object",
                "properties": {
                    "query": { "type": "string" },
                    "module": { "type": "string" }
                },
                "required": ["query"]
            }),
            "cari_spesifikasi_skema" => json!({
                "type": "object",
                "properties": {
                    "pattern": { "type": "string" },
                    "scope": { "type": "string" }
                },
                "required": ["pattern"]
            }),
            "muat_keterampilan_ai" => json!({
                "type": "object",
                "properties": {
                    "name": { "type": "string" },
                    "file": { "type": "string" }
                },
                "required": ["name"]
            }),
            "baca_dokumen_referensi" => json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string" }
                },
                "required": ["path"]
            }),
            "baca_lampiran" => json!({
                "type": "object",
                "properties": {
                    "file": { "type": "string" },
                    "offset": { "type": "integer" },
                    "limit": { "type": "integer" }
                },
                "required": ["file"]
            }),
            "baca_rekaman" => json!({
                "type": "object",
                "properties": {
                    "doctype": { "type": "string" },
                    "filters": { "type": "object" },
                    "fields": { "type": "array", "items": { "type": "string" } },
                    "limit": { "type": "integer", "maximum": 200 },
                    "parent_doctype": { "type": "string" }
                },
                "required": ["doctype"]
            }),
            "ui.baca_layar_aktif" => json!({
                "type": "object",
                "properties": {}
            }),
            "jalankan_laporan" => json!({
                "type": "object",
                "properties": {
                    "report_name": { "type": "string" },
                    "filters": { "type": "object" },
                    "limit": { "type": "integer" }
                },
                "required": ["report_name"]
            }),
            "cari_lampiran" => json!({
                "type": "object",
                "properties": {
                    "query": { "type": "string" }
                },
                "required": ["query"]
            }),
            "cari_panduan_countimo" => json!({
                "type": "object",
                "properties": {
                    "query": { "type": "string" }
                },
                "required": ["query"]
            }),
            "cari_basis_pengetahuan" => json!({
                "type": "object",
                "properties": {
                    "query": { "type": "string" }
                },
                "required": ["query"]
            }),
            "delegasi_subagen" => json!({
                "type": "object",
                "properties": {
                    "task": { "type": "string" },
                    "context": { "type": "object" }
                },
                "required": ["task"]
            }),
            "simpan_memori_preferensi" => json!({
                "type": "object",
                "properties": {
                    "scope": { "type": "string", "enum": ["user", "agent"] },
                    "memory_id": { "type": "string" },
                    "content": { "type": "string" }
                },
                "required": ["scope", "memory_id", "content"]
            }),
            "cari_web_referensi" => json!({
                "type": "object",
                "properties": {
                    "query": { "type": "string" }
                },
                "required": ["query"]
            }),
            _ => json!({ "type": "object", "properties": {} }),
        }
    }

    pub fn to_llm_tool_schema(&self) -> Value {
        json!({
            "name": self.id,
            "description": self.description_id,
            "requires_confirmation": self.requires_confirmation,
            "parameters": self.parameter_schema(),
        })
    }
}

/// Complete registry of all 25 Countimo Flow Tools (`8` confirmation-required + `17` read/helper).
pub const FLOW_TOOLS: &[StaticFlowToolDef] = &[
    // 8 tools requiring Dual Ed25519 Signed Confirmation
    StaticFlowToolDef {
        id: "panggil_aksi_domain",
        legacy_id: "frappe/call_api",
        requires_confirmation: true,
        risk_class: FlowToolRiskClass::MutatingConfirmRequired,
        phase1_live: false,
        tier0_only: false,
        description_id: "Panggil aksi bisnis domain terdaftar (Fase 2/3 DomainProvider).",
    },
    StaticFlowToolDef {
        id: "buat_dokumen_draf",
        legacy_id: "frappe/create",
        requires_confirmation: true,
        risk_class: FlowToolRiskClass::MutatingConfirmRequired,
        phase1_live: true,
        tier0_only: false,
        description_id: "Buat satu atau lebih rekaman dokumen draf baru.",
    },
    StaticFlowToolDef {
        id: "hapus_dokumen_draf",
        legacy_id: "frappe/delete",
        requires_confirmation: true,
        risk_class: FlowToolRiskClass::MutatingConfirmRequired,
        phase1_live: true,
        tier0_only: false,
        description_id: "Hapus rekaman dokumen berstatus Draf (docstatus = 0).",
    },
    StaticFlowToolDef {
        id: "eksekusi_kalkulasi_terbatas",
        legacy_id: "frappe/execute",
        requires_confirmation: true,
        risk_class: FlowToolRiskClass::MutatingConfirmRequired,
        phase1_live: true,
        tier0_only: true,
        description_id: "Jalankan kalkulasi deterministik terbatas (nonaktif default untuk non-Tier 0).",
    },
    StaticFlowToolDef {
        id: "minta_kredensial_aman",
        legacy_id: "frappe/request_secret",
        requires_confirmation: true,
        risk_class: FlowToolRiskClass::MutatingConfirmRequired,
        phase1_live: true,
        tier0_only: false,
        description_id: "Minta input rahasia pengguna langsung ke OS Keyring tanpa melewati riwayat chat LLM.",
    },
    StaticFlowToolDef {
        id: "jalankan_aksi_dokumen",
        legacy_id: "frappe/run_action",
        requires_confirmation: true,
        risk_class: FlowToolRiskClass::MutatingConfirmRequired,
        phase1_live: true,
        tier0_only: false,
        description_id: "Jalankan Submit, Cancel, Amend, Rename, atau transisi alur dokumen.",
    },
    StaticFlowToolDef {
        id: "ubah_dokumen_draf",
        legacy_id: "frappe/update",
        requires_confirmation: true,
        risk_class: FlowToolRiskClass::MutatingConfirmRequired,
        phase1_live: true,
        tier0_only: false,
        description_id: "Ubah kolom pada dokumen draf yang sudah ada.",
    },
    StaticFlowToolDef {
        id: "ambil_halaman_web",
        legacy_id: "frappe/web_fetch",
        requires_confirmation: true,
        risk_class: FlowToolRiskClass::MutatingConfirmRequired,
        phase1_live: true,
        tier0_only: false,
        description_id: "Ambil konten halaman web publik pada domain whitelist Admin Server (Untrusted Data Fence).",
    },
    // 17 read / UI-helper tools
    StaticFlowToolDef {
        id: "deskripsi_entitas",
        legacy_id: "frappe/describe",
        requires_confirmation: false,
        risk_class: FlowToolRiskClass::ReadOnly,
        phase1_live: true,
        tier0_only: false,
        description_id: "Inspeksi skema, relasi, dan izin DocType.",
    },
    StaticFlowToolDef {
        id: "deskripsi_aksi_domain",
        legacy_id: "frappe/describe_api",
        requires_confirmation: false,
        risk_class: FlowToolRiskClass::ReadOnly,
        phase1_live: false,
        tier0_only: false,
        description_id: "Baca kontrak parameter aksi bisnis domain (Fase 2/3 DomainProvider).",
    },
    StaticFlowToolDef {
        id: "cari_aksi_domain",
        legacy_id: "frappe/find_apis",
        requires_confirmation: false,
        risk_class: FlowToolRiskClass::ReadOnly,
        phase1_live: false,
        tier0_only: false,
        description_id: "Cari daftar aksi dan pemeta dokumen yang tersedia (Fase 2/3 DomainProvider).",
    },
    StaticFlowToolDef {
        id: "cari_entitas",
        legacy_id: "frappe/find_doctypes",
        requires_confirmation: false,
        risk_class: FlowToolRiskClass::ReadOnly,
        phase1_live: true,
        tier0_only: false,
        description_id: "Cari DocType dalam bahasa Indonesia/Inggris yang diizinkan Module Profile akun.",
    },
    StaticFlowToolDef {
        id: "cari_spesifikasi_skema",
        legacy_id: "frappe/grep",
        requires_confirmation: false,
        risk_class: FlowToolRiskClass::ReadOnly,
        phase1_live: true,
        tier0_only: false,
        description_id: "Pencarian pola regex pada spesifikasi metadata dan SOP internal.",
    },
    StaticFlowToolDef {
        id: "muat_keterampilan_ai",
        legacy_id: "frappe/load_skill",
        requires_confirmation: false,
        risk_class: FlowToolRiskClass::ReadOnly,
        phase1_live: true,
        tier0_only: false,
        description_id: "Muat panduan alur kerja UMKM terverifikasi.",
    },
    StaticFlowToolDef {
        id: "baca_dokumen_referensi",
        legacy_id: "frappe/read",
        requires_confirmation: false,
        risk_class: FlowToolRiskClass::ReadOnly,
        phase1_live: true,
        tier0_only: false,
        description_id: "Baca berkas panduan atau templat internal yang diizinkan.",
    },
    StaticFlowToolDef {
        id: "baca_lampiran",
        legacy_id: "frappe/read_attachment",
        requires_confirmation: false,
        risk_class: FlowToolRiskClass::ReadOnly,
        phase1_live: true,
        tier0_only: false,
        description_id: "Ekstrak teks dari lampiran sesi dalam Untrusted Data Fence.",
    },
    StaticFlowToolDef {
        id: "baca_rekaman",
        legacy_id: "frappe/read_records",
        requires_confirmation: false,
        risk_class: FlowToolRiskClass::ReadOnly,
        phase1_live: true,
        tier0_only: false,
        description_id: "Kueri rekaman DocType sesuai RBAC dan RLS akun aktif.",
    },
    StaticFlowToolDef {
        id: "ui.baca_layar_aktif",
        legacy_id: "frappe/read_screen",
        requires_confirmation: false,
        risk_class: FlowToolRiskClass::UiDraftOnly,
        phase1_live: true,
        tier0_only: false,
        description_id: "Baca rute aktif, tipe tampilan, dan nilai formulir (Password disensor).",
    },
    StaticFlowToolDef {
        id: "jalankan_laporan",
        legacy_id: "frappe/run_report",
        requires_confirmation: false,
        risk_class: FlowToolRiskClass::ReadOnly,
        phase1_live: false,
        tier0_only: false,
        description_id: "Jalankan laporan terstruktur (Fase 2/3 DomainProvider).",
    },
    StaticFlowToolDef {
        id: "cari_lampiran",
        legacy_id: "frappe/search_attachments",
        requires_confirmation: false,
        risk_class: FlowToolRiskClass::ReadOnly,
        phase1_live: true,
        tier0_only: false,
        description_id: "Cari potongan teks pada lampiran sesi aktif.",
    },
    StaticFlowToolDef {
        id: "cari_panduan_countimo",
        legacy_id: "frappe/search_docs",
        requires_confirmation: false,
        risk_class: FlowToolRiskClass::ReadOnly,
        phase1_live: true,
        tier0_only: false,
        description_id: "Cari panduan pengguna Countimo berbahasa Indonesia.",
    },
    StaticFlowToolDef {
        id: "cari_basis_pengetahuan",
        legacy_id: "frappe/search_knowledge",
        requires_confirmation: false,
        risk_class: FlowToolRiskClass::ReadOnly,
        phase1_live: false,
        tier0_only: false,
        description_id: "Cari basis pengetahuan Flow (Fase 2/3 DomainProvider).",
    },
    StaticFlowToolDef {
        id: "delegasi_subagen",
        legacy_id: "frappe/subagent",
        requires_confirmation: false,
        risk_class: FlowToolRiskClass::ReadOnly,
        phase1_live: true,
        tier0_only: false,
        description_id: "Delegasikan sub-tugas terisolasi yang mewarisi RBAC akun induk.",
    },
    StaticFlowToolDef {
        id: "simpan_memori_preferensi",
        legacy_id: "frappe/update_memory",
        requires_confirmation: false,
        risk_class: FlowToolRiskClass::ReadOnly,
        phase1_live: true,
        tier0_only: false,
        description_id: "Simpan preferensi pengguna atau agen pada ruang lingkup terotorisasi.",
    },
    StaticFlowToolDef {
        id: "cari_web_referensi",
        legacy_id: "frappe/web_search",
        requires_confirmation: false,
        risk_class: FlowToolRiskClass::ReadOnly,
        phase1_live: true,
        tier0_only: false,
        description_id: "Cari referensi web publik sesuai kebijakan internet Admin Server.",
    },
];

pub fn flow_tool_by_id(id: &str) -> Option<&'static StaticFlowToolDef> {
    FLOW_TOOLS.iter().find(|t| t.id == id || t.legacy_id == id)
}

pub fn is_sensitive_flow_tool(id: &str) -> bool {
    flow_tool_by_id(id).is_some_and(|t| t.requires_confirmation)
}

/// Builds LLM tool schemas filtered by the principal's tier and `AiAccountPolicy`.
/// Also includes the 7 additional In-App Computer Use `ui.*` schemas when UI drafting is allowed.
pub fn flow_tool_schemas_for_llm(principal: Option<&AuthPrincipal>) -> Vec<Value> {
    let mut schemas = Vec::new();
    for tool in FLOW_TOOLS {
        if let Some(p) = principal {
            if !p.ai_policy.ai_enabled || p.ai_policy.ai_mode == AiMode::Disabled {
                return Vec::new();
            }
            if p.ai_policy
                .blocked_tools
                .iter()
                .any(|b| b == tool.id || b == tool.legacy_id)
            {
                continue;
            }
            if tool.tier0_only && !p.tier.is_admin_server() {
                continue;
            }
            if p.ai_policy.ai_mode == AiMode::ReadOnly && tool.requires_confirmation {
                continue;
            }
            if p.ai_policy.ai_mode == AiMode::DraftOnly
                && matches!(tool.id, "jalankan_aksi_dokumen" | "hapus_dokumen_draf")
            {
                continue;
            }
        } else if tool.tier0_only {
            continue;
        }
        schemas.push(tool.to_llm_tool_schema());
    }

    let allow_ui_draft = principal
        .map(|p| {
            p.ai_policy.ai_enabled
                && matches!(
                    p.ai_policy.ai_mode,
                    AiMode::DraftOnly | AiMode::FullWithConfirmation
                )
        })
        .unwrap_or(true);

    if allow_ui_draft {
        let extra_ui = [
            (
                "ui.navigasi_menu",
                "Buka menu/rute Countimo yang diizinkan Module Profile.",
                json!({ "type": "object", "properties": { "rute": { "type": "string" } }, "required": ["rute"] }),
            ),
            (
                "ui.buka_formulir_baru",
                "Buka form draf baru untuk DocType tertentu.",
                json!({ "type": "object", "properties": { "doctype": { "type": "string" } }, "required": ["doctype"] }),
            ),
            (
                "ui.isi_field_formulir",
                "Isi field formulir aktif secara visual (belum tersimpan ke DB).",
                json!({ "type": "object", "properties": { "peta_field": { "type": "object" } }, "required": ["peta_field"] }),
            ),
            (
                "ui.isi_baris_tabel_anak",
                "Tambahkan/isi baris pada tabel anak secara visual.",
                json!({ "type": "object", "properties": { "tabel": { "type": "string" }, "baris": { "type": "array", "items": { "type": "object" } } }, "required": ["tabel", "baris"] }),
            ),
            (
                "ui.sorot_field_butuh_review",
                "Sorot field yang butuh verifikasi manusia.",
                json!({ "type": "object", "properties": { "fields": { "type": "array", "items": { "type": "object" } } }, "required": ["fields"] }),
            ),
            (
                "ui.terapkan_filter_daftar",
                "Terapkan filter pada tampilan daftar/laporan.",
                json!({ "type": "object", "properties": { "filters": { "type": "object" } }, "required": ["filters"] }),
            ),
            (
                "ui.simpan_draf",
                "Ajukan simpan draf ke server (wajib konfirmasi manusia).",
                json!({ "type": "object", "properties": { "doctype": { "type": "string" }, "doc_name": { "type": "string" } }, "required": ["doctype"] }),
            ),
        ];
        for (name, desc, params) in extra_ui {
            schemas.push(json!({
                "name": name,
                "description": desc,
                "parameters": params,
            }));
        }
        if principal.is_none_or(|p| p.ai_policy.ai_mode == AiMode::FullWithConfirmation) {
            schemas.push(json!({
                "name": "ui.jalankan_submit",
                "description": "Ajukan submit dokumen ke server (wajib konfirmasi manusia).",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "doctype": { "type": "string" },
                        "doc_name": { "type": "string" }
                    },
                    "required": ["doctype"]
                }
            }));
        }
    }

    schemas
}
