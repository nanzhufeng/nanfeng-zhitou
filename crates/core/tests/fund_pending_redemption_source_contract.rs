use nanfeng_core::{
    cash_reconciliation::Reconciliation,
    fund_orders::{FundOrder, FundOrderKind, FundOrderConfirmation, FundOrderTermination, TerminationKind},
    fund_pending_source::{EvidenceSet, KnownOrder, KnownConfirmation, KnownTermination},
    fund_pending_redemption_source::{compare, Source, BASIS, UNIT},
    fund_platforms::FundPlatformCapability,
};

fn id(n: u32) -> String { format!("{n:032x}") }
fn source() -> Source {
    Source {
        owner: id(1), account: id(2), profile_id: id(3), catalog: id(5), fund: id(6),
        currency: "CNY".into(), original_id: id(4), original_sha256: "a".repeat(64),
        locator: "page 2 fund SIX pending redemption shares".into(),
        mapping_reason: "independently reviewed exact share class and account".into(),
        basis: BASIS.into(), unit: UNIT.into(), shares: Some("12.25".parse().unwrap()),
        cutoff_ms: Some(150), collected_ms: 160,
    }
}
fn order(n: u32, kind: FundOrderKind, shares: &str) -> KnownOrder {
    KnownOrder { fact_seq: u64::from(n), recorded_ms: 170, order: FundOrder {
        id: id(n), owner: id(1), account: id(2), catalog: id(5), fund: id(6), currency: "CNY".into(),
        profile_id: Some(id(3)), profile_capability: Some(FundPlatformCapability::ManualConfirmation),
        kind, requested_amount: Some("100".parse().unwrap()), requested_shares: Some(shares.parse().unwrap()),
        estimated_value: Some("999".parse().unwrap()), estimate_as_of_ms: Some(140),
        order_date_ms: 100, disclosure_date_ms: Some(140), source: "synthetic independent order".into(),
        source_dedup: format!("request-{n}"), source_fingerprint: "b".repeat(64), reverses: None,
    }}
}
fn facts(orders: Vec<KnownOrder>) -> EvidenceSet {
    EvidenceSet { complete: true, knowledge_end: 100, orders, confirmations: vec![], terminations: vec![] }
}

#[test]
fn exact_fund_redemption_shares_do_not_add_other_funds_subscriptions_or_estimated_cash() {
    let mut other_fund = order(12, FundOrderKind::Redeem, "900");
    other_fund.order.fund = id(7);
    let mut other_catalog = order(13, FundOrderKind::Redeem, "800");
    other_catalog.order.catalog = id(8);
    let input = facts(vec![
        order(10, FundOrderKind::Redeem, "10"), order(11, FundOrderKind::Redeem, "2.5"),
        other_fund, other_catalog, order(14, FundOrderKind::Subscribe, "500"),
    ]);
    let result = compare(&source(), &input, 180).unwrap();
    assert_eq!(result.comparison, Reconciliation::Difference {
        derived: "12.5".parse().unwrap(), stated: "12.25".parse().unwrap(), difference: "0.25".parse().unwrap(),
    });
    assert_eq!(result.pending_order_ids, vec![id(10), id(11)]);
    assert_eq!((&result.catalog, &result.fund), (&id(5), &id(6)));
    assert_eq!(result.unit, UNIT);
    assert_eq!(result.basis, BASIS);
}

#[test]
fn duplicate_request_identity_is_rejected_even_when_evidence_is_incomplete() {
    let mut input = facts(vec![order(10, FundOrderKind::Redeem, "10"), order(11, FundOrderKind::Redeem, "2.5")]);
    input.orders[1].order.id = id(10);
    input.complete = false;
    assert!(compare(&source(), &input, 180).is_err(), "incomplete is not permission to accept duplicate immutable facts");
}

fn confirmation() -> KnownConfirmation {
    KnownConfirmation { fact_seq: 20, recorded_ms: 180, confirmation: FundOrderConfirmation {
        id: id(20), order_id: id(10), confirmed_shares: Some("10".parse().unwrap()),
        confirmed_value: Some("97".parse().unwrap()), confirmed_nav: Some("9.7".parse().unwrap()),
        confirmation_date_ms: 110, nav_date_ms: Some(105), disclosure_date_ms: 120,
        evidence_fingerprint: "c".repeat(64), official: true, reviewer: None,
    }}
}
fn cancellation() -> KnownTermination {
    KnownTermination { fact_seq: 20, termination: FundOrderTermination {
        id: id(20), order_id: id(10), owner: id(1), account: id(2), catalog: id(5), fund: id(6),
        currency: "CNY".into(), order_source_fingerprint: "b".repeat(64),
        kind: TerminationKind::SourceCancelled, reason: "independent source cancelled this request".into(),
        source: "synthetic cancellation".into(), source_ref: "C1".into(),
        effective_ms: 130, recorded_ms: 180, evidence_fingerprint: "d".repeat(64), reviewer: id(1),
    }}
}

