//! Order-to-Cash / Procure-to-Pay draft mappers.
//!
//! Every transition is described declaratively in [`MAPPER_SPECS`]; the
//! executor below is shared so later Phase-2 tasks can add actions without
//! branching on a slug. All writes run through [`AuthorizedTx`] (RLS) after
//! `ensure_policy(target_slug, Write)` and an explicit `allowed_companies` check.

use axum::Json;
use axum::extract::{Path, State};
use axum::routing::post;
use chrono::{NaiveDate, Utc};
use countimo_ledger::{
    InvoiceTaxChargeLine, TaxAddDeduct, TaxChargeType, compute_invoice_schedule,
};
use countimo_manufacturing::{Bom, BomLine, BomOperation, ManufacturingEngine, ProductionPlanItem};
use countimo_rbac::AuthorizedTx;
use countimo_types::{AuthPrincipal, CountimoError, Money, PermissionAction, Quantity};
use rust_decimal::Decimal;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::postgres::{PgArguments, PgRow};
use sqlx::query::Query;
use sqlx::{PgConnection, Postgres, Row};
use std::collections::BTreeMap;

use crate::AppState;
use crate::ServerError;
use crate::auth_routes::ApiV1Principal;
use crate::lifecycle::ensure_policy;

#[derive(Debug, Clone, Deserialize)]
pub struct MapperRequest {
    pub company: String,
    pub source_name: String,
}

/// Declarative description of one source → target draft transition.
#[derive(Debug, Clone, Copy)]
pub struct MapperSpec {
    pub action: &'static str,
    pub source_slug: &'static str,
    pub source_doctype: &'static str,
    pub source_table: &'static str,
    pub source_child: &'static str,
    pub target_slug: &'static str,
    pub target_doctype: &'static str,
    pub target_table: &'static str,
    pub target_child: &'static str,
    /// Party column on the source header (customer / supplier / party_name / vendor).
    pub source_party_col: &'static str,
    /// Party column copied to the target header.
    pub target_party_col: &'static str,
    pub suffix: &'static str,
    pub description_id: &'static str,
    /// Source date columns tried in order; the first non-null wins.
    /// Empty means the target draft is dated today.
    pub date_sources: &'static [&'static str],
    /// Target column receiving the resolved date. `None` when the target has no date column.
    pub date_target: Option<&'static str>,
    pub copy_title: bool,
    /// Copy `set_warehouse` from the source header when both sides have it.
    pub copy_warehouse: bool,
    /// Source column used as the item warehouse fallback (and as the target
    /// `set_warehouse` value when `copy_warehouse` is true).
    pub warehouse_source: Option<&'static str>,
    /// Extra header columns copied by name or re-pointed (source column → target column).
    pub header_fields: &'static [HeaderFieldSpec],
    /// Child columns copied or computed; fields the target lacks are omitted.
    pub item_fields: &'static [ItemFieldSpec],
    /// Line/tax totals recomputed from the rows copied into the target.
    pub totals: TotalsSpec,
}

#[derive(Debug, Clone, Copy)]
pub struct HeaderFieldSpec {
    pub source: &'static str,
    pub target: &'static str,
}

