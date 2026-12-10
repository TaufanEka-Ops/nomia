use std::collections::BTreeMap;

use chrono::{TimeZone, Utc};
use countimo_types::{
    AiAccountPolicy, AiMode, AuthPrincipal, ChallengePreview, CountimoError, DocStatus,
    DoctypeSlug, FieldDiffPreview, KillSwitchState, Money, Percent, PermissionAction,
    PreparedChallenge, Quantity, ReviewHighlight, SignedConfirmationApproval, UiAction,
    UiSubmitKind, UserTier,
};
use proptest::prelude::*;
use rust_decimal::Decimal;
use serde_json::json;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(1000))]

    #[test]
    fn money_json_roundtrip_preserves_exact_decimal(
        mantissa in -999_999_999_999i64..=999_999_999_999i64,
        scale in 0u32..=9u32,
    ) {
        let dec = Decimal::new(mantissa, scale);
        let money = Money::new(dec);
        let json = serde_json::to_string(&money).expect("serialize Money");
        prop_assert!(json.starts_with('"') && json.ends_with('"'), "must serialize as JSON string, got {}", json);
        let parsed: Money = serde_json::from_str(&json).expect("deserialize Money");
        prop_assert_eq!(parsed.as_decimal(), dec);
    }

    #[test]
    fn quantity_and_percent_json_roundtrip_preserve_exact_decimal(
        mantissa in -100_000_000i64..=100_000_000i64,
        scale in 0u32..=4u32,
    ) {
        let dec = Decimal::new(mantissa, scale);
        let qty = Quantity::new(dec);
        let pct = Percent::new(dec);

        let qty_json = serde_json::to_string(&qty).expect("serialize Quantity");
        let pct_json = serde_json::to_string(&pct).expect("serialize Percent");

        prop_assert!(qty_json.starts_with('"'));
        prop_assert!(pct_json.starts_with('"'));

        let qty_back: Quantity = serde_json::from_str(&qty_json).expect("deserialize Quantity");
        let pct_back: Percent = serde_json::from_str(&pct_json).expect("deserialize Percent");
        prop_assert_eq!(qty_back.as_decimal(), dec);
        prop_assert_eq!(pct_back.as_decimal(), dec);
    }
}

#[test]
fn docstatus_transition_matrix_enforces_immutability() {
    use DocStatus::{Cancelled, Draft, Submitted};

    let cases = [
        (Draft, Draft, true),
        (Draft, Submitted, true),
        (Draft, Cancelled, false),
        (Submitted, Draft, false),
        (Submitted, Submitted, false),
        (Submitted, Cancelled, true),
        (Cancelled, Draft, false),
        (Cancelled, Submitted, false),
        (Cancelled, Cancelled, false),
    ];

    for (from, to, expected_ok) in cases {
        assert_eq!(
            from.can_transition_to(to),
            expected_ok,
            "transition {from:?} -> {to:?}"
        );
        let res = from.transition(to);
        assert_eq!(res.is_ok(), expected_ok, "result {from:?} -> {to:?}");
        if !expected_ok {
            assert!(matches!(res, Err(CountimoError::InvalidTransition { .. })));
        }
    }

    assert_eq!(Draft.label_id(), "Draf");
    assert_eq!(Submitted.label_id(), "Disubmit");
    assert_eq!(Cancelled.label_id(), "Dibatalkan");
}

#[test]
fn money_formats_indonesian_rupiah_and_parses_strings() {
    let m = Money::parse("1250000.50").expect("valid decimal string");
    assert_eq!(m.format_idr(), "Rp 1.250.000,50");

    let neg = Money::parse("-50000").expect("valid negative integer");
    assert_eq!(neg.format_idr(), "-Rp 50.000,00");

    assert!(Money::parse("bukan-angka").is_err());
}

#[test]
fn doctype_slug_validation_and_table_name() {
    let ok = DoctypeSlug::parse("sales_invoice").expect("valid slug");
    assert_eq!(ok.as_str(), "sales_invoice");
    assert_eq!(ok.table_name(), "doc_sales_invoice");

    for bad in [
        "",
        "SalesInvoice",
        "1bad",
        "bad-slug",
        "a".repeat(56).as_str(),
    ] {
        assert!(
            matches!(
                DoctypeSlug::parse(bad),
                Err(CountimoError::InvalidIdentifier(_))
            ),
            "expected error for slug {bad:?}"
        );
    }
}

