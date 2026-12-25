-- Nomia Migration 0048: RBAC Tier 1 Operational Roles
-- Adds standard operational manager roles to the Tier 1 preset and existing active Tier 1
-- accounts so owners/Admin Operasional are not denied on Asset, Project, Tax, etc.
-- Idempotent: unions and deduplicates JSONB role arrays while preserving existing order.
-- Registered in NON_CODEGEN_MIGRATIONS (crates/countimo-codegen/src/lib.rs).

WITH extra_roles(role_name, ord) AS (
    VALUES
        ('Accounts Manager', 1),
        ('Stock Manager', 2),
        ('Sales Manager', 3),
        ('Purchase Manager', 4),
        ('Manufacturing Manager', 5),
        ('Projects Manager', 6),
        ('Pajak Admin', 7),
        ('HR Manager', 8),
        ('Quality Manager', 9)
)
UPDATE "sys_rbac_tier_preset" AS p
SET "default_roles" = (
    SELECT jsonb_agg(to_jsonb(merged.role_name) ORDER BY merged.ord)
    FROM (
        SELECT role_name, MIN(ord) AS ord
        FROM (
            SELECT value AS role_name, ordinality AS ord
            FROM jsonb_array_elements_text(COALESCE(p."default_roles", '[]'::jsonb)) WITH ORDINALITY
            UNION ALL
            SELECT er.role_name, 1000 + er.ord
            FROM extra_roles er
        ) all_roles
        GROUP BY role_name
    ) merged
)
WHERE p."tier" = 1;

WITH extra_roles(role_name, ord) AS (
    VALUES
        ('Accounts Manager', 1),
        ('Stock Manager', 2),
        ('Sales Manager', 3),
        ('Purchase Manager', 4),
        ('Manufacturing Manager', 5),
        ('Projects Manager', 6),
        ('Pajak Admin', 7),
        ('HR Manager', 8),
        ('Quality Manager', 9)
)
UPDATE "sys_auth_account" AS a
SET "roles" = (
    SELECT jsonb_agg(to_jsonb(merged.role_name) ORDER BY merged.ord)
    FROM (
        SELECT role_name, MIN(ord) AS ord
        FROM (
            SELECT value AS role_name, ordinality AS ord
            FROM jsonb_array_elements_text(COALESCE(a."roles", '[]'::jsonb)) WITH ORDINALITY
            UNION ALL
            SELECT er.role_name, 1000 + er.ord
            FROM extra_roles er
        ) all_roles
        GROUP BY role_name
    ) merged
)
WHERE a."tier" = 1
  AND a."is_active" = TRUE;
