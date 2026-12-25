-- Countimo Migration 0046: AI Hub (Skills, 2-way MCP, Layered Memory & Knowledge Graph, Activity Logs)
-- Registered in NON_CODEGEN_MIGRATIONS (crates/countimo-codegen/src/lib.rs).

CREATE TABLE IF NOT EXISTS "sys_agent_skill" (
    "id" TEXT PRIMARY KEY,
    "slug" VARCHAR(100) NOT NULL UNIQUE,
    "name" VARCHAR(160) NOT NULL,
    "category" VARCHAR(80) NOT NULL DEFAULT 'umum',
    "summary" TEXT NOT NULL DEFAULT '',
    "content_md" TEXT NOT NULL DEFAULT '',
    "enabled" BOOLEAN NOT NULL DEFAULT TRUE,
    "is_builtin" BOOLEAN NOT NULL DEFAULT FALSE,
    "tags_json" JSONB NOT NULL DEFAULT '[]'::jsonb,
    "updated_at" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "created_at" TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS "sys_agent_mcp_server" (
    "id" TEXT PRIMARY KEY,
    "name" VARCHAR(140) NOT NULL UNIQUE,
    "direction" VARCHAR(16) NOT NULL DEFAULT 'client'
        CHECK ("direction" IN ('client', 'server')),
    "transport" VARCHAR(32) NOT NULL DEFAULT 'streamable_http'
        CHECK ("transport" IN ('stdio', 'http_sse', 'streamable_http')),
    "endpoint_or_cmd" TEXT NOT NULL,
    "args_json" JSONB NOT NULL DEFAULT '[]'::jsonb,
    "description" TEXT NOT NULL DEFAULT '',
    "enabled" BOOLEAN NOT NULL DEFAULT TRUE,
    "status" VARCHAR(32) NOT NULL DEFAULT 'untested',
    "last_checked_at" TIMESTAMPTZ,
    "last_error" TEXT,
    "created_at" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "updated_at" TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS "sys_agent_memory" (
    "id" TEXT PRIMARY KEY,
    "title" VARCHAR(200) NOT NULL,
    "layer" VARCHAR(32) NOT NULL DEFAULT 'company_rule'
        CHECK ("layer" IN ('prompt_memory', 'company_rule', 'user_preference', 'session_lesson', 'entity')),
    "content" TEXT NOT NULL,
    "status" VARCHAR(24) NOT NULL DEFAULT 'approved'
        CHECK ("status" IN ('approved', 'pending_review', 'rejected')),
    "source_session" VARCHAR(140),
    "tags_json" JSONB NOT NULL DEFAULT '[]'::jsonb,
    "created_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "reviewed_by" VARCHAR(140),
    "created_at" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "updated_at" TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS "sys_agent_memory_link" (
    "id" TEXT PRIMARY KEY,
    "source_kind" VARCHAR(32) NOT NULL,
    "source_id" TEXT NOT NULL,
    "target_kind" VARCHAR(32) NOT NULL,
    "target_id" TEXT NOT NULL,
    "relation" VARCHAR(80) NOT NULL DEFAULT 'related_to',
    "created_at" TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS "sys_agent_log" (
    "id" TEXT PRIMARY KEY,
    "event_type" VARCHAR(64) NOT NULL,
    "actor" VARCHAR(140) NOT NULL,
    "summary" TEXT NOT NULL,
    "detail_json" JSONB NOT NULL DEFAULT '{}'::jsonb,
    "created_at" TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS "idx_sys_agent_log_created"
    ON "sys_agent_log" ("created_at" DESC);

-- Built-in Countimo ERP Skills (agentskills.io style with summary for progressive disclosure)
INSERT INTO "sys_agent_skill" ("id", "slug", "name", "category", "summary", "content_md", "enabled", "is_builtin", "tags_json")
VALUES
(
    'skill-akuntansi-psak',
    'akuntansi-psak',
    'Akuntansi & Pembukuan PSAK',
    'keuangan',
    'Memeriksa keseimbangan Debit/Kredit, jurnal umum, rekonsiliasi bank, dan laporan keuangan PSAK UMKM.',
    E'# Akuntansi & Pembukuan PSAK\n- Selalu pastikan total Debit = total Kredit sebelum mengusulkan submit jurnal.\n- Gunakan periode fiskal aktif dan pusat biaya perusahaan.\n- Setiap mutasi akuntansi wajib melewati konfirmasi manusia (Zero-Trust).',
    TRUE, TRUE, '["akuntansi","jurnal","psak","neraca"]'::jsonb
),
(
    'skill-pajak-coretax',
    'pajak-coretax',
    'Pajak Indonesia & CoreTax',
    'pajak',
    'Validasi PPN 11%, DPP Nilai Lain, NPWP 16 digit, NSFP, serta persiapan ekspor XML CoreTax.',
    E'# Pajak Indonesia & CoreTax\n- Periksa format NPWP/NITKU pelanggan dan perusahaan sebelum faktur pajak.\n- Pisahkan DPP, PPN keluaran, dan PPh secara eksplisit.\n- Jangan mengubah data pajak yang sudah ter-submit tanpa persetujuan Admin.',
    TRUE, TRUE, '["pajak","coretax","ppn","npwp"]'::jsonb
),
(
    'skill-penjualan-piutang',
    'penjualan-piutang',
    'Penjualan, Piutang & Update Customer',
    'penjualan',
    'Membantu penawaran, faktur B2B, pengingat piutang jatuh tempo, dan ringkasan status order untuk customer.',
    E'# Penjualan & Layanan Customer\n- Jawab pertanyaan posisi order menggunakan data Tracking Produksi terbaru.\n- Tandai faktur lewat jatuh tempo dan siapkan ringkasan ramah WhatsApp.\n- Cantumkan nomor order, tahap aktif, status, dan keterangan kendala jika ada.',
    TRUE, TRUE, '["penjualan","customer","piutang","tracking"]'::jsonb
),
(
    'skill-stok-manufaktur',
    'stok-manufaktur',
    'Stok, Gudang, BOM & Tracking Produksi',
    'operasional',
    'Memantau stok menipis, Work Order / SPK, BOM, antrean Tracking Produksi, serta eskalasi kendala.',
    E'# Stok & Manufaktur\n- Jangan mengasumsikan urutan tahap industri tertentu; ikuti master tahap perusahaan di Tracking Produksi.\n- Saat staf melaporkan kendala produksi, pastikan catatan kendala terisi dan terlihat oleh Marketing.\n- Periksa ketersediaan stok bahan baku sebelum menyarankan rilis SPK.',
    TRUE, TRUE, '["stok","bom","spk","tracking","manufaktur"]'::jsonb
),
(
    'skill-desain-dokumen',
    'desain-dokumen',
    'Desain & Format Dokumen B2B',
    'dokumen',
    'Membantu menyusun placeholder {{...}}, kop surat, logo, layer watermark/stempel, dan ukuran kertas cetak.',
    E'# Format Dokumen B2B\n- Gunakan placeholder resmi ({{company.*}}, {{party.*}}, {{doc.*}}, {{user.name}}).\n- Gunakan layer behind_text untuk kop surat/watermark dan in_front untuk stempel/tanda tangan.\n- Pastikan kolom harga disembunyikan bila membuat template Surat Jalan tanpa harga.',
    TRUE, TRUE, '["dokumen","cetak","template","pdf"]'::jsonb
),
(
    'skill-self-improvement',
    'self-improvement-review',
    'Self-Improvement Review Loop (Hermes)',
    'meta',
    'Mengevaluasi koreksi user pasca-sesi dan mengusulkan pembaruan memori/skill untuk ditinjau manusia.',
    E'# Self-Improvement Loop\n- Catat koreksi berulang dari pengguna sebagai usulan memori (status: pending_review).\n- Jangan pernah memodifikasi aturan akuntansi/pajak secara diam-diam tanpa persetujuan admin.\n- Prioritaskan patch ringkas daripada menulis ulang seluruh instruksi.',
    TRUE, TRUE, '["memory","hermes","review","meta"]'::jsonb
)
ON CONFLICT ("slug") DO NOTHING;

-- Built-in Countimo MCP Server entry (2-way MCP exposure)
INSERT INTO "sys_agent_mcp_server" ("id", "name", "direction", "transport", "endpoint_or_cmd", "description", "enabled", "status")
VALUES (
    'mcp-countimo-server',
    'Countimo MCP Server (Lokal)',
    'server',
    'streamable_http',
    'http://127.0.0.1:8443/api/v1/mcp',
    'Endpoint MCP JSON-RPC 2.0 milik Countimo agar agent eksternal (VS Code Copilot, Claude, OpenCode, Antigravity) dapat mengakses data ERP secara aman melalui JWT & RBAC.',
    TRUE,
    'ready'
)
ON CONFLICT ("name") DO NOTHING;

-- Starter approved memories (graph seeds)
INSERT INTO "sys_agent_memory" ("id", "title", "layer", "content", "status", "source_session", "tags_json", "created_by")
VALUES
(
    'mem-zero-trust',
    'Prinsip Zero-Trust Mutasi Data',
    'prompt_memory',
    'Seluruh perubahan dokumen transaksi (simpan, submit, cancel, hapus) wajib meminta konfirmasi eksplisit manusia dan tunduk pada RBAC/RLS PostgreSQL.',
    'approved', 'system-init', '["keamanan","rbac","jurnal","dokumen"]'::jsonb, 'system'
),
(
    'mem-tracking-custom',
    'Tahapan Tracking Produksi Bersifat Kustom',
    'company_rule',
    'Setiap perusahaan menentukan sendiri divisi, tahap, sub-proses, dan Kepala Divisi di menu Tracking Produksi. Jangan mengasumsikan alur industri tertentu.',
    'approved', 'system-init', '["tracking","manufaktur","operasional"]'::jsonb, 'system'
)
ON CONFLICT ("id") DO NOTHING;

INSERT INTO "sys_agent_memory_link" ("id", "source_kind", "source_id", "target_kind", "target_id", "relation")
VALUES
('lnk-1', 'memory', 'mem-zero-trust', 'skill', 'skill-akuntansi-psak', 'governs'),
('lnk-2', 'memory', 'mem-zero-trust', 'skill', 'skill-pajak-coretax', 'governs'),
('lnk-3', 'memory', 'mem-tracking-custom', 'skill', 'skill-stok-manufaktur', 'guides'),
('lnk-4', 'memory', 'mem-tracking-custom', 'skill', 'skill-penjualan-piutang', 'informs'),
('lnk-5', 'skill', 'skill-self-improvement', 'memory', 'mem-zero-trust', 'reviews'),
('lnk-6', 'mcp', 'mcp-countimo-server', 'skill', 'skill-penjualan-piutang', 'exposes')
ON CONFLICT ("id") DO NOTHING;