/// Typed, declarative instruction for writing one target child column.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemValue {
    /// Copy a text/varchar source column.
    Text(&'static str),
    /// Copy a numeric source column into a NUMERIC target column.
    Decimal(&'static str),
    /// Copy a warehouse, falling back to the source header `set_warehouse`.
    Warehouse(&'static str),
    /// Compute `qty * rate` from the source row.
    QtyTimesRate,
    /// Write the source document header `name` (used for back-links such as
    /// `material_request` / `against_pick_list`).
    SourceName,
}

#[derive(Debug, Clone, Copy)]
pub struct ItemFieldSpec {
    pub source: ItemValue,
    pub target: &'static str,
}

/// Tax child table copied alongside the document items.
#[derive(Debug, Clone, Copy)]
pub struct TaxSpec {
    pub source_table: &'static str,
    pub target_table: &'static str,
    /// Tax child columns copied by name.
    pub fields: &'static [&'static str],
    /// Purchase taxes can be added or deducted (`Add`/`Deduct`).
    pub deduct_field: Option<&'static str>,
}

/// Header totals recomputed from the copied child rows.
#[derive(Debug, Clone, Copy)]
pub struct TotalsSpec {
    pub net_total_col: Option<&'static str>,
    pub total_col: Option<&'static str>,
    pub tax_total_col: Option<&'static str>,
    pub grand_total_col: Option<&'static str>,
    pub tax: Option<TaxSpec>,
}

impl TotalsSpec {
    /// Whether the target child rows carry monetary `amount` values worth summing.
    fn tracks_amounts(&self) -> bool {
        self.net_total_col.is_some()
            || self.total_col.is_some()
            || self.tax_total_col.is_some()
            || self.grand_total_col.is_some()
    }
}

const fn text(source: &'static str, target: &'static str) -> ItemFieldSpec {
    ItemFieldSpec {
        source: ItemValue::Text(source),
        target,
    }
}

const fn decimal(source: &'static str, target: &'static str) -> ItemFieldSpec {
    ItemFieldSpec {
        source: ItemValue::Decimal(source),
        target,
    }
}

const fn copied(source: &'static str) -> ItemFieldSpec {
    text(source, source)
}

const fn copied_decimal(source: &'static str) -> ItemFieldSpec {
    decimal(source, source)
}

const WAREHOUSE: ItemFieldSpec = ItemFieldSpec {
    source: ItemValue::Warehouse("warehouse"),
    target: "warehouse",
};

const AMOUNT: ItemFieldSpec = ItemFieldSpec {
    source: ItemValue::QtyTimesRate,
    target: "amount",
};

/// Fields shared by every source/target child table in the O2C/P2P flow.
const COMMON_ITEM_FIELDS: &[ItemFieldSpec] = &[
    copied("item_code"),
    copied_decimal("qty"),
    copied_decimal("rate"),
    WAREHOUSE,
    copied("stock_uom"),
    copied("uom"),
    copied_decimal("stock_qty"),
    AMOUNT,
];

/// Proforma Invoice Item only stores the commercial fields.
const PROFORMA_ITEM_FIELDS: &[ItemFieldSpec] = &[
    copied("item_code"),
    copied_decimal("qty"),
    copied("uom"),
    copied_decimal("rate"),
    AMOUNT,
];

/// Request for Quotation Item has no `rate`; the Supplier Quotation draft
/// keeps the schema default (0) until purchasing fills it in.
const RFQ_ITEM_FIELDS: &[ItemFieldSpec] = &[
    copied("item_code"),
    copied_decimal("qty"),
    WAREHOUSE,
    copied("stock_uom"),
    copied("uom"),
    copied_decimal("stock_qty"),
];

const NO_HEADER_FIELDS: &[HeaderFieldSpec] = &[];
const CUSTOMER_NAME: &[HeaderFieldSpec] = &[HeaderFieldSpec {
    source: "customer_name",
    target: "customer_name",
}];
const PO_NO: &[HeaderFieldSpec] = &[HeaderFieldSpec {
    source: "po_no",
    target: "po_no",
}];
const SOURCE_LINK: &[HeaderFieldSpec] = &[HeaderFieldSpec {
    source: "name",
    target: "sales_order",
}];
const SUPPLIER_QUOTATION_LINK: &[HeaderFieldSpec] = &[HeaderFieldSpec {
    source: "name",
    target: "ref_sq",
}];

const SALES_TAX_FIELDS: &[&str] = &[
    "charge_type",
    "account_head",
    "description",
    "rate",
    "tax_amount",
    "total",
    "cost_center",
    "project",
    "account_currency",
    "included_in_print_rate",
];

const PURCHASE_TAX_FIELDS: &[&str] = &[
    "charge_type",
    "account_head",
    "description",
    "rate",
    "tax_amount",
    "total",
    "cost_center",
    "project",
    "account_currency",
    "included_in_print_rate",
    "add_deduct_tax",
];

const SALES_TAX: TaxSpec = TaxSpec {
    source_table: "doc_sales_taxes_and_charges",
    target_table: "doc_sales_taxes_and_charges",
    fields: SALES_TAX_FIELDS,
    deduct_field: None,
};

const PURCHASE_TAX: TaxSpec = TaxSpec {
    source_table: "doc_purchase_taxes_and_charges",
    target_table: "doc_purchase_taxes_and_charges",
    fields: PURCHASE_TAX_FIELDS,
    deduct_field: Some("add_deduct_tax"),
};

const SALES_TOTALS: TotalsSpec = TotalsSpec {
    net_total_col: Some("net_total"),
    total_col: Some("total"),
    tax_total_col: Some("total_taxes_and_charges"),
    grand_total_col: Some("grand_total"),
    tax: Some(SALES_TAX),
};

const PURCHASE_TOTALS: TotalsSpec = TotalsSpec {
    net_total_col: Some("net_total"),
    total_col: Some("total"),
    tax_total_col: Some("total_taxes_and_charges"),
    grand_total_col: Some("grand_total"),
    tax: Some(PURCHASE_TAX),
};

const LINE_ONLY_TOTALS: TotalsSpec = TotalsSpec {
    net_total_col: Some("net_total"),
    total_col: Some("total"),
    tax_total_col: Some("total_taxes_and_charges"),
    grand_total_col: Some("grand_total"),
    tax: None,
};

const PROFORMA_TOTALS: TotalsSpec = TotalsSpec {
    net_total_col: None,
    total_col: None,
    tax_total_col: None,
    grand_total_col: Some("grand_total"),
    tax: None,
};

/// Pick List has no monetary totals; only its child quantities are copied.
const QUANTITY_ONLY_TOTALS: TotalsSpec = TotalsSpec {
    net_total_col: None,
    total_col: None,
    tax_total_col: None,
    grand_total_col: None,
    tax: None,
};

const MATERIAL_REQUEST_TO_PICK_LIST_HEADERS: &[HeaderFieldSpec] = &[
    HeaderFieldSpec {
        source: "name",
        target: "material_request",
    },
    HeaderFieldSpec {
        source: "set_warehouse",
        target: "parent_warehouse",
    },
];

const PICK_LIST_TO_DELIVERY_NOTE_HEADERS: &[HeaderFieldSpec] = &[HeaderFieldSpec {
    source: "parent_warehouse",
    target: "set_warehouse",
}];

/// Material Request Item → Pick List Item: qty/warehouse plus both back-links.
const MATERIAL_REQUEST_ITEM_FIELDS: &[ItemFieldSpec] = &[
    copied("item_code"),
    copied_decimal("qty"),
    copied_decimal("stock_qty"),
    WAREHOUSE,
    copied("stock_uom"),
    copied("uom"),
    ItemFieldSpec {
        source: ItemValue::SourceName,
        target: "material_request",
    },
    text("name", "material_request_item"),
];

/// Pick List Item → Delivery Note Item: copies picked quantities, warehouse and
/// serial/batch trace without inventing a selling `rate` the source lacks.
const PICK_LIST_ITEM_FIELDS: &[ItemFieldSpec] = &[
    copied("item_code"),
    copied_decimal("qty"),
    copied_decimal("stock_qty"),
    WAREHOUSE,
    copied("stock_uom"),
    copied("uom"),
    copied("serial_no"),
    copied("batch_no"),
    ItemFieldSpec {
        source: ItemValue::SourceName,
        target: "against_pick_list",
    },
    text("name", "pick_list_item"),
];

const OPPORTUNITY_ITEM_FIELDS: &[ItemFieldSpec] = &[
    text("item_code", "item_code"),
    text("item_name", "item_name"),
    copied_decimal("qty"),
    copied_decimal("rate"),
    copied_decimal("amount"),
    copied("uom"),
];

const LEAD_OPPORTUNITY_HEADERS: &[HeaderFieldSpec] = &[
    HeaderFieldSpec {
        source: "company_name",
        target: "customer_name",
    },
    HeaderFieldSpec {
        source: "email_id",
        target: "contact_email",
    },
    HeaderFieldSpec {
        source: "mobile_no",
        target: "contact_mobile",
    },
    HeaderFieldSpec {
        source: "website",
        target: "website",
    },
    HeaderFieldSpec {
        source: "industry",
        target: "industry",
    },
    HeaderFieldSpec {
        source: "territory",
        target: "territory",
    },
];

const OPPORTUNITY_TO_QUOTATION_HEADERS: &[HeaderFieldSpec] = &[
    HeaderFieldSpec {
        source: "name",
        target: "opportunity",
    },
    HeaderFieldSpec {
        source: "customer_name",
        target: "customer_name",
    },
];

const OPPORTUNITY_TO_SUPPLIER_QUOTATION_HEADERS: &[HeaderFieldSpec] = &[
    HeaderFieldSpec {
        source: "name",
        target: "opportunity",
    },
    HeaderFieldSpec {
        source: "party_name",
        target: "supplier_name",
    },
];

const ISSUE_TO_MAINTENANCE_VISIT_HEADERS: &[HeaderFieldSpec] = &[
    HeaderFieldSpec {
        source: "customer_name",
        target: "customer_name",
    },
    HeaderFieldSpec {
        source: "contact",
        target: "contact_person",
    },
    HeaderFieldSpec {
        source: "raised_by",
        target: "contact_email",
    },
    HeaderFieldSpec {
        source: "subject",
        target: "customer_feedback",
    },
];

/// Single source of truth for the O2C/P2P mapper catalog.
pub static MAPPER_SPECS: &[MapperSpec] = &[
    MapperSpec {
        action: "make_sales_order_from_quotation",
        source_slug: "quotation",
        source_doctype: "Quotation",
        source_table: "doc_quotation",
        source_child: "doc_quotation_item",
        target_slug: "sales_order",
        target_doctype: "Sales Order",
        target_table: "doc_sales_order",
        target_child: "doc_sales_order_item",
        source_party_col: "party_name",
        target_party_col: "customer",
        suffix: "SO",
        description_id: "Petakan Penawaran Penjualan menjadi draf Pesanan Penjualan (Fase 2).",
        date_sources: &["transaction_date"],
        date_target: Some("transaction_date"),
        copy_title: true,
        copy_warehouse: false,
        warehouse_source: None,
        header_fields: CUSTOMER_NAME,
        item_fields: COMMON_ITEM_FIELDS,
        totals: SALES_TOTALS,
    },
    MapperSpec {
        action: "make_proforma_invoice_from_sales_order",
        source_slug: "sales_order",
        source_doctype: "Sales Order",
        source_table: "doc_sales_order",
        source_child: "doc_sales_order_item",
        target_slug: "proforma_invoice",
        target_doctype: "Proforma Invoice",
        target_table: "doc_proforma_invoice",
        target_child: "doc_proforma_invoice_item",
        source_party_col: "customer",
        target_party_col: "customer",
        suffix: "PFI",
        description_id: "Petakan Pesanan Penjualan menjadi draf Faktur Proforma (Fase 2).",
        date_sources: &[],
        date_target: Some("proforma_date"),
        copy_title: false,
        copy_warehouse: false,
        warehouse_source: None,
        header_fields: SOURCE_LINK,
        item_fields: PROFORMA_ITEM_FIELDS,
        totals: PROFORMA_TOTALS,
    },
    MapperSpec {
        action: "make_delivery_note_from_sales_order",
        source_slug: "sales_order",
        source_doctype: "Sales Order",
        source_table: "doc_sales_order",
        source_child: "doc_sales_order_item",
        target_slug: "delivery_note",
        target_doctype: "Delivery Note",
        target_table: "doc_delivery_note",
        target_child: "doc_delivery_note_item",
        source_party_col: "customer",
        target_party_col: "customer",
        suffix: "DN",
        description_id: "Petakan Pesanan Penjualan menjadi draf Surat Jalan (Fase 2).",
        date_sources: &["delivery_date"],
        date_target: Some("posting_date"),
        copy_title: true,
        copy_warehouse: true,
        warehouse_source: Some("set_warehouse"),
        header_fields: PO_NO,
        item_fields: COMMON_ITEM_FIELDS,
        totals: SALES_TOTALS,
    },
    MapperSpec {
        action: "make_sales_invoice_from_delivery_note",
        source_slug: "delivery_note",
        source_doctype: "Delivery Note",
        source_table: "doc_delivery_note",
        source_child: "doc_delivery_note_item",
        target_slug: "sales_invoice",
        target_doctype: "Sales Invoice",
        target_table: "doc_sales_invoice",
        target_child: "doc_sales_invoice_item",
        source_party_col: "customer",
        target_party_col: "customer",
        suffix: "SI",
        description_id: "Petakan Surat Jalan menjadi draf Faktur Penjualan (Fase 2).",
        date_sources: &["posting_date"],
        date_target: Some("posting_date"),
        copy_title: true,
        copy_warehouse: true,
        warehouse_source: Some("set_warehouse"),
        header_fields: PO_NO,
        item_fields: COMMON_ITEM_FIELDS,
        totals: SALES_TOTALS,
    },
    MapperSpec {
        action: "make_sales_invoice_from_sales_order",
        source_slug: "sales_order",
        source_doctype: "Sales Order",
        source_table: "doc_sales_order",
        source_child: "doc_sales_order_item",
        target_slug: "sales_invoice",
        target_doctype: "Sales Invoice",
        target_table: "doc_sales_invoice",
        target_child: "doc_sales_invoice_item",
        source_party_col: "customer",
        target_party_col: "customer",
        suffix: "SI",
        description_id: "Petakan Pesanan Penjualan menjadi draf Faktur Penjualan (Fase 2).",
        date_sources: &[],
        date_target: Some("posting_date"),
        copy_title: true,
        copy_warehouse: true,
        warehouse_source: Some("set_warehouse"),
        header_fields: PO_NO,
        item_fields: COMMON_ITEM_FIELDS,
        totals: SALES_TOTALS,
    },
    MapperSpec {
        action: "make_supplier_quotation_from_request_for_quotation",
        source_slug: "request_for_quotation",
        source_doctype: "Request for Quotation",
        source_table: "doc_request_for_quotation",
        source_child: "doc_request_for_quotation_item",
        target_slug: "supplier_quotation",
        target_doctype: "Supplier Quotation",
        target_table: "doc_supplier_quotation",
        target_child: "doc_supplier_quotation_item",
        source_party_col: "vendor",
        target_party_col: "supplier",
        suffix: "SQ",
        description_id: "Petakan Permintaan Penawaran menjadi draf Penawaran Pemasok (Fase 2).",
        date_sources: &["transaction_date"],
        date_target: Some("transaction_date"),
        copy_title: true,
        copy_warehouse: false,
        warehouse_source: None,
        header_fields: NO_HEADER_FIELDS,
        item_fields: RFQ_ITEM_FIELDS,
        totals: LINE_ONLY_TOTALS,
    },
    MapperSpec {
        action: "make_purchase_order_from_supplier_quotation",
        source_slug: "supplier_quotation",
        source_doctype: "Supplier Quotation",
        source_table: "doc_supplier_quotation",
        source_child: "doc_supplier_quotation_item",
        target_slug: "purchase_order",
        target_doctype: "Purchase Order",
        target_table: "doc_purchase_order",
        target_child: "doc_purchase_order_item",
        source_party_col: "supplier",
        target_party_col: "supplier",
        suffix: "PO",
        description_id: "Petakan Penawaran Pemasok menjadi draf Pesanan Pembelian (Fase 2).",
        date_sources: &["transaction_date"],
        date_target: Some("transaction_date"),
        copy_title: true,
        copy_warehouse: false,
        warehouse_source: None,
        header_fields: SUPPLIER_QUOTATION_LINK,
        item_fields: COMMON_ITEM_FIELDS,
        totals: PURCHASE_TOTALS,
    },
    MapperSpec {
        action: "make_purchase_receipt_from_purchase_order",
        source_slug: "purchase_order",
        source_doctype: "Purchase Order",
        source_table: "doc_purchase_order",
        source_child: "doc_purchase_order_item",
        target_slug: "purchase_receipt",
        target_doctype: "Purchase Receipt",
        target_table: "doc_purchase_receipt",
        target_child: "doc_purchase_receipt_item",
        source_party_col: "supplier",
        target_party_col: "supplier",
        suffix: "PR",
        description_id: "Petakan Pesanan Pembelian menjadi draf Penerimaan Barang (Fase 2).",
        date_sources: &[],
        date_target: Some("posting_date"),
        copy_title: true,
        copy_warehouse: true,
        warehouse_source: Some("set_warehouse"),
        header_fields: NO_HEADER_FIELDS,
        item_fields: COMMON_ITEM_FIELDS,
        totals: PURCHASE_TOTALS,
    },
    MapperSpec {
        action: "make_purchase_invoice_from_purchase_receipt",
        source_slug: "purchase_receipt",
        source_doctype: "Purchase Receipt",
        source_table: "doc_purchase_receipt",
        source_child: "doc_purchase_receipt_item",
        target_slug: "purchase_invoice",
        target_doctype: "Purchase Invoice",
        target_table: "doc_purchase_invoice",
        target_child: "doc_purchase_invoice_item",
        source_party_col: "supplier",
        target_party_col: "supplier",
        suffix: "PI",
        description_id: "Petakan Penerimaan Barang menjadi draf Faktur Pembelian (Fase 2).",
        date_sources: &["posting_date"],
        date_target: Some("posting_date"),
        copy_title: true,
        copy_warehouse: true,
        warehouse_source: Some("set_warehouse"),
        header_fields: NO_HEADER_FIELDS,
        item_fields: COMMON_ITEM_FIELDS,
        totals: PURCHASE_TOTALS,
    },
    MapperSpec {
        action: "make_purchase_invoice_from_purchase_order",
        source_slug: "purchase_order",
        source_doctype: "Purchase Order",
        source_table: "doc_purchase_order",
        source_child: "doc_purchase_order_item",
        target_slug: "purchase_invoice",
        target_doctype: "Purchase Invoice",
        target_table: "doc_purchase_invoice",
        target_child: "doc_purchase_invoice_item",
        source_party_col: "supplier",
        target_party_col: "supplier",
        suffix: "PI",
        description_id: "Petakan Pesanan Pembelian menjadi draf Faktur Pembelian (Fase 2).",
        date_sources: &[],
        date_target: Some("posting_date"),
        copy_title: true,
        copy_warehouse: true,
        warehouse_source: Some("set_warehouse"),
        header_fields: NO_HEADER_FIELDS,
        item_fields: COMMON_ITEM_FIELDS,
        totals: PURCHASE_TOTALS,
    },
    MapperSpec {
        action: "make_pick_list_from_material_request",
        source_slug: "material_request",
        source_doctype: "Material Request",
        source_table: "doc_material_request",
        source_child: "doc_material_request_item",
        target_slug: "pick_list",
        target_doctype: "Pick List",
        target_table: "doc_pick_list",
        target_child: "doc_pick_list_item",
        source_party_col: "customer",
        target_party_col: "customer",
        suffix: "PL",
        description_id: "Petakan Permintaan Barang menjadi draf Daftar Ambil dengan tautan baris sumber (Fase 2).",
        date_sources: &[],
        date_target: None,
        copy_title: false,
        copy_warehouse: false,
        warehouse_source: Some("set_warehouse"),
        header_fields: MATERIAL_REQUEST_TO_PICK_LIST_HEADERS,
        item_fields: MATERIAL_REQUEST_ITEM_FIELDS,
        totals: QUANTITY_ONLY_TOTALS,
    },
    MapperSpec {
        action: "make_delivery_note_from_pick_list",
        source_slug: "pick_list",
        source_doctype: "Pick List",
        source_table: "doc_pick_list",
        source_child: "doc_pick_list_item",
        target_slug: "delivery_note",
        target_doctype: "Delivery Note",
        target_table: "doc_delivery_note",
        target_child: "doc_delivery_note_item",
        source_party_col: "customer",
        target_party_col: "customer",
        suffix: "DN",
        description_id: "Petakan Daftar Ambil menjadi draf Surat Jalan dengan tautan baris Pick List (Fase 2).",
        date_sources: &[],
        date_target: Some("posting_date"),
        copy_title: true,
        copy_warehouse: false,
        warehouse_source: Some("parent_warehouse"),
        header_fields: PICK_LIST_TO_DELIVERY_NOTE_HEADERS,
        item_fields: PICK_LIST_ITEM_FIELDS,
        totals: SALES_TOTALS,
    },
    MapperSpec {
        action: "make_opportunity_from_lead",
        source_slug: "lead",
        source_doctype: "Lead",
        source_table: "doc_lead",
        source_child: "doc_opportunity_item",
        target_slug: "opportunity",
        target_doctype: "Opportunity",
        target_table: "doc_opportunity",
        target_child: "doc_opportunity_item",
        source_party_col: "lead_name",
        target_party_col: "party_name",
        suffix: "OPP",
        description_id: "Petakan Lead menjadi draf Peluang Penjualan (Fase 3).",
        date_sources: &[],
        date_target: Some("transaction_date"),
        copy_title: true,
        copy_warehouse: false,
        warehouse_source: None,
        header_fields: LEAD_OPPORTUNITY_HEADERS,
        item_fields: &[],
        totals: QUANTITY_ONLY_TOTALS,
    },
    MapperSpec {
        action: "make_quotation_from_opportunity",
        source_slug: "opportunity",
        source_doctype: "Opportunity",
        source_table: "doc_opportunity",
        source_child: "doc_opportunity_item",
        target_slug: "quotation",
        target_doctype: "Quotation",
        target_table: "doc_quotation",
        target_child: "doc_quotation_item",
        source_party_col: "party_name",
        target_party_col: "party_name",
        suffix: "QTN",
        description_id: "Petakan Peluang Penjualan menjadi draf Penawaran Penjualan (Fase 3).",
        date_sources: &["transaction_date"],
        date_target: Some("transaction_date"),
        copy_title: true,
        copy_warehouse: false,
        warehouse_source: None,
        header_fields: OPPORTUNITY_TO_QUOTATION_HEADERS,
        item_fields: OPPORTUNITY_ITEM_FIELDS,
        totals: SALES_TOTALS,
    },
    MapperSpec {
        action: "make_supplier_quotation_from_opportunity",
        source_slug: "opportunity",
        source_doctype: "Opportunity",
        source_table: "doc_opportunity",
        source_child: "doc_opportunity_item",
        target_slug: "supplier_quotation",
        target_doctype: "Supplier Quotation",
        target_table: "doc_supplier_quotation",
        target_child: "doc_supplier_quotation_item",
        source_party_col: "party_name",
        target_party_col: "supplier",
        suffix: "SQ",
        description_id: "Petakan Peluang Penjualan menjadi draf Penawaran Pemasok (Fase 3).",
        date_sources: &["transaction_date"],
        date_target: Some("transaction_date"),
        copy_title: true,
        copy_warehouse: false,
        warehouse_source: None,
        header_fields: OPPORTUNITY_TO_SUPPLIER_QUOTATION_HEADERS,
        item_fields: OPPORTUNITY_ITEM_FIELDS,
        totals: PURCHASE_TOTALS,
    },
    MapperSpec {
        action: "make_maintenance_visit_from_issue",
        source_slug: "issue",
        source_doctype: "Issue",
        source_table: "doc_issue",
        source_child: "doc_maintenance_visit_purpose",
        target_slug: "maintenance_visit",
        target_doctype: "Maintenance Visit",
        target_table: "doc_maintenance_visit",
        target_child: "doc_maintenance_visit_purpose",
        source_party_col: "customer",
        target_party_col: "customer",
        suffix: "MVS",
        description_id: "Petakan Keluhan Pelanggan menjadi draf Kunjungan Pemeliharaan (Fase 3).",
        date_sources: &["opening_date"],
        date_target: Some("mntc_date"),
        copy_title: false,
        copy_warehouse: false,
        warehouse_source: None,
        header_fields: ISSUE_TO_MAINTENANCE_VISIT_HEADERS,
        item_fields: &[],
        totals: QUANTITY_ONLY_TOTALS,
    },
];

/// Resolves an action name to its declarative spec.
pub fn spec_for(action: &str) -> Option<&'static MapperSpec> {
    MAPPER_SPECS.iter().find(|spec| spec.action == action)
}

