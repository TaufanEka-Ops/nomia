-- Countimo Clean-Room Migration 0003: Non-Superuser Role `countimo_app`, Grants & Default RBAC Seeds
-- Owned by Sub-Milestone 1A (countimo-rbac).

DO $$
BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'countimo_app') THEN
        CREATE ROLE countimo_app NOLOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOINHERIT;
    END IF;
END
$$;

GRANT USAGE ON SCHEMA public TO countimo_app;
GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA public TO countimo_app;
ALTER DEFAULT PRIVILEGES IN SCHEMA public GRANT SELECT, INSERT, UPDATE, DELETE ON TABLES TO countimo_app;

-- Immutable security_audit_log: INSERT & SELECT only for countimo_app (UPDATE/DELETE/TRUNCATE yield SQLSTATE 42501)
REVOKE UPDATE, DELETE, TRUNCATE ON "security_audit_log" FROM countimo_app;
GRANT SELECT, INSERT ON "security_audit_log" TO countimo_app;

-- Protect AuthAccount credentials & tokens from generic CRUD queries executed under countimo_app
REVOKE ALL ON "sys_auth_account", "sys_refresh_token", "sys_bootstrap_lock" FROM countimo_app;

-- Default Kill-Switch & Bootstrap Lock singleton rows
INSERT INTO "sys_kill_switch" ("id", "global_disabled", "disabled_accounts")
VALUES (1, FALSE, '[]'::jsonb)
ON CONFLICT ("id") DO NOTHING;

INSERT INTO "sys_bootstrap_lock" ("id", "is_locked")
VALUES (1, FALSE)
ON CONFLICT ("id") DO NOTHING;

