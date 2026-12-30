use countimo_metadata::{
    DocPermSpec, DoctypeSpec, EntityKind, EvalContext, ExprKind, MetadataRegistry, SafeExpr,
    SidebarSpec, ValueRef, WorkspaceSpec,
};
use serde_json::{Map, json};
use std::path::Path;

#[test]
fn safe_expr_evaluates_visibility_mandatory_and_child_predicates() {
    let mut parent = Map::new();
    parent.insert("update_stock".to_owned(), json!(1));
    parent.insert("purpose".to_owned(), json!("Manufacture"));

    let mut doc = Map::new();
    doc.insert("payment_type".to_owned(), json!("Receive"));
    doc.insert("party_type".to_owned(), json!("Customer"));
    doc.insert("write_off_amount".to_owned(), json!("0.00"));
    doc.insert("enabled".to_owned(), json!(true));
    doc.insert("owner_name".to_owned(), json!("budi@umkm.id"));
    doc.insert(
        "items".to_owned(),
        json!([
            { "item_code": "KAIN-01", "dn_detail": null },
            { "item_code": "BENANG-01", "dn_detail": "" }
        ]),
    );

    let ctx = EvalContext {
        doc: &doc,
        parent: Some(&parent),
        parent_doctype: Some("Sales Invoice"),
        is_local: false,
        docstatus: 0,
        current_user: Some("budi@umkm.id"),
    };

    // in_list(["Receive", "Pay"], doc.payment_type) && doc.party_type
    let expr_in = SafeExpr::And {
        args: vec![
            SafeExpr::In {
                needle: ValueRef::Doc {
                    field: "payment_type".to_owned(),
                },
                haystack: vec![json!("Receive"), json!("Pay")],
            },
            SafeExpr::Truthy {
                target: ValueRef::Doc {
                    field: "party_type".to_owned(),
                },
            },
        ],
    };
    assert!(expr_in.evaluate(ExprKind::Visibility, &ctx));

    // !doc.__islocal && doc.docstatus == 0
    let expr_saved_draft = SafeExpr::And {
        args: vec![
            SafeExpr::Not {
                arg: Box::new(SafeExpr::Truthy {
                    target: ValueRef::IsLocal,
                }),
            },
            SafeExpr::Eq {
                left: ValueRef::Docstatus,
                right: ValueRef::Lit { value: json!(0) },
            },
        ],
    };
    assert!(expr_saved_draft.evaluate(ExprKind::Visibility, &ctx));

    // flt(doc.write_off_amount) != 0 -> false because "0.00" is numerically 0
    let expr_nonzero = SafeExpr::Ne {
        left: ValueRef::FloatCoerce {
            target: Box::new(ValueRef::Doc {
                field: "write_off_amount".to_owned(),
            }),
        },
        right: ValueRef::Lit { value: json!(0) },
    };
    assert!(!expr_nonzero.evaluate(ExprKind::Visibility, &ctx));

    // parent.update_stock == 1 (parent field check)
    let expr_parent = SafeExpr::Eq {
        left: ValueRef::Parent {
            field: "update_stock".to_owned(),
        },
        right: ValueRef::Lit { value: json!(1) },
    };
    assert!(expr_parent.evaluate(ExprKind::Visibility, &ctx));

    // doc.items.every((item) => !item.dn_detail)
    let expr_every = SafeExpr::EveryNotTruthy {
        table: "items".to_owned(),
        field: "dn_detail".to_owned(),
    };
    assert!(expr_every.evaluate(ExprKind::Visibility, &ctx));

    // doc.owner_name == session_user && doc.items.length > 0
    let expr_len_user = SafeExpr::And {
        args: vec![
            SafeExpr::Eq {
                left: ValueRef::Doc {
                    field: "owner_name".to_owned(),
                },
                right: ValueRef::SessionUser,
            },
            SafeExpr::Gt {
                left: ValueRef::Len {
                    target: Box::new(ValueRef::Doc {
                        field: "items".to_owned(),
                    }),
                },
                right: ValueRef::Lit { value: json!(0) },
            },
        ],
    };
    assert!(expr_len_user.evaluate(ExprKind::Visibility, &ctx));

    // UnsupportedHook policy: fail-open for visibility, fail-safe for mandatory/read_only
    let hook = SafeExpr::UnsupportedHook {
        reason: "hook fase 2".to_owned(),
    };
    assert!(hook.evaluate(ExprKind::Visibility, &ctx));
    assert!(!hook.evaluate(ExprKind::Mandatory, &ctx));
    assert!(!hook.evaluate(ExprKind::ReadOnly, &ctx));
}