pub fn router() -> axum::Router<AppState> {
    axum::Router::new().route("/api/v1/mappers/{action}", post(run_mapper))
}

async fn run_mapper(
    State(state): State<AppState>,
    Path(action): Path<String>,
    ApiV1Principal(principal): ApiV1Principal,
    Json(body): Json<MapperRequest>,
) -> Result<Json<Value>, ServerError> {
    Ok(Json(
        map_document(&state, &principal, &action, &body).await?,
    ))
}

/// Creates a draft target document by copying source header + items and
/// recomputing line/tax totals from the copied rows.
pub async fn map_document(
    state: &AppState,
    principal: &AuthPrincipal,
    action: &str,
    body: &MapperRequest,
) -> Result<Value, ServerError> {
    if let Some(result) =
        crate::subcontracting_lifecycle_routes::try_map_document(state, principal, action, body)
            .await?
    {
        return Ok(result);
    }
    let spec = spec_for(action)
        .ok_or_else(|| ServerError::Validation(format!("mapper '{action}' tidak dikenal")))?;
    if !principal.tier.is_admin_server()
        && !principal
            .allowed_companies
            .iter()
            .any(|company| company == &body.company)
    {
        return Err(ServerError::Forbidden(format!(
            "principal tidak berwenang pada company '{}'",
            body.company
        )));
    }
    ensure_policy(state, principal, spec.source_slug, PermissionAction::Read).await?;
    ensure_policy(state, principal, spec.target_slug, PermissionAction::Write).await?;

    let new_name = format!(
        "{}-{}-{}",
        body.source_name,
        spec.suffix,
        Utc::now().timestamp_millis()
    );

    let mut tx = AuthorizedTx::begin(&state.pool, principal).await?;
    let header = read_source_header(&mut tx, spec, body).await?;
    ensure_no_discounts(&mut tx, spec, &body.source_name).await?;
    insert_target_header(&mut tx, spec, &new_name, &body.company, &header).await?;
    apply_spec_defaults(&mut tx, spec, &new_name).await?;
    let items = copy_target_items(
        &mut tx,
        spec,
        &body.source_name,
        &new_name,
        header.set_warehouse.as_deref(),
    )
    .await?;
    let (print_total, net_total, tax_total, grand_total) =
        compute_and_copy_target_taxes(&mut tx, spec, &body.source_name, &new_name).await?;
    update_target_totals(
        &mut tx,
        spec,
        &new_name,
        print_total,
        net_total,
        tax_total,
        grand_total,
    )
    .await?;
    tx.commit().await?;

    Ok(json!({
        "action": action,
        "source": body.source_name,
        "target_doctype": spec.target_slug,
        "target_name": new_name,
        "items": items,
        "net_total": net_total.to_string(),
        "total_taxes_and_charges": tax_total.to_string(),
        "grand_total": grand_total.to_string(),
    }))
}

