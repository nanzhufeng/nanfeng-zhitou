use nanfeng_core::{
    fund_settlement_source::{compare, EvidenceSet, KnownSettlement, Source, BASIS},
    fund_orders::{FundOrder, FundOrderConfirmation, FundOrderKind},
    fund_platforms::FundPlatformCapability,
    fund_settlements::{SettlementWire, SettlementSplit, SettlementMerge},
    events::AccountContext, cash_reconciliation::Reconciliation,
};

fn id(n: u32) -> String { format!("{n:032x}") }
fn source() -> Source {
    Source {
        owner: id(1), account: id(2), profile_id: id(3), cash_account: id(4), currency: "CNY".into(),
        original_id: id(5), original_sha256: "a".repeat(64), locator: "page 2 actual bank movement".into(),
        mapping_reason: "reviewed exact archived cash event".into(), cash_event_id: id(6),
        basis: BASIS.into(), amount: Some("98".parse().unwrap()), cutoff_ms: Some(150), collected_ms: 160,
    }
}

#[test]
fn missing_actual_settlement_is_unknown_not_confirmation_or_request_cash() {
    let facts = EvidenceSet { complete: true, knowledge_end: 0, settlements: vec![] };
    let result = compare(&source(), &facts, 180).unwrap();
    assert!(matches!(result.comparison, nanfeng_core::cash_reconciliation::Reconciliation::Unknown { .. }));
}

fn row(n: u32, amount: &str) -> KnownSettlement {
    let order = FundOrder {
        id: id(n), owner: id(1), account: id(2), catalog: id(7), fund: id(8), currency: "CNY".into(),
        profile_id: Some(id(3)), profile_capability: Some(FundPlatformCapability::ManualConfirmation),
        kind: FundOrderKind::Redeem, requested_amount: Some("500".parse().unwrap()),
        requested_shares: Some("10".parse().unwrap()), estimated_value: Some("999".parse().unwrap()),
        estimate_as_of_ms: Some(100), order_date_ms: 100, disclosure_date_ms: Some(100),
        source: "synthetic source".into(), source_dedup: format!("order-{n}"), source_fingerprint: "b".repeat(64), reverses: None,
    };
    let confirmation = FundOrderConfirmation {
        id: id(n+100), order_id: order.id.clone(), confirmed_shares: Some("10".parse().unwrap()),
        confirmed_value: Some("100".parse().unwrap()), confirmed_nav: Some("10".parse().unwrap()),
        confirmation_date_ms: 110, nav_date_ms: Some(105), disclosure_date_ms: 120,
        evidence_fingerprint: "c".repeat(64), official: true, reviewer: None,
    };
    let wire = SettlementWire {
        order_id: order.id.clone(), confirmation_id: confirmation.id.clone(),
        order_source_fingerprint: order.source_fingerprint.clone(), confirmation_evidence_fingerprint: confirmation.evidence_fingerprint.clone(),
        currency: "CNY".into(), source: "bank synthetic".into(), source_ref: format!("allocation-{n}"),
        status: "settled".into(), settlement_ms: Some(140), actual_amount: Some(amount.parse().unwrap()),
        fee_amount: None, split: None, merge: None,
    };
    KnownSettlement {
        fact_seq: u64::from(n), recorded_ms: 170, receipt_id: id(n+200), order, confirmation, terminated: false, wire,
        cash: AccountContext { owner: id(1), account: id(4), currency: "CNY".into() },
        cash_event_id: id(6), cash_amount: amount.parse().unwrap(), cash_effective_ms: 140, cash_current: true,
    }
}
fn facts(rows: Vec<KnownSettlement>) -> EvidenceSet {
    EvidenceSet { complete: true, knowledge_end: 100, settlements: rows }
}
fn merged() -> EvidenceSet {
    let mut rows = vec![row(10, "60"), row(11, "38")];
    for (index, row) in rows.iter_mut().enumerate() {
        row.wire.merge = Some(SettlementMerge {
            allocation_index: index as u32+1, allocation_count: 2, cash_source: "bank cash".into(),
            cash_source_ref: "one exact movement".into(), total_actual_amount: "98".parse().unwrap(), total_fee_amount: None,
        });
        row.cash_amount = "98".parse().unwrap();
    }
    facts(rows)
}

