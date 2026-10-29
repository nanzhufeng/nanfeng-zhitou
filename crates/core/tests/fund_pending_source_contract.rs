use nanfeng_core::{
    cash_reconciliation::Reconciliation,
    fund_orders::{FundOrder, FundOrderConfirmation, FundOrderKind},
    fund_pending_source::{compare, EvidenceSet, KnownConfirmation, KnownOrder, Source, BASIS},
    fund_platforms::FundPlatformCapability,
};
fn id(n: u32) -> String { format!("{n:032x}") }
fn source() -> Source {
    Source { owner: id(1), account: id(2), profile_id: id(3), currency: "CNY".into(),
        original_id: id(4), original_sha256: "a".repeat(64), locator: "page 2 pending subscription requests".into(),
        mapping_reason: "exact source account reviewed".into(), basis: BASIS.into(),
        amount: Some("99.5".parse().unwrap()), cutoff_ms: Some(150), collected_ms: 160 }
}
fn order(n: u32, kind: FundOrderKind) -> KnownOrder {
    KnownOrder { fact_seq: n as u64, recorded_ms: 170, order: FundOrder {
        id: id(n), owner: id(1), account: id(2), catalog: id(5), fund: id(6), currency: "CNY".into(),
        profile_id: Some(id(3)), profile_capability: Some(FundPlatformCapability::ManualConfirmation), kind,
        requested_amount: Some("100".parse().unwrap()), requested_shares: Some("10".parse().unwrap()),
        estimated_value: Some("101".parse().unwrap()), estimate_as_of_ms: Some(140), order_date_ms: 100,
        disclosure_date_ms: Some(140), source: "synthetic".into(), source_dedup: format!("request-{n}"),
        source_fingerprint: "b".repeat(64), reverses: None,
    }}
}
fn facts(orders: Vec<KnownOrder>) -> EvidenceSet { EvidenceSet { complete: true, knowledge_end: 100, orders, confirmations: vec![], terminations: vec![] } }

#[test]
fn source_pending_subscription_compares_requests_without_pricing_redemption_or_estimates() {
    let mut redeem = order(11, FundOrderKind::Redeem); redeem.order.requested_amount = None;
    let input = facts(vec![order(10, FundOrderKind::Subscribe), redeem]);
    let result = compare(&source(), &input, 180).unwrap();
    assert_eq!(result.comparison, Reconciliation::Difference { derived: "100".parse().unwrap(), stated: "99.5".parse().unwrap(), difference: "0.5".parse().unwrap() });
    assert_eq!(result.pending_order_ids, vec![id(10)]);
    assert_eq!(result.basis, BASIS);
}

#[test]
fn incomplete_source_or_request_keeps_unknown_instead_of_zero_or_estimate() {
    let mut input = facts(vec![order(10, FundOrderKind::Subscribe)]);
    input.complete = false;
    assert!(matches!(compare(&source(), &input, 180).unwrap().comparison, Reconciliation::Unknown { .. }));
    input.complete = true; input.orders[0].order.requested_amount = None;
    assert!(matches!(compare(&source(), &input, 180).unwrap().comparison, Reconciliation::Unknown { .. }));
    let mut missing = source(); missing.amount = None;
    assert!(matches!(compare(&missing, &facts(vec![]), 180).unwrap().comparison, Reconciliation::Unknown { .. }));
    missing = source(); missing.cutoff_ms = None;
    assert!(matches!(compare(&missing, &facts(vec![]), 180).unwrap().comparison, Reconciliation::Unknown { .. }));
}

#[test]
fn currency_scope_basis_and_future_source_are_rejected_without_netting() {
    for field in ["currency", "owner", "account", "profile", "basis", "future", "locator"] {
        let mut s = source();
        match field { "currency" => s.currency = "USD".into(), "owner" => s.owner = id(99),
            "account" => s.account = id(99), "profile" => s.profile_id = id(99),
            "basis" => s.basis = "actual_settled_cash".into(), "future" => s.cutoff_ms = Some(181), _ => s.locator.clear() }
        assert!(compare(&s, &facts(vec![order(10, FundOrderKind::Subscribe)]), 180).is_err(), "{field}");
    }
}