/// Creates one draft Work Order per Production Plan item.
///
/// Idempotency key: `(production_plan, production_plan_item)` on
/// `doc_work_order`. Re-running skips items that already have a Work Order, so
/// the same plan never produces duplicates.
///
/// Single-writer assumption: this action is the only writer of those two
/// columns. The spec/codegen surface only supports single-field unique indexes,
/// so the composite key cannot be a DB constraint; it is enforced by the
/// `FOR UPDATE` lock on the Production Plan row plus the existence check in the
/// same transaction. Generic document create must not populate these columns.
pub async fn make_work_orders_from_production_plan(
    state: &AppState,
    principal: &AuthPrincipal,
    body: &MapperRequest,
) -> Result<Value, ServerError> {
    if !principal.tier.is_admin_server()
        && !principal
            .allowed_companies
            .iter()
            .any(|company| company == &body.company)
    {
        return Err(ServerError::Forbidden(format!(
            "principal tidak berwenang pada company '{}'",
            body.company
        )));
    }
    ensure_policy(state, principal, "production_plan", PermissionAction::Read).await?;
    ensure_policy(state, principal, "work_order", PermissionAction::Write).await?;

    let mut tx = AuthorizedTx::begin(&state.pool, principal).await?;
    let plan = sqlx::query(
        "SELECT name, for_warehouse, docstatus FROM doc_production_plan \
         WHERE name = $1 AND company = $2 FOR UPDATE",
    )
    .bind(&body.source_name)
    .bind(&body.company)
    .fetch_optional(&mut **tx.tx_mut())
    .await?
    .ok_or_else(|| ServerError::NotFound(format!("Production Plan '{}'", body.source_name)))?;
    // Only an approved plan may generate Work Orders.
    match plan.try_get::<i16, _>("docstatus")? {
        1 => {}
        0 => {
            return Err(ServerError::Validation(format!(
                "Production Plan '{}' masih draft; submit rencana produksi terlebih dahulu",
                body.source_name
            )));
        }
        2 => {
            return Err(ServerError::Validation(format!(
                "Production Plan '{}' sudah dibatalkan dan tidak bisa diproses",
                body.source_name
            )));
        }
        other => {
            return Err(ServerError::Validation(format!(
                "status Production Plan '{}' tidak dikenal ({other})",
                body.source_name
            )));
        }
    }
    let plan_warehouse: Option<String> = plan.try_get("for_warehouse")?;

    let rows = sqlx::query(
        "SELECT name, item_code, bom_no, planned_qty, process_loss_percentage, warehouse \
         FROM doc_production_plan_item WHERE parent = $1 ORDER BY idx, name",
    )
    .bind(&body.source_name)
    .fetch_all(&mut **tx.tx_mut())
    .await?;
    if rows.is_empty() {
        return Err(ServerError::Validation(format!(
            "Production Plan '{}' tidak memiliki item",
            body.source_name
        )));
    }

    let mut items = Vec::with_capacity(rows.len());
    for row in &rows {
        let item_code: Option<String> = row.try_get("item_code")?;
        let bom_no: Option<String> = row.try_get("bom_no")?;
        let (Some(item_code), Some(bom_no)) = (item_code, bom_no) else {
            return Err(ServerError::Validation(
                "setiap baris Production Plan wajib memiliki item_code dan bom_no".to_owned(),
            ));
        };
        items.push(ProductionPlanItem {
            source_row: row.try_get("name")?,
            item_code,
            bom_no,
            planned_qty: Quantity::new(row.try_get("planned_qty")?),
        });
    }

    let boms = load_bom_graph(
        tx.tx_mut(),
        &body.company,
        items.iter().map(|item| item.bom_no.clone()),
    )
    .await?;
    let planned = ManufacturingEngine
        .plan_production_plan(&body.source_name, &items, &boms)
        .map_err(|err| ServerError::from(CountimoError::from(err)))?;

    let work_order_spec = state
        .registry
        .get("work_order")
        .ok_or_else(|| ServerError::NotFound("DocType 'work_order'".to_owned()))?;

    let mut created = 0usize;
    let mut skipped = 0usize;
    let mut names = Vec::new();
    for (index, work_order) in planned.iter().enumerate() {
        let existing = crate::crud::lock_work_order_production_plan_item(
            tx.tx_mut(),
            &body.company,
            Some(&work_order.production_plan),
            Some(&work_order.production_plan_item),
            None,
        )
        .await?;
        if existing.is_some() {
            skipped += 1;
            continue;
        }

        let mut payload = serde_json::Map::new();
        payload.insert("naming_series".to_owned(), json!("MFG-WO-.YYYY.-"));
        let name =
            crate::autoname::generate_doc_name(tx.tx_mut(), work_order_spec, &payload).await?;
        let bom = boms.get(&work_order.bom_no);
        let warehouse: Option<String> = rows[index].try_get("warehouse")?;
        let warehouse = warehouse.or_else(|| plan_warehouse.clone());

        sqlx::query(
            "INSERT INTO doc_work_order \
                (name, company, naming_series, production_item, bom_no, qty, status, docstatus, \
                 production_plan, production_plan_item, fg_warehouse) \
             VALUES ($1, $2, 'MFG-WO-.YYYY.-', $3, $4, $5, 'Draft', 0, $6, $7, $8)",
        )
        .bind(&name)
        .bind(&body.company)
        .bind(&work_order.item_code)
        .bind(&work_order.bom_no)
        .bind(work_order.qty.as_decimal())
        .bind(&work_order.production_plan)
        .bind(&work_order.production_plan_item)
        .bind(&warehouse)
        .execute(&mut **tx.tx_mut())
        .await?;

        for (line_index, line) in work_order
            .materials
            .iter()
            .filter(|line| !line.is_scrap_item)
            .enumerate()
        {
            let amount = line
                .qty
                .as_decimal()
                .checked_mul(line.rate.as_decimal())
                .ok_or_else(|| {
                    ServerError::Validation("overflow nilai material Work Order".to_owned())
                })?;
            // The BOM line's warehouse wins; the plan/item warehouse is only
            // the fallback when the BOM does not specify one.
            let source_warehouse = line.source_warehouse.as_deref().or(warehouse.as_deref());
            sqlx::query(
                "INSERT INTO doc_work_order_item \
                    (name, parent, parenttype, parentfield, idx, item_code, required_qty, rate, \
                     amount, source_warehouse, include_item_in_manufacturing) \
                 VALUES ($1, $2, 'Work Order', 'required_items', $3, $4, $5, $6, $7, $8, $9)",
            )
            .bind(format!("{name}-REQ-{}", line_index + 1))
            .bind(&name)
            .bind(line_index as i32 + 1)
            .bind(&line.item_code)
            .bind(line.qty.as_decimal())
            .bind(line.rate.as_decimal())
            .bind(amount)
            .bind(source_warehouse)
            .bind(line.include_item_in_manufacturing)
            .execute(&mut **tx.tx_mut())
            .await?;
        }

        if let Some(bom) = bom {
            for (op_index, operation) in bom.operations.iter().enumerate() {
                // Mirror the engine: routing hour rate wins, otherwise the
                // workstation rate (hour rate + operating components).
                let hour_rate = match operation.hour_rate {
                    Some(rate) => rate.as_decimal(),
                    None => effective_workstation_rate(&mut tx, &operation.workstation).await?,
                };
                let planned_cost = (operation.time_in_mins / Decimal::from(60))
                    .checked_mul(hour_rate)
                    .unwrap_or(Decimal::ZERO);
                sqlx::query(
                    "INSERT INTO doc_work_order_operation \
                        (name, parent, parenttype, parentfield, idx, operation, workstation, \
                         status, time_in_mins, hour_rate, planned_operating_cost) \
                     VALUES ($1, $2, 'Work Order', 'operations', $3, $4, $5, 'Pending', $6, $7, $8)",
                )
                .bind(format!("{name}-OP-{}", op_index + 1))
                .bind(&name)
                .bind(op_index as i32 + 1)
                .bind(&operation.operation)
                .bind(&operation.workstation)
                .bind(operation.time_in_mins)
                .bind(hour_rate)
                .bind(planned_cost)
                .execute(&mut **tx.tx_mut())
                .await?;
            }
        }
        created += 1;
        names.push(name);
    }
    tx.commit().await?;

    Ok(json!({
        "action": "make_work_orders_from_production_plan",
        "source": body.source_name,
        "created": created,
        "skipped": skipped,
        "work_orders": names,
    }))
}

