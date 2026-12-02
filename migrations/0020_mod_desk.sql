-- Countimo Clean-Room Migration 0020: Module Desk (62 physical, 5 single, 0 virtual)
-- Generated deterministically by countimo-codegen (do not edit by hand).

-- [single] Bulk Update (bulk_update) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('bulk_update', 'Bulk Update', 'single', NULL, 5)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Calendar View (Tampilan Kalender)
CREATE TABLE IF NOT EXISTS "doc_calendar_view" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "reference_doctype" VARCHAR(140),
    "subject_field" VARCHAR(140),
    "start_date_field" VARCHAR(140),
    "end_date_field" VARCHAR(140),
    "all_day" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_calendar_view_reference_doctype" ON "doc_calendar_view" ("reference_doctype");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('calendar_view', 'Calendar View', 'document', 'doc_calendar_view', 6)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Console Log (Console Log)
CREATE TABLE IF NOT EXISTS "doc_console_log" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "script" TEXT,
    "type" VARCHAR(255),
    "committed" BOOLEAN NOT NULL DEFAULT FALSE
);

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('console_log', 'Console Log', 'document', 'doc_console_log', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Custom HTML Block (Kustom HTML Blokir)
CREATE TABLE IF NOT EXISTS "doc_custom_html_block" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "private" BOOLEAN NOT NULL DEFAULT FALSE,
    "html" TEXT,
    "script" TEXT,
    "style" TEXT
);

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('custom_html_block', 'Custom HTML Block', 'document', 'doc_custom_html_block', 12)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Custom Sidebar (Kustom Sidebar)
CREATE TABLE IF NOT EXISTS "doc_custom_sidebar" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "module" VARCHAR(140),
    "user" VARCHAR(140),
    "label" VARCHAR(255),
    "header_icon" VARCHAR(64)
);
CREATE INDEX IF NOT EXISTS "idx_custom_sidebar_module" ON "doc_custom_sidebar" ("module");
CREATE INDEX IF NOT EXISTS "idx_custom_sidebar_user" ON "doc_custom_sidebar" ("user");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('custom_sidebar', 'Custom Sidebar', 'document', 'doc_custom_sidebar', 7)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Custom Workspace (Kustom Ruang Kerja)
CREATE TABLE IF NOT EXISTS "doc_custom_workspace" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "workspace" VARCHAR(140),
    "visibility" VARCHAR(140) CHECK ("visibility" IS NULL OR "visibility" = '' OR "visibility" IN ('Inherit', 'Visible', 'Hidden')),
    "icon" VARCHAR(255),
    "indicator_color" VARCHAR(140) CHECK ("indicator_color" IS NULL OR "indicator_color" = '' OR "indicator_color" IN ('green', 'cyan', 'blue', 'orange', 'yellow', 'gray', 'grey', 'red', 'pink', 'darkgrey', 'purple', 'light-blue')),
    "override_sequence" BOOLEAN NOT NULL DEFAULT FALSE,
    "sequence_id" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "content" TEXT,
    "widgets" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_custom_workspace_workspace" ON "doc_custom_workspace" ("workspace");
