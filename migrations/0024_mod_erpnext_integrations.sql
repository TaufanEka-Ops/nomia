-- Countimo Clean-Room Migration 0024: Module ERPNext Integrations (0 physical, 1 single, 0 virtual)
-- Generated deterministically by countimo-codegen (do not edit by hand).

-- [single] Plaid Settings (plaid_settings) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('plaid_settings', 'Plaid Settings', 'single', NULL, 9)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

