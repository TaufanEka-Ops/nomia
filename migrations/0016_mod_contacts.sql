-- Countimo Clean-Room Migration 0016: Module Contacts (7 physical, 0 single, 0 virtual)
-- Generated deterministically by countimo-codegen (do not edit by hand).

-- DocType: Address (Alamat)
CREATE TABLE IF NOT EXISTS "doc_address" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "address_title" VARCHAR(255),
    "address_type" VARCHAR(140) CHECK ("address_type" IS NULL OR "address_type" = '' OR "address_type" IN ('Billing', 'Shipping', 'Office', 'Personal', 'Plant', 'Postal', 'Shop', 'Subsidiary', 'Warehouse', 'Current', 'Permanent', 'Other')),
    "address_line1" VARCHAR(255),
    "address_line2" VARCHAR(255),
    "city" VARCHAR(255),
    "county" VARCHAR(255),
    "state" VARCHAR(255),
    "country" VARCHAR(140),
    "pincode" VARCHAR(255),
    "email_id" VARCHAR(255),
    "phone" VARCHAR(255),
    "fax" VARCHAR(255),
    "is_primary_address" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_shipping_address" BOOLEAN NOT NULL DEFAULT FALSE,
    "disabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_your_company_address" BOOLEAN NOT NULL DEFAULT FALSE,
    "tax_category" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_address_country" ON "doc_address" ("country");
CREATE INDEX IF NOT EXISTS "idx_address_tax_category" ON "doc_address" ("tax_category");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('address', 'Address', 'document', 'doc_address', 21)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Address Template (Alamat Templat)
CREATE TABLE IF NOT EXISTS "doc_address_template" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "country" VARCHAR(140),
    "is_default" BOOLEAN NOT NULL DEFAULT FALSE,
    "template" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_address_template_country" ON "doc_address_template" ("country");
CREATE UNIQUE INDEX IF NOT EXISTS "uq_address_template_country" ON "doc_address_template" ("country") WHERE "country" IS NOT NULL AND "country" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('address_template', 'Address Template', 'document', 'doc_address_template', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Contact (Kontak)
CREATE TABLE IF NOT EXISTS "doc_contact" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "first_name" VARCHAR(255),
    "middle_name" VARCHAR(255),
    "last_name" VARCHAR(255),
    "full_name" VARCHAR(255),
    "email_id" VARCHAR(255),
    "user" VARCHAR(140),
    "address" VARCHAR(140),
    "sync_with_google_contacts" BOOLEAN NOT NULL DEFAULT FALSE,
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Passive', 'Open', 'Replied')),
    "salutation" VARCHAR(140),
    "designation" VARCHAR(255),
    "gender" VARCHAR(140),
    "phone" VARCHAR(255),
    "mobile_no" VARCHAR(255),
    "company_name" VARCHAR(255),
    "image" TEXT,
    "google_contacts" VARCHAR(140),
    "google_contacts_id" VARCHAR(255),
    "pulled_from_google_contacts" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_primary_contact" BOOLEAN NOT NULL DEFAULT FALSE,
    "department" VARCHAR(255),
    "unsubscribed" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_billing_contact" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_contact_user" ON "doc_contact" ("user");
CREATE INDEX IF NOT EXISTS "idx_contact_address" ON "doc_contact" ("address");
CREATE INDEX IF NOT EXISTS "idx_contact_salutation" ON "doc_contact" ("salutation");
CREATE INDEX IF NOT EXISTS "idx_contact_gender" ON "doc_contact" ("gender");
CREATE INDEX IF NOT EXISTS "idx_contact_google_contacts" ON "doc_contact" ("google_contacts");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('contact', 'Contact', 'document', 'doc_contact', 33)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Contact Email (Kontak Email)
CREATE TABLE IF NOT EXISTS "doc_contact_email" (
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
    "email_id" VARCHAR(255),
    "is_primary" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_contact_email_parent_lookup" ON "doc_contact_email" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('contact_email', 'Contact Email', 'child_table', 'doc_contact_email', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Contact Phone (Kontak Telepon)
CREATE TABLE IF NOT EXISTS "doc_contact_phone" (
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
    "phone" VARCHAR(255),
    "is_primary_phone" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_primary_mobile_no" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_contact_phone_parent_lookup" ON "doc_contact_phone" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('contact_phone', 'Contact Phone', 'child_table', 'doc_contact_phone', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Gender (Gender)
CREATE TABLE IF NOT EXISTS "doc_gender" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "gender" VARCHAR(255)
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_gender_gender" ON "doc_gender" ("gender") WHERE "gender" IS NOT NULL AND "gender" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('gender', 'Gender', 'document', 'doc_gender', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Salutation (Sapaan)
CREATE TABLE IF NOT EXISTS "doc_salutation" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "salutation" VARCHAR(255)
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_salutation_salutation" ON "doc_salutation" ("salutation") WHERE "salutation" IS NOT NULL AND "salutation" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('salutation', 'Salutation', 'document', 'doc_salutation', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'countimo_app') THEN
        GRANT SELECT, INSERT, UPDATE, DELETE ON TABLE "doc_address", "doc_address_template", "doc_contact", "doc_contact_email", "doc_contact_phone", "doc_gender", "doc_salutation" TO "countimo_app";
    END IF;
END $$;