#[test]
fn registry_loads_all_826_active_doctypes_navigation_and_glossary() {
    let specs_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../specs");
    let reg = MetadataRegistry::load_from_dir(&specs_dir).expect("load specs/");

    assert_eq!(reg.len(), 826, "harus memuat tepat 826 DocType aktif");

    let total_fields: usize = reg.doctypes().map(|d| d.fields.len()).sum();
    assert_eq!(
        total_fields, 14_145,
        "total field efektif 826 DocType aktif harus 14.145"
    );

    let total_perms: usize = reg.doctypes().map(|d| d.permissions.len()).sum();
    assert_eq!(total_perms, 1_539, "total DocPerm aktif harus 1.539");

    let mut fetch_from_total = 0usize;
    let mut fetch_from_intra_doc = 0usize;
    for dt in reg.doctypes() {
        for f in &dt.fields {
            if let Some(ref ff) = f.fetch_from {
                fetch_from_total += 1;
                if ff.source_field.is_empty() {
                    fetch_from_intra_doc += 1;
                }
            }
        }
    }
    assert_eq!(fetch_from_total, 406, "total fetch_from aktif harus 406");
    assert_eq!(
        fetch_from_intra_doc, 3,
        "harus mencakup 3 aturan fetch_from intra-dokumen tanpa titik"
    );

    let mut submittables = 0usize;
    let mut trees = 0usize;
    let mut child_tables = 0usize;
    let mut singles = 0usize;
    let mut virtuals = 0usize;
    let mut documents = 0usize;
    let mut physicals = 0usize;
    for dt in reg.doctypes() {
        if dt.is_physical_table() {
            physicals += 1;
        }
        match dt.kind {
            EntityKind::Submittable => submittables += 1,
            EntityKind::Tree => trees += 1,
            EntityKind::ChildTable => child_tables += 1,
            EntityKind::Single => singles += 1,
            EntityKind::Virtual => virtuals += 1,
            EntityKind::Document => documents += 1,
        }
    }
    assert_eq!(singles, 62, "harus ada 62 Single DocType");
    assert_eq!(virtuals, 4, "harus ada 4 standalone Virtual DocType");
    assert_eq!(physicals, 760, "harus ada 760 tabel fisik");
    assert_eq!(
        (
            documents,
            submittables,
            trees,
            child_tables,
            singles,
            virtuals
        ),
        (312, 78, 14, 356, 62, 4)
    );

    // Zero raw `eval:` anywhere in specs/doctypes/*.json
    for entry in std::fs::read_dir(specs_dir.join("doctypes")).expect("read specs/doctypes") {
        let entry = entry.expect("dir entry");
        if entry.path().extension().and_then(|s| s.to_str()) == Some("json") {
            let raw = std::fs::read_to_string(entry.path()).expect("read json");
            assert!(
                !raw.contains("\"eval:"),
                "ditemukan eval: mentah di {}",
                entry.path().display()
            );
        }
    }

    // S1B-1 TC-UI-01: 24 active Sidebars & 26 active Workspaces with Indonesian labels
    assert_eq!(reg.sidebars().len(), 24, "harus ada tepat 24 Sidebar aktif");
    assert_eq!(
        reg.workspaces().len(),
        26,
        "harus ada tepat 26 Workspace aktif"
    );

    let forbidden_raw_english = [
        "Accounting",
        "Buying",
        "Selling",
        "Manufacturing",
        "Stock",
        "Assets",
        "Support",
        "Quality",
        "Projects",
        "Customization",
        "Scripting",
        "Views",
        "Modules",
        "Packages",
        "Value Changes",
        "Budgeting",
        "Settings",
        "Reports",
        "Home",
        "Users",
        "System",
        "Printing",
        "Integrations",
        "Automation",
        "Financial Reports",
        "Taxes and Charges",
        "Invoicing",
        "Payments",
    ];
    for sb in reg.sidebars() {
        assert!(
            !sb.label_id.trim().is_empty(),
            "sidebar {} label_id kosong",
            sb.name
        );
        assert!(
            !forbidden_raw_english.contains(&sb.label_id.as_str()),
            "TC-UI-01 gagal: sidebar {} memakai label Inggris mentah {:?}",
            sb.name,
            sb.label_id
        );
        for item in &sb.items {
            assert!(
                !item.label_id.trim().is_empty(),
                "sidebar {} item {} label_id kosong",
                sb.name,
                item.label
            );
            assert!(
                !forbidden_raw_english.contains(&item.label_id.as_str()),
                "TC-UI-01 gagal: sidebar {} item {} memakai label Inggris mentah {:?}",
                sb.name,
                item.label,
                item.label_id
            );
        }
    }
    for ws in reg.workspaces() {
        assert!(
            !ws.label_id.trim().is_empty(),
            "workspace {} label_id kosong",
            ws.name
        );
        assert!(
            !forbidden_raw_english.contains(&ws.label_id.as_str()),
            "TC-UI-01 gagal: workspace {} memakai label Inggris mentah {:?}",
            ws.name,
            ws.label_id
        );
        for sc in &ws.shortcuts {
            assert!(
                !sc.label_id.trim().is_empty(),
                "workspace {} shortcut {} label_id kosong",
                ws.name,
                sc.label
            );
        }
        for lnk in &ws.links {
            assert!(
                !lnk.label_id.trim().is_empty(),
                "workspace {} link {} label_id kosong",
                ws.name,
                lnk.label
            );
        }
    }

    // S1B-1 TC-UI-02: Glossary coverage & non-empty hint_awam
    assert!(
        reg.glossary_file().terms.len() >= 71,
        "glosarium minimal 71 istilah"
    );
    for term in &reg.glossary_file().terms {
        assert!(
            !term.hint_awam.trim().is_empty(),
            "TC-UI-02 gagal: hint_awam kosong untuk {}",
            term.glossary_key
        );
    }
    for required_key in [
        "bom", "wip", "fifo", "sku", "coa", "rfq", "pos", "routing", "coretax",
    ] {
        let term = reg.get_term(required_key).unwrap_or_else(|| {
            panic!("istilah wajib '{required_key}' hilang dari glossary_id.json")
        });
        assert!(!term.hint_awam.trim().is_empty());
    }

    let si = reg.get("sales_invoice").expect("sales_invoice must exist");
    assert_eq!(si.fields.len(), 255);
    assert_eq!(si.label_id, "Faktur Penjualan");

    let emp = reg.get("employee").expect("employee must exist");
    assert_eq!(emp.tree_parent_field.as_deref(), Some("reports_to"));
    assert!(emp.is_physical_table());
}