-- Seed all 52 Roles
INSERT INTO "sys_rbac_role" ("role_name", "desk_access", "tier_category", "default_tier", "is_active_desktop", "note_id") VALUES
('Academics User', TRUE, 'tier3_staff', 3, TRUE, 'Input harian & buat draf pada modul divisinya'),
('Accounts Manager', TRUE, 'tier2_head', 2, TRUE, 'Hak Submit, Cancel, Amend & persetujuan modul akuntansi'),
('Accounts User', TRUE, 'tier3_staff', 3, TRUE, 'Input harian & buat draf pada modul akuntansi'),
('Administrator', TRUE, 'tier0_admin_server', 0, TRUE, 'Super-Admin Server (eksklusif di PC Server loopback + TOTP + Device Key)'),
('All', TRUE, 'base_all_accounts', NULL, TRUE, 'Peran dasar semua akun aktif'),
('Analytics', TRUE, 'base_all_accounts', NULL, TRUE, 'Peran dasar analitik dasbor'),
('Auditor', TRUE, 'tier4_auditor', 4, TRUE, 'Baca saja seluruh dokumen keuangan & laporan'),
('Customer', FALSE, 'drop_web', NULL, FALSE, 'Peran portal/CMS publik (non-aktif di desktop internal)'),
('Dashboard Manager', TRUE, 'tier2_head', 2, TRUE, 'Pengelola dasbor & metrik divisi'),
('Delivery Manager', TRUE, 'tier2_head', 2, TRUE, 'Hak Submit, Cancel, Amend & persetujuan pengiriman'),
('Delivery User', TRUE, 'tier3_staff', 3, TRUE, 'Input harian & buat draf pengiriman'),
('Desk User', TRUE, 'base_all_accounts', NULL, TRUE, 'Peran dasar akses desktop Countimo'),
('Employee', TRUE, 'base_all_accounts', NULL, TRUE, 'Peran dasar karyawan aktif'),
('Fleet Manager', TRUE, 'tier2_head', 2, TRUE, 'Pengelola armada operasional'),
('Flow User', TRUE, 'base_all_accounts', NULL, TRUE, 'Peran dasar penggunaan asisten AI sesuai ai_account_policy'),
('Fulfillment User', TRUE, 'tier3_staff', 3, TRUE, 'Input harian pemenuhan pesanan'),
('Guest', FALSE, 'drop_web', NULL, FALSE, 'Peran portal/CMS publik (non-aktif di desktop internal)'),
('HR Manager', TRUE, 'tier2_head', 2, TRUE, 'Hak Submit, Cancel, Amend & persetujuan SDM'),
('HR User', TRUE, 'tier3_staff', 3, TRUE, 'Input harian & buat draf SDM'),
('Inbox User', TRUE, 'tier3_staff', 3, TRUE, 'Akses kotak masuk komunikasi'),
('Item Manager', TRUE, 'tier2_head', 2, TRUE, 'Pengelola master barang & varian'),
('Knowledge Base Contributor', TRUE, 'drop_web', NULL, FALSE, 'Peran portal/CMS publik (non-aktif di desktop internal)'),
('Knowledge Base Editor', TRUE, 'drop_web', NULL, FALSE, 'Peran portal/CMS publik (non-aktif di desktop internal)'),
('Maintenance Manager', TRUE, 'tier2_head', 2, TRUE, 'Hak Submit, Cancel, Amend & persetujuan pemeliharaan'),
('Maintenance User', TRUE, 'tier3_staff', 3, TRUE, 'Input harian & buat draf pemeliharaan'),
('Manufacturing Manager', TRUE, 'tier2_head', 2, TRUE, 'Hak Submit, Cancel, Amend & persetujuan manufaktur'),
('Manufacturing User', TRUE, 'tier3_staff', 3, TRUE, 'Input harian & buat draf manufaktur'),
('Marketing Manager', TRUE, 'tier2_head', 2, TRUE, 'Pengelola kampanye & pemasaran'),
('Newsletter Manager', TRUE, 'drop_web', NULL, FALSE, 'Peran portal/CMS publik (non-aktif di desktop internal)'),
('Pajak Admin', TRUE, 'tier2_head', 2, TRUE, 'Ekspor XML CoreTax DJP & pengelolaan NSFP'),
('Pajak User', TRUE, 'tier3_staff', 3, TRUE, 'Input draf dokumen pajak lokal Indonesia'),
('Prepared Report User', TRUE, 'base_all_accounts', NULL, TRUE, 'Peran dasar laporan terjadwal'),
('Projects Manager', TRUE, 'tier2_head', 2, TRUE, 'Hak Submit, Cancel, Amend & persetujuan proyek'),
('Projects User', TRUE, 'tier3_staff', 3, TRUE, 'Input harian & buat draf proyek'),
('Purchase Manager', TRUE, 'tier2_head', 2, TRUE, 'Hak Submit, Cancel, Amend & persetujuan pembelian'),
('Purchase Master Manager', TRUE, 'tier2_head', 2, TRUE, 'Pengelola master pemasok & harga beli'),
('Purchase User', TRUE, 'tier3_staff', 3, TRUE, 'Input harian & buat draf pembelian'),
('Quality Manager', TRUE, 'tier2_head', 2, TRUE, 'Hak Submit, Cancel, Amend & persetujuan mutu'),
('Report Manager', TRUE, 'tier2_head', 2, TRUE, 'Pengelola laporan lintas modul'),
('Sales Manager', TRUE, 'tier2_head', 2, TRUE, 'Hak Submit, Cancel, Amend & persetujuan penjualan'),
('Sales Master Manager', TRUE, 'tier2_head', 2, TRUE, 'Pengelola master pelanggan & daftar harga'),
('Sales User', TRUE, 'tier3_staff', 3, TRUE, 'Input harian & buat draf penjualan'),
('Script Manager', TRUE, 'tier0_only', 0, TRUE, 'Eksklusif Tier 0 Admin Server'),
('Stock Manager', TRUE, 'tier2_head', 2, TRUE, 'Hak Submit, Cancel, Amend & persetujuan persediaan'),
('Stock User', TRUE, 'tier3_staff', 3, TRUE, 'Input harian & buat draf persediaan'),
('Studio User', TRUE, 'tier3_staff', 3, TRUE, 'Input kustomisasi formulir terbatas'),
('Supplier', FALSE, 'drop_web', NULL, FALSE, 'Peran portal/CMS publik (non-aktif di desktop internal)'),
('Support Team', TRUE, 'tier3_staff', 3, TRUE, 'Penanganan tiket dukungan pelanggan'),
('System Manager', TRUE, 'tier0_or_tier1', 1, TRUE, 'Pengelola bisnis & modul; tetap diblokir 403 di endpoint tata kelola Tier 0'),
('Translator', TRUE, 'tier3_staff', 3, TRUE, 'Kontribusi terjemahan istilah'),
('Website Manager', TRUE, 'drop_web', NULL, FALSE, 'Peran portal/CMS publik (non-aktif di desktop internal)'),
('Workspace Manager', TRUE, 'tier0_or_tier1', 1, TRUE, 'Pengelola tata letak workspace operasional')
ON CONFLICT ("role_name") DO NOTHING;

