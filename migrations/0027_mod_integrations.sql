-- Countimo Clean-Room Migration 0027: Module Integrations (18 physical, 6 single, 0 virtual)
-- Generated deterministically by countimo-codegen (do not edit by hand).

-- DocType: Connected App (Connected App)
CREATE TABLE IF NOT EXISTS "doc_connected_app" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "provider_name" VARCHAR(255),
    "openid_configuration" VARCHAR(255),
    "client_id" VARCHAR(255),
    "redirect_uri" VARCHAR(255),
    "client_secret" BYTEA,
    "authorization_uri" TEXT,
    "token_uri" VARCHAR(255),
    "revocation_uri" VARCHAR(255),
    "userinfo_uri" VARCHAR(255),
    "introspection_uri" VARCHAR(255)
);

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('connected_app', 'Connected App', 'document', 'doc_connected_app', 19)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] Geolocation Settings (geolocation_settings) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('geolocation_settings', 'Geolocation Settings', 'single', NULL, 4)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Google Calendar (Google Kalender)
CREATE TABLE IF NOT EXISTS "doc_google_calendar" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "enable" BOOLEAN NOT NULL DEFAULT FALSE,
    "calendar_name" VARCHAR(255),
    "user" VARCHAR(140),
    "pull_from_google_calendar" BOOLEAN NOT NULL DEFAULT FALSE,
    "sync_as_public" BOOLEAN NOT NULL DEFAULT FALSE,
    "push_to_google_calendar" BOOLEAN NOT NULL DEFAULT FALSE,
    "google_calendar_id" VARCHAR(255),
    "refresh_token" BYTEA,
    "authorization_code" BYTEA,
    "next_sync_token" BYTEA
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_google_calendar_calendar_name" ON "doc_google_calendar" ("calendar_name") WHERE "calendar_name" IS NOT NULL AND "calendar_name" <> '';
CREATE INDEX IF NOT EXISTS "idx_google_calendar_user" ON "doc_google_calendar" ("user");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('google_calendar', 'Google Calendar', 'document', 'doc_google_calendar', 15)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Google Contacts (Google Kontak)
CREATE TABLE IF NOT EXISTS "doc_google_contacts" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "enable" BOOLEAN NOT NULL DEFAULT FALSE,
    "email_id" VARCHAR(255),
    "last_sync_on" TIMESTAMPTZ,
    "authorization_code" BYTEA,
    "refresh_token" BYTEA,
    "next_sync_token" BYTEA,
    "pull_from_google_contacts" BOOLEAN NOT NULL DEFAULT FALSE,
    "push_to_google_contacts" BOOLEAN NOT NULL DEFAULT FALSE
);

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('google_contacts', 'Google Contacts', 'document', 'doc_google_contacts', 13)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] Google Settings (google_settings) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('google_settings', 'Google Settings', 'single', NULL, 9)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Integration Request (Integrasi Permintaan)
CREATE TABLE IF NOT EXISTS "doc_integration_request" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "request_id" VARCHAR(255),
    "integration_request_service" VARCHAR(255),
    "is_remote_request" BOOLEAN NOT NULL DEFAULT FALSE,
    "request_description" VARCHAR(255),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Queued', 'Authorized', 'Completed', 'Cancelled', 'Failed')),
    "url" TEXT,
    "request_headers" TEXT,
    "data" TEXT,
    "response_headers" TEXT,
    "output" TEXT,
    "error" TEXT,
    "reference_doctype" VARCHAR(140),
    "reference_docname" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_integration_request_reference_doctype" ON "doc_integration_request" ("reference_doctype");
CREATE INDEX IF NOT EXISTS "idx_integration_request_reference_doctype_reference_docname" ON "doc_integration_request" ("reference_doctype", "reference_docname");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('integration_request', 'Integration Request', 'document', 'doc_integration_request', 18)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: LDAP Group Mapping (LDAP Grup Pemetaan)
CREATE TABLE IF NOT EXISTS "doc_ldap_group_mapping" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "parent" VARCHAR(140) NOT NULL,
    "parenttype" VARCHAR(140) NOT NULL,
    "parentfield" VARCHAR(140) NOT NULL,
    "ldap_group" VARCHAR(255),
    "erpnext_role" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_ldap_group_mapping_parent_lookup" ON "doc_ldap_group_mapping" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_ldap_group_mapping_erpnext_role" ON "doc_ldap_group_mapping" ("erpnext_role");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('ldap_group_mapping', 'LDAP Group Mapping', 'child_table', 'doc_ldap_group_mapping', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] LDAP Settings (ldap_settings) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('ldap_settings', 'LDAP Settings', 'single', NULL, 43)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: OAuth Authorization Code (OAuth Otorisasi Kode)