#[test]
fn doc_perm_virtual_classification_and_navigation_specs_parse() {
    let raw_doctype = json!({
        "slug": "rq_job",
        "name": "RQ Job",
        "label_id": "Pekerjaan Antrean",
        "module": "Core",
        "area_nav": "setelan",
        "kind": "virtual",
        "autoname": { "mode": "none" },
        "is_virtual_doctype": true,
        "permissions": [
            { "role": "System Manager", "permlevel": 0, "read": true, "write": false }
        ],
        "fields": [
            { "fieldname": "status", "fieldtype": "Data", "label_id": "Status" }
        ]
    });
    let dt: DoctypeSpec = serde_json::from_value(raw_doctype).expect("parse virtual doctype");
    assert!(!dt.is_physical_table());
    assert!(dt.is_virtual_doctype);
    assert_eq!(
        dt.permissions,
        vec![DocPermSpec {
            role: "System Manager".to_owned(),
            read: true,
            ..Default::default()
        }]
    );

    let sidebar: SidebarSpec = serde_json::from_value(json!({
        "name": "Accounts",
        "label_id": "Akuntansi",
        "module": "Accounts",
        "items": [
            { "label": "Sales Invoice", "label_id": "Faktur Penjualan", "item_type": "Link", "link_to": "Sales Invoice", "link_type": "DocType", "idx": 1 }
        ]
    }))
    .expect("parse SidebarSpec");
    assert_eq!(sidebar.items.len(), 1);

    let workspace: WorkspaceSpec = serde_json::from_value(json!({
        "name": "Accounting",
        "label_id": "Akuntansi",
        "module": "Accounts",
        "title": "Akuntansi",
        "shortcuts": [
            { "label": "Sales Invoice", "label_id": "Faktur Penjualan", "link_to": "Sales Invoice", "shortcut_type": "DocType" }
        ],
        "links": []
    }))
    .expect("parse WorkspaceSpec");
    assert_eq!(workspace.shortcuts.len(), 1);
    assert!(workspace.public);
}
