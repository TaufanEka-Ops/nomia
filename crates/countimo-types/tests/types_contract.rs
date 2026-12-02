use countimo_types::{CountimoError, DocStatus, DoctypeSlug, Money, Percent, Quantity};
use proptest::prelude::*;
use rust_decimal::Decimal;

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
