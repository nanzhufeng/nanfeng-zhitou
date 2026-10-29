use nanfeng_core::contribution_attribution::*;

#[test]
fn paid_dividend_correction_requires_exact_bounded_proof_and_preserves_default_income() {
 let d=|s:&str|s.parse().unwrap();
 let paid=DeclaredDividendItem{cash_event_id:"paid-cash".into(),account:"account-a".into(),at_ms:140,source_ref:"a".repeat(64),native_currency:"USD".into(),native_amount:d("8.75"),report_currency:"USD".into(),amount:d("8.75"),fx_observation_ids:vec![],fx_context_ids:vec![]};
 let correction=DeclaredDividendItem{cash_event_id:"b".repeat(32),at_ms:150,source_ref:"b".repeat(64),native_amount:d("-8.75"),amount:d("-8.75"),..paid.clone()};
 let proof=PaidDividendCorrectionProof{cash_event_id:correction.cash_event_id.clone(),source_ref:correction.source_ref.clone(),original_paid_receipt:paid.source_ref.clone(),account:paid.account.clone(),currency:"USD".into(),original_net:d("8.75")};
 let old=declared_dividend_cash("frozen-old",100,200,"USD",vec![paid.clone()],None);
 assert_eq!(old.total,Some(d("8.75")));assert_eq!(old.version,DECLARED_DIVIDEND_VERSION);
 assert!(declared_dividend_cash("frozen",100,200,"USD",vec![paid.clone(),correction.clone()],None).total.is_none());
 assert!(declared_interest_cash("frozen",100,200,"USD",vec![correction.clone()],None).total.is_none());
 fn checked(items:Vec<DeclaredDividendItem>,proofs:&[PaidDividendCorrectionProof])->DeclaredDividendReport{declared_dividend_cash_with_paid_corrections("frozen",100,200,"USD",items,None,proofs)}
 let result=checked(vec![paid.clone(),correction.clone()],std::slice::from_ref(&proof));
 assert_eq!(result.total,Some(d("0")));assert_eq!(result.items.len(),2);assert_eq!(result.version,DECLARED_PAID_DIVIDEND_CORRECTION_VERSION);
 // A scoped interval may include only the later correction; it remains signed.
 assert_eq!(checked(vec![correction.clone()],std::slice::from_ref(&proof)).total,Some(d("-8.75")));
 for invalid in [
  PaidDividendCorrectionProof{account:"other".into(),..proof.clone()},
  PaidDividendCorrectionProof{currency:"EUR".into(),..proof.clone()},
  PaidDividendCorrectionProof{source_ref:"c".repeat(64),..proof.clone()},
  PaidDividendCorrectionProof{original_paid_receipt:proof.source_ref.clone(),..proof.clone()},
  PaidDividendCorrectionProof{original_net:d("8"),..proof.clone()},
 ]{assert!(checked(vec![paid.clone(),correction.clone()],&[invalid]).total.is_none())}
 assert!(checked(vec![paid.clone(),correction.clone()],&[proof.clone(),proof.clone()]).total.is_none());
 assert!(checked(vec![paid.clone()],std::slice::from_ref(&proof)).total.is_none());
 let extra=DeclaredDividendItem{cash_event_id:"c".repeat(32),source_ref:"c".repeat(64),native_amount:d("-1"),amount:d("-1"),..correction.clone()};
 let extra_proof=PaidDividendCorrectionProof{cash_event_id:extra.cash_event_id.clone(),source_ref:extra.source_ref.clone(),..proof.clone()};
 assert!(checked(vec![correction,extra],&[proof,extra_proof]).total.is_none());
 assert_eq!(declared_dividend_cash("frozen-old",100,200,"USD",vec![paid],None),old);
}