/// Effective hourly rate of a workstation: base hour rate plus its operating
/// components, mirroring [`Workstation::hourly_rate`] + `overhead_rate`.
async fn effective_workstation_rate(
    tx: &mut AuthorizedTx<'_>,
    workstation: &str,
) -> Result<Decimal, ServerError> {
    if workstation.trim().is_empty() {
        return Ok(Decimal::ZERO);
    }
    let rate: Option<Decimal> = sqlx::query_scalar(
        "SELECT COALESCE(w.hour_rate, 0) + COALESCE((SELECT SUM(c.operating_cost) \
                FROM doc_workstation_cost c WHERE c.parent = w.name), 0) \
         FROM doc_workstation w WHERE w.name = $1",
    )
    .bind(workstation)
    .fetch_optional(&mut **tx.tx_mut())
    .await?;
    Ok(rate.unwrap_or_default())
}

/// Loads every BOM reachable from `roots`, resolving sub-assemblies by item.
pub(crate) async fn load_bom_graph(
    conn: &mut PgConnection,
    company: &str,
    roots: impl IntoIterator<Item = String>,
) -> Result<BTreeMap<String, Bom>, ServerError> {
    let mut pending: Vec<String> = roots.into_iter().collect();
    let mut boms = BTreeMap::new();
    while let Some(bom_no) = pending.pop() {
        if boms.contains_key(&bom_no) {
            continue;
        }
        let Some(header) = sqlx::query(
            "SELECT name, item, quantity, process_loss_percentage, is_active \
             FROM doc_bom WHERE name = $1 AND company = $2",
        )
        .bind(&bom_no)
        .bind(company)
        .fetch_optional(&mut *conn)
        .await?
        else {
            // The engine reports the missing BOM with its domain error.
            continue;
        };
        let item_code: Option<String> = header.try_get("item")?;
        let item_code = item_code.unwrap_or_default();

        let line_rows = sqlx::query(
            "SELECT item_code, qty, rate, source_warehouse, include_item_in_manufacturing \
             FROM doc_bom_item WHERE parent = $1 ORDER BY idx, name",
        )
        .bind(&bom_no)
        .fetch_all(&mut *conn)
        .await?;
        let mut lines = Vec::with_capacity(line_rows.len());
        for row in &line_rows {
            let item: Option<String> = row.try_get("item_code")?;
            let item = item.unwrap_or_default();
            lines.push(BomLine {
                detail_no: None,
                item_code: item.clone(),
                qty: Quantity::new(row.try_get("qty")?),
                rate: Money::new(row.try_get("rate")?),
                is_scrap_item: false,
                secondary_item_type: None,
                source_warehouse: row.try_get("source_warehouse")?,
                include_item_in_manufacturing: row
                    .try_get::<Option<bool>, _>("include_item_in_manufacturing")?
                    .unwrap_or(false),
            });
            if !item.trim().is_empty() {
                let child: Option<String> = sqlx::query_scalar(
                    "SELECT name FROM doc_bom \
                     WHERE item = $1 AND company = $2 AND is_active = TRUE \
                     ORDER BY is_default DESC, name LIMIT 1",
                )
                .bind(&item)
                .bind(company)
                .fetch_optional(&mut *conn)
                .await?;
                if let Some(child) = child {
                    pending.push(child);
                }
            }
        }

        let operation_rows = sqlx::query(
            "SELECT operation, workstation, time_in_mins, hour_rate FROM doc_bom_operation \
             WHERE parent = $1 ORDER BY idx, name",
        )
        .bind(&bom_no)
        .fetch_all(&mut *conn)
        .await?;
        let operations = operation_rows
            .iter()
            .map(|row| {
                // NULL means unset (fall back to workstation); an explicit 0 is a
                // legitimately free operation and must not fall back.
                let hour_rate: Option<Decimal> = row.try_get("hour_rate")?;
                Ok(BomOperation {
                    detail_no: None,
                    operation: row
                        .try_get::<Option<String>, _>("operation")?
                        .unwrap_or_default(),
                    workstation: row
                        .try_get::<Option<String>, _>("workstation")?
                        .unwrap_or_default(),
                    time_in_mins: row.try_get("time_in_mins")?,
                    hour_rate: hour_rate.map(Money::new),
                })
            })
            .collect::<Result<Vec<_>, ServerError>>()?;

        boms.insert(
            bom_no,
            Bom {
                name: header.try_get("name")?,
                item_code,
                qty: Quantity::new(header.try_get("quantity")?),
                lines,
                operations,
                process_loss_percentage: header.try_get("process_loss_percentage")?,
                is_active: header.try_get("is_active")?,
            },
        );
    }
    Ok(boms)
}

