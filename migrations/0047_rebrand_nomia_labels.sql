-- Nomia Migration 0047: Rebrand display labels from Countimo to Nomia
-- Updates seeded display text only; internal IDs (e.g. mcp-countimo-server) stay stable.
-- Registered in NON_CODEGEN_MIGRATIONS (crates/countimo-codegen/src/lib.rs).

UPDATE "sys_rbac_role"
SET "note_id" = 'Peran dasar akses desktop Nomia'
WHERE "role_name" = 'Desk User'
  AND "note_id" = 'Peran dasar akses desktop Countimo';

UPDATE "sys_agent_mcp_server"
SET
    "name" = 'Nomia MCP Server (Lokal)',
    "description" = 'Endpoint MCP JSON-RPC 2.0 milik Nomia agar agent eksternal (VS Code Copilot, Claude, OpenCode, Antigravity) dapat mengakses data ERP secara aman melalui JWT & RBAC.',
    "updated_at" = NOW()
WHERE "id" = 'mcp-countimo-server';

UPDATE "sys_agent_skill"
SET
    "summary" = 'Memeriksa keseimbangan Debit/Kredit, jurnal umum, rekonsiliasi bank, dan laporan keuangan PSAK untuk bisnis.',
    "updated_at" = NOW()
WHERE "slug" = 'akuntansi-psak'
  AND "summary" LIKE '%PSAK UMKM%';

UPDATE "sys_knowledge_entry"
SET "body" = REPLACE("body", 'Countimo ', 'Nomia ')
WHERE "body" LIKE '%Countimo %';