CREATE TABLE IF NOT EXISTS "doc_oauth_authorization_code" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "client" VARCHAR(140),
    "user" VARCHAR(140),
    "scopes" TEXT,
    "authorization_code" VARCHAR(255),
    "expiration_time" TIMESTAMPTZ,
    "redirect_uri_bound_to_authorization_code" VARCHAR(255),
    "validity" VARCHAR(140) CHECK ("validity" IS NULL OR "validity" = '' OR "validity" IN ('Valid', 'Invalid')),
    "nonce" VARCHAR(255),
    "code_challenge" VARCHAR(255),
    "code_challenge_method" VARCHAR(140) CHECK ("code_challenge_method" IS NULL OR "code_challenge_method" = '' OR "code_challenge_method" IN ('s256', 'plain'))
);
CREATE INDEX IF NOT EXISTS "idx_oauth_authorization_code_client" ON "doc_oauth_authorization_code" ("client");
CREATE INDEX IF NOT EXISTS "idx_oauth_authorization_code_user" ON "doc_oauth_authorization_code" ("user");
CREATE UNIQUE INDEX IF NOT EXISTS "uq_oauth_authorization_code_authorization_code" ON "doc_oauth_authorization_code" ("authorization_code") WHERE "authorization_code" IS NOT NULL AND "authorization_code" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('oauth_authorization_code', 'OAuth Authorization Code', 'document', 'doc_oauth_authorization_code', 10)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: OAuth Bearer Token (OAuth Bearer Token)
CREATE TABLE IF NOT EXISTS "doc_oauth_bearer_token" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "client" VARCHAR(140),
    "user" VARCHAR(140),
    "scopes" TEXT,
    "access_token" VARCHAR(255),
    "refresh_token" VARCHAR(255),
    "expiration_time" TIMESTAMPTZ,
    "expires_in" BIGINT NOT NULL DEFAULT 0,
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Active', 'Revoked'))
);
CREATE INDEX IF NOT EXISTS "idx_oauth_bearer_token_client" ON "doc_oauth_bearer_token" ("client");
CREATE INDEX IF NOT EXISTS "idx_oauth_bearer_token_user" ON "doc_oauth_bearer_token" ("user");
CREATE UNIQUE INDEX IF NOT EXISTS "uq_oauth_bearer_token_access_token" ON "doc_oauth_bearer_token" ("access_token") WHERE "access_token" IS NOT NULL AND "access_token" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('oauth_bearer_token', 'OAuth Bearer Token', 'document', 'doc_oauth_bearer_token', 8)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: OAuth Client (OAuth Klien)
CREATE TABLE IF NOT EXISTS "doc_oauth_client" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "client_id" VARCHAR(255),
    "user" VARCHAR(140),
    "client_secret" VARCHAR(255),
    "default_redirect_uri" VARCHAR(255),
    "skip_authorization" BOOLEAN NOT NULL DEFAULT FALSE,
    "app_name" VARCHAR(255),
    "scopes" TEXT,
    "redirect_uris" TEXT,
    "client_uri" VARCHAR(255),
    "software_id" VARCHAR(255),
    "tos_uri" VARCHAR(255),
    "contacts" TEXT,
    "logo_uri" VARCHAR(255),
    "software_version" VARCHAR(255),
    "policy_uri" VARCHAR(255),
    "grant_type" VARCHAR(140) CHECK ("grant_type" IS NULL OR "grant_type" = '' OR "grant_type" IN ('Authorization Code', 'Implicit')),
    "token_endpoint_auth_method" VARCHAR(140) CHECK ("token_endpoint_auth_method" IS NULL OR "token_endpoint_auth_method" = '' OR "token_endpoint_auth_method" IN ('Client Secret Basic', 'Client Secret Post', 'None')),
    "response_type" VARCHAR(140) CHECK ("response_type" IS NULL OR "response_type" = '' OR "response_type" IN ('Code', 'Token'))
);
CREATE INDEX IF NOT EXISTS "idx_oauth_client_user" ON "doc_oauth_client" ("user");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('oauth_client', 'OAuth Client', 'document', 'doc_oauth_client', 26)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: OAuth Client Role (OAuth Klien Peran)
CREATE TABLE IF NOT EXISTS "doc_oauth_client_role" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "parent" VARCHAR(140) NOT NULL,
    "parenttype" VARCHAR(140) NOT NULL,
    "parentfield" VARCHAR(140) NOT NULL,
    "role" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_oauth_client_role_parent_lookup" ON "doc_oauth_client_role" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_oauth_client_role_role" ON "doc_oauth_client_role" ("role");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('oauth_client_role', 'OAuth Client Role', 'child_table', 'doc_oauth_client_role', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] OAuth Provider Settings (oauth_provider_settings) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('oauth_provider_settings', 'OAuth Provider Settings', 'single', NULL, 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: OAuth Scope (OAuth Scope)
CREATE TABLE IF NOT EXISTS "doc_oauth_scope" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "parent" VARCHAR(140) NOT NULL,
    "parenttype" VARCHAR(140) NOT NULL,
    "parentfield" VARCHAR(140) NOT NULL,
    "scope" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_oauth_scope_parent_lookup" ON "doc_oauth_scope" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('oauth_scope', 'OAuth Scope', 'child_table', 'doc_oauth_scope', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] OAuth Settings (oauth_settings) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('oauth_settings', 'OAuth Settings', 'single', NULL, 19)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] Push Notification Settings (push_notification_settings) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('push_notification_settings', 'Push Notification Settings', 'single', NULL, 5)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Query Parameters (Query Parameter)
CREATE TABLE IF NOT EXISTS "doc_query_parameters" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "parent" VARCHAR(140) NOT NULL,
    "parenttype" VARCHAR(140) NOT NULL,
    "parentfield" VARCHAR(140) NOT NULL,
    "key" VARCHAR(255),
    "value" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_query_parameters_parent_lookup" ON "doc_query_parameters" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('query_parameters', 'Query Parameters', 'child_table', 'doc_query_parameters', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Slack Webhook URL (Slack Webhook URL)
CREATE TABLE IF NOT EXISTS "doc_slack_webhook_url" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "webhook_name" VARCHAR(255),
    "webhook_url" VARCHAR(255),
    "show_document_link" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_slack_webhook_url_webhook_name" ON "doc_slack_webhook_url" ("webhook_name") WHERE "webhook_name" IS NOT NULL AND "webhook_name" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('slack_webhook_url', 'Slack Webhook URL', 'document', 'doc_slack_webhook_url', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Social Login Key (Sosial Login Kunci)
CREATE TABLE IF NOT EXISTS "doc_social_login_key" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "enable_social_login" BOOLEAN NOT NULL DEFAULT FALSE,
    "social_login_provider" VARCHAR(140) CHECK ("social_login_provider" IS NULL OR "social_login_provider" = '' OR "social_login_provider" IN ('Custom', 'Facebook', 'Frappe', 'GitHub', 'Google', 'Office 365', 'Salesforce', 'fairlogin', 'Keycloak')),
    "client_id" VARCHAR(255),
    "provider_name" VARCHAR(255),
    "client_secret" BYTEA,
    "icon" VARCHAR(255),
    "base_url" VARCHAR(255),
    "sign_ups" VARCHAR(140) CHECK ("sign_ups" IS NULL OR "sign_ups" = '' OR "sign_ups" IN ('Allow', 'Deny')),
    "show_in_resource_metadata" BOOLEAN NOT NULL DEFAULT FALSE,
    "authorize_url" VARCHAR(255),
    "access_token_url" VARCHAR(255),
    "redirect_url" VARCHAR(255),
    "api_endpoint" VARCHAR(255),
    "custom_base_url" BOOLEAN NOT NULL DEFAULT FALSE,
    "api_endpoint_args" TEXT,
    "auth_url_data" TEXT,
    "user_id_property" VARCHAR(255)
);

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('social_login_key', 'Social Login Key', 'document', 'doc_social_login_key', 25)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Token Cache (Token Cache)
CREATE TABLE IF NOT EXISTS "doc_token_cache" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "user" VARCHAR(140),
    "connected_app" VARCHAR(140),
    "provider_name" VARCHAR(255),
    "access_token" BYTEA,
    "refresh_token" BYTEA,
    "expires_in" BIGINT NOT NULL DEFAULT 0,
    "state" VARCHAR(255),
    "success_uri" VARCHAR(255),
    "token_type" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_token_cache_user" ON "doc_token_cache" ("user");