struct SourceHeader {
    party: Option<String>,
    set_warehouse: Option<String>,
    posting_date: NaiveDate,
    extras: Vec<Option<String>>,
}

fn discount_error() -> ServerError {
    ServerError::Validation("mapper belum mendukung dokumen sumber berdiskon".to_owned())
}

/// Rejects a source document that carries a header or line discount.
///
/// The mapper copies item `qty * rate` as gross amount and copies tax rows
/// verbatim, so a discounted source would produce an inflated net total and a
/// stale tax basis. There is no reusable tax/totals engine yet, so the honest
/// behavior is an explicit rejection instead of a silently wrong draft.
async fn ensure_no_discounts(
    tx: &mut AuthorizedTx<'_>,
    spec: &MapperSpec,
    source_name: &str,
) -> Result<(), ServerError> {
    for (table, key) in [(spec.source_table, "name"), (spec.source_child, "parent")] {
        let columns: Vec<String> = sqlx::query_scalar(
            "SELECT column_name FROM information_schema.columns \
             WHERE table_schema = 'public' AND table_name = $1 \
               AND column_name LIKE '%discount%' \
               AND data_type IN ('numeric', 'double precision', 'real', 'integer', 'bigint', 'smallint')",
        )
        .bind(table)
        .fetch_all(&mut **tx.tx_mut())
        .await?;
        if columns.is_empty() {
            continue;
        }
        let condition = columns
            .iter()
            .map(|column| format!("COALESCE(\"{column}\", 0) <> 0"))
            .collect::<Vec<_>>()
            .join(" OR ");
        let has_discount: bool = sqlx::query_scalar(&format!(
            "SELECT EXISTS(SELECT 1 FROM \"{table}\" WHERE \"{key}\" = $1 AND ({condition}))"
        ))
        .bind(source_name)
        .fetch_one(&mut **tx.tx_mut())
        .await?;
        if has_discount {
            return Err(discount_error());
        }
    }
    Ok(())
}

async fn read_source_header(
    tx: &mut AuthorizedTx<'_>,
    spec: &MapperSpec,
    body: &MapperRequest,
) -> Result<SourceHeader, ServerError> {
    let mut select = vec![format!("\"{}\" AS party", spec.source_party_col)];
    if let Some(source) = spec.warehouse_source {
        select.push(format!("\"{source}\" AS set_warehouse"));
    }
    for (index, source) in spec.date_sources.iter().enumerate() {
        select.push(format!("\"{source}\" AS date_{index}"));
    }
    for (index, field) in spec.header_fields.iter().enumerate() {
        select.push(format!("\"{}\" AS extra_{index}", field.source));
    }
    select.push("\"docstatus\" AS source_docstatus".to_owned());
    let sql = format!(
        "SELECT {} FROM \"{}\" WHERE name = $1 AND company = $2",
        select.join(", "),
        spec.source_table
    );
    let header = sqlx::query(&sql)
        .bind(&body.source_name)
        .bind(&body.company)
        .fetch_optional(&mut **tx.tx_mut())
        .await?
        .ok_or_else(|| ServerError::NotFound(format!("sumber '{}'", body.source_name)))?;

    // Mapping is a business transition: a draft source has not been approved
    // yet and a cancelled source is void. Only submitted documents may become
    // a new target document.
    let document_source = matches!(spec.source_slug, "lead" | "opportunity" | "issue");
    match header.try_get::<i16, _>("source_docstatus")? {
        1 => {}
        0 if document_source => {}
        0 => {
            return Err(ServerError::Validation(format!(
                "sumber '{}' masih draft; submit dokumen sumber terlebih dahulu",
                body.source_name
            )));
        }
        2 => {
            return Err(ServerError::Validation(format!(
                "sumber '{}' sudah dibatalkan dan tidak bisa dipetakan",
                body.source_name
            )));
        }
        other => {
            return Err(ServerError::Validation(format!(
                "status dokumen sumber '{}' tidak dikenal ({other})",
                body.source_name
            )));
        }
    }

    let party: Option<String> = header.try_get("party")?;
    let set_warehouse: Option<String> = if spec.warehouse_source.is_some() {
        header.try_get("set_warehouse")?
    } else {
        None
    };
    let mut posting_date = Utc::now().date_naive();
    for index in 0..spec.date_sources.len() {
        let alias = format!("date_{index}");
        if let Some(candidate) = header.try_get::<Option<NaiveDate>, _>(alias.as_str())? {
            posting_date = candidate;
            break;
        }
    }
    let mut extras = Vec::with_capacity(spec.header_fields.len());
    for index in 0..spec.header_fields.len() {
        let alias = format!("extra_{index}");
        extras.push(header.try_get::<Option<String>, _>(alias.as_str())?);
    }
    Ok(SourceHeader {
        party,
        set_warehouse,
        posting_date,
        extras,
    })
}

async fn insert_target_header(
    tx: &mut AuthorizedTx<'_>,
    spec: &MapperSpec,
    new_name: &str,
    company: &str,
    header: &SourceHeader,
) -> Result<(), ServerError> {
    let mut columns = vec![
        "name".to_owned(),
        "company".to_owned(),
        spec.target_party_col.to_owned(),
    ];
    let mut placeholders = vec!["$1".to_owned(), "$2".to_owned(), "$3".to_owned()];
    let mut next_bind = 4;
    if let Some(date_target) = spec.date_target {
        columns.push(date_target.to_owned());
        placeholders.push(format!("${next_bind}"));
        next_bind += 1;
    }
    columns.push("docstatus".to_owned());
    placeholders.push("0".to_owned());
    columns.push("status".to_owned());
    let initial_status = if spec.target_slug == "opportunity" {
        "'Open'"
    } else {
        "'Draft'"
    };
    placeholders.push(initial_status.to_owned());
    if spec.copy_title {
        // `title` is seeded from the document name ($1), so it adds no bind.
        columns.push("title".to_owned());
        placeholders.push("$1".to_owned());
    }
    if spec.copy_warehouse {
        columns.push("set_warehouse".to_owned());
        placeholders.push(format!("${next_bind}"));
        next_bind += 1;
    }
    for field in spec.header_fields {
        columns.push(field.target.to_owned());
        placeholders.push(format!("${next_bind}"));
        next_bind += 1;
    }
    let sql = format!(
        "INSERT INTO \"{}\" ({}) VALUES ({})",
        spec.target_table,
        columns.join(", "),
        placeholders.join(", ")
    );
    let mut query = sqlx::query(&sql)
        .bind(new_name)
        .bind(company)
        .bind(&header.party);
    if spec.date_target.is_some() {
        query = query.bind(header.posting_date);
    }
    if spec.copy_warehouse {
        query = query.bind(&header.set_warehouse);
    }
    for value in &header.extras {
        query = query.bind(value);
    }
    query.execute(&mut **tx.tx_mut()).await?;
    Ok(())
}