#[test]
fn auth_contracts_roundtrip_and_tier_invariants() {
    assert_eq!(UserTier::Tier0AdminServer.as_u8(), 0);
    assert!(UserTier::Tier0AdminServer.is_admin_server());
    assert!(!UserTier::Tier1AdminOps.is_admin_server());
    assert_eq!(UserTier::try_from(4).unwrap(), UserTier::Tier4Auditor);
    assert!(UserTier::try_from(9).is_err());

    let ks = KillSwitchState {
        global_disabled: false,
        disabled_accounts: vec!["acc-2".to_owned()],
        reason: Some("audit".to_owned()),
        updated_at: None,
        updated_by: None,
    };
    assert!(!ks.is_blocked("acc-1"));
    assert!(ks.is_blocked("acc-2"));

    let principal = AuthPrincipal {
        auth_account_id: "acc-1".to_owned(),
        user_id: "budi@umkm.id".to_owned(),
        username: "budi".to_owned(),
        tier: UserTier::Tier2Head,
        device_id: "dev-1".to_owned(),
        session_id: "sess-1".to_owned(),
        roles: vec!["Accounts Manager".to_owned()],
        module_profile: Some("Keuangan".to_owned()),
        allowed_companies: vec!["PT Maju".to_owned()],
        ai_policy: AiAccountPolicy {
            ai_enabled: true,
            ai_mode: AiMode::FullWithConfirmation,
            allowed_llm_providers: vec!["ollama".to_owned()],
            max_transaction_amount_ai: Decimal::new(5_000_000, 0),
            blocked_tools: vec!["eksekusi_kalkulasi_terbatas".to_owned()],
            require_pin_above_amount: Some(Decimal::new(1_000_000, 0)),
        },
    };
    let json = serde_json::to_string(&principal).expect("serialize AuthPrincipal");
    let decoded: AuthPrincipal = serde_json::from_str(&json).expect("deserialize AuthPrincipal");
    assert_eq!(decoded, principal);

    let issued = Utc.with_ymd_and_hms(2026, 12, 2, 10, 0, 0).unwrap();
    let expires = Utc.with_ymd_and_hms(2026, 12, 2, 10, 2, 0).unwrap();
    let challenge = PreparedChallenge {
        challenge_id: "chg-1".to_owned(),
        session_id: "sess-1".to_owned(),
        auth_account_id: "acc-1".to_owned(),
        tool_name: "buat_dokumen_draf".to_owned(),
        canonical_payload_hash_hex: "deadbeef".to_owned(),
        issued_at: issued,
        expires_at: expires,
        server_key_id: "srv-1".to_owned(),
        server_signature_b64: "c2ln".to_owned(),
        preview: ChallengePreview {
            tool_name: "buat_dokumen_draf".to_owned(),
            doctype: Some("sales_invoice".to_owned()),
            doc_name: None,
            summary_id: "Buat draf Faktur Penjualan".to_owned(),
            changed_fields: vec![FieldDiffPreview {
                fieldname: "grand_total".to_owned(),
                label_id: "Total".to_owned(),
                before: None,
                after: Some(json!("1250000.50")),
            }],
            monetary_total: Some(Decimal::new(125000050, 2)),
            gl_or_stock_impact: None,
            untrusted_taint: true,
            taint_sources: vec!["lampiran:faktur.pdf".to_owned()],
            requires_pin_or_totp: true,
        },
    };
    let chg_json = serde_json::to_string(&challenge).unwrap();
    let chg_back: PreparedChallenge = serde_json::from_str(&chg_json).unwrap();
    assert_eq!(chg_back, challenge);

    let approval = SignedConfirmationApproval {
        challenge_id: "chg-1".to_owned(),
        canonical_payload_hash_hex: "deadbeef".to_owned(),
        device_id: "dev-1".to_owned(),
        device_signature_b64: "ZGV2".to_owned(),
        pin_or_totp_code: Some("123456".to_owned()),
        approved_at: issued,
    };
    assert_eq!(
        serde_json::from_str::<SignedConfirmationApproval>(
            &serde_json::to_string(&approval).unwrap()
        )
        .unwrap(),
        approval
    );

    let mut peta = BTreeMap::new();
    peta.insert("customer".to_owned(), json!("PT Pelanggan"));
    let ui_actions = vec![
        UiAction::BacaLayarAktif,
        UiAction::NavigasiMenu {
            rute: "/desk/sales_invoice".to_owned(),
        },
        UiAction::BukaFormulirBaru {
            doctype: "sales_invoice".to_owned(),
        },
        UiAction::IsiFieldFormulir { peta_field: peta },
        UiAction::IsiBarisTabelAnak {
            tabel: "items".to_owned(),
            baris: vec![],
        },
        UiAction::SorotFieldButuhReview {
            fields: vec![ReviewHighlight {
                fieldname: "grand_total".to_owned(),
                note: "Periksa nominal".to_owned(),
                row_index: None,
                table_fieldname: None,
            }],
        },
        UiAction::TerapkanFilterDaftar {
            filters: BTreeMap::new(),
        },
        UiAction::SimpanAtauSubmit {
            kind: UiSubmitKind::JalankanSubmit,
            doctype: "sales_invoice".to_owned(),
            doc_name: Some("SINV-001".to_owned()),
        },
    ];
    for act in &ui_actions {
        let rt: UiAction = serde_json::from_str(&serde_json::to_string(act).unwrap()).unwrap();
        assert_eq!(&rt, act);
    }
    assert!(!ui_actions[0].requires_confirmation());
    assert!(ui_actions[7].requires_confirmation());
    assert_eq!(ui_actions[7].action_name(), "ui.jalankan_submit");
    assert_eq!(PermissionAction::Share, PermissionAction::Share);
    assert!(matches!(
        CountimoError::Forbidden("x".into()),
        CountimoError::Forbidden(_)
    ));
}