-- Seed 5 Role Profiles
INSERT INTO "sys_rbac_role_profile" ("name", "label_id", "default_tier", "focus_modules", "roles") VALUES
('Accounts', 'Profil Tim Keuangan & Pajak', 2, '["Accounts", "ERPNext Indonesia Localisation", "Setup"]'::jsonb, '["All", "Desk User", "Employee", "Flow User", "Prepared Report User", "Accounts User", "Accounts Manager", "Pajak User", "Pajak Admin"]'::jsonb),
('Inventory', 'Profil Tim Gudang & Persediaan', 2, '["Stock", "Setup"]'::jsonb, '["All", "Desk User", "Employee", "Flow User", "Prepared Report User", "Stock User", "Stock Manager", "Delivery User", "Item Manager"]'::jsonb),
('Manufacturing', 'Profil Tim Produksi & Manufaktur', 2, '["Manufacturing", "Stock", "Quality Management"]'::jsonb, '["All", "Desk User", "Employee", "Flow User", "Prepared Report User", "Manufacturing User", "Manufacturing Manager", "Stock User", "Quality Manager"]'::jsonb),
('Purchase', 'Profil Tim Pembelian', 3, '["Buying", "Stock", "Accounts"]'::jsonb, '["All", "Desk User", "Employee", "Flow User", "Prepared Report User", "Purchase User", "Purchase Manager", "Purchase Master Manager"]'::jsonb),
('Sales', 'Profil Tim Penjualan & Kasir', 3, '["Selling", "CRM", "Stock", "Accounts"]'::jsonb, '["All", "Desk User", "Employee", "Flow User", "Prepared Report User", "Sales User", "Sales Manager", "Sales Master Manager", "Delivery User"]'::jsonb)
ON CONFLICT ("name") DO NOTHING;

-- Seed 9 Custom DocPerms (Address)
INSERT INTO "sys_rbac_custom_docperm" ("id", "parent", "role", "permlevel", "if_owner", "read", "write", "create", "delete", "submit", "cancel", "amend", "report", "export", "import", "print", "email", "select", "share") VALUES
('cdp_address_accounts_user_0', 'Address', 'Accounts User', 0, FALSE, TRUE, TRUE, TRUE, FALSE, FALSE, FALSE, FALSE, TRUE, FALSE, FALSE, TRUE, TRUE, FALSE, TRUE),
('cdp_address_purchase_user_0', 'Address', 'Purchase User', 0, FALSE, TRUE, TRUE, TRUE, FALSE, FALSE, FALSE, FALSE, TRUE, FALSE, FALSE, TRUE, TRUE, FALSE, TRUE),
('cdp_address_all_0', 'Address', 'All', 0, TRUE, TRUE, TRUE, TRUE, FALSE, FALSE, FALSE, FALSE, FALSE, TRUE, FALSE, TRUE, FALSE, FALSE, FALSE),
('cdp_address_sales_user_0', 'Address', 'Sales User', 0, FALSE, TRUE, TRUE, TRUE, FALSE, FALSE, FALSE, FALSE, TRUE, FALSE, FALSE, TRUE, TRUE, FALSE, TRUE),
('cdp_address_maintenance_user_0', 'Address', 'Maintenance User', 0, FALSE, TRUE, TRUE, TRUE, FALSE, FALSE, FALSE, FALSE, TRUE, FALSE, FALSE, TRUE, TRUE, FALSE, TRUE),
('cdp_address_system_manager_0', 'Address', 'System Manager', 0, FALSE, TRUE, TRUE, TRUE, TRUE, FALSE, FALSE, FALSE, TRUE, TRUE, TRUE, TRUE, TRUE, FALSE, TRUE),
('cdp_address_accounts_manager_0', 'Address', 'Accounts Manager', 0, FALSE, TRUE, FALSE, FALSE, FALSE, FALSE, FALSE, FALSE, FALSE, FALSE, FALSE, FALSE, FALSE, FALSE, FALSE),
('cdp_address_system_manager_1', 'Address', 'System Manager', 1, FALSE, TRUE, TRUE, FALSE, FALSE, FALSE, FALSE, FALSE, FALSE, TRUE, FALSE, FALSE, FALSE, FALSE, FALSE),
('cdp_address_accounts_manager_1', 'Address', 'Accounts Manager', 1, FALSE, TRUE, TRUE, FALSE, FALSE, FALSE, FALSE, FALSE, FALSE, TRUE, FALSE, FALSE, FALSE, FALSE, FALSE)
ON CONFLICT ("id") DO NOTHING;