async fn apply_spec_defaults(
    tx: &mut AuthorizedTx<'_>,
    spec: &MapperSpec,
    new_name: &str,
) -> Result<(), ServerError> {
    let sql = match spec.target_slug {
        "opportunity" => {
            "UPDATE doc_opportunity SET \
                naming_series = COALESCE(NULLIF(naming_series, ''), 'CRM-OPP-.YYYY.-'), \
                opportunity_from = COALESCE(NULLIF(opportunity_from, ''), 'Lead'), \
                status = 'Open', \
                sales_stage = COALESCE(NULLIF(sales_stage, ''), 'Prospecting'), \
                transaction_date = COALESCE(transaction_date, CURRENT_DATE), \
                modified = NOW() \
             WHERE name = $1"
        }
        "quotation" => {
            "UPDATE doc_quotation SET \
                naming_series = COALESCE(NULLIF(naming_series, ''), 'SAL-QTN-.YYYY.-'), \
                quotation_to = COALESCE(NULLIF(quotation_to, ''), 'Customer'), \
                currency = COALESCE(NULLIF(currency, ''), 'IDR'), \
                conversion_rate = COALESCE(NULLIF(conversion_rate, 0), 1), \
                selling_price_list = COALESCE(NULLIF(selling_price_list, ''), 'Standard Selling'), \
                plc_conversion_rate = COALESCE(NULLIF(plc_conversion_rate, 0), 1), \
                status = 'Draft', \
                transaction_date = COALESCE(transaction_date, CURRENT_DATE), \
                modified = NOW() \
             WHERE name = $1"
        }
        "supplier_quotation" => {
            "UPDATE doc_supplier_quotation SET \
                naming_series = COALESCE(NULLIF(naming_series, ''), 'PUR-SQTN-.YYYY.-'), \
                currency = COALESCE(NULLIF(currency, ''), 'IDR'), \
                conversion_rate = COALESCE(NULLIF(conversion_rate, 0), 1), \
                status = 'Draft', \
                transaction_date = COALESCE(transaction_date, CURRENT_DATE), \
                modified = NOW() \
             WHERE name = $1"
        }
        "maintenance_visit" => {
            "UPDATE doc_maintenance_visit SET \
                naming_series = COALESCE(NULLIF(naming_series, ''), 'MAT-MVS-.YYYY.-'), \
                completion_status = COALESCE(NULLIF(completion_status, ''), 'Partially Completed'), \
                maintenance_type = COALESCE(NULLIF(maintenance_type, ''), 'Unscheduled'), \
                status = 'Draft', \
                mntc_date = COALESCE(mntc_date, CURRENT_DATE), \
                modified = NOW() \
             WHERE name = $1"
        }
        _ => return Ok(()),
    };
    sqlx::query(sql)
        .bind(new_name)
        .execute(&mut **tx.tx_mut())
        .await?;
    Ok(())
}

async fn copy_target_items(
    tx: &mut AuthorizedTx<'_>,
    spec: &MapperSpec,
    source_name: &str,
    new_name: &str,
    fallback_warehouse: Option<&str>,
) -> Result<usize, ServerError> {
    if spec.item_fields.is_empty() {
        return Ok(0);
    }
    let mut source_columns: Vec<&str> = Vec::new();
    for field in spec.item_fields {
        match field.source {
            ItemValue::Text(source) | ItemValue::Decimal(source) | ItemValue::Warehouse(source) => {
                if !source_columns.contains(&source) {
                    source_columns.push(source);
                }
            }
            ItemValue::QtyTimesRate => {
                for source in ["qty", "rate"] {
                    if !source_columns.contains(&source) {
                        source_columns.push(source);
                    }
                }
            }
            ItemValue::SourceName => {}
        }
    }
    let source_columns = source_columns
        .iter()
        .map(|field| format!("\"{field}\""))
        .collect::<Vec<_>>()
        .join(", ");
    let rows = sqlx::query(&format!(
        "SELECT {source_columns} FROM \"{}\" WHERE parent = $1 ORDER BY idx, name",
        spec.source_child
    ))
    .bind(source_name)
    .fetch_all(&mut **tx.tx_mut())
    .await?;

    let mut columns = vec![
        "name".to_owned(),
        "parent".to_owned(),
        "parenttype".to_owned(),
        "parentfield".to_owned(),
        "idx".to_owned(),
    ];
    columns.extend(spec.item_fields.iter().map(|field| field.target.to_owned()));
    let mut placeholders = vec![
        "$1".to_owned(),
        "$2".to_owned(),
        "$3".to_owned(),
        "'items'".to_owned(),
        "$4".to_owned(),
    ];
    for index in 0..spec.item_fields.len() {
        placeholders.push(format!("${}", index + 5));
    }
    let sql = format!(
        "INSERT INTO \"{}\" ({}) VALUES ({})",
        spec.target_child,
        columns.join(", "),
        placeholders.join(", ")
    );

    for (index, row) in rows.iter().enumerate() {
        let item_name = format!("{new_name}-ITM-{}", index + 1);
        let mut query = sqlx::query(&sql)
            .bind(item_name)
            .bind(new_name)
            .bind(spec.target_doctype)
            .bind(index as i32 + 1);
        for field in spec.item_fields {
            query = bind_item_field(query, row, *field, fallback_warehouse, source_name)?;
        }
        query.execute(&mut **tx.tx_mut()).await?;
    }
    Ok(rows.len())
}

fn bind_item_field<'q>(
    query: Query<'q, Postgres, PgArguments>,
    row: &PgRow,
    field: ItemFieldSpec,
    fallback_warehouse: Option<&str>,
    source_name: &'q str,
) -> Result<Query<'q, Postgres, PgArguments>, ServerError> {
    Ok(match field.source {
        ItemValue::Text(source) => query.bind(row.try_get::<Option<String>, _>(source)?),
        ItemValue::Decimal(source) => query.bind(row.try_get::<Decimal, _>(source)?),
        ItemValue::Warehouse(source) => query.bind(
            row.try_get::<Option<String>, _>(source)?
                .or_else(|| fallback_warehouse.map(str::to_owned)),
        ),
        ItemValue::QtyTimesRate => {
            let qty: Decimal = row.try_get("qty")?;
            let rate: Decimal = row.try_get("rate")?;
            query.bind(qty * rate)
        }
        ItemValue::SourceName => query.bind(source_name),
    })
}