#[test]
fn missing_shares_cutoff_or_evidence_are_unknown_and_never_priced_from_cash() {
    let mut input = facts(vec![order(10, FundOrderKind::Redeem, "10")]);
    input.orders[0].order.requested_shares = None;
    assert_eq!(compare(&source(), &input, 180).unwrap().comparison,
        Reconciliation::Unknown { reason: "pending_redemption_requested_shares_missing".into() });
    input = facts(vec![order(10, FundOrderKind::Redeem, "10")]);
    input.complete = false;
    assert_eq!(compare(&source(), &input, 180).unwrap().comparison,
        Reconciliation::Unknown { reason: "pending_redemption_evidence_incomplete".into() });
    let mut missing = source(); missing.shares = None;
    assert_eq!(compare(&missing, &facts(vec![]), 180).unwrap().comparison,
        Reconciliation::Unknown { reason: "pending_redemption_source_shares_missing".into() });
    missing = source(); missing.cutoff_ms = None;
    assert_eq!(compare(&missing, &facts(vec![]), 180).unwrap().comparison,
        Reconciliation::Unknown { reason: "pending_redemption_source_cutoff_missing".into() });
    missing = source(); missing.shares = Some("0".parse().unwrap());
    assert_eq!(compare(&missing, &facts(vec![]), 180).unwrap().comparison,
        Reconciliation::Matched { derived: "0".parse().unwrap() });
}

#[test]
fn confirmation_needs_business_disclosure_recorded_time_and_publication_prefix() {
    let mut input = facts(vec![order(10, FundOrderKind::Redeem, "10")]);
    input.confirmations.push(confirmation());
    input.knowledge_end = 10;
    let frozen = compare(&source(), &input, 180).unwrap();
    let frozen_bytes = serde_json::to_vec(&frozen).unwrap();
    assert_eq!(frozen.pending_order_ids, vec![id(10)]);
    input.knowledge_end = 20;
    let current = compare(&source(), &input, 180).unwrap();
    assert!(current.pending_order_ids.is_empty());
    assert_eq!(current.comparison, Reconciliation::Difference {
        derived: "0".parse().unwrap(), stated: "12.25".parse().unwrap(), difference: "-12.25".parse().unwrap(),
    });
    assert_eq!(serde_json::to_vec(&frozen).unwrap(), frozen_bytes, "pure object only; not persistence evidence");
    let mut early = source(); early.cutoff_ms = Some(105);
    assert_eq!(compare(&early, &input, 180).unwrap().pending_order_ids, vec![id(10)]);
    input.confirmations[0].recorded_ms = 250;
    assert_eq!(compare(&source(), &input, 180).unwrap().pending_order_ids, vec![id(10)]);
    assert!(compare(&source(), &input, 260).unwrap().pending_order_ids.is_empty());
    input.confirmations[0].recorded_ms = 180;
    input.confirmations[0].confirmation.disclosure_date_ms = 190;
    input.confirmations[0].recorded_ms = 200;
    assert_eq!(compare(&source(), &input, 180).unwrap().pending_order_ids, vec![id(10)]);
    input.knowledge_end = 10;
    input.confirmations[0] = confirmation();
    assert_eq!(compare(&source(), &input, 180).unwrap(), frozen);
}

#[test]
fn same_millisecond_requests_and_cancellation_keep_old_prefix_and_early_business_cutoff() {
    let mut input = facts(vec![order(10, FundOrderKind::Redeem, "10"), order(11, FundOrderKind::Redeem, "2.5")]);
    input.orders[1].recorded_ms = 180; input.knowledge_end = 10;
    let frozen = compare(&source(), &input, 180).unwrap();
    input.knowledge_end = 11;
    assert_eq!(compare(&source(), &input, 180).unwrap().pending_order_ids, vec![id(10), id(11)]);
    input.terminations.push(cancellation());
    assert_eq!(compare(&source(), &input, 180).unwrap().pending_order_ids, vec![id(10), id(11)]);
    input.knowledge_end = 20;
    assert_eq!(compare(&source(), &input, 180).unwrap().pending_order_ids, vec![id(11)]);
    let mut early = source(); early.cutoff_ms = Some(120);
    assert_eq!(compare(&early, &input, 180).unwrap().pending_order_ids, vec![id(10), id(11)]);
    assert_eq!(compare(&source(), &input, 170).unwrap().pending_order_ids, vec![id(10)]);
    input.knowledge_end = 10;
    assert_eq!(compare(&source(), &input, 180).unwrap(), frozen);
}