CREATE INDEX IF NOT EXISTS "idx_token_cache_connected_app" ON "doc_token_cache" ("connected_app");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('token_cache', 'Token Cache', 'document', 'doc_token_cache', 10)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Webhook (Webhook)
CREATE TABLE IF NOT EXISTS "doc_webhook" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "webhook_doctype" VARCHAR(140),
    "webhook_docevent" VARCHAR(140) CHECK ("webhook_docevent" IS NULL OR "webhook_docevent" = '' OR "webhook_docevent" IN ('after_insert', 'on_update', 'on_submit', 'on_cancel', 'on_trash', 'on_update_after_submit', 'on_change', 'workflow_transition')),
    "enabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "condition" TEXT,
    "request_url" TEXT,
    "is_dynamic_url" BOOLEAN NOT NULL DEFAULT FALSE,
    "timeout" BIGINT NOT NULL DEFAULT 0,
    "background_jobs_queue" VARCHAR(255),
    "request_method" VARCHAR(140) CHECK ("request_method" IS NULL OR "request_method" = '' OR "request_method" IN ('POST', 'PUT', 'DELETE')),
    "request_structure" VARCHAR(140) CHECK ("request_structure" IS NULL OR "request_structure" = '' OR "request_structure" IN ('Form URL-Encoded', 'JSON')),
    "enable_security" BOOLEAN NOT NULL DEFAULT FALSE,
    "webhook_secret" BYTEA,
    "webhook_json" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_webhook_webhook_doctype" ON "doc_webhook" ("webhook_doctype");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('webhook', 'Webhook', 'document', 'doc_webhook', 25)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Webhook Data (Webhook Data)