#[test]
fn declared_dividend_cash_is_a_proven_subtotal_only_with_original_cash_and_fx() {
    let d = |s: &str| s.parse().unwrap();
    let item = DeclaredDividendItem {
        cash_event_id: "cash-a".into(), account: "account-a".into(), at_ms: 150,
        source_ref: "owner-reviewed-original-row-a".into(), native_currency: "CNY".into(),
        native_amount: d("3"), report_currency: "CNY".into(), amount: d("3"),
        fx_observation_ids: vec![], fx_context_ids: vec![],
    };
    let report = |items, issue| declared_dividend_cash("frozen-a", 100, 200, "CNY", items, issue);
    let proven = report(vec![item.clone()], None);
    assert_eq!(proven.status, DeclaredDividendStatus::ProvenCashDeclarations);
    assert_eq!(proven.total.unwrap().to_string(), "3");
    for invalid in [
        vec![],
        vec![item.clone(), item.clone()],
        vec![DeclaredDividendItem { at_ms: 100, ..item.clone() }],
        vec![DeclaredDividendItem { amount: d("2"), ..item.clone() }],
        vec![DeclaredDividendItem { source_ref: "".into(), ..item.clone() }],
        vec![DeclaredDividendItem { native_currency: "USD".into(), ..item.clone() }],
    ] {
        let unknown = report(invalid, None);
        assert_eq!(unknown.status, DeclaredDividendStatus::Unknown);
        assert!(unknown.total.is_none());
        assert!(unknown.items.is_empty());
    }
    assert_eq!(report(vec![item], Some("declared_dividend_fx_missing")).status, DeclaredDividendStatus::Unknown);
}

#[test]
fn declared_interest_cash_is_separate_and_requires_original_cash_proof() {
    let d = |s: &str| s.parse().unwrap();
    let item = DeclaredDividendItem {
        cash_event_id: "interest-cash-a".into(), account: "account-a".into(), at_ms: 150,
        source_ref: "owner-reviewed-interest-row".into(), native_currency: "CNY".into(),
        native_amount: d("3"), report_currency: "CNY".into(), amount: d("3"),
        fx_observation_ids: vec![], fx_context_ids: vec![],
    };
    let proven = declared_interest_cash("frozen-a", 100, 200, "CNY", vec![item.clone()], None);
    assert_eq!(proven.version, DECLARED_INTEREST_VERSION);
    assert_eq!(proven.status, DeclaredDividendStatus::ProvenCashDeclarations);
    assert_eq!(proven.total.unwrap().to_string(), "3");
    for invalid in [vec![], vec![item.clone(), item.clone()],
        vec![DeclaredDividendItem { source_ref: "".into(), ..item.clone() }],
        vec![DeclaredDividendItem { native_currency: "USD".into(), ..item.clone() }]] {
        let unknown = declared_interest_cash("frozen-a", 100, 200, "CNY", invalid, None);
        assert_eq!(unknown.status, DeclaredDividendStatus::Unknown);
        assert!(unknown.total.is_none());
    }
}

#[test]
fn declared_fee_tax_cash_requires_negative_originals_and_complete_frozen_fx() {
    let d = |s: &str| s.parse().unwrap();
    let fee = DeclaredExpenseItem {
        cash_event_id: "fee-cash-a".into(), account: "account-a".into(), at_ms: 150,
        category: DeclaredExpenseKind::Fee, source_ref: "owner-reviewed-fee-row".into(),
        native_currency: "CNY".into(), native_amount: d("-2"),
        report_currency: "CNY".into(), amount: d("-2"),
        fx_observation_ids: vec![], fx_context_ids: vec![],
    };
    let tax = DeclaredExpenseItem {
        cash_event_id: "tax-cash-b".into(), category: DeclaredExpenseKind::Tax,
        native_amount: d("-1"), amount: d("-1"), ..fee.clone()
    };
    let report = |items, issue| declared_fee_tax_cash("frozen-a", 100, 200, "CNY", items, issue);
    let proven = report(vec![fee.clone(), tax.clone()], None);
    assert_eq!(proven.version, DECLARED_FEE_TAX_VERSION);
    assert_eq!(proven.status, DeclaredExpenseStatus::ProvenCashDeclarations);
    assert_eq!(proven.total, Some(d("-3")));
    assert_eq!(proven.items.len(), 2);
    for invalid in [
        vec![], vec![fee.clone(), fee.clone()],
        vec![DeclaredExpenseItem { source_ref: "".into(), ..fee.clone() }],
        vec![DeclaredExpenseItem { at_ms: 100, ..fee.clone() }],
        vec![DeclaredExpenseItem { native_amount: d("2"), ..fee.clone() }],
        vec![DeclaredExpenseItem { amount: d("-3"), ..fee.clone() }],
        vec![DeclaredExpenseItem { native_currency: "USD".into(), ..fee.clone() }],
    ] {
        let unknown = report(invalid, None);
        assert_eq!(unknown.status, DeclaredExpenseStatus::Unknown);
        assert!(unknown.total.is_none());
        assert!(unknown.items.is_empty());
    }
    assert_eq!(report(vec![fee, tax], Some("declared_fee_tax_fx_missing")).status, DeclaredExpenseStatus::Unknown);
}