#[test]
fn precision_is_lossless_and_duplicate_prefix_overflow_and_reversal_do_not_net() {
    let mut input = facts(vec![order(10, FundOrderKind::Redeem, "9007199254740993.125")]);
    let mut stated = source(); stated.shares = Some("9007199254740993.12".parse().unwrap());
    assert_eq!(compare(&stated, &input, 180).unwrap().comparison, Reconciliation::Difference {
        derived: "9007199254740993.125".parse().unwrap(), stated: "9007199254740993.12".parse().unwrap(),
        difference: "0.005".parse().unwrap(),
    });
    input.orders[0].order.requested_shares = Some("0.0000000000000000000000000001".parse().unwrap());
    stated.shares = Some("0".parse().unwrap());
    assert_eq!(compare(&stated, &input, 180).unwrap().comparison, Reconciliation::Difference {
        derived: "0.0000000000000000000000000001".parse().unwrap(), stated: "0".parse().unwrap(),
        difference: "0.0000000000000000000000000001".parse().unwrap(),
    });
    input = facts(vec![order(10, FundOrderKind::Redeem, "79228162514264337593543950335"),
        order(11, FundOrderKind::Redeem, "79228162514264337593543950335")]);
    assert_eq!(compare(&source(), &input, 180).unwrap_err(), "pending_redemption_shares_numeric_limit");
    input.orders[1].order.requested_shares = Some("0.0000000000000000000000000001".parse().unwrap());
    assert_eq!(compare(&source(), &input, 180).unwrap_err(), "pending_redemption_shares_numeric_limit",
        "a small extra request cannot disappear through decimal rescaling");
    input.orders[1].fact_seq = 10;
    assert_eq!(compare(&source(), &input, 180).unwrap_err(), "pending_redemption_fact_sequence_invalid");
    input = facts(vec![order(10, FundOrderKind::Redeem, "10")]);
    input.orders[0].order.reverses = Some(id(9));
    assert_eq!(compare(&source(), &input, 180).unwrap().comparison,
        Reconciliation::Unknown { reason: "pending_redemption_reversal_requires_review".into() });
    input.orders[0].order.fund = id(7);
    assert!(matches!(compare(&source(), &input, 180).unwrap().comparison, Reconciliation::Difference { derived, .. } if derived.to_string() == "0"));
    input.knowledge_end = u64::MAX;
    assert!(compare(&source(), &input, 180).is_err());
}

#[test]
fn invalid_scope_unit_and_lifecycle_are_rejected_and_fingerprint_is_canonical() {
    let input = facts(vec![order(10, FundOrderKind::Redeem, "10"), order(11, FundOrderKind::Redeem, "2.5")]);
    for field in ["owner", "account", "profile", "currency", "basis", "unit", "fund", "catalog", "negative", "future", "reason"] {
        let mut invalid = source();
        match field {
            "owner" => invalid.owner = id(99), "account" => invalid.account = id(99),
            "profile" => invalid.profile_id = id(99), "currency" => invalid.currency = "USD".into(),
            "basis" => invalid.basis = "pending_subscribe_requested_amount".into(),
            "unit" => invalid.unit = "CNY".into(), "fund" => invalid.fund.clear(), "catalog" => invalid.catalog.clear(),
            "negative" => invalid.shares = Some("-1".parse().unwrap()), "future" => invalid.cutoff_ms = Some(181),
            _ => invalid.mapping_reason.clear(),
        }
        assert!(compare(&invalid, &input, 180).is_err(), "{field}");
    }
    let baseline = compare(&source(), &input, 180).unwrap();
    let mut reordered = input.clone(); reordered.orders.reverse();
    assert_eq!(compare(&source(), &reordered, 180).unwrap(), baseline);
    reordered.orders[0].recorded_ms = 171;
    assert_ne!(compare(&source(), &reordered, 180).unwrap().input_fingerprint, baseline.input_fingerprint);
    reordered = input.clone(); reordered.confirmations.push(confirmation());
    reordered.confirmations[0].confirmation.order_id = id(99);
    assert!(compare(&source(), &reordered, 180).is_err());
    reordered = input; reordered.terminations.push(cancellation());
    reordered.terminations[0].termination.account = id(99);
    assert!(compare(&source(), &reordered, 180).is_err());
}

#[test]
fn json_new_source_and_comparison_keep_integer_text_and_reject_numbers_and_unknown_fields() {
    let value = serde_json::to_value(source()).unwrap();
    assert_eq!(value["cutoff_ms"], "150"); assert_eq!(value["collected_ms"], "160");
    for key in ["cutoff_ms", "collected_ms", "shares"] {
        let mut wrong = value.clone(); wrong[key] = 150.into();
        assert!(serde_json::from_value::<Source>(wrong).is_err(), "{key}");
    }
    let mut wrong = value; wrong["cash_amount"] = "999".into();
    assert!(serde_json::from_value::<Source>(wrong).is_err());
    let result = compare(&source(), &facts(vec![]), 180).unwrap();
    let mut dto = serde_json::to_value(&result).unwrap();
    assert_eq!(dto["knowledge_end"], "100"); assert_eq!(dto["known_ms"], "180");
    dto["knowledge_end"] = 100.into();
    assert!(serde_json::from_value::<nanfeng_core::fund_pending_redemption_source::Comparison>(dto).is_err());
}