CREATE UNIQUE INDEX IF NOT EXISTS "uq_custom_workspace_workspace" ON "doc_custom_workspace" ("workspace") WHERE "workspace" IS NOT NULL AND "workspace" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('custom_workspace', 'Custom Workspace', 'document', 'doc_custom_workspace', 15)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Dashboard (Dasbor)
CREATE TABLE IF NOT EXISTS "doc_dashboard" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "dashboard_name" VARCHAR(255),
    "is_default" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_standard" BOOLEAN NOT NULL DEFAULT FALSE,
    "module" VARCHAR(140),
    "chart_options" TEXT
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_dashboard_dashboard_name" ON "doc_dashboard" ("dashboard_name") WHERE "dashboard_name" IS NOT NULL AND "dashboard_name" <> '';
CREATE INDEX IF NOT EXISTS "idx_dashboard_module" ON "doc_dashboard" ("module");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('dashboard', 'Dashboard', 'document', 'doc_dashboard', 7)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Dashboard Chart (Grafik Dasbor)
CREATE TABLE IF NOT EXISTS "doc_dashboard_chart" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "is_standard" BOOLEAN NOT NULL DEFAULT FALSE,
    "module" VARCHAR(140),
    "chart_name" VARCHAR(255),
    "chart_type" VARCHAR(140) CHECK ("chart_type" IS NULL OR "chart_type" = '' OR "chart_type" IN ('Count', 'Sum', 'Average', 'Group By', 'Custom', 'Report')),
    "report_name" VARCHAR(140),
    "use_report_chart" BOOLEAN NOT NULL DEFAULT FALSE,
    "x_field" VARCHAR(140),
    "source" VARCHAR(140),
    "document_type" VARCHAR(140),
    "parent_document_type" VARCHAR(140),
    "based_on" VARCHAR(140),
    "value_based_on" VARCHAR(140),
    "group_by_type" VARCHAR(140) CHECK ("group_by_type" IS NULL OR "group_by_type" = '' OR "group_by_type" IN ('Count', 'Sum', 'Average')),
    "group_by_based_on" VARCHAR(140),
    "aggregate_function_based_on" VARCHAR(140),
    "number_of_groups" BIGINT NOT NULL DEFAULT 0,
    "is_public" BOOLEAN NOT NULL DEFAULT FALSE,
    "heatmap_year" VARCHAR(140),
    "timespan" VARCHAR(140) CHECK ("timespan" IS NULL OR "timespan" = '' OR "timespan" IN ('Last Year', 'Last Quarter', 'Last Month', 'Last Week', 'Select Date Range')),
    "from_date" DATE,
    "to_date" DATE,
    "time_interval" VARCHAR(140) CHECK ("time_interval" IS NULL OR "time_interval" = '' OR "time_interval" IN ('Yearly', 'Quarterly', 'Monthly', 'Weekly', 'Daily')),
    "timeseries" BOOLEAN NOT NULL DEFAULT FALSE,
    "type" VARCHAR(140) CHECK ("type" IS NULL OR "type" = '' OR "type" IN ('Line', 'Bar', 'Percentage', 'Pie', 'Donut', 'Heatmap')),
    "show_values_over_chart" BOOLEAN NOT NULL DEFAULT FALSE,
    "currency" VARCHAR(140),
    "filters_json" TEXT,
    "dynamic_filters_json" TEXT,
    "custom_options" TEXT,
    "color" VARCHAR(16),
    "empty_state_message" TEXT,
    "last_synced_on" TIMESTAMPTZ
);
CREATE INDEX IF NOT EXISTS "idx_dashboard_chart_module" ON "doc_dashboard_chart" ("module");
CREATE UNIQUE INDEX IF NOT EXISTS "uq_dashboard_chart_chart_name" ON "doc_dashboard_chart" ("chart_name") WHERE "chart_name" IS NOT NULL AND "chart_name" <> '';
CREATE INDEX IF NOT EXISTS "idx_dashboard_chart_report_name" ON "doc_dashboard_chart" ("report_name");
CREATE INDEX IF NOT EXISTS "idx_dashboard_chart_source" ON "doc_dashboard_chart" ("source");
CREATE INDEX IF NOT EXISTS "idx_dashboard_chart_document_type" ON "doc_dashboard_chart" ("document_type");
CREATE INDEX IF NOT EXISTS "idx_dashboard_chart_parent_document_type" ON "doc_dashboard_chart" ("parent_document_type");
CREATE INDEX IF NOT EXISTS "idx_dashboard_chart_currency" ON "doc_dashboard_chart" ("currency");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('dashboard_chart', 'Dashboard Chart', 'document', 'doc_dashboard_chart', 40)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Dashboard Chart Field (Dasbor Grafik Kolom)
CREATE TABLE IF NOT EXISTS "doc_dashboard_chart_field" (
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
    "y_field" VARCHAR(140),
    "color" VARCHAR(16)
);
CREATE INDEX IF NOT EXISTS "idx_dashboard_chart_field_parent_lookup" ON "doc_dashboard_chart_field" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('dashboard_chart_field', 'Dashboard Chart Field', 'child_table', 'doc_dashboard_chart_field', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Dashboard Chart Link (Dasbor Grafik Tautan)
CREATE TABLE IF NOT EXISTS "doc_dashboard_chart_link" (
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
    "chart" VARCHAR(140),
    "width" VARCHAR(140) CHECK ("width" IS NULL OR "width" = '' OR "width" IN ('Half', 'Full'))
);
CREATE INDEX IF NOT EXISTS "idx_dashboard_chart_link_parent_lookup" ON "doc_dashboard_chart_link" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_dashboard_chart_link_chart" ON "doc_dashboard_chart_link" ("chart");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('dashboard_chart_link', 'Dashboard Chart Link', 'child_table', 'doc_dashboard_chart_link', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Dashboard Chart Source (Sumber Grafik Dasbor)
CREATE TABLE IF NOT EXISTS "doc_dashboard_chart_source" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "source_name" VARCHAR(255),
    "module" VARCHAR(140),
    "timeseries" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_dashboard_chart_source_source_name" ON "doc_dashboard_chart_source" ("source_name") WHERE "source_name" IS NOT NULL AND "source_name" <> '';
CREATE INDEX IF NOT EXISTS "idx_dashboard_chart_source_module" ON "doc_dashboard_chart_source" ("module");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('dashboard_chart_source', 'Dashboard Chart Source', 'document', 'doc_dashboard_chart_source', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Dashboard Settings (Dasbor Pengaturan)
CREATE TABLE IF NOT EXISTS "doc_dashboard_settings" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "user" VARCHAR(140),
    "chart_config" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_dashboard_settings_user" ON "doc_dashboard_settings" ("user");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('dashboard_settings', 'Dashboard Settings', 'document', 'doc_dashboard_settings', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Desktop Icon (Ikon Desktop)
CREATE TABLE IF NOT EXISTS "doc_desktop_icon" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "label" VARCHAR(255),
    "icon_type" VARCHAR(140) CHECK ("icon_type" IS NULL OR "icon_type" = '' OR "icon_type" IN ('Link', 'Folder', 'App')),
    "link_type" VARCHAR(140) CHECK ("link_type" IS NULL OR "link_type" = '' OR "link_type" IN ('Workspace Sidebar', 'External')),
    "link_to" VARCHAR(140),
    "parent_icon" VARCHAR(140),
    "sidebar" VARCHAR(140),
    "icon_image" TEXT,
    "standard" BOOLEAN NOT NULL DEFAULT FALSE,
    "app" VARCHAR(255),
    "icon" VARCHAR(64),
    "logo_url" VARCHAR(255),
    "link" TEXT,
    "hidden" BOOLEAN NOT NULL DEFAULT FALSE,
    "restrict_removal" BOOLEAN NOT NULL DEFAULT FALSE,
    "bg_color" VARCHAR(140) CHECK ("bg_color" IS NULL OR "bg_color" = '' OR "bg_color" IN ('gray', 'blue'))
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_desktop_icon_label" ON "doc_desktop_icon" ("label") WHERE "label" IS NOT NULL AND "label" <> '';
CREATE INDEX IF NOT EXISTS "idx_desktop_icon_parent_icon" ON "doc_desktop_icon" ("parent_icon");
CREATE INDEX IF NOT EXISTS "idx_desktop_icon_sidebar" ON "doc_desktop_icon" ("sidebar");
CREATE INDEX IF NOT EXISTS "idx_desktop_icon_link_type_link_to" ON "doc_desktop_icon" ("link_type", "link_to");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('desktop_icon', 'Desktop Icon', 'document', 'doc_desktop_icon', 19)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Desktop Layout (Desktop Tata Letak)
CREATE TABLE IF NOT EXISTS "doc_desktop_layout" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "user" VARCHAR(140),
    "layout" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_desktop_layout_user" ON "doc_desktop_layout" ("user");
CREATE UNIQUE INDEX IF NOT EXISTS "uq_desktop_layout_user" ON "doc_desktop_layout" ("user") WHERE "user" IS NOT NULL AND "user" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('desktop_layout', 'Desktop Layout', 'document', 'doc_desktop_layout', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] Desktop Settings (desktop_settings) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('desktop_settings', 'Desktop Settings', 'single', NULL, 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Dock (Dock)
CREATE TABLE IF NOT EXISTS "doc_dock" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "app" VARCHAR(255),
    "user" VARCHAR(140),
    "standard" BOOLEAN NOT NULL DEFAULT FALSE,
    "mount_on" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_dock_user" ON "doc_dock" ("user");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('dock', 'Dock', 'document', 'doc_dock', 6)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Dock Item (Dock Barang)
CREATE TABLE IF NOT EXISTS "doc_dock_item" (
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
    "link_type" VARCHAR(140) CHECK ("link_type" IS NULL OR "link_type" = '' OR "link_type" IN ('Sidebar', 'Workspace', 'URL')),
    "link_to" VARCHAR(140),
    "url" VARCHAR(255),
    "icon" VARCHAR(64),
    "title" VARCHAR(255),
    "added" BOOLEAN NOT NULL DEFAULT FALSE,
    "hidden" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_dock_item_parent_lookup" ON "doc_dock_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_dock_item_link_type_link_to" ON "doc_dock_item" ("link_type", "link_to");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('dock_item', 'Dock Item', 'child_table', 'doc_dock_item', 7)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Event (Kalender / Acara)
CREATE TABLE IF NOT EXISTS "doc_event" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "subject" TEXT,
    "event_category" VARCHAR(140) CHECK ("event_category" IS NULL OR "event_category" = '' OR "event_category" IN ('Event', 'Meeting', 'Call', 'Sent/Received Email', 'Other')),
    "event_type" VARCHAR(140) CHECK ("event_type" IS NULL OR "event_type" = '' OR "event_type" IN ('Private', 'Public')),
    "color" VARCHAR(16),
    "repeat_this_event" BOOLEAN NOT NULL DEFAULT FALSE,
    "location" VARCHAR(255),
    "starts_on" TIMESTAMPTZ,
    "ends_on" TIMESTAMPTZ,
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Open', 'Completed', 'Closed', 'Cancelled')),
    "sender" VARCHAR(255),
    "attending" VARCHAR(140) CHECK ("attending" IS NULL OR "attending" = '' OR "attending" IN ('Yes', 'No', 'Maybe')),
    "all_day" BOOLEAN NOT NULL DEFAULT FALSE,
    "sync_with_google_calendar" BOOLEAN NOT NULL DEFAULT FALSE,
    "add_video_conferencing" BOOLEAN NOT NULL DEFAULT FALSE,
    "google_calendar" VARCHAR(140),
    "google_calendar_id" VARCHAR(255),
    "google_calendar_event_id" VARCHAR(255),
    "google_meet_link" TEXT,
    "pulled_from_google_calendar" BOOLEAN NOT NULL DEFAULT FALSE,
    "repeat_on" VARCHAR(140) CHECK ("repeat_on" IS NULL OR "repeat_on" = '' OR "repeat_on" IN ('Daily', 'Weekly', 'Monthly', 'Quarterly', 'Half Yearly', 'Yearly')),
    "repeat_till" DATE,
    "monday" BOOLEAN NOT NULL DEFAULT FALSE,
    "tuesday" BOOLEAN NOT NULL DEFAULT FALSE,
    "wednesday" BOOLEAN NOT NULL DEFAULT FALSE,
    "thursday" BOOLEAN NOT NULL DEFAULT FALSE,
    "friday" BOOLEAN NOT NULL DEFAULT FALSE,
    "saturday" BOOLEAN NOT NULL DEFAULT FALSE,
    "sunday" BOOLEAN NOT NULL DEFAULT FALSE,
    "description" TEXT,
    "reference_doctype" VARCHAR(140),
    "reference_docname" VARCHAR(140),
    "send_reminder" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_event_google_calendar" ON "doc_event" ("google_calendar");
CREATE INDEX IF NOT EXISTS "idx_event_reference_doctype" ON "doc_event" ("reference_doctype");
CREATE INDEX IF NOT EXISTS "idx_event_reference_doctype_reference_docname" ON "doc_event" ("reference_doctype", "reference_docname");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('event', 'Event', 'document', 'doc_event', 48)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Event Notifications (Acara Notifikasi)
CREATE TABLE IF NOT EXISTS "doc_event_notifications" (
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
    "type" VARCHAR(140) CHECK ("type" IS NULL OR "type" = '' OR "type" IN ('Notification', 'Email')),
    "before" BIGINT NOT NULL DEFAULT 0,
    "interval" VARCHAR(140),
    "time" TIME
);
CREATE INDEX IF NOT EXISTS "idx_event_notifications_parent_lookup" ON "doc_event_notifications" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('event_notifications', 'Event Notifications', 'child_table', 'doc_event_notifications', 4)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Event Participants (Acara Participants)
CREATE TABLE IF NOT EXISTS "doc_event_participants" (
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
    "reference_doctype" VARCHAR(140),
    "reference_docname" VARCHAR(140),
    "email" VARCHAR(255),
    "attending" VARCHAR(140) CHECK ("attending" IS NULL OR "attending" = '' OR "attending" IN ('Yes', 'No', 'Maybe'))
);
CREATE INDEX IF NOT EXISTS "idx_event_participants_parent_lookup" ON "doc_event_participants" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_event_participants_reference_doctype" ON "doc_event_participants" ("reference_doctype");
CREATE INDEX IF NOT EXISTS "idx_event_participants_reference_doctype_reference_docname" ON "doc_event_participants" ("reference_doctype", "reference_docname");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('event_participants', 'Event Participants', 'child_table', 'doc_event_participants', 4)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Form Tour (Formulir Tur Panduan)
CREATE TABLE IF NOT EXISTS "doc_form_tour" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "title" VARCHAR(255),
    "view_name" VARCHAR(140) CHECK ("view_name" IS NULL OR "view_name" = '' OR "view_name" IN ('Workspaces', 'List', 'Form', 'Tree', 'Page')),
    "workspace_name" VARCHAR(140),
    "list_name" VARCHAR(140) CHECK ("list_name" IS NULL OR "list_name" = '' OR "list_name" IN ('List', 'Report', 'Dashboard', 'Kanban', 'Gantt', 'Calendar', 'File', 'Image', 'Inbox', 'Map')),
    "report_name" VARCHAR(140),
    "dashboard_name" VARCHAR(140),
    "new_document_form" BOOLEAN NOT NULL DEFAULT FALSE,
    "page_name" VARCHAR(140),
    "reference_doctype" VARCHAR(140),
    "module" VARCHAR(140),
    "ui_tour" BOOLEAN NOT NULL DEFAULT FALSE,
    "track_steps" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_standard" BOOLEAN NOT NULL DEFAULT FALSE,
    "save_on_complete" BOOLEAN NOT NULL DEFAULT FALSE,
    "first_document" BOOLEAN NOT NULL DEFAULT FALSE,
    "include_name_field" BOOLEAN NOT NULL DEFAULT FALSE,
    "page_route" TEXT
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_form_tour_title" ON "doc_form_tour" ("title") WHERE "title" IS NOT NULL AND "title" <> '';
CREATE INDEX IF NOT EXISTS "idx_form_tour_workspace_name" ON "doc_form_tour" ("workspace_name");
CREATE INDEX IF NOT EXISTS "idx_form_tour_report_name" ON "doc_form_tour" ("report_name");
CREATE INDEX IF NOT EXISTS "idx_form_tour_dashboard_name" ON "doc_form_tour" ("dashboard_name");
CREATE INDEX IF NOT EXISTS "idx_form_tour_page_name" ON "doc_form_tour" ("page_name");
CREATE INDEX IF NOT EXISTS "idx_form_tour_reference_doctype" ON "doc_form_tour" ("reference_doctype");
CREATE INDEX IF NOT EXISTS "idx_form_tour_module" ON "doc_form_tour" ("module");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('form_tour', 'Form Tour', 'document', 'doc_form_tour', 20)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Form Tour Step (Formulir Tur Panduan Langkah)
CREATE TABLE IF NOT EXISTS "doc_form_tour_step" (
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
    "ui_tour" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_table_field" BOOLEAN NOT NULL DEFAULT FALSE,
    "title" VARCHAR(255),
    "parent_fieldname" VARCHAR(140),
    "fieldname" VARCHAR(140),
    "element_selector" VARCHAR(255),
    "parent_element_selector" VARCHAR(255),
    "description" TEXT,
    "ondemand_description" TEXT,
    "position" VARCHAR(140) CHECK ("position" IS NULL OR "position" = '' OR "position" IN ('Left', 'Left Center', 'Left Bottom', 'Top', 'Top Center', 'Top Right', 'Right', 'Right Center', 'Right Bottom', 'Bottom', 'Bottom Center', 'Bottom Right', 'Mid Center')),
    "hide_buttons" BOOLEAN NOT NULL DEFAULT FALSE,
    "popover_element" BOOLEAN NOT NULL DEFAULT FALSE,
    "modal_trigger" BOOLEAN NOT NULL DEFAULT FALSE,
    "offset_x" BIGINT NOT NULL DEFAULT 0,
    "offset_y" BIGINT NOT NULL DEFAULT 0,
    "next_on_click" BOOLEAN NOT NULL DEFAULT FALSE,
    "label" VARCHAR(255),
    "fieldtype" VARCHAR(255),
    "has_next_condition" BOOLEAN NOT NULL DEFAULT FALSE,
    "next_step_condition" TEXT,
    "next_form_tour" VARCHAR(140),
    "child_doctype" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_form_tour_step_parent_lookup" ON "doc_form_tour_step" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_form_tour_step_next_form_tour" ON "doc_form_tour_step" ("next_form_tour");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('form_tour_step', 'Form Tour Step', 'child_table', 'doc_form_tour_step', 25)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Global Search DocType (Global Pencarian DocType)
CREATE TABLE IF NOT EXISTS "doc_global_search_doctype" (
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
    "document_type" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_global_search_doctype_parent_lookup" ON "doc_global_search_doctype" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_global_search_doctype_document_type" ON "doc_global_search_doctype" ("document_type");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('global_search_doctype', 'Global Search DocType', 'child_table', 'doc_global_search_doctype', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] Global Search Settings (global_search_settings) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('global_search_settings', 'Global Search Settings', 'single', NULL, 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Kanban Board (Papan Kanban)
CREATE TABLE IF NOT EXISTS "doc_kanban_board" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "kanban_board_name" VARCHAR(255),
    "reference_doctype" VARCHAR(140),
    "field_name" VARCHAR(140),
    "is_standard" VARCHAR(140) CHECK ("is_standard" IS NULL OR "is_standard" = '' OR "is_standard" IN ('No', 'Yes')),
    "module" VARCHAR(140),
    "private" BOOLEAN NOT NULL DEFAULT FALSE,
    "show_labels" BOOLEAN NOT NULL DEFAULT FALSE,
    "use_kanban_v2" BOOLEAN NOT NULL DEFAULT FALSE,
    "filters" TEXT,
    "fields" TEXT,
    "title_field" VARCHAR(255),
    "show_assigned_to" BOOLEAN NOT NULL DEFAULT FALSE,
    "show_tags_on_card" BOOLEAN NOT NULL DEFAULT FALSE,
    "image_field" VARCHAR(255),
    "footer_date_field" VARCHAR(140) CHECK ("footer_date_field" IS NULL OR "footer_date_field" = '' OR "footer_date_field" IN ('Modified', 'Creation'))
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_kanban_board_kanban_board_name" ON "doc_kanban_board" ("kanban_board_name") WHERE "kanban_board_name" IS NOT NULL AND "kanban_board_name" <> '';
CREATE INDEX IF NOT EXISTS "idx_kanban_board_reference_doctype" ON "doc_kanban_board" ("reference_doctype");
CREATE INDEX IF NOT EXISTS "idx_kanban_board_module" ON "doc_kanban_board" ("module");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('kanban_board', 'Kanban Board', 'document', 'doc_kanban_board', 24)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Kanban Board Column (Kanban Papan Kolom)
CREATE TABLE IF NOT EXISTS "doc_kanban_board_column" (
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
    "column_name" VARCHAR(255),
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Active', 'Archived')),
    "indicator" VARCHAR(140) CHECK ("indicator" IS NULL OR "indicator" = '' OR "indicator" IN ('Blue', 'Cyan', 'Gray', 'Green', 'Light Blue', 'Orange', 'Pink', 'Purple', 'Red', 'Yellow')),
    "order" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_kanban_board_column_parent_lookup" ON "doc_kanban_board_column" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('kanban_board_column', 'Kanban Board Column', 'child_table', 'doc_kanban_board_column', 4)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Kanban Board Field (Kanban Papan Kolom)
CREATE TABLE IF NOT EXISTS "doc_kanban_board_field" (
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
    "fieldname" VARCHAR(255),
    "icon" VARCHAR(64),
    "label" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_kanban_board_field_parent_lookup" ON "doc_kanban_board_field" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('kanban_board_field', 'Kanban Board Field', 'child_table', 'doc_kanban_board_field', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Kanban Board Group Field (Kanban Papan Grup Kolom)
CREATE TABLE IF NOT EXISTS "doc_kanban_board_group_field" (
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
    "fieldname" VARCHAR(255),
    "label" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_kanban_board_group_field_parent_lookup" ON "doc_kanban_board_group_field" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('kanban_board_group_field', 'Kanban Board Group Field', 'child_table', 'doc_kanban_board_group_field', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: List Filter (Filter Daftar)
CREATE TABLE IF NOT EXISTS "doc_list_filter" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "filter_name" VARCHAR(255),
    "reference_doctype" VARCHAR(140),
    "is_standard" BOOLEAN NOT NULL DEFAULT FALSE,
    "module" VARCHAR(140),
    "layout_order" BIGINT NOT NULL DEFAULT 0,
    "sort_field" VARCHAR(255),
    "sort_order" VARCHAR(255),
    "for_user" VARCHAR(140),
    "route_signature" TEXT,
    "filters" TEXT,
    "columns" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_list_filter_reference_doctype" ON "doc_list_filter" ("reference_doctype");
CREATE INDEX IF NOT EXISTS "idx_list_filter_module" ON "doc_list_filter" ("module");
CREATE INDEX IF NOT EXISTS "idx_list_filter_for_user" ON "doc_list_filter" ("for_user");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('list_filter', 'List Filter', 'document', 'doc_list_filter', 14)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: List View Settings (Daftar Tampilan Pengaturan)
CREATE TABLE IF NOT EXISTS "doc_list_view_settings" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "disable_count" BOOLEAN NOT NULL DEFAULT FALSE,
    "disable_auto_refresh" BOOLEAN NOT NULL DEFAULT FALSE,
    "disable_sidebar_stats" BOOLEAN NOT NULL DEFAULT FALSE,
    "disable_automatic_recency_filters" BOOLEAN NOT NULL DEFAULT FALSE,
    "show_tags" BOOLEAN NOT NULL DEFAULT FALSE,
    "disable_comment_count" BOOLEAN NOT NULL DEFAULT FALSE,
    "disable_scrolling" BOOLEAN NOT NULL DEFAULT FALSE,
    "allow_edit" BOOLEAN NOT NULL DEFAULT FALSE,
    "fields" TEXT
);

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('list_view_settings', 'List View Settings', 'document', 'doc_list_view_settings', 12)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Module Onboarding (Panduan Awal Modul)
CREATE TABLE IF NOT EXISTS "doc_module_onboarding" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "title" VARCHAR(255),
    "module" VARCHAR(140),
    "is_complete" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_module_onboarding_module" ON "doc_module_onboarding" ("module");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('module_onboarding', 'Module Onboarding', 'document', 'doc_module_onboarding', 7)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Note (Catatan)
CREATE TABLE IF NOT EXISTS "doc_note" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "title" VARCHAR(255),
    "public" BOOLEAN NOT NULL DEFAULT FALSE,
    "notify_on_login" BOOLEAN NOT NULL DEFAULT FALSE,
    "notify_on_every_login" BOOLEAN NOT NULL DEFAULT FALSE,
    "expire_notification_on" TIMESTAMPTZ,
    "content" TEXT
);

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('note', 'Note', 'document', 'doc_note', 8)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Note Seen By (Catatan Seen berdasarkan)
CREATE TABLE IF NOT EXISTS "doc_note_seen_by" (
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
CREATE INDEX IF NOT EXISTS "idx_note_seen_by_parent_lookup" ON "doc_note_seen_by" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_note_seen_by_user" ON "doc_note_seen_by" ("user");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('note_seen_by', 'Note Seen By', 'child_table', 'doc_note_seen_by', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Notification Log (Log Notifikasi)
CREATE TABLE IF NOT EXISTS "doc_notification_log" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "type" VARCHAR(140),
    "title" TEXT,
    "description" TEXT,
    "document_type" VARCHAR(140),
    "document_name" VARCHAR(255),
    "source_doctype" VARCHAR(140),
    "source_name" VARCHAR(140),
    "app" VARCHAR(140),
    "link" TEXT,
    "for_user" VARCHAR(140),
    "from_user" VARCHAR(140),
    "read" BOOLEAN NOT NULL DEFAULT FALSE,
    "attached_file" TEXT,
    "subject" TEXT,
    "email_content" TEXT,
    "email_header" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_notification_log_type" ON "doc_notification_log" ("type");
CREATE INDEX IF NOT EXISTS "idx_notification_log_document_type" ON "doc_notification_log" ("document_type");
CREATE INDEX IF NOT EXISTS "idx_notification_log_source_doctype" ON "doc_notification_log" ("source_doctype");
CREATE INDEX IF NOT EXISTS "idx_notification_log_for_user" ON "doc_notification_log" ("for_user");
CREATE INDEX IF NOT EXISTS "idx_notification_log_from_user" ON "doc_notification_log" ("from_user");
CREATE INDEX IF NOT EXISTS "idx_notification_log_source_doctype_source_name" ON "doc_notification_log" ("source_doctype", "source_name");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('notification_log', 'Notification Log', 'document', 'doc_notification_log', 25)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Notification Settings (Pengaturan Notifikasi)
CREATE TABLE IF NOT EXISTS "doc_notification_settings" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "enabled" BOOLEAN NOT NULL DEFAULT FALSE,
    "enable_email_notifications" BOOLEAN NOT NULL DEFAULT FALSE,
    "enable_email_threads_on_assigned_document" BOOLEAN NOT NULL DEFAULT FALSE,
    "enable_email_event_reminders" BOOLEAN NOT NULL DEFAULT FALSE,
    "enable_email_mention" BOOLEAN NOT NULL DEFAULT FALSE,
    "enable_email_assignment" BOOLEAN NOT NULL DEFAULT FALSE,
    "enable_email_share" BOOLEAN NOT NULL DEFAULT FALSE,
    "seen" BOOLEAN NOT NULL DEFAULT FALSE
);

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('notification_settings', 'Notification Settings', 'document', 'doc_notification_settings', 12)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Notification Subscribed Document (Notifikasi Subscribed Dokumen)
CREATE TABLE IF NOT EXISTS "doc_notification_subscribed_document" (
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
    "document" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_notification_subscribed_document_parent_lookup" ON "doc_notification_subscribed_document" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_notification_subscribed_document_document" ON "doc_notification_subscribed_document" ("document");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('notification_subscribed_document', 'Notification Subscribed Document', 'child_table', 'doc_notification_subscribed_document', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Notification Type (Notifikasi Tipe)
CREATE TABLE IF NOT EXISTS "doc_notification_type" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "type_name" VARCHAR(255),
    "enabled" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_notification_type_type_name" ON "doc_notification_type" ("type_name") WHERE "type_name" IS NOT NULL AND "type_name" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('notification_type', 'Notification Type', 'document', 'doc_notification_type', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Notification Type Preference (Notifikasi Tipe Preference)
CREATE TABLE IF NOT EXISTS "doc_notification_type_preference" (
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
    "notification_type" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_notification_type_preference_parent_lookup" ON "doc_notification_type_preference" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_notification_type_preference_notification_type" ON "doc_notification_type_preference" ("notification_type");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('notification_type_preference', 'Notification Type Preference', 'child_table', 'doc_notification_type_preference', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Number Card (Nomor Kartu)
CREATE TABLE IF NOT EXISTS "doc_number_card" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "is_standard" BOOLEAN NOT NULL DEFAULT FALSE,
    "module" VARCHAR(140),
    "label" VARCHAR(255),
    "type" VARCHAR(140) CHECK ("type" IS NULL OR "type" = '' OR "type" IN ('Document Type', 'Report', 'Custom')),
    "report_name" VARCHAR(140),
    "method" VARCHAR(255),
    "function" VARCHAR(140) CHECK ("function" IS NULL OR "function" = '' OR "function" IN ('Count', 'Sum', 'Average', 'Minimum', 'Maximum')),
    "aggregate_function_based_on" VARCHAR(140),
    "document_type" VARCHAR(140),
    "parent_document_type" VARCHAR(140),
    "report_field" VARCHAR(140),
    "report_function" VARCHAR(140) CHECK ("report_function" IS NULL OR "report_function" = '' OR "report_function" IN ('Sum', 'Average', 'Minimum', 'Maximum')),
    "is_public" BOOLEAN NOT NULL DEFAULT FALSE,
    "currency" VARCHAR(140),
    "show_full_number" BOOLEAN NOT NULL DEFAULT FALSE,
    "filters_config" TEXT,
    "show_percentage_stats" BOOLEAN NOT NULL DEFAULT FALSE,
    "stats_time_interval" VARCHAR(140) CHECK ("stats_time_interval" IS NULL OR "stats_time_interval" = '' OR "stats_time_interval" IN ('Daily', 'Weekly', 'Monthly', 'Yearly')),
    "filters_json" TEXT,
    "dynamic_filters_json" TEXT,
    "color" VARCHAR(16),
    "background_color" VARCHAR(16)
);
CREATE INDEX IF NOT EXISTS "idx_number_card_module" ON "doc_number_card" ("module");
CREATE INDEX IF NOT EXISTS "idx_number_card_report_name" ON "doc_number_card" ("report_name");
CREATE INDEX IF NOT EXISTS "idx_number_card_document_type" ON "doc_number_card" ("document_type");
CREATE INDEX IF NOT EXISTS "idx_number_card_parent_document_type" ON "doc_number_card" ("parent_document_type");
CREATE INDEX IF NOT EXISTS "idx_number_card_currency" ON "doc_number_card" ("currency");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('number_card', 'Number Card', 'document', 'doc_number_card', 29)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Number Card Link (Nomor Kartu Tautan)
CREATE TABLE IF NOT EXISTS "doc_number_card_link" (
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
    "card" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_number_card_link_parent_lookup" ON "doc_number_card_link" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_number_card_link_card" ON "doc_number_card_link" ("card");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('number_card_link', 'Number Card Link', 'child_table', 'doc_number_card_link', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Onboarding Permission (Panduan Awal Izin)
CREATE TABLE IF NOT EXISTS "doc_onboarding_permission" (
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
CREATE INDEX IF NOT EXISTS "idx_onboarding_permission_parent_lookup" ON "doc_onboarding_permission" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_onboarding_permission_role" ON "doc_onboarding_permission" ("role");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('onboarding_permission', 'Onboarding Permission', 'child_table', 'doc_onboarding_permission', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Onboarding Step (Panduan Awal Langkah)
CREATE TABLE IF NOT EXISTS "doc_onboarding_step" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "title" VARCHAR(255),
    "is_complete" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_skipped" BOOLEAN NOT NULL DEFAULT FALSE,
    "description" TEXT,
    "intro_video_url" VARCHAR(255),
    "action" VARCHAR(140) CHECK ("action" IS NULL OR "action" = '' OR "action" IN ('Create Entry', 'Update Settings', 'Show Form Tour', 'View Report', 'Go to Page', 'View Docs', 'Complete Onboarding')),
    "action_label" VARCHAR(255),
    "reference_document" VARCHAR(140),
    "module_onboarding" VARCHAR(140),
    "show_full_form" BOOLEAN NOT NULL DEFAULT FALSE,
    "show_form_tour" BOOLEAN NOT NULL DEFAULT FALSE,
    "form_tour" VARCHAR(140),
    "is_single" BOOLEAN NOT NULL DEFAULT FALSE,
    "reference_report" VARCHAR(140),
    "report_reference_doctype" VARCHAR(255),
    "report_type" VARCHAR(255),
    "report_description" VARCHAR(255),
    "path" VARCHAR(255),
    "callback_title" VARCHAR(255),
    "callback_message" TEXT,
    "validate_action" BOOLEAN NOT NULL DEFAULT FALSE,
    "field" VARCHAR(140),
    "value_to_validate" VARCHAR(255),
    "video_url" VARCHAR(255),
    "route_options" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_onboarding_step_reference_document" ON "doc_onboarding_step" ("reference_document");
CREATE INDEX IF NOT EXISTS "idx_onboarding_step_module_onboarding" ON "doc_onboarding_step" ("module_onboarding");
CREATE INDEX IF NOT EXISTS "idx_onboarding_step_form_tour" ON "doc_onboarding_step" ("form_tour");
CREATE INDEX IF NOT EXISTS "idx_onboarding_step_reference_report" ON "doc_onboarding_step" ("reference_report");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('onboarding_step', 'Onboarding Step', 'document', 'doc_onboarding_step', 30)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Onboarding Step Map (Panduan Awal Langkah Map)
CREATE TABLE IF NOT EXISTS "doc_onboarding_step_map" (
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
    "step" VARCHAR(140),
    "is_optional" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_onboarding_step_map_parent_lookup" ON "doc_onboarding_step_map" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_onboarding_step_map_step" ON "doc_onboarding_step_map" ("step");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('onboarding_step_map', 'Onboarding Step Map', 'child_table', 'doc_onboarding_step_map', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Route History (Riwayat Navigasi)
CREATE TABLE IF NOT EXISTS "doc_route_history" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "route" VARCHAR(255),
    "user" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_route_history_user" ON "doc_route_history" ("user");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('route_history', 'Route History', 'document', 'doc_route_history', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Sidebar (Sidebar)
CREATE TABLE IF NOT EXISTS "doc_sidebar" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "title" VARCHAR(255),
    "module" VARCHAR(140),
    "header_icon" VARCHAR(64),
    "app" VARCHAR(255),
    "standard" BOOLEAN NOT NULL DEFAULT FALSE,
    "merged_from" TEXT
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_sidebar_title" ON "doc_sidebar" ("title") WHERE "title" IS NOT NULL AND "title" <> '';
CREATE INDEX IF NOT EXISTS "idx_sidebar_module" ON "doc_sidebar" ("module");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('sidebar', 'Sidebar', 'document', 'doc_sidebar', 11)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Sidebar Item (Sidebar Barang)
CREATE TABLE IF NOT EXISTS "doc_sidebar_item" (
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
    "label" VARCHAR(255),
    "link_type" VARCHAR(140) CHECK ("link_type" IS NULL OR "link_type" = '' OR "link_type" IN ('DocType', 'Page', 'Report', 'Workspace', 'Dashboard', 'URL')),
    "icon" VARCHAR(64),
    "is_default_module" BOOLEAN NOT NULL DEFAULT FALSE,
    "type" VARCHAR(140) CHECK ("type" IS NULL OR "type" = '' OR "type" IN ('Link', 'Section Break', 'Spacer')),
    "link_to" VARCHAR(140),
    "route" VARCHAR(255),
    "child" BOOLEAN NOT NULL DEFAULT FALSE,
    "navigate_to_tab" VARCHAR(255),
    "url" VARCHAR(255),
    "open_in_new_tab" BOOLEAN NOT NULL DEFAULT FALSE,
    "collapsible" BOOLEAN NOT NULL DEFAULT FALSE,
    "indent" BOOLEAN NOT NULL DEFAULT FALSE,
    "keep_closed" BOOLEAN NOT NULL DEFAULT FALSE,
    "show_arrow" BOOLEAN NOT NULL DEFAULT FALSE,
    "filters" TEXT,
    "route_options" TEXT,
    "hidden" BOOLEAN NOT NULL DEFAULT FALSE,
    "added" BOOLEAN NOT NULL DEFAULT FALSE,
    "key" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_sidebar_item_parent_lookup" ON "doc_sidebar_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_sidebar_item_link_type_link_to" ON "doc_sidebar_item" ("link_type", "link_to");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('sidebar_item', 'Sidebar Item', 'child_table', 'doc_sidebar_item', 29)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Sidebar Item Group (Sidebar Barang Grup)
CREATE TABLE IF NOT EXISTS "doc_sidebar_item_group" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "sidebar" VARCHAR(140),
    "app" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_sidebar_item_group_sidebar" ON "doc_sidebar_item_group" ("sidebar");
CREATE UNIQUE INDEX IF NOT EXISTS "uq_sidebar_item_group_sidebar" ON "doc_sidebar_item_group" ("sidebar") WHERE "sidebar" IS NOT NULL AND "sidebar" <> '';

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('sidebar_item_group', 'Sidebar Item Group', 'document', 'doc_sidebar_item_group', 3)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Sidebar Item Group Link (Sidebar Barang Grup Tautan)
CREATE TABLE IF NOT EXISTS "doc_sidebar_item_group_link" (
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
    "report" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_sidebar_item_group_link_parent_lookup" ON "doc_sidebar_item_group_link" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_sidebar_item_group_link_report" ON "doc_sidebar_item_group_link" ("report");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('sidebar_item_group_link', 'Sidebar Item Group Link', 'child_table', 'doc_sidebar_item_group_link', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] System Console (system_console) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('system_console', 'System Console', 'single', NULL, 9)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- [single] System Health Report (system_health_report) stored in sys_singles / virtual provider
INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('system_health_report', 'System Health Report', 'single', NULL, 63)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = NULL, "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: System Health Report Errors (Sistem Kesehatan Laporan Kesalahan)
CREATE TABLE IF NOT EXISTS "doc_system_health_report_errors" (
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
    "title" VARCHAR(255),
    "occurrences" BIGINT NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_system_health_report_errors_parent_lookup" ON "doc_system_health_report_errors" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('system_health_report_errors', 'System Health Report Errors', 'child_table', 'doc_system_health_report_errors', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: System Health Report Failing Jobs (Sistem Kesehatan Laporan Failing Pekerjaan)
CREATE TABLE IF NOT EXISTS "doc_system_health_report_failing_jobs" (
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
    "scheduled_job_type" VARCHAR(140),
    "failure_rate" NUMERIC(9,4) NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_system_health_report_failing_jobs_parent_lookup" ON "doc_system_health_report_failing_jobs" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_system_health_report_failing_jobs_scheduled_job_type" ON "doc_system_health_report_failing_jobs" ("scheduled_job_type");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('system_health_report_failing_jobs', 'System Health Report Failing Jobs', 'child_table', 'doc_system_health_report_failing_jobs', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: System Health Report Queue (Sistem Kesehatan Laporan Antrean)
CREATE TABLE IF NOT EXISTS "doc_system_health_report_queue" (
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
    "queue" VARCHAR(255),
    "pending_jobs" BIGINT NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_system_health_report_queue_parent_lookup" ON "doc_system_health_report_queue" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('system_health_report_queue', 'System Health Report Queue', 'child_table', 'doc_system_health_report_queue', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: System Health Report Tables (Sistem Kesehatan Laporan Tabel)
CREATE TABLE IF NOT EXISTS "doc_system_health_report_tables" (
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
    "table" VARCHAR(255),
    "size" NUMERIC(21,9) NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_system_health_report_tables_parent_lookup" ON "doc_system_health_report_tables" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('system_health_report_tables', 'System Health Report Tables', 'child_table', 'doc_system_health_report_tables', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: System Health Report Workers (Sistem Kesehatan Laporan Pekerja)
CREATE TABLE IF NOT EXISTS "doc_system_health_report_workers" (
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
    "queues" VARCHAR(255),
    "count" BIGINT NOT NULL DEFAULT 0,
    "utilization" NUMERIC(9,4) NOT NULL DEFAULT 0,
    "failed_jobs" BIGINT NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_system_health_report_workers_parent_lookup" ON "doc_system_health_report_workers" ("parenttype", "parent", "parentfield", "idx");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('system_health_report_workers', 'System Health Report Workers', 'child_table', 'doc_system_health_report_workers', 4)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Tag (Penanda (Tag))
CREATE TABLE IF NOT EXISTS "doc_tag" (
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
VALUES ('tag', 'Tag', 'document', 'doc_tag', 1)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Tag Link (Tag Tautan)
CREATE TABLE IF NOT EXISTS "doc_tag_link" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "document_type" VARCHAR(140),
    "document_name" VARCHAR(140),
    "tag" VARCHAR(140),
    "title" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_tag_link_document_type" ON "doc_tag_link" ("document_type");
CREATE INDEX IF NOT EXISTS "idx_tag_link_tag" ON "doc_tag_link" ("tag");
CREATE INDEX IF NOT EXISTS "idx_tag_link_document_type_document_name" ON "doc_tag_link" ("document_type", "document_name");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('tag_link', 'Tag Link', 'document', 'doc_tag_link', 4)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: ToDo (Daftar Tugas (ToDo))
CREATE TABLE IF NOT EXISTS "doc_todo" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "status" VARCHAR(140) CHECK ("status" IS NULL OR "status" = '' OR "status" IN ('Open', 'Closed', 'Cancelled')),
    "priority" VARCHAR(140) CHECK ("priority" IS NULL OR "priority" = '' OR "priority" IN ('High', 'Medium', 'Low')),
    "color" VARCHAR(16),
    "date" DATE,
    "allocated_to" VARCHAR(140),
    "description" TEXT,
    "reference_type" VARCHAR(140),
    "reference_name" VARCHAR(140),
    "role" VARCHAR(140),
    "assigned_by" VARCHAR(140),
    "assigned_by_full_name" VARCHAR(255),
    "sender" VARCHAR(255),
    "assignment_rule" VARCHAR(140)
);
CREATE INDEX IF NOT EXISTS "idx_todo_allocated_to" ON "doc_todo" ("allocated_to");
CREATE INDEX IF NOT EXISTS "idx_todo_reference_type" ON "doc_todo" ("reference_type");
CREATE INDEX IF NOT EXISTS "idx_todo_role" ON "doc_todo" ("role");
CREATE INDEX IF NOT EXISTS "idx_todo_assigned_by" ON "doc_todo" ("assigned_by");
CREATE INDEX IF NOT EXISTS "idx_todo_assignment_rule" ON "doc_todo" ("assignment_rule");
CREATE INDEX IF NOT EXISTS "idx_todo_reference_type_reference_name" ON "doc_todo" ("reference_type", "reference_name");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('todo', 'ToDo', 'document', 'doc_todo', 18)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Workspace (Ruang Kerja)
CREATE TABLE IF NOT EXISTS "doc_workspace" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "label" VARCHAR(255),
    "icon" VARCHAR(64),
    "title" VARCHAR(255),
    "sequence_id" NUMERIC(21,9) NOT NULL DEFAULT 0,
    "for_user" VARCHAR(255),
    "parent_page" VARCHAR(140),
    "module" VARCHAR(140),
    "type" VARCHAR(140) CHECK ("type" IS NULL OR "type" = '' OR "type" IN ('Workspace', 'Link', 'URL')),
    "link_type" VARCHAR(140) CHECK ("link_type" IS NULL OR "link_type" = '' OR "link_type" IN ('DocType', 'Page', 'Report')),
    "link_to" VARCHAR(140),
    "external_link" VARCHAR(255),
    "standard" BOOLEAN NOT NULL DEFAULT FALSE,
    "indicator_color" VARCHAR(140) CHECK ("indicator_color" IS NULL OR "indicator_color" = '' OR "indicator_color" IN ('green', 'cyan', 'blue', 'orange', 'yellow', 'gray', 'grey', 'red', 'pink', 'darkgrey', 'purple', 'light-blue')),
    "restrict_to_domain" VARCHAR(140),
    "hide_custom" BOOLEAN NOT NULL DEFAULT FALSE,
    "public" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_hidden" BOOLEAN NOT NULL DEFAULT FALSE,
    "content" TEXT,
    "module_onboarding" VARCHAR(140)
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_workspace_label" ON "doc_workspace" ("label") WHERE "label" IS NOT NULL AND "label" <> '';
CREATE INDEX IF NOT EXISTS "idx_workspace_parent_page" ON "doc_workspace" ("parent_page");
CREATE INDEX IF NOT EXISTS "idx_workspace_module" ON "doc_workspace" ("module");
CREATE INDEX IF NOT EXISTS "idx_workspace_restrict_to_domain" ON "doc_workspace" ("restrict_to_domain");
CREATE INDEX IF NOT EXISTS "idx_workspace_module_onboarding" ON "doc_workspace" ("module_onboarding");
CREATE INDEX IF NOT EXISTS "idx_workspace_link_type_link_to" ON "doc_workspace" ("link_type", "link_to");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('workspace', 'Workspace', 'document', 'doc_workspace', 34)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Workspace Chart (Ruang Kerja Grafik)
CREATE TABLE IF NOT EXISTS "doc_workspace_chart" (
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
    "chart_name" VARCHAR(140),
    "label" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_workspace_chart_parent_lookup" ON "doc_workspace_chart" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_workspace_chart_chart_name" ON "doc_workspace_chart" ("chart_name");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('workspace_chart', 'Workspace Chart', 'child_table', 'doc_workspace_chart', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Workspace Custom Block (Ruang Kerja Kustom Blokir)
CREATE TABLE IF NOT EXISTS "doc_workspace_custom_block" (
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
    "custom_block_name" VARCHAR(140),
    "label" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_workspace_custom_block_parent_lookup" ON "doc_workspace_custom_block" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_workspace_custom_block_custom_block_name" ON "doc_workspace_custom_block" ("custom_block_name");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('workspace_custom_block', 'Workspace Custom Block', 'child_table', 'doc_workspace_custom_block', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Workspace Link (Ruang Kerja Tautan)
CREATE TABLE IF NOT EXISTS "doc_workspace_link" (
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
    "type" VARCHAR(140) CHECK ("type" IS NULL OR "type" = '' OR "type" IN ('Link', 'Card Break')),
    "label" VARCHAR(255),
    "icon" VARCHAR(255),
    "description" TEXT,
    "hidden" BOOLEAN NOT NULL DEFAULT FALSE,
    "link_type" VARCHAR(140) CHECK ("link_type" IS NULL OR "link_type" = '' OR "link_type" IN ('DocType', 'Page', 'Report')),
    "link_to" VARCHAR(140),
    "report_ref_doctype" VARCHAR(140),
    "dependencies" VARCHAR(255),
    "only_for" VARCHAR(140),
    "onboard" BOOLEAN NOT NULL DEFAULT FALSE,
    "is_query_report" BOOLEAN NOT NULL DEFAULT FALSE,
    "link_count" BIGINT NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS "idx_workspace_link_parent_lookup" ON "doc_workspace_link" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_workspace_link_report_ref_doctype" ON "doc_workspace_link" ("report_ref_doctype");
CREATE INDEX IF NOT EXISTS "idx_workspace_link_only_for" ON "doc_workspace_link" ("only_for");
CREATE INDEX IF NOT EXISTS "idx_workspace_link_link_type_link_to" ON "doc_workspace_link" ("link_type", "link_to");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('workspace_link', 'Workspace Link', 'child_table', 'doc_workspace_link', 15)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Workspace Number Card (Ruang Kerja Nomor Kartu)
CREATE TABLE IF NOT EXISTS "doc_workspace_number_card" (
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
    "number_card_name" VARCHAR(140),
    "label" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_workspace_number_card_parent_lookup" ON "doc_workspace_number_card" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_workspace_number_card_number_card_name" ON "doc_workspace_number_card" ("number_card_name");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('workspace_number_card', 'Workspace Number Card', 'child_table', 'doc_workspace_number_card', 2)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Workspace Quick List (Ruang Kerja Cepat Daftar)
CREATE TABLE IF NOT EXISTS "doc_workspace_quick_list" (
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
    "document_type" VARCHAR(140),
    "label" VARCHAR(255),
    "quick_list_filter" TEXT
);
CREATE INDEX IF NOT EXISTS "idx_workspace_quick_list_parent_lookup" ON "doc_workspace_quick_list" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_workspace_quick_list_document_type" ON "doc_workspace_quick_list" ("document_type");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('workspace_quick_list', 'Workspace Quick List', 'child_table', 'doc_workspace_quick_list', 5)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Workspace Shortcut (Ruang Kerja Pintasan)
CREATE TABLE IF NOT EXISTS "doc_workspace_shortcut" (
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
    "type" VARCHAR(140) CHECK ("type" IS NULL OR "type" = '' OR "type" IN ('DocType', 'Report', 'Page', 'Dashboard', 'URL')),
    "link_to" VARCHAR(140),
    "url" VARCHAR(255),
    "doc_view" VARCHAR(140) CHECK ("doc_view" IS NULL OR "doc_view" = '' OR "doc_view" IN ('List', 'Report Builder', 'Dashboard', 'Tree', 'New', 'Calendar', 'Kanban', 'Image')),
    "kanban_board" VARCHAR(140),
    "label" VARCHAR(255),
    "icon" VARCHAR(255),
    "restrict_to_domain" VARCHAR(140),
    "report_ref_doctype" VARCHAR(140),
    "stats_filter" TEXT,
    "color" VARCHAR(16),
    "format" VARCHAR(255)
);
CREATE INDEX IF NOT EXISTS "idx_workspace_shortcut_parent_lookup" ON "doc_workspace_shortcut" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_workspace_shortcut_kanban_board" ON "doc_workspace_shortcut" ("kanban_board");
CREATE INDEX IF NOT EXISTS "idx_workspace_shortcut_restrict_to_domain" ON "doc_workspace_shortcut" ("restrict_to_domain");
CREATE INDEX IF NOT EXISTS "idx_workspace_shortcut_report_ref_doctype" ON "doc_workspace_shortcut" ("report_ref_doctype");
CREATE INDEX IF NOT EXISTS "idx_workspace_shortcut_type_link_to" ON "doc_workspace_shortcut" ("type", "link_to");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('workspace_shortcut', 'Workspace Shortcut', 'child_table', 'doc_workspace_shortcut', 15)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Workspace Sidebar (Ruang Kerja Sidebar)
CREATE TABLE IF NOT EXISTS "doc_workspace_sidebar" (
    "name" VARCHAR(140) PRIMARY KEY,
    "creation" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified" TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    "modified_by" VARCHAR(140) NOT NULL DEFAULT 'system',
    "owner" VARCHAR(140) NOT NULL DEFAULT 'system',
    "docstatus" SMALLINT NOT NULL DEFAULT 0,
    "idx" INTEGER NOT NULL DEFAULT 0,
    "title" VARCHAR(255),
    "header_icon" VARCHAR(64),
    "for_user" VARCHAR(140),
    "module" TEXT,
    "standard" BOOLEAN NOT NULL DEFAULT FALSE,
    "app" VARCHAR(255),
    "module_onboarding" VARCHAR(140)
);
CREATE UNIQUE INDEX IF NOT EXISTS "uq_workspace_sidebar_title" ON "doc_workspace_sidebar" ("title") WHERE "title" IS NOT NULL AND "title" <> '';
CREATE INDEX IF NOT EXISTS "idx_workspace_sidebar_for_user" ON "doc_workspace_sidebar" ("for_user");
CREATE INDEX IF NOT EXISTS "idx_workspace_sidebar_module_onboarding" ON "doc_workspace_sidebar" ("module_onboarding");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('workspace_sidebar', 'Workspace Sidebar', 'document', 'doc_workspace_sidebar', 10)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

-- DocType: Workspace Sidebar Item (Ruang Kerja Sidebar Barang)
CREATE TABLE IF NOT EXISTS "doc_workspace_sidebar_item" (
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
    "label" VARCHAR(255),
    "link_type" VARCHAR(140) CHECK ("link_type" IS NULL OR "link_type" = '' OR "link_type" IN ('DocType', 'Page', 'Report', 'Workspace', 'Dashboard', 'URL')),
    "icon" VARCHAR(64),
    "default_workspace" BOOLEAN NOT NULL DEFAULT FALSE,
    "type" VARCHAR(140) CHECK ("type" IS NULL OR "type" = '' OR "type" IN ('Link', 'Section Break', 'Spacer', 'Sidebar Item Group')),
    "link_to" VARCHAR(140),
    "child" BOOLEAN NOT NULL DEFAULT FALSE,
    "navigate_to_tab" VARCHAR(255),
    "url" VARCHAR(255),
    "collapsible" BOOLEAN NOT NULL DEFAULT FALSE,
    "indent" BOOLEAN NOT NULL DEFAULT FALSE,
    "keep_closed" BOOLEAN NOT NULL DEFAULT FALSE,
    "show_arrow" BOOLEAN NOT NULL DEFAULT FALSE,
    "filters" TEXT,
    "route_options" TEXT,
    "open_in_new_tab" BOOLEAN NOT NULL DEFAULT FALSE
);
CREATE INDEX IF NOT EXISTS "idx_workspace_sidebar_item_parent_lookup" ON "doc_workspace_sidebar_item" ("parenttype", "parent", "parentfield", "idx");
CREATE INDEX IF NOT EXISTS "idx_workspace_sidebar_item_link_type_link_to" ON "doc_workspace_sidebar_item" ("link_type", "link_to");

INSERT INTO "meta_doctype_manifest" ("slug", "name", "kind", "table_name", "field_count")
VALUES ('workspace_sidebar_item', 'Workspace Sidebar Item', 'child_table', 'doc_workspace_sidebar_item', 23)
ON CONFLICT ("slug") DO UPDATE SET "name" = EXCLUDED."name", "kind" = EXCLUDED."kind", "table_name" = EXCLUDED."table_name", "field_count" = EXCLUDED."field_count", "updated_at" = NOW();

DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'countimo_app') THEN
        GRANT SELECT, INSERT, UPDATE, DELETE ON TABLE "doc_calendar_view", "doc_console_log", "doc_custom_html_block", "doc_custom_sidebar", "doc_custom_workspace", "doc_dashboard", "doc_dashboard_chart", "doc_dashboard_chart_field", "doc_dashboard_chart_link", "doc_dashboard_chart_source", "doc_dashboard_settings", "doc_desktop_icon", "doc_desktop_layout", "doc_dock", "doc_dock_item", "doc_event", "doc_event_notifications", "doc_event_participants", "doc_form_tour", "doc_form_tour_step", "doc_global_search_doctype", "doc_kanban_board", "doc_kanban_board_column", "doc_kanban_board_field", "doc_kanban_board_group_field", "doc_list_filter", "doc_list_view_settings", "doc_module_onboarding", "doc_note", "doc_note_seen_by", "doc_notification_log", "doc_notification_settings", "doc_notification_subscribed_document", "doc_notification_type", "doc_notification_type_preference", "doc_number_card", "doc_number_card_link", "doc_onboarding_permission", "doc_onboarding_step", "doc_onboarding_step_map", "doc_route_history", "doc_sidebar", "doc_sidebar_item", "doc_sidebar_item_group", "doc_sidebar_item_group_link", "doc_system_health_report_errors", "doc_system_health_report_failing_jobs", "doc_system_health_report_queue", "doc_system_health_report_tables", "doc_system_health_report_workers", "doc_tag", "doc_tag_link", "doc_todo", "doc_workspace", "doc_workspace_chart", "doc_workspace_custom_block", "doc_workspace_link", "doc_workspace_number_card", "doc_workspace_quick_list", "doc_workspace_shortcut", "doc_workspace_sidebar", "doc_workspace_sidebar_item" TO "countimo_app";
    END IF;
END $$;