#[test]
fn settled_term_interest_is_independent_and_rejects_unproven_inputs() {
    let d = |s: &str| s.parse().unwrap();
    let item = TermInterestItem {
        deposit_id: "deposit-a".into(), settlement_id: "settlement-a".into(),
        account: "account-a".into(), settled_ms: 150, native_currency: "CNY".into(),
        native_interest: d("3"), native_tax: d("1"), native_penalty: d("0"),
        native_net_interest: d("2"), report_currency: "CNY".into(), amount: d("2"),
        fx_observation_ids: vec![], fx_context_ids: vec![],
    };
    let report = |items, issue| settled_term_interest("frozen-a", 100, 200, "CNY", items, issue);
    let proven = report(vec![item.clone()], None);
    assert_eq!(proven.status, TermInterestStatus::ProvenSettlements);
    assert_eq!(proven.total.unwrap().to_string(), "2");
    assert_eq!(report(vec![], None).status, TermInterestStatus::Unknown);
    assert_eq!(report(vec![item.clone(), item.clone()], None).status, TermInterestStatus::Unknown);
    assert_eq!(report(vec![TermInterestItem { settled_ms: 100, ..item.clone() }], None).status, TermInterestStatus::Unknown);
    assert_eq!(report(vec![TermInterestItem { native_net_interest: d("3"), ..item.clone() }], None).status, TermInterestStatus::Unknown);
    assert_eq!(report(vec![item.clone()], Some("term_interest_source_invalid")).status, TermInterestStatus::Unknown);
    assert_eq!(report(vec![TermInterestItem { native_currency: "USD".into(), fx_observation_ids: vec![], fx_context_ids: vec![], ..item }], None).status, TermInterestStatus::Unknown);
}

#[test]
fn frozen_trade_cost_is_independent_and_requires_complete_original_proof() {
    use nanfeng_core::trade_executions::{TradeExecution, TradeSide};
    let d = |s: &str| s.parse().unwrap();
    let trade = TradeExecution {
        id: "11111111111111111111111111111111".into(), owner: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into(), account: "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb".into(),
        catalog: "cccccccccccccccccccccccccccccccc".into(), instrument: "dddddddddddddddddddddddddddddddd".into(),
        listing: "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee".into(), listing_revision: 1, side: TradeSide::Buy,
        quantity: d("1"), execution_price: d("10"), fee: d("2"), tax: d("3"),
        currency: "CNY".into(), trade_ms: 150, settlement_ms: 150,
        recorded_ms: 160, source: "synthetic".into(), dedup_id: "source-a".into(),
        source_version: "v1".into(), reverses: None,
    };
    let item = TradeCostItem {
        trade_id: trade.id.clone(), account: trade.account.clone(), at_ms: 150,
        native_currency: "CNY".into(), native_fee: d("2"), native_tax: d("3"),
        report_currency: "CNY".into(), amount: d("-5"),
        fx_observation_ids: vec![], fx_context_ids: vec![],
    };
    let accounts = vec![trade.account.clone()];
    let report = |trades: &[TradeExecution], items: Vec<TradeCostItem>, known| {
        confirmed_trade_cost("frozen-a", "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", 100, 200, known, "CNY", &accounts, trades, items)
    };
    let proven = report(&[trade.clone()], vec![item.clone()], 200);
    assert_eq!(proven.status, TradeCostStatus::ProvenTrades);
    assert_eq!(proven.total.unwrap().to_string(), "-5");
    let unknown = |trades: &[TradeExecution], items, known| {
        let result = report(trades, items, known);
        assert_eq!(result.status, TradeCostStatus::Unknown);
        assert!(result.total.is_none());
        assert!(result.items.is_empty());
    };
    unknown(&[trade.clone()], vec![], 200);
    unknown(&[trade.clone()], vec![item.clone(), item.clone()], 200);
    unknown(&[trade.clone(), trade.clone()], vec![item.clone()], 200);
    unknown(&[trade.clone()], vec![TradeCostItem { amount: d("-4"), ..item.clone() }], 200);
    let late = TradeExecution { recorded_ms: 210, ..trade.clone() };
    unknown(&[late], vec![item.clone()], 200);
    let mut outside = trade.clone(); outside.account = "ffffffffffffffffffffffffffffffff".into();
    unknown(&[outside], vec![item.clone()], 200);
    let mut reversal = trade.clone();
    reversal.id = "22222222222222222222222222222222".into(); reversal.dedup_id = "reverse-source-a".into();
    reversal.reverses = Some(trade.id.clone()); reversal.recorded_ms = 180;
    unknown(&[trade.clone(), reversal.clone()], vec![item.clone()], 200);
    let later_reversal = TradeExecution { recorded_ms: 210, ..reversal };
    assert_eq!(report(&[trade.clone(), later_reversal], vec![item.clone()], 200).status, TradeCostStatus::ProvenTrades);
    let cross = TradeCostItem { native_currency: "USD".into(), report_currency: "EUR".into(),
        amount: d("-4.5"), fx_observation_ids: vec!["fx-a".into()],
        fx_context_ids: vec!["fx-context-a".into()], ..item.clone() };
    let usd = TradeExecution { currency: "USD".into(), ..trade.clone() };
    let cross_report = confirmed_trade_cost("frozen-a", "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", 100, 200, 200, "EUR", &accounts, &[usd.clone()], vec![cross.clone()]);
    assert_eq!(cross_report.total.unwrap().to_string(), "-4.5");
    unknown(&[usd], vec![TradeCostItem { native_currency: "USD".into(), report_currency: "CNY".into(), fx_observation_ids: vec![], fx_context_ids: vec![], ..item.clone() }], 200);
    let huge = TradeExecution { fee: d("79228162514264337593543950335"), tax: d("1"), ..trade };
    unknown(&[huge], vec![item], 200);
}