#[test]
fn independent_actual_98_not_requested_500_estimated_999_or_confirmed_100() {
    let result = compare(&source(), &facts(vec![row(10, "98")]), 180).unwrap();
    assert_eq!(result.comparison, Reconciliation::Matched { derived: "98".parse().unwrap() });
    assert_eq!(result.amounts[0].difference_from_confirmation.to_string(), "-2");
    assert_eq!(result.amounts[0].unexplained_difference, None, "unknown fee is not an inferred fee");
    let mut stated = source(); stated.amount = Some("97.75".parse().unwrap());
    assert_eq!(compare(&stated, &facts(vec![row(10, "98")]), 180).unwrap().comparison,
        Reconciliation::Difference { derived: "98".parse().unwrap(), stated: "97.75".parse().unwrap(), difference: "0.25".parse().unwrap() });
}

#[test]
fn merged_allocations_compare_shared_cash_once_and_require_complete_distribution() {
    let input = merged();
    let result = compare(&source(), &input, 180).unwrap();
    assert_eq!(result.comparison, Reconciliation::Matched { derived: "98".parse().unwrap() });
    assert_eq!(result.settlement_ids, vec![id(210), id(211)]);
    assert_eq!(result.amounts.len(), 2);
    let mut partial = input.clone(); partial.settlements.pop();
    assert!(matches!(compare(&source(), &partial, 180).unwrap().comparison, Reconciliation::Unknown { .. }));
    let mut wrong_total = input.clone(); wrong_total.settlements[1].wire.actual_amount = Some("37".parse().unwrap());
    assert!(compare(&source(), &wrong_total, 180).is_err());
    let mut wrong_index = input.clone(); wrong_index.settlements[1].wire.merge.as_mut().unwrap().allocation_index = 1;
    assert!(compare(&source(), &wrong_index, 180).is_err());
    let mut wrong_order = input.clone(); wrong_order.settlements[1].order = wrong_order.settlements[0].order.clone();
    wrong_order.settlements[1].confirmation = wrong_order.settlements[0].confirmation.clone();
    wrong_order.settlements[1].wire.order_id = id(10); wrong_order.settlements[1].wire.confirmation_id = id(110);
    assert!(compare(&source(), &wrong_order, 180).is_err());
}

#[test]
fn split_compares_one_actual_cash_leg_without_claiming_whole_order_or_remaining_receivable() {
    let mut leg = row(10, "40");
    leg.wire.split = Some(SettlementSplit { part_index: 1, part_count: 2,
        total_actual_amount: "98".parse().unwrap(), total_fee_amount: None });
    let mut stated = source(); stated.amount = Some("40".parse().unwrap());
    let input = facts(vec![leg.clone()]);
    assert_eq!(compare(&stated, &input, 180).unwrap().comparison, Reconciliation::Matched { derived: "40".parse().unwrap() });
    assert_eq!(compare(&source(), &input, 180).unwrap().comparison, Reconciliation::Difference {
        derived: "40".parse().unwrap(), stated: "98".parse().unwrap(), difference: "-58".parse().unwrap() });
    let mut second = leg.clone(); second.fact_seq = 11; second.receipt_id = id(211); second.cash_event_id = id(9);
    second.wire.source_ref = "leg2".into(); second.wire.actual_amount = Some("58".parse().unwrap());
    second.cash_amount = "58".parse().unwrap(); second.wire.split.as_mut().unwrap().part_index = 2;
    assert_eq!(compare(&stated, &facts(vec![leg, second]), 180).unwrap().comparison, Reconciliation::Matched { derived: "40".parse().unwrap() });
}