async fn compute_and_copy_target_taxes(
    tx: &mut AuthorizedTx<'_>,
    spec: &MapperSpec,
    source_name: &str,
    new_name: &str,
) -> Result<(Decimal, Decimal, Decimal, Decimal), ServerError> {
    if !spec.totals.tracks_amounts() {
        return Ok((Decimal::ZERO, Decimal::ZERO, Decimal::ZERO, Decimal::ZERO));
    }

    let item_rows = sqlx::query(&format!(
        "SELECT qty, rate, amount FROM \"{}\" WHERE parent = $1 ORDER BY idx, name",
        spec.target_child
    ))
    .bind(new_name)
    .fetch_all(&mut **tx.tx_mut())
    .await?;

    let print_total: Decimal = item_rows
        .iter()
        .map(|r| r.try_get::<Decimal, _>("amount").unwrap_or(Decimal::ZERO))
        .sum();
    let raw_lines: Vec<(Decimal, Decimal, Decimal)> = item_rows
        .iter()
        .map(|r| {
            Ok((
                r.try_get::<Decimal, _>("qty")?,
                r.try_get::<Decimal, _>("rate")?,
                Decimal::ZERO,
            ))
        })
        .collect::<Result<Vec<_>, sqlx::Error>>()?;

    let Some(tax) = spec.totals.tax else {
        return Ok((print_total, print_total, Decimal::ZERO, print_total));
    };

    let mut select_cols: Vec<String> = vec!["\"name\"".to_owned(), "\"row_id\"".to_owned()];
    for field in tax.fields {
        let quoted = format!("\"{field}\"");
        if !select_cols.contains(&quoted) {
            select_cols.push(quoted);
        }
    }
    let rows = sqlx::query(&format!(
        "SELECT {} FROM \"{}\" WHERE parent = $1 ORDER BY idx, name",
        select_cols.join(", "),
        tax.source_table
    ))
    .bind(source_name)
    .fetch_all(&mut **tx.tx_mut())
    .await?;

    if rows.is_empty() || raw_lines.is_empty() {
        return Ok((print_total, print_total, Decimal::ZERO, print_total));
    }

    let names: Vec<String> = rows.iter().map(|row| row.get("name")).collect();
    let mut tax_inputs = Vec::with_capacity(rows.len());
    for (idx, row) in rows.iter().enumerate() {
        let charge_type_raw: Option<String> = row.try_get("charge_type")?;
        let rate: Decimal = row.try_get("rate")?;
        let raw_amount: Decimal = row.try_get("tax_amount")?;
        let included_in_print_rate: bool = row
            .try_get::<bool, _>("included_in_print_rate")
            .unwrap_or(false);
        let row_id: Option<String> = row.try_get("row_id")?;
        let charge_type = match charge_type_raw.as_deref().unwrap_or("Actual") {
            "Actual" => TaxChargeType::Actual {
                amount_trx: raw_amount,
            },
            "On Net Total" => TaxChargeType::OnNetTotal {
                rate_percent: rate,
                included_in_print_rate,
            },
            "On Previous Row Amount" => TaxChargeType::OnPreviousRowAmount {
                row_index: crate::pos_routes::previous_row_original(
                    row_id.as_deref(),
                    &names,
                    idx,
                )?,
                rate_percent: rate,
                included_in_print_rate,
            },
            "On Previous Row Total" => TaxChargeType::OnPreviousRowTotal {
                row_index: crate::pos_routes::previous_row_original(
                    row_id.as_deref(),
                    &names,
                    idx,
                )?,
                rate_percent: rate,
                included_in_print_rate,
            },
            other => {
                return Err(ServerError::Validation(format!(
                    "jenis pajak '{other}' belum didukung pada mapper dokumen"
                )));
            }
        };
        let is_deduction = match tax.deduct_field {
            Some(field) => row
                .try_get::<Option<String>, _>(field)?
                .is_some_and(|value| value.eq_ignore_ascii_case("Deduct")),
            None => false,
        };
        let account_head = row
            .try_get::<Option<String>, _>("account_head")?
            .filter(|a| !a.trim().is_empty())
            .unwrap_or_else(|| "__tax__".to_owned());
        tax_inputs.push(InvoiceTaxChargeLine {
            account_head,
            charge_type,
            add_deduct: if is_deduction {
                TaxAddDeduct::Deduct
            } else {
                TaxAddDeduct::Add
            },
            cost_center: row.try_get("cost_center").ok().flatten(),
            project: row.try_get("project").ok().flatten(),
            description: row.try_get("description").ok().flatten(),
        });
    }

    let schedule =
        compute_invoice_schedule(&raw_lines, Decimal::ZERO, false, &tax_inputs, false, 2)
            .map_err(|err| ServerError::Validation(err.to_string()))?;

    let net_total: Decimal = schedule.line_posting_trx.iter().copied().sum();
    let tax_total: Decimal = schedule.taxes.iter().map(|t| t.signed_tax_trx).sum();
    let grand_total = schedule.grand_total_trx;

    let mut columns = vec![
        "name".to_owned(),
        "parent".to_owned(),
        "parenttype".to_owned(),
        "parentfield".to_owned(),
        "idx".to_owned(),
    ];
    columns.extend(tax.fields.iter().map(|field| (*field).to_owned()));
    let mut placeholders = vec![
        "$1".to_owned(),
        "$2".to_owned(),
        "$3".to_owned(),
        "'taxes'".to_owned(),
        "$4".to_owned(),
    ];
    for index in 0..tax.fields.len() {
        placeholders.push(format!("${}", index + 5));
    }
    let sql = format!(
        "INSERT INTO \"{}\" ({}) VALUES ({})",
        tax.target_table,
        columns.join(", "),
        placeholders.join(", ")
    );

    let mut running_total = net_total;
    for (index, row) in rows.iter().enumerate() {
        let computed = &schedule.taxes[index];
        running_total += computed.signed_tax_trx;
        let tax_name = format!("{new_name}-TAX-{}", index + 1);
        let mut query = sqlx::query(&sql)
            .bind(tax_name)
            .bind(new_name)
            .bind(spec.target_doctype)
            .bind(index as i32 + 1);
        for &field in tax.fields {
            query = match field {
                "tax_amount" => query.bind(computed.tax_amount_trx),
                "total" => query.bind(running_total),
                _ => bind_tax_field(query, row, field)?,
            };
        }
        query.execute(&mut **tx.tx_mut()).await?;
    }
    Ok((print_total, net_total, tax_total, grand_total))
}

fn bind_tax_field<'q>(
    query: Query<'q, Postgres, PgArguments>,
    row: &PgRow,
    field: &str,
) -> Result<Query<'q, Postgres, PgArguments>, ServerError> {
    Ok(match field {
        "charge_type" | "account_head" | "cost_center" | "project" | "account_currency"
        | "add_deduct_tax" => query.bind(row.try_get::<Option<String>, _>(field)?),
        "description" => query.bind(row.try_get::<Option<String>, _>(field)?),
        "rate" | "tax_amount" | "total" => query.bind(row.try_get::<Decimal, _>(field)?),
        "included_in_print_rate" => query.bind(row.try_get::<bool, _>(field)?),
        other => {
            return Err(ServerError::Internal(format!(
                "mapper tax field '{other}' tidak didukung"
            )));
        }
    })
}

async fn update_target_totals(
    tx: &mut AuthorizedTx<'_>,
    spec: &MapperSpec,
    new_name: &str,
    print_total: Decimal,
    net_total: Decimal,
    tax_total: Decimal,
    grand_total: Decimal,
) -> Result<(), ServerError> {
    let mut columns: Vec<&str> = Vec::new();
    let mut values: Vec<Decimal> = Vec::new();
    if let Some(column) = spec.totals.net_total_col {
        columns.push(column);
        values.push(net_total);
    }
    if let Some(column) = spec.totals.total_col {
        columns.push(column);
        values.push(print_total);
    }
    if let Some(column) = spec.totals.tax_total_col {
        columns.push(column);
        values.push(tax_total);
    }
    if let Some(column) = spec.totals.grand_total_col {
        columns.push(column);
        values.push(grand_total);
    }
    if columns.is_empty() {
        return Ok(());
    }

    let assignments = columns
        .iter()
        .enumerate()
        .map(|(index, column)| format!("\"{column}\" = ${}", index + 1))
        .collect::<Vec<_>>()
        .join(", ");
    let sql = format!(
        "UPDATE \"{}\" SET {assignments} WHERE name = ${}",
        spec.target_table,
        values.len() + 1
    );
    let mut query = sqlx::query(&sql);
    for value in values {
        query = query.bind(value);
    }
    query.bind(new_name).execute(&mut **tx.tx_mut()).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mapper_specs_expose_declarative_header_and_item_hooks() {
        // Renamed / link header fields are declared per spec, not hard-coded in
        // the executor: Proforma Invoice links back to the Sales Order `name`.
        let proforma = spec_for("make_proforma_invoice_from_sales_order").unwrap();
        assert_eq!(proforma.header_fields.len(), 1);
        assert_eq!(proforma.header_fields[0].source, "name");
        assert_eq!(proforma.header_fields[0].target, "sales_order");

        // Per-item computed fields are declarative too: the target `amount` is
        // derived from `qty * rate` instead of being copied from the source.
        let quote_to_order = spec_for("make_sales_order_from_quotation").unwrap();
        let amount = quote_to_order
            .item_fields
            .iter()
            .find(|field| field.target == "amount")
            .expect("spec harus mendeklarasikan amount");
        assert_eq!(amount.source, ItemValue::QtyTimesRate);

        // Totals/tax configuration is part of the spec as well.
        assert_eq!(quote_to_order.totals.grand_total_col, Some("grand_total"));
        assert!(quote_to_order.totals.tax.is_some());
    }

    #[test]
    fn unknown_action_has_no_mapper_spec() {
        assert!(spec_for("make_unknown_document").is_none());
    }
}
