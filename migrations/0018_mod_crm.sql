-- Countimo Clean-Room Migration 0018: Module CRM (26 physical, 2 single, 0 virtual)
-- Generated deterministically by countimo-codegen (do not edit by hand).

-- DocType: Appointment (Janji Temu)
CREATE TABLE IF NOT EXISTS "doc_appointment" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "scheduled_time" TIMESTAMPTZ,
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Open', 'Unverified', 'Closed')),
    "created_through_portal" BOOLEAN NOT NULL DEFAULT FALSE,
    "email_verified" BOOLEAN NOT NULL DEFAULT FALSE,
    "verification_token" VARCHAR(255),
    "customer_name" VARCHAR(255),
    "customer_phone_number" VARCHAR(255),
    "customer_skype" VARCHAR(255),
    "customer_email" VARCHAR(255),
    "customer_details" TEXT,
    "appointment_with" VARCHAR(140),
    "party" VARCHAR(140),
    "calendar_event" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_appointment_appointment_with" ON "doc_appointment" ("appointment_with");
CREATE INDEX IF NOT EXISTS "idx_appointment_calendar_event" ON "doc_appointment" ("calendar_event");
CREATE INDEX IF NOT EXISTS "idx_appointment_appointment_with_party" ON "doc_appointment" ("appointment_with", "party");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('appointment', 'Appointment', 'document', 'doc_appointment', 18)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] Appointment Booking Settings (appointment_booking_settings) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('appointment_booking_settings', 'Appointment Booking Settings', 'single', NULL, 20)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Appointment Booking Slots (Janji Temu Pemesanan Slots)
CREATE TABLE IF NOT EXISTS "doc_appointment_booking_slots" (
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
    "day_of_week" VARCHAR(140) CHECK ("day_of_week" IS NULL OR "day_of_week" = '' OR "day_of_week" IN ('Sunday', 'Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday')),
    "from_time" TIME,
    "to_time" TIME
);
CREATE INDEX IF NOT EXISTS "idx_appointment_booking_slots_parent_lookup" ON "doc_appointment_booking_slots" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('appointment_booking_slots', 'Appointment Booking Slots', 'child_table', 'doc_appointment_booking_slots', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Availability Of Slots (Availability dari Slots)
CREATE TABLE IF NOT EXISTS "doc_availability_of_slots" (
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
    "day_of_week" VARCHAR(140) CHECK ("day_of_week" IS NULL OR "day_of_week" = '' OR "day_of_week" IN ('Sunday', 'Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday')),
    "from_time" TIME,
    "to_time" TIME
);
CREATE INDEX IF NOT EXISTS "idx_availability_of_slots_parent_lookup" ON "doc_availability_of_slots" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('availability_of_slots', 'Availability Of Slots', 'child_table', 'doc_availability_of_slots', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Campaign (Kampanye)
CREATE TABLE IF NOT EXISTS "doc_campaign" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "campaign_name" VARCHAR(255),
    "naming_series" VARCHAR(140),
    "description" TEXT
);

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('campaign', 'Campaign', 'document', 'doc_campaign', 7)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Campaign Email Schedule (Kampanye Email Jadwal)
CREATE TABLE IF NOT EXISTS "doc_campaign_email_schedule" (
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
    "email_template" VARCHAR(140),
    "send_after_days" BIGINT NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_campaign_email_schedule_parent_lookup" ON "doc_campaign_email_schedule" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_campaign_email_schedule_email_template" ON "doc_campaign_email_schedule" ("email_template");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('campaign_email_schedule', 'Campaign Email Schedule', 'child_table', 'doc_campaign_email_schedule', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Competitor (Kompetitor)
CREATE TABLE IF NOT EXISTS "doc_competitor" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "competitor_name" VARCHAR(255),
    "website" VARCHAR(255)
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_competitor_competitor_name" ON "doc_competitor" ("competitor_name") WHERE "competitor_name" IS NOT NULL AND "competitor_name" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('competitor', 'Competitor', 'document', 'doc_competitor', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Competitor Detail (Kompetitor Rincian)
CREATE TABLE IF NOT EXISTS "doc_competitor_detail" (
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
    "competitor" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_competitor_detail_parent_lookup" ON "doc_competitor_detail" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_competitor_detail_competitor" ON "doc_competitor_detail" ("competitor");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('competitor_detail', 'Competitor Detail', 'child_table', 'doc_competitor_detail', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Contract (Kontrak)
CREATE TABLE IF NOT EXISTS "doc_contract" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "amended_from" VARCHAR(140),
    "party_type" VARCHAR(140) CHECK ("party_type" IS NULL OR "party_type" = '' OR "party_type" IN ('Customer', 'Supplier', 'Employee')),
    "is_signed" BOOLEAN NOT NULL DEFAULT FALSE,
    "party_name" VARCHAR(140),
    "party_user" VARCHAR(140),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Unsigned', 'Active', 'Inactive', 'Cancelled')),
    "fulfilment_status" VARCHAR(140) CHECK ("fulfilment_status" IS NULL OR "fulfilment_status" = '' OR "fulfilment_status" IN ('N/A', 'Unfulfilled', 'Partially Fulfilled', 'Fulfilled', 'Lapsed')),
    "party_full_name" VARCHAR(255),
    "start_date" DATE,
    "end_date" DATE,
    "signee" VARCHAR(255),
    "signed_on" TIMESTAMPTZ,
    "ip_address" VARCHAR(255),
    "contract_template" VARCHAR(140),
    "contract_terms" TEXT,
    "requires_fulfilment" BOOLEAN NOT NULL DEFAULT FALSE,
    "fulfilment_deadline" DATE,
    "signee_company" TEXT,
    "signed_by_company" VARCHAR(140),
    "document_type" VARCHAR(140) CHECK ("document_type" IS NULL OR "document_type" = '' OR "document_type" IN ('Quotation', 'Project', 'Sales Order', 'Purchase Order', 'Sales Invoice', 'Purchase Invoice')),
    "document_name" VARCHAR(140),
    CHECK ("docstatus" IN (0, 1, 2))
);
CREATE INDEX IF NOT EXISTS "idx_contract_amended_from" ON "doc_contract" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_contract_party_user" ON "doc_contract" ("party_user");
CREATE INDEX IF NOT EXISTS "idx_contract_contract_template" ON "doc_contract" ("contract_template");
CREATE INDEX IF NOT EXISTS "idx_contract_signed_by_company" ON "doc_contract" ("signed_by_company");
CREATE INDEX IF NOT EXISTS "idx_contract_party_type_party_name" ON "doc_contract" ("party_type", "party_name");
CREATE INDEX IF NOT EXISTS "idx_contract_document_type_document_name" ON "doc_contract" ("document_type", "document_name");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('contract', 'Contract', 'submittable', 'doc_contract', 32)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Contract Fulfilment Checklist (Kontrak Fulfilment Daftar Periksa)
CREATE TABLE IF NOT EXISTS "doc_contract_fulfilment_checklist" (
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
    "fulfilled" BOOLEAN NOT NULL DEFAULT FALSE,
    "requirement" VARCHAR(255),
    "notes" TEXT,
    "amended_from" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_contract_fulfilment_checklist_parent_lookup" ON "doc_contract_fulfilment_checklist" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_contract_fulfilment_checklist_amended_from" ON "doc_contract_fulfilment_checklist" ("amended_from");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('contract_fulfilment_checklist', 'Contract Fulfilment Checklist', 'child_table', 'doc_contract_fulfilment_checklist', 6)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Contract Template (Kontrak Templat)
CREATE TABLE IF NOT EXISTS "doc_contract_template" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "title" VARCHAR(255),
    "contract_terms" TEXT,
    "requires_fulfilment" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_contract_template_title" ON "doc_contract_template" ("title") WHERE "title" IS NOT NULL AND "title" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('contract_template', 'Contract Template', 'document', 'doc_contract_template', 7)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Contract Template Fulfilment Terms (Kontrak Templat Fulfilment Ketentuan)
CREATE TABLE IF NOT EXISTS "doc_contract_template_fulfilment_terms" (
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
    "requirement" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_contract_template_fulfilment_terms_parent_lookup" ON "doc_contract_template_fulfilment_terms" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('contract_template_fulfilment_terms', 'Contract Template Fulfilment Terms', 'child_table', 'doc_contract_template_fulfilment_terms', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: CRM Note (CRM Catatan)
CREATE TABLE IF NOT EXISTS "doc_crm_note" (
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
    "note" TEXT,
    "added_by" VARCHAR(140),
    "added_on" TIMESTAMPTZ
);
CREATE INDEX IF NOT EXISTS "idx_crm_note_parent_lookup" ON "doc_crm_note" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_crm_note_added_by" ON "doc_crm_note" ("added_by");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('crm_note', 'CRM Note', 'child_table', 'doc_crm_note', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] CRM Settings (crm_settings) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('crm_settings', 'CRM Settings', 'single', NULL, 19)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Email Campaign (Email Kampanye)
CREATE TABLE IF NOT EXISTS "doc_email_campaign" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "campaign_name" VARCHAR(140),
    "email_campaign_for" VARCHAR(140) CHECK ("email_campaign_for" IS NULL OR "email_campaign_for" = '' OR "email_campaign_for" IN ('Lead', 'Contact', 'Email Group')),
    "recipient" VARCHAR(140),
    "sender" VARCHAR(140),
    "start_date" DATE,
    "end_date" DATE,
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Scheduled', 'In Progress', 'Completed', 'Unsubscribed'))
);
CREATE INDEX IF NOT EXISTS "idx_email_campaign_campaign_name" ON "doc_email_campaign" ("campaign_name");
CREATE INDEX IF NOT EXISTS "idx_email_campaign_sender" ON "doc_email_campaign" ("sender");
CREATE INDEX IF NOT EXISTS "idx_email_campaign_email_campaign_for_recipient" ON "doc_email_campaign" ("email_campaign_for", "recipient");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('email_campaign', 'Email Campaign', 'document', 'doc_email_campaign', 8)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Frappe CRM Allowed User (Frappe CRM Diizinkan Pengguna)
CREATE TABLE IF NOT EXISTS "doc_frappe_crm_allowed_user" (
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
    "user" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_frappe_crm_allowed_user_parent_lookup" ON "doc_frappe_crm_allowed_user" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_frappe_crm_allowed_user_user" ON "doc_frappe_crm_allowed_user" ("user");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('frappe_crm_allowed_user', 'Frappe CRM Allowed User', 'child_table', 'doc_frappe_crm_allowed_user', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Lead (Prospek (Lead))
CREATE TABLE IF NOT EXISTS "doc_lead" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "naming_series" VARCHAR(140),
    "salutation" VARCHAR(140),
    "first_name" VARCHAR(255),
    "middle_name" VARCHAR(255),
    "last_name" VARCHAR(255),
    "lead_name" VARCHAR(255),
    "job_title" VARCHAR(255),
    "gender" VARCHAR(140),
    "lead_owner" VARCHAR(140),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Lead', 'Open', 'Replied', 'Opportunity', 'Quotation', 'Lost Quotation', 'Interested', 'Converted', 'Do Not Contact')),
    "customer" VARCHAR(140),
    "type" VARCHAR(140) CHECK ("type" IS NULL OR "type" = '' OR "type" IN ('Client', 'Channel Partner', 'Consultant')),
    "request_type" VARCHAR(140) CHECK ("request_type" IS NULL OR "request_type" = '' OR "request_type" IN ('Product Enquiry', 'Request for Information', 'Suggestions', 'Other')),
    "email_id" VARCHAR(255),
    "website" VARCHAR(255),
    "mobile_no" VARCHAR(255),
    "whatsapp_no" VARCHAR(255),
    "phone" VARCHAR(255),
    "phone_ext" VARCHAR(255),
    "company_name" VARCHAR(255),
    "no_of_employees" VARCHAR(140) CHECK ("no_of_employees" IS NULL OR "no_of_employees" = '' OR "no_of_employees" IN ('1-10', '11-50', '51-200', '201-500', '501-1000', '1000+')),
    "annual_revenue" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "industry" VARCHAR(140),
    "market_segment" VARCHAR(140),
    "territory" VARCHAR(140),
    "fax" VARCHAR(255),
    "city" VARCHAR(255),
    "state" VARCHAR(255),
    "country" VARCHAR(140),
    "utm_source" VARCHAR(140),
    "utm_medium" VARCHAR(140),
    "utm_campaign" VARCHAR(140),
    "utm_content" VARCHAR(255),
    "qualification_status" VARCHAR(140) CHECK ("qualification_status" IS NULL OR "qualification_status" = '' OR "qualification_status" IN ('Unqualified', 'In Process', 'Qualified')),
    "qualified_by" VARCHAR(140),
    "qualified_on" DATE,
    "company" VARCHAR(140),
    "language" VARCHAR(140),
    "image" TEXT,
    "title" VARCHAR(255),
    "disabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "unsubscribed" BOOLEAN NOT NULL DEFAULT FALSE,
    "blog_subscriber" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_lead_salutation" ON "doc_lead" ("salutation");
CREATE INDEX IF NOT EXISTS "idx_lead_gender" ON "doc_lead" ("gender");
CREATE INDEX IF NOT EXISTS "idx_lead_lead_owner" ON "doc_lead" ("lead_owner");
CREATE INDEX IF NOT EXISTS "idx_lead_customer" ON "doc_lead" ("customer");
CREATE INDEX IF NOT EXISTS "idx_lead_industry" ON "doc_lead" ("industry");
CREATE INDEX IF NOT EXISTS "idx_lead_market_segment" ON "doc_lead" ("market_segment");
CREATE INDEX IF NOT EXISTS "idx_lead_territory" ON "doc_lead" ("territory");
CREATE INDEX IF NOT EXISTS "idx_lead_country" ON "doc_lead" ("country");
CREATE INDEX IF NOT EXISTS "idx_lead_utm_source" ON "doc_lead" ("utm_source");
CREATE INDEX IF NOT EXISTS "idx_lead_utm_medium" ON "doc_lead" ("utm_medium");
CREATE INDEX IF NOT EXISTS "idx_lead_utm_campaign" ON "doc_lead" ("utm_campaign");
CREATE INDEX IF NOT EXISTS "idx_lead_qualified_by" ON "doc_lead" ("qualified_by");
CREATE INDEX IF NOT EXISTS "idx_lead_company" ON "doc_lead" ("company");
CREATE INDEX IF NOT EXISTS "idx_lead_language" ON "doc_lead" ("language");
ALTER TABLE "doc_lead" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_lead" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_lead";
CREATE POLICY "company_isolation" ON "doc_lead"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('lead', 'Lead', 'document', 'doc_lead', 71)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Lost Reason Detail (Hilang Alasan Rincian)
CREATE TABLE IF NOT EXISTS "doc_lost_reason_detail" (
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
    "lost_reason" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_lost_reason_detail_parent_lookup" ON "doc_lost_reason_detail" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_lost_reason_detail_lost_reason" ON "doc_lost_reason_detail" ("lost_reason");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('lost_reason_detail', 'Lost Reason Detail', 'child_table', 'doc_lost_reason_detail', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Market Segment (Pasar Segmen)
CREATE TABLE IF NOT EXISTS "doc_market_segment" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "market_segment" VARCHAR(255)
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_market_segment_market_segment" ON "doc_market_segment" ("market_segment") WHERE "market_segment" IS NOT NULL AND "market_segment" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('market_segment', 'Market Segment', 'document', 'doc_market_segment', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Opportunity (Peluang Penjualan)
CREATE TABLE IF NOT EXISTS "doc_opportunity" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "naming_series" VARCHAR(140),
    "opportunity_from" VARCHAR(140),
    "party_name" VARCHAR(140),
    "customer_name" VARCHAR(255),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Open', 'Quotation', 'Converted', 'Lost', 'Replied', 'Closed')),
    "opportunity_type" VARCHAR(140),
    "opportunity_owner" VARCHAR(140),
    "sales_stage" VARCHAR(140),
    "expected_closing" DATE,
    "probability" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "no_of_employees" VARCHAR(140) CHECK ("no_of_employees" IS NULL OR "no_of_employees" = '' OR "no_of_employees" IN ('1-10', '11-50', '51-200', '201-500', '501-1000', '1000+')),
    "annual_revenue" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "customer_group" VARCHAR(140),
    "industry" VARCHAR(140),
    "market_segment" VARCHAR(140),
    "website" VARCHAR(255),
    "city" VARCHAR(255),
    "state" VARCHAR(255),
    "country" VARCHAR(140),
    "territory" VARCHAR(140),
    "currency" VARCHAR(140),
    "conversion_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "opportunity_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_opportunity_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "utm_source" VARCHAR(140),
    "utm_medium" VARCHAR(140),
    "utm_campaign" VARCHAR(140),
    "utm_content" VARCHAR(255),
    "company" VARCHAR(140),
    "transaction_date" DATE,
    "language" VARCHAR(140),
    "amended_from" VARCHAR(140),
    "title" VARCHAR(255),
    "first_response_time" BIGINT NOT NULL DEFAULT 0,
    "order_lost_reason" TEXT,
    "lost_on" DATE,
    "contact_person" VARCHAR(140),
    "job_title" VARCHAR(255),
    "contact_email" VARCHAR(255),
    "contact_mobile" VARCHAR(255),
    "whatsapp" VARCHAR(255),
    "phone" VARCHAR(255),
    "phone_ext" VARCHAR(255),
    "customer_address" VARCHAR(140),
    "address_display" TEXT,
    "contact_display" TEXT,
    "base_total" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "total" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_opportunity_opportunity_from" ON "doc_opportunity" ("opportunity_from");
CREATE INDEX IF NOT EXISTS "idx_opportunity_opportunity_type" ON "doc_opportunity" ("opportunity_type");
CREATE INDEX IF NOT EXISTS "idx_opportunity_opportunity_owner" ON "doc_opportunity" ("opportunity_owner");
CREATE INDEX IF NOT EXISTS "idx_opportunity_sales_stage" ON "doc_opportunity" ("sales_stage");
CREATE INDEX IF NOT EXISTS "idx_opportunity_customer_group" ON "doc_opportunity" ("customer_group");
CREATE INDEX IF NOT EXISTS "idx_opportunity_industry" ON "doc_opportunity" ("industry");
CREATE INDEX IF NOT EXISTS "idx_opportunity_market_segment" ON "doc_opportunity" ("market_segment");
CREATE INDEX IF NOT EXISTS "idx_opportunity_country" ON "doc_opportunity" ("country");
CREATE INDEX IF NOT EXISTS "idx_opportunity_territory" ON "doc_opportunity" ("territory");
CREATE INDEX IF NOT EXISTS "idx_opportunity_currency" ON "doc_opportunity" ("currency");
CREATE INDEX IF NOT EXISTS "idx_opportunity_utm_source" ON "doc_opportunity" ("utm_source");
CREATE INDEX IF NOT EXISTS "idx_opportunity_utm_medium" ON "doc_opportunity" ("utm_medium");
CREATE INDEX IF NOT EXISTS "idx_opportunity_utm_campaign" ON "doc_opportunity" ("utm_campaign");
CREATE INDEX IF NOT EXISTS "idx_opportunity_company" ON "doc_opportunity" ("company");
CREATE INDEX IF NOT EXISTS "idx_opportunity_language" ON "doc_opportunity" ("language");
CREATE INDEX IF NOT EXISTS "idx_opportunity_amended_from" ON "doc_opportunity" ("amended_from");
CREATE INDEX IF NOT EXISTS "idx_opportunity_contact_person" ON "doc_opportunity" ("contact_person");
CREATE INDEX IF NOT EXISTS "idx_opportunity_customer_address" ON "doc_opportunity" ("customer_address");
CREATE INDEX IF NOT EXISTS "idx_opportunity_opportunity_from_party_name" ON "doc_opportunity" ("opportunity_from", "party_name");
ALTER TABLE "doc_opportunity" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_opportunity" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_opportunity";
CREATE POLICY "company_isolation" ON "doc_opportunity"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('opportunity', 'Opportunity', 'document', 'doc_opportunity', 84)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Opportunity Item (Peluang Barang)
CREATE TABLE IF NOT EXISTS "doc_opportunity_item" (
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
    "item_code" VARCHAR(140),
    "item_name" VARCHAR(255),
    "uom" VARCHAR(140),
    "qty" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "brand" VARCHAR(140),
    "item_group" VARCHAR(140),
    "description" TEXT,
    "image" TEXT,
    "base_rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "base_amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "rate" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "amount" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_opportunity_item_parent_lookup" ON "doc_opportunity_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_opportunity_item_item_code" ON "doc_opportunity_item" ("item_code");
CREATE INDEX IF NOT EXISTS "idx_opportunity_item_uom" ON "doc_opportunity_item" ("uom");
CREATE INDEX IF NOT EXISTS "idx_opportunity_item_brand" ON "doc_opportunity_item" ("brand");
CREATE INDEX IF NOT EXISTS "idx_opportunity_item_item_group" ON "doc_opportunity_item" ("item_group");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('opportunity_item', 'Opportunity Item', 'child_table', 'doc_opportunity_item', 18)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Opportunity Lost Reason (Peluang Hilang Alasan)
CREATE TABLE IF NOT EXISTS "doc_opportunity_lost_reason" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "lost_reason" VARCHAR(255)
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_opportunity_lost_reason_lost_reason" ON "doc_opportunity_lost_reason" ("lost_reason") WHERE "lost_reason" IS NOT NULL AND "lost_reason" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('opportunity_lost_reason', 'Opportunity Lost Reason', 'document', 'doc_opportunity_lost_reason', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Opportunity Lost Reason Detail (Peluang Hilang Alasan Rincian)
CREATE TABLE IF NOT EXISTS "doc_opportunity_lost_reason_detail" (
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
    "lost_reason" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_opportunity_lost_reason_detail_parent_lookup" ON "doc_opportunity_lost_reason_detail" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_opportunity_lost_reason_detail_lost_reason" ON "doc_opportunity_lost_reason_detail" ("lost_reason");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('opportunity_lost_reason_detail', 'Opportunity Lost Reason Detail', 'child_table', 'doc_opportunity_lost_reason_detail', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Opportunity Type (Peluang Tipe)
CREATE TABLE IF NOT EXISTS "doc_opportunity_type" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "description" TEXT
);

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('opportunity_type', 'Opportunity Type', 'document', 'doc_opportunity_type', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Prospect (Calon Pelanggan)
CREATE TABLE IF NOT EXISTS "doc_prospect" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "company_name" VARCHAR(255),
    "customer_group" VARCHAR(140),
    "no_of_employees" VARCHAR(140) CHECK ("no_of_employees" IS NULL OR "no_of_employees" = '' OR "no_of_employees" IN ('1-10', '11-50', '51-200', '201-500', '501-1000', '1000+')),
    "annual_revenue" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "market_segment" VARCHAR(140),
    "industry" VARCHAR(140),
    "territory" VARCHAR(140),
    "prospect_owner" VARCHAR(140),
    "website" VARCHAR(255),
    "fax" VARCHAR(255),
    "company" VARCHAR(140)
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_prospect_company_name" ON "doc_prospect" ("company_name") WHERE "company_name" IS NOT NULL AND "company_name" <> '';
CREATE INDEX IF NOT EXISTS "idx_prospect_customer_group" ON "doc_prospect" ("customer_group");
CREATE INDEX IF NOT EXISTS "idx_prospect_market_segment" ON "doc_prospect" ("market_segment");
CREATE INDEX IF NOT EXISTS "idx_prospect_industry" ON "doc_prospect" ("industry");
CREATE INDEX IF NOT EXISTS "idx_prospect_territory" ON "doc_prospect" ("territory");
CREATE INDEX IF NOT EXISTS "idx_prospect_prospect_owner" ON "doc_prospect" ("prospect_owner");
CREATE INDEX IF NOT EXISTS "idx_prospect_company" ON "doc_prospect" ("company");
ALTER TABLE "doc_prospect" ENABLE ROW LEVEL SECURITY;
ALTER TABLE "doc_prospect" FORCE ROW LEVEL SECURITY;
DROP POLICY IF EXISTS "company_isolation" ON "doc_prospect";
CREATE POLICY "company_isolation" ON "doc_prospect"
    USING (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    )
    WITH CHECK (
        current_setting('countimo.bypass_rls', true) = 'on'
        OR "company" = ANY(string_to_array(NULLIF(current_setting('countimo.allowed_companies', true), ''), ','))
    );

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('prospect', 'Prospect', 'document', 'doc_prospect', 31)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Prospect Lead (Calon Pelanggan Prospek)
CREATE TABLE IF NOT EXISTS "doc_prospect_lead" (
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
    "lead" VARCHAR(140),
    "lead_name" VARCHAR(255),
    "email" VARCHAR(255),
    "mobile_no" VARCHAR(255),
    "lead_owner" VARCHAR(255),
    "status" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_prospect_lead_parent_lookup" ON "doc_prospect_lead" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_prospect_lead_lead" ON "doc_prospect_lead" ("lead");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('prospect_lead', 'Prospect Lead', 'child_table', 'doc_prospect_lead', 7)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Prospect Opportunity (Calon Pelanggan Peluang)
CREATE TABLE IF NOT EXISTS "doc_prospect_opportunity" (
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
    "opportunity" VARCHAR(140),
    "amount" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "stage" VARCHAR(255),
    "deal_owner" VARCHAR(255),
    "probability" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "expected_closing" DATE,
    "currency" VARCHAR(140),
    "contact_person" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_prospect_opportunity_parent_lookup" ON "doc_prospect_opportunity" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_prospect_opportunity_opportunity" ON "doc_prospect_opportunity" ("opportunity");
CREATE INDEX IF NOT EXISTS "idx_prospect_opportunity_currency" ON "doc_prospect_opportunity" ("currency");
CREATE INDEX IF NOT EXISTS "idx_prospect_opportunity_contact_person" ON "doc_prospect_opportunity" ("contact_person");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('prospect_opportunity', 'Prospect Opportunity', 'child_table', 'doc_prospect_opportunity', 9)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Sales Stage (Penjualan Stage)
CREATE TABLE IF NOT EXISTS "doc_sales_stage" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "stage_name" VARCHAR(255)
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_sales_stage_stage_name" ON "doc_sales_stage" ("stage_name") WHERE "stage_name" IS NOT NULL AND "stage_name" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('sales_stage', 'Sales Stage', 'document', 'doc_sales_stage', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'countimo_app') THEN
        GRANT SELECT, INSERT, UPDATE, DELETE ON TABLE "doc_appointment", "doc_appointment_booking_slots", "doc_availability_of_slots", "doc_campaign", "doc_campaign_email_schedule", "doc_competitor", "doc_competitor_detail", "doc_contract", "doc_contract_fulfilment_checklist", "doc_contract_template", "doc_contract_template_fulfilment_terms", "doc_crm_note", "doc_email_campaign", "doc_frappe_crm_allowed_user", "doc_lead", "doc_lost_reason_detail", "doc_market_segment", "doc_opportunity", "doc_opportunity_item", "doc_opportunity_lost_reason", "doc_opportunity_lost_reason_detail", "doc_opportunity_type", "doc_prospect", "doc_prospect_lead", "doc_prospect_opportunity", "doc_sales_stage" TO "countimo_app";
    END IF;
END $$;