CREATE TABLE IF NOT EXISTS "doc_webhook_data" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "parent" VARCHAR(140) NOT NULL,
    "parenttype" VARCHAR(140) NOT NULL,
    "parentfield" VARCHAR(140) NOT NULL,
    "fieldname" VARCHAR(140),
    "key" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_webhook_data_parent_lookup" ON "doc_webhook_data" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('webhook_data', 'Webhook Data', 'child_table', 'doc_webhook_data', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Webhook Header (Webhook Kepala)
CREATE TABLE IF NOT EXISTS "doc_webhook_header" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "parent" VARCHAR(140) NOT NULL,
    "parenttype" VARCHAR(140) NOT NULL,
    "parentfield" VARCHAR(140) NOT NULL,
    "key" TEXT,
    "value" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_webhook_header_parent_lookup" ON "doc_webhook_header" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('webhook_header', 'Webhook Header', 'child_table', 'doc_webhook_header', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Webhook Request Log (Webhook Permintaan Log)
CREATE TABLE IF NOT EXISTS "doc_webhook_request_log" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "webhook" VARCHAR(140),
    "reference_doctype" VARCHAR(255),
    "reference_document" VARCHAR(255),
    "headers" TEXT,
    "data" TEXT,
    "user" VARCHAR(140),
    "url" TEXT,
    "response" TEXT,
    "error" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_webhook_request_log_webhook" ON "doc_webhook_request_log" ("webhook");
CREATE INDEX IF NOT EXISTS "idx_webhook_request_log_user" ON "doc_webhook_request_log" ("user");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('webhook_request_log', 'Webhook Request Log', 'document', 'doc_webhook_request_log', 10)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'countimo_app') THEN
        GRANT SELECT, INSERT, UPDATE, DELETE ON TABLE "doc_connected_app", "doc_google_calendar", "doc_google_contacts", "doc_integration_request", "doc_ldap_group_mapping", "doc_oauth_authorization_code", "doc_oauth_bearer_token", "doc_oauth_client", "doc_oauth_client_role", "doc_oauth_scope", "doc_query_parameters", "doc_slack_webhook_url", "doc_social_login_key", "doc_token_cache", "doc_webhook", "doc_webhook_data", "doc_webhook_header", "doc_webhook_request_log" TO "countimo_app";
    END IF;
END $$;