#[test]
fn late_known_confirmation_changes_current_request_comparison_without_rewriting_prior_result() {
    let mut input = facts(vec![order(10, FundOrderKind::Subscribe)]);
    input.confirmations.push(KnownConfirmation { fact_seq: 20, recorded_ms: 250, confirmation: FundOrderConfirmation {
        id: id(20), order_id: id(10), confirmed_shares: Some("10".parse().unwrap()),
        confirmed_value: Some("100".parse().unwrap()), confirmed_nav: Some("10".parse().unwrap()),
        confirmation_date_ms: 110, nav_date_ms: Some(105), disclosure_date_ms: 120,
        evidence_fingerprint: "c".repeat(64), official: true, reviewer: None,
    }});
    let old = compare(&source(), &input, 180).unwrap();
    let bytes = serde_json::to_vec(&old).unwrap();
    let current = compare(&source(), &input, 260).unwrap();
    assert_eq!(old.pending_order_ids, vec![id(10)]); assert!(current.pending_order_ids.is_empty());
    assert_eq!(current.comparison, Reconciliation::Difference { derived: "0".parse().unwrap(), stated: "99.5".parse().unwrap(), difference: "-99.5".parse().unwrap() });
    assert_ne!(old.input_fingerprint, current.input_fingerprint);
    assert_eq!(serde_json::to_vec(&old).unwrap(), bytes);
    assert_eq!(compare(&source(), &input, 180).unwrap(), old);
    let mut early_source = source(); early_source.cutoff_ms = Some(109);
    assert_eq!(compare(&early_source, &input, 260).unwrap().pending_order_ids, vec![id(10)], "later business confirmation is not effective at earlier cutoff");
    input.confirmations[0].recorded_ms = 180;
    input.knowledge_end = 10;
    let same_ms_frozen = compare(&source(), &input, 180).unwrap();
    assert_eq!(same_ms_frozen.pending_order_ids, vec![id(10)]);
    input.knowledge_end = 20;
    assert!(compare(&source(), &input, 180).unwrap().pending_order_ids.is_empty());
    input.knowledge_end = 10;
    assert_eq!(compare(&source(), &input, 180).unwrap(), same_ms_frozen);
}

#[test]
fn same_millisecond_publication_prefix_excludes_later_requests_and_terminations() {
    use nanfeng_core::fund_orders::{FundOrderTermination, TerminationKind};
    use nanfeng_core::fund_pending_source::KnownTermination;
    let mut input = facts(vec![order(10, FundOrderKind::Subscribe), order(11, FundOrderKind::Subscribe)]);
    input.orders[1].recorded_ms = 180; input.knowledge_end = 10;
    let frozen = compare(&source(), &input, 180).unwrap();
    assert_eq!(frozen.pending_order_ids, vec![id(10)]);
    input.knowledge_end = 11;
    let later_request = compare(&source(), &input, 180).unwrap();
    assert_eq!(later_request.comparison, Reconciliation::Difference { derived: "200".parse().unwrap(), stated: "99.5".parse().unwrap(), difference: "100.5".parse().unwrap() });
    input.terminations.push(KnownTermination { fact_seq: 12, termination: FundOrderTermination {
        id: id(30), order_id: id(10), owner: id(1), account: id(2), catalog: id(5), fund: id(6), currency: "CNY".into(),
        order_source_fingerprint: "b".repeat(64), kind: TerminationKind::SourceCancelled,
        reason: "source independently cancelled request".into(), source: "synthetic cancellation".into(), source_ref: "C1".into(),
        effective_ms: 130, recorded_ms: 180, evidence_fingerprint: "d".repeat(64), reviewer: id(1),
    }});
    assert_eq!(compare(&source(), &input, 180).unwrap(), later_request);
    input.knowledge_end = 12;
    let current = compare(&source(), &input, 180).unwrap();
    assert_eq!(current.pending_order_ids, vec![id(11)]);
    let mut early_source = source(); early_source.cutoff_ms = Some(120);
    assert_eq!(compare(&early_source, &input, 180).unwrap().pending_order_ids, vec![id(10), id(11)]);
    assert_eq!(compare(&source(), &input, 170).unwrap().pending_order_ids, vec![id(10)]);
    input.orders.reverse();
    assert_eq!(compare(&source(), &input, 180).unwrap(), current, "input enumeration must not alter canonical fingerprint");
    input.knowledge_end = 10;
    assert_eq!(compare(&source(), &input, 180).unwrap(), frozen);
}

#[test]
fn exact_request_sum_rejects_overflow_and_duplicate_publication_sequence() {
    let mut input = facts(vec![order(10, FundOrderKind::Subscribe), order(11, FundOrderKind::Subscribe)]);
    for row in &mut input.orders { row.order.requested_amount = Some("79228162514264337593543950335".parse().unwrap()); }
    assert!(compare(&source(), &input, 180).is_err());
    input.orders[1].fact_seq = 10;
    assert_eq!(compare(&source(), &input, 180).unwrap_err(), "pending_fact_sequence_invalid");
    let mut duplicate = facts(vec![order(10, FundOrderKind::Subscribe), order(11, FundOrderKind::Subscribe)]);
    duplicate.orders[1].order.id = id(10);
    assert!(compare(&source(), &duplicate, 180).is_err(), "duplicate request ID must not double count");
}