#[test]
fn confirmed_transfer_cost_requires_original_pair_and_fx_proof_before_reporting_a_subset() {
    let item = TransferCostItem {
        debit_id: "debit-a".into(), credit_id: "credit-a".into(), at_ms: 150,
        native_currency: "USD".into(), native_fee: "-2".parse().unwrap(),
        native_tax: "-3".parse().unwrap(), report_currency: "EUR".into(),
        amount: "-4.5".parse().unwrap(), fx_observation_ids: vec!["fx-1".into()],
        fx_context_ids: vec![],
    };
    let report = confirmed_transfer_cost("frozen-a", 100, 200, "EUR", vec![item.clone()]);
    assert_eq!(report.status, TransferCostStatus::ProvenPairs);
    assert_eq!(report.total.unwrap().to_string(), "-4.5");
    assert_eq!(report.items.len(), 1);

    let missing = confirmed_transfer_cost("frozen-a", 100, 200, "EUR", vec![]);
    assert_eq!(missing.status, TransferCostStatus::Unknown);
    assert!(missing.total.is_none());

    for invalid in [
        vec![item.clone(), item.clone()],
        vec![TransferCostItem { fx_observation_ids: vec![], ..item.clone() }],
        vec![TransferCostItem { amount: "4.5".parse().unwrap(), ..item.clone() }],
        vec![TransferCostItem { at_ms: 201, ..item.clone() }],
    ] {
        let rejected = confirmed_transfer_cost("frozen-a", 100, 200, "EUR", invalid);
        assert_eq!(rejected.status, TransferCostStatus::Unknown);
        assert!(rejected.total.is_none());
        assert!(rejected.items.is_empty());
    }
}

fn value(id: &str, at_ms: i64, amount: &str) -> FrozenValue {
    FrozenValue {
        snapshot_id: id.into(),
        at_ms,
        report_currency: "USD".into(),
        amount: amount.parse().unwrap(),
    }
}

fn flow(id: &str, at_ms: i64, amount: &str) -> FrozenExternalFlow {
    FrozenExternalFlow {
        flow_id: id.into(),
        at_ms,
        report_currency: "USD".into(),
        amount: amount.parse().unwrap(),
    }
}

#[test]
fn frozen_components_report_exact_money_contribution_without_calling_it_return_or_attribution() {
    let report = calculate(&ContributionRequest {
        owner: "owner-1".into(),
        report_currency: "USD".into(),
        from_ms: 100,
        to_ms: 200,
        components: vec![
            ContributionComponent {
                component_id: "security-a".into(),
                opening: Some(value("open-a", 100, "100")),
                closing: Some(value("close-a", 200, "130")),
                external_flows: vec![flow("deposit-a", 150, "10")],
            },
            ContributionComponent {
                component_id: "security-b".into(),
                opening: Some(value("open-b", 100, "50")),
                closing: Some(value("close-b", 200, "35")),
                external_flows: vec![],
            },
        ],
    });

    assert_eq!(report.status, ContributionStatus::Certified);
    assert_eq!(report.total_money_contribution.unwrap().to_string(), "5");
    assert_eq!(
        report.components[0]
            .money_contribution
            .as_ref()
            .unwrap()
            .to_string(),
        "20"
    );
    assert_eq!(
        report.components[1]
            .money_contribution
            .as_ref()
            .unwrap()
            .to_string(),
        "-15"
    );
    assert!(report
        .components
        .iter()
        .all(|component| component.issue.is_none()));
}