-- Seed Tier 0..4 Presets
INSERT INTO "sys_rbac_tier_preset" ("tier", "tier_key", "label_id", "default_roles", "default_ai_policy") VALUES
(0, 'tier0_admin_server', 'Admin Server (Tier 0)', '["Administrator", "System Manager", "Script Manager", "Workspace Manager", "All", "Desk User", "Flow User"]'::jsonb, '{"ai_enabled":true,"ai_mode":"full_with_confirmation","allowed_llm_providers":["openai_compatible","gemini","anthropic","ollama"],"max_transaction_amount_ai":"999999999999","blocked_tools":[],"require_pin_above_amount":null}'::jsonb),
(1, 'tier1_admin_ops', 'Admin Operasional / Pemilik (Tier 1)', '["System Manager", "Workspace Manager", "All", "Analytics", "Desk User", "Employee", "Flow User", "Prepared Report User"]'::jsonb, '{"ai_enabled":true,"ai_mode":"full_with_confirmation","allowed_llm_providers":["openai_compatible","gemini","anthropic","ollama"],"max_transaction_amount_ai":"500000000","blocked_tools":["eksekusi_kalkulasi_terbatas"],"require_pin_above_amount":"50000000"}'::jsonb),
(2, 'tier2_head', 'Kepala Divisi / Approver (Tier 2)', '["All", "Analytics", "Desk User", "Employee", "Flow User", "Prepared Report User", "Accounts Manager", "Stock Manager", "Sales Manager", "Purchase Manager"]'::jsonb, '{"ai_enabled":true,"ai_mode":"full_with_confirmation","allowed_llm_providers":["openai_compatible","gemini","anthropic","ollama"],"max_transaction_amount_ai":"100000000","blocked_tools":["eksekusi_kalkulasi_terbatas"],"require_pin_above_amount":"25000000"}'::jsonb),
(3, 'tier3_staff', 'Staf Operasional (Tier 3)', '["All", "Desk User", "Employee", "Flow User", "Prepared Report User", "Sales User", "Purchase User", "Stock User", "Accounts User"]'::jsonb, '{"ai_enabled":true,"ai_mode":"draft_only","allowed_llm_providers":["ollama","gemini","openai_compatible"],"max_transaction_amount_ai":"25000000","blocked_tools":["eksekusi_kalkulasi_terbatas","jalankan_aksi_dokumen","hapus_dokumen_draf"],"require_pin_above_amount":"10000000"}'::jsonb),
(4, 'tier4_auditor', 'Auditor / Viewer (Tier 4)', '["All", "Analytics", "Desk User", "Employee", "Flow User", "Prepared Report User", "Auditor"]'::jsonb, '{"ai_enabled":true,"ai_mode":"read_only","allowed_llm_providers":["ollama","gemini","openai_compatible"],"max_transaction_amount_ai":"0","blocked_tools":["buat_dokumen_draf","ubah_dokumen_draf","hapus_dokumen_draf","jalankan_aksi_dokumen","eksekusi_kalkulasi_terbatas","panggil_aksi_domain","ambil_halaman_web","minta_kredensial_aman"],"require_pin_above_amount":null}'::jsonb)
ON CONFLICT ("tier") DO NOTHING;