#[test]
fn signed_subscribe_cash_and_known_fee_preserve_existing_settlement_algorithm() {
    let mut subscribe = row(10, "102"); subscribe.order.kind = FundOrderKind::Subscribe;
    subscribe.cash_amount = "-102".parse().unwrap(); subscribe.wire.fee_amount = Some("2".parse().unwrap());
    let mut stated = source(); stated.amount = Some("-102".parse().unwrap());
    let result = compare(&stated, &facts(vec![subscribe]), 180).unwrap();
    assert_eq!(result.comparison, Reconciliation::Matched { derived: "-102".parse().unwrap() });
    assert_eq!(result.amounts[0].unexplained_difference.unwrap().to_string(), "0");
}

#[test]
fn dual_cutoff_real_prefix_and_late_recording_are_independent() {
    let input = merged();
    let frozen = compare(&source(), &input, 180).unwrap();
    let mut shortened = input.clone(); shortened.knowledge_end = 10;
    assert!(matches!(compare(&source(), &shortened, 180).unwrap().comparison, Reconciliation::Unknown { .. }));
    let mut late = input.clone(); late.settlements[1].recorded_ms = 190;
    let earlier = compare(&source(), &late, 180).unwrap();
    assert!(matches!(earlier.comparison, Reconciliation::Unknown { .. }));
    assert_eq!(compare(&source(), &late, 200).unwrap().comparison, frozen.comparison);
    assert_ne!(compare(&source(), &late, 200).unwrap().input_fingerprint, frozen.input_fingerprint);
    let mut old_cutoff = source(); old_cutoff.cutoff_ms = Some(130);
    assert!(matches!(compare(&old_cutoff, &input, 180).unwrap().comparison, Reconciliation::Unknown { .. }));
    assert_eq!(compare(&source(), &input, 180).unwrap(), frozen, "later independent comparison cannot mutate frozen value");
}

#[test]
fn absent_cutoff_amount_or_incomplete_evidence_never_becomes_zero_or_actual_cash() {
    let mut input = facts(vec![row(10, "98")]);
    input.complete = false;
    assert!(matches!(compare(&source(), &input, 180).unwrap().comparison, Reconciliation::Unknown { .. }));
    input.complete = true;
    let mut stated = source(); stated.cutoff_ms = None;
    assert!(matches!(compare(&stated, &input, 180).unwrap().comparison, Reconciliation::Unknown { .. }));
    stated = source(); stated.amount = None;
    assert!(matches!(compare(&stated, &input, 180).unwrap().comparison, Reconciliation::Unknown { .. }));
    input.settlements[0].wire.status = "pending".into();
    assert!(matches!(compare(&source(), &input, 180).unwrap().comparison, Reconciliation::Unknown { .. }));
    input.settlements[0].terminated = true;
    assert!(compare(&source(), &input, 180).is_err());
}

#[test]
fn identity_binding_duplicates_and_mixed_merge_claims_fail_closed() {
    let input = facts(vec![row(10, "98")]);
    for field in 0..6 {
        let mut bad = input.clone(); let row = &mut bad.settlements[0];
        match field {
            0 => row.order.owner = id(99), 1 => row.order.account = id(99),
            2 => row.order.profile_id = Some(id(99)), 3 => row.cash.account = id(99),
            4 => row.cash_amount = "100".parse().unwrap(), _ => row.cash_effective_ms = 141,
        }
        assert!(compare(&source(), &bad, 180).is_err(), "field {field}");
    }
    let mut duplicate = input.clone(); duplicate.settlements.push(duplicate.settlements[0].clone()); duplicate.complete = false;
    assert!(compare(&source(), &duplicate, 180).is_err());
    let mut double_cash = facts(vec![row(10, "98"), row(11, "98")]);
    assert!(compare(&source(), &double_cash, 180).is_err());
    double_cash = merged(); double_cash.settlements[1].wire.merge = None;
    double_cash.settlements[1].cash_amount = "38".parse().unwrap();
    assert!(compare(&source(), &double_cash, 180).is_err());
}

