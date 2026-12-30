-- 0050_perf_indexes.sql
-- Hot-path indexes identified in full pre-demo audit (safe & idempotent).

DROP INDEX IF EXISTS idx_sys_auth_account_user_id;

CREATE INDEX IF NOT EXISTS idx_meta_custom_field_dt
    ON "meta_custom_field" ("dt");

CREATE INDEX IF NOT EXISTS idx_meta_property_setter_doc_type
    ON "meta_property_setter" ("doc_type");

CREATE INDEX IF NOT EXISTS idx_sys_rbac_auth_rule_tx_company
    ON "sys_rbac_authorization_rule" ("transaction", "company");

CREATE INDEX IF NOT EXISTS idx_sys_refresh_token_account
    ON "sys_refresh_token" ("auth_account_id");

CREATE INDEX IF NOT EXISTS idx_sys_refresh_token_expires
    ON "sys_refresh_token" ("expires_at");

CREATE INDEX IF NOT EXISTS idx_sys_agent_memory_link_src
    ON "sys_agent_memory_link" ("source_kind", "source_id");

CREATE INDEX IF NOT EXISTS idx_sys_agent_memory_link_tgt
    ON "sys_agent_memory_link" ("target_kind", "target_id");

CREATE INDEX IF NOT EXISTS idx_sys_prod_tracker_status_stage
    ON "sys_production_tracker" ("status", "current_stage_id");

CREATE INDEX IF NOT EXISTS idx_sys_prod_tracker_order_no
    ON "sys_production_tracker" ("order_no");

CREATE INDEX IF NOT EXISTS idx_sys_prod_tracker_spk_no
    ON "sys_production_tracker" ("spk_no");

-- Ledger & Stock lookup by (company, voucher_no) for active entries
CREATE INDEX IF NOT EXISTS idx_doc_gl_entry_company_voucher_active
    ON "doc_gl_entry" ("company", "voucher_no")
    WHERE "is_cancelled" = FALSE;

CREATE INDEX IF NOT EXISTS idx_doc_sle_company_voucher_active
    ON "doc_stock_ledger_entry" ("company", "voucher_no")
    WHERE "is_cancelled" = FALSE;

-- CoreTax NSFP allocation hot path
CREATE INDEX IF NOT EXISTS idx_doc_tax_invoice_number_avail
    ON "doc_tax_invoice_number" ("company", "tax_invoice_number_formatted", "name")
    WHERE "status" = 'Available';

-- List view ORDER BY modified DESC, name ASC on major transactional & master tables
CREATE INDEX IF NOT EXISTS idx_doc_sales_invoice_co_mod ON "doc_sales_invoice" ("company", "modified" DESC, "name" ASC);
CREATE INDEX IF NOT EXISTS idx_doc_sales_invoice_co_ds_dt ON "doc_sales_invoice" ("company", "docstatus", "posting_date");

CREATE INDEX IF NOT EXISTS idx_doc_purchase_invoice_co_mod ON "doc_purchase_invoice" ("company", "modified" DESC, "name" ASC);
CREATE INDEX IF NOT EXISTS idx_doc_purchase_invoice_co_ds_dt ON "doc_purchase_invoice" ("company", "docstatus", "posting_date");

CREATE INDEX IF NOT EXISTS idx_doc_delivery_note_co_mod ON "doc_delivery_note" ("company", "modified" DESC, "name" ASC);
CREATE INDEX IF NOT EXISTS idx_doc_delivery_note_co_ds_dt ON "doc_delivery_note" ("company", "docstatus", "posting_date");

CREATE INDEX IF NOT EXISTS idx_doc_purchase_receipt_co_mod ON "doc_purchase_receipt" ("company", "modified" DESC, "name" ASC);
CREATE INDEX IF NOT EXISTS idx_doc_purchase_receipt_co_ds_dt ON "doc_purchase_receipt" ("company", "docstatus", "posting_date");

CREATE INDEX IF NOT EXISTS idx_doc_sales_order_co_mod ON "doc_sales_order" ("company", "modified" DESC, "name" ASC);
CREATE INDEX IF NOT EXISTS idx_doc_purchase_order_co_mod ON "doc_purchase_order" ("company", "modified" DESC, "name" ASC);

CREATE INDEX IF NOT EXISTS idx_doc_stock_entry_co_mod ON "doc_stock_entry" ("company", "modified" DESC, "name" ASC);
CREATE INDEX IF NOT EXISTS idx_doc_stock_entry_co_ds_dt ON "doc_stock_entry" ("company", "docstatus", "posting_date");

CREATE INDEX IF NOT EXISTS idx_doc_journal_entry_co_mod ON "doc_journal_entry" ("company", "modified" DESC, "name" ASC);
CREATE INDEX IF NOT EXISTS idx_doc_journal_entry_co_ds_dt ON "doc_journal_entry" ("company", "docstatus", "posting_date");

CREATE INDEX IF NOT EXISTS idx_doc_payment_entry_co_mod ON "doc_payment_entry" ("company", "modified" DESC, "name" ASC);
CREATE INDEX IF NOT EXISTS idx_doc_payment_entry_co_ds_dt ON "doc_payment_entry" ("company", "docstatus", "posting_date");

CREATE INDEX IF NOT EXISTS idx_doc_pos_invoice_co_mod ON "doc_pos_invoice" ("company", "modified" DESC, "name" ASC);
CREATE INDEX IF NOT EXISTS idx_doc_work_order_co_mod ON "doc_work_order" ("company", "modified" DESC, "name" ASC);
CREATE INDEX IF NOT EXISTS idx_doc_production_plan_co_mod ON "doc_production_plan" ("company", "modified" DESC, "name" ASC);
CREATE INDEX IF NOT EXISTS idx_doc_bom_co_mod ON "doc_bom" ("company", "modified" DESC, "name" ASC);

CREATE INDEX IF NOT EXISTS idx_doc_item_mod ON "doc_item" ("modified" DESC, "name" ASC);
CREATE INDEX IF NOT EXISTS idx_doc_customer_mod ON "doc_customer" ("modified" DESC, "name" ASC);
CREATE INDEX IF NOT EXISTS idx_doc_supplier_mod ON "doc_supplier" ("modified" DESC, "name" ASC);
CREATE INDEX IF NOT EXISTS idx_doc_account_co_mod ON "doc_account" ("company", "modified" DESC, "name" ASC);
CREATE INDEX IF NOT EXISTS idx_doc_warehouse_co_mod ON "doc_warehouse" ("company", "modified" DESC, "name" ASC);