#[test]
fn absent_or_misaligned_frozen_sources_make_the_whole_contribution_report_unavailable() {
    let report = calculate(&ContributionRequest {
        owner: "owner-1".into(),
        report_currency: "USD".into(),
        from_ms: 100,
        to_ms: 200,
        components: vec![ContributionComponent {
            component_id: "security-a".into(),
            opening: Some(value("open-a", 99, "100")),
            closing: None,
            external_flows: vec![flow("late-flow", 201, "10")],
        }],
    });

    assert_eq!(report.status, ContributionStatus::NotAvailable);
    assert!(report.total_money_contribution.is_none());
    assert_eq!(
        report.components[0].issue.as_deref(),
        Some("opening_snapshot_time_mismatch|closing_snapshot_missing|external_flow_outside_interval")
    );
}

#[test]
fn duplicate_external_flow_cannot_be_counted_twice_or_silently_net_out() {
    let report = calculate(&ContributionRequest {
        owner: "owner-1".into(),
        report_currency: "USD".into(),
        from_ms: 100,
        to_ms: 200,
        components: vec![
            ContributionComponent {
                component_id: "security-a".into(),
                opening: Some(value("open-a", 100, "100")),
                closing: Some(value("close-a", 200, "130")),
                external_flows: vec![flow("shared-flow", 150, "10")],
            },
            ContributionComponent {
                component_id: "security-b".into(),
                opening: Some(value("open-b", 100, "10")),
                closing: Some(value("close-b", 200, "10")),
                external_flows: vec![flow("shared-flow", 150, "10")],
            },
        ],
    });

    assert_eq!(report.status, ContributionStatus::NotAvailable);
    assert!(report.total_money_contribution.is_none());
    assert_eq!(
        report.components[1].issue.as_deref(),
        Some("external_flow_id_duplicate")
    );
}

#[test]
fn frozen_money_contribution_marks_unpreserved_return_dimensions_unknown_instead_of_zero() {
    let report = calculate(&ContributionRequest {
        owner: "owner-1".into(),
        report_currency: "USD".into(),
        from_ms: 100,
        to_ms: 200,
        components: vec![ContributionComponent {
            component_id: "account-a".into(),
            opening: Some(value("open-a", 100, "100")),
            closing: Some(value("close-a", 200, "130")),
            external_flows: vec![flow("deposit-a", 150, "10")],
        }],
    });

    assert_eq!(report.version, FROZEN_MONEY_CONTRIBUTION_V2);
    assert_eq!(
        report
            .details
            .iter()
            .find(|detail| detail.kind == ContributionDetailKind::ExternalCashFlow)
            .and_then(|detail| detail.amount)
            .unwrap()
            .to_string(),
        "10"
    );
    for kind in [
        ContributionDetailKind::Realized,
        ContributionDetailKind::Unrealized,
        ContributionDetailKind::Price,
        ContributionDetailKind::Dividend,
        ContributionDetailKind::Fee,
        ContributionDetailKind::Tax,
        ContributionDetailKind::Fx,
    ] {
        let detail = report.details.iter().find(|detail| detail.kind == kind).unwrap();
        assert!(detail.amount.is_none());
        assert_eq!(detail.issue.as_deref(), Some("frozen_return_dimension_not_preserved"));
    }
}

#[test]
fn unavailable_owner_freeze_clears_every_amount_without_changing_its_source_request() {
    let request = ContributionRequest {
        owner: "owner-1".into(),
        report_currency: "USD".into(),
        from_ms: 100,
        to_ms: 200,
        components: vec![ContributionComponent {
            component_id: "account-a".into(),
            opening: Some(value("open-a", 100, "100")),
            closing: Some(value("close-a", 200, "130")),
            external_flows: vec![flow("deposit-a", 150, "10")],
        }],
    };
    let report = unavailable(&request, "frozen_return_not_certified");

    assert_eq!(report.request, request);
    assert_eq!(report.status, ContributionStatus::NotAvailable);
    assert!(report.total_money_contribution.is_none());
    assert!(report.components.iter().all(|component| component.money_contribution.is_none()));
    assert!(report.details.iter().all(|detail| detail.amount.is_none()));
}