#[test]
fn source_times_are_text_and_actual_decimal_above_js_precision_is_exact() {
    let mut stated = source(); stated.amount = Some("9007199254740993.01".parse().unwrap());
    let mut actual = row(10, "9007199254740993.02");
    actual.confirmation.confirmed_value = Some("9007199254740993.02".parse().unwrap());
    let result = compare(&stated, &facts(vec![actual]), 180).unwrap();
    assert_eq!(result.comparison, Reconciliation::Difference {
        derived: "9007199254740993.02".parse().unwrap(), stated: "9007199254740993.01".parse().unwrap(), difference: "0.01".parse().unwrap() });
    let wire = serde_json::to_value(&stated).unwrap();
    assert_eq!(wire["cutoff_ms"], "150"); assert_eq!(wire["collected_ms"], "160");
    let mut numeric = wire.clone(); numeric["cutoff_ms"] = serde_json::json!(150);
    assert!(serde_json::from_value::<Source>(numeric).is_err());
    let mut null = stated.clone(); null.cutoff_ms = None; null.amount = None;
    assert_eq!(serde_json::from_value::<Source>(serde_json::to_value(&null).unwrap()).unwrap(), null);
    let output = serde_json::to_value(result).unwrap();
    assert!(output["knowledge_end"].is_string());
    assert_eq!(output["amounts"][0]["settlement_ms"], "140");
    assert_eq!(output["amounts"][0]["confirmation_ms"], "110");
}

#[test]
fn later_cash_correction_does_not_claim_archived_binding_is_current() {
    let input = facts(vec![row(10, "98")]);
    let frozen = compare(&source(), &input, 180).unwrap();
    let mut current = input.clone(); current.settlements[0].cash_current = false;
    let after = compare(&source(), &current, 200).unwrap();
    assert!(matches!(after.comparison, Reconciliation::Unknown { .. }));
    assert_ne!(after.input_fingerprint, frozen.input_fingerprint);
    assert_eq!(compare(&source(), &input, 180).unwrap(), frozen);
}

#[test]
fn exact_merge_sum_overflow_fails_without_rounding_or_fallback() {
    let mut input = merged();
    for row in &mut input.settlements {
        row.wire.actual_amount = Some("79228162514264337593543950334".parse().unwrap());
        row.wire.merge.as_mut().unwrap().total_actual_amount = "79228162514264337593543950335".parse().unwrap();
        row.cash_amount = "79228162514264337593543950335".parse().unwrap();
    }
    assert!(compare(&source(), &input, 180).is_err());
}

#[test]
fn merge_preserves_explicit_fee_allocations_and_rejects_fee_or_direction_conflicts() {
    let mut input = merged();
    for (index, row) in input.settlements.iter_mut().enumerate() {
        row.wire.merge.as_mut().unwrap().total_fee_amount = Some("3".parse().unwrap());
        row.wire.fee_amount = Some(if index == 0 { "1" } else { "2" }.parse().unwrap());
    }
    let result = compare(&source(), &input, 180).unwrap();
    assert_eq!(result.comparison, Reconciliation::Matched { derived: "98".parse().unwrap() });
    assert_eq!(result.amounts[0].fee_amount.unwrap().to_string(), "1");
    assert_eq!(result.amounts[1].fee_amount.unwrap().to_string(), "2");
    let mut fee_mismatch = input.clone(); fee_mismatch.settlements[1].wire.fee_amount = Some("1".parse().unwrap());
    assert!(compare(&source(), &fee_mismatch, 180).is_err());
    let mut unknown_fee = input.clone(); unknown_fee.settlements[1].wire.fee_amount = None;
    assert!(compare(&source(), &unknown_fee, 180).is_err());
    let mut opposite = input; opposite.settlements[1].order.kind = FundOrderKind::Subscribe;
    opposite.settlements[1].cash_amount = "-98".parse().unwrap();
    assert!(compare(&source(), &opposite, 180).is_err());
}
