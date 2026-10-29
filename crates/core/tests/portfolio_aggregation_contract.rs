use nanfeng_core::{events::AccountContext, fx_reporting::FxInputs, portfolio_aggregation::*};
fn id(n: u32) -> String {
    format!("{n:032x}")
}
#[path = "support/portfolio_aggregation_fixture.rs"]
mod fixture;
#[test]
fn explicit_missing_member_is_blocked_instead_of_omitted_from_total() {
    let member = MemberSelection {
        context: AccountContext {
            owner: id(15000),
            account: id(30000),
            currency: "USD".into(),
        },
        fx_snapshot_id: id(30001),
        holdings_complete: true,
        evidence: "synthetic full account scope".into(),
    };
    let q = AggregateRequest {
        owner: id(15000),
        report_currency: "EUR".into(),
        from_ms: 0,
        at_ms: 100,
        known_ms: 200,
        max_fx_age_ms: 1000,
        members: vec![member.clone()],
        boundary: TransferBoundary::NoInternalTransfers {
            evidence: "synthetic reviewed no transfers".into(),
        },
    };
    let i = AggregateInputs {
        members: vec![AccountInput {
            selection: member,
            account: None,
            currency: None,
            snapshot: None,
            source_issues: vec![],
        }],
        fx: FxInputs {
            rates: vec![],
            contexts: vec![],
        },
    };
    let r = aggregate(&q, &i).unwrap();
    assert_eq!(r.status, AggregateStatus::Blocked);
    assert!(r.holding_total.is_none());
    assert!(r.cash_total.is_none());
    assert!(r.money_pnl.is_none());
    assert_eq!(r.members.len(), 1);
    assert!(r.members[0].issues.iter().any(|s| s == "account_missing"));
}
#[test]
fn two_currency_accounts_keep_native_snapshots_and_exact_separate_totals() {
    let q = fixture::request();
    let i = fixture::inputs();
    let before = i.clone();
    let r = aggregate(&q, &i).unwrap();
    assert_eq!(r.status, AggregateStatus::Ready, "{:?}", r.issues);
    assert_eq!(r.holding_total.unwrap().to_string(), "3562.5");
    assert_eq!(r.cash_total.unwrap().to_string(), "590");
    assert_eq!(r.money_pnl.unwrap().to_string(), "352.5");
    assert_eq!(r.inputs, i);
    assert_eq!(i, before);
    assert!(!r.combined_rate_available);
    assert!(!r.writes_financial_facts);
    assert_eq!(r.members.len(), 2);
}
#[test]
fn incomplete_member_or_component_never_publishes_any_portfolio_total() {
    for case in ["member", "holdings", "cash", "returns", "coverage"] {
        let mut i = fixture::inputs();
        let mut q = fixture::request();
        match case {
            "member" => i.members[1].snapshot = None,
            "coverage" => {
                q.members[1].holdings_complete = false;
                i.members[1].selection = q.members[1].clone();
            }
            _ => {
                let origin = &mut i.members[1].snapshot.as_mut().unwrap().report;
                let mut req = origin.request.clone();
                let mut inputs = origin.inputs.clone();
                match case {
                    "holdings" => {
                        req.holding_snapshots.clear();
                        inputs.holdings.clear();
                    }
                    "cash" => {
                        req.cash.clear();
                        inputs.cash.clear();
                    }
                    _ => {
                        req.returns.clear();
                        inputs.returns.clear();
                    }
                }
                *origin = nanfeng_core::fx_reporting::report(&req, &inputs).unwrap();
            }
        }
        let r = aggregate(&q, &i).unwrap();
        assert_eq!(r.status, AggregateStatus::Blocked, "{case}");
        assert!(r.holding_total.is_none() && r.cash_total.is_none() && r.money_pnl.is_none());
        assert!(!r.members[1].issues.is_empty());
    }
}
#[test]
fn foreign_owner_duplicate_members_and_mixed_account_snapshots_are_rejected() {
    let mut i = fixture::inputs();
    let mut q = fixture::request();
    q.members[1].context.owner = id(999);
    i.members[1].selection = q.members[1].clone();
    let r = aggregate(&q, &i).unwrap();
    assert_eq!(r.status, AggregateStatus::Blocked);
    assert!(r.inputs.members[1].snapshot.is_none());
    assert!(r.inputs.members[1].account.is_none());
    let mut q = fixture::request();
    q.members.push(q.members[0].clone());
    assert!(aggregate(&q, &fixture::inputs()).is_err());
    let mut i = fixture::inputs();
    i.members[1].snapshot.as_mut().unwrap().report = fixture::account_report(0);
    assert!(
        aggregate(&fixture::request(), &i).unwrap().members[1]
            .issues
            .iter()
            .any(|s| s == "snapshot_contains_other_accounts")
    );
}
#[test]
fn cutoff_period_and_reporting_currency_mismatch_block_all_totals() {
    for case in ["business", "knowledge", "period", "currency"] {
        let mut q = fixture::request();
        match case {
            "business" => q.at_ms += 1,
            "knowledge" => q.known_ms += 1,
            "period" => q.from_ms += 1,
            _ => q.report_currency = "USD".into(),
        };
        let r = aggregate(&q, &fixture::inputs()).unwrap();
        assert_eq!(r.status, AggregateStatus::Blocked);
        assert!(r.cash_total.is_none());
    }
}
#[test]
fn uncertain_transfer_boundary_keeps_account_values_but_blocks_portfolio_claim() {
    let mut q = fixture::request();
    q.boundary = TransferBoundary::Unknown;
    let r = aggregate(&q, &fixture::inputs()).unwrap();
    assert_eq!(r.status, AggregateStatus::Blocked);
    assert!(r.members.iter().all(|m| m.converted.is_some()));
    assert!(r.money_pnl.is_none());
    assert!(!r.combined_rate_available);
}
#[test]
fn late_fx_conflict_or_unknown_calendar_is_not_hidden_by_other_ready_accounts() {
    for case in ["missing", "conflict", "calendar", "future"] {
        let mut i = fixture::inputs();
        match case {
            "missing" => i.fx.rates.clear(),
            "calendar" => i.fx.contexts[1].market_date = "1970-01-03".into(),
            _ => {
                let mut r = i.fx.rates[1].clone();
                r.id = id(31350);
                r.rate = Some("0.8".parse().unwrap());
                if case == "future" {
                    r.recorded_ms = fixture::KNOWN + 1;
                }
                i.fx.rates.push(r);
            }
        }
        let r = aggregate(&fixture::request(), &i).unwrap();
        if case == "future" {
            assert_eq!(r.status, AggregateStatus::Ready);
        } else {
            assert_eq!(r.status, AggregateStatus::Blocked);
            assert!(r.holding_total.is_none());
            assert!(r.members[1].issues.is_empty());
        }
    }
}
#[test]
fn invalid_source_and_closing_asset_mismatch_do_not_become_complete_account() {
    let mut i = fixture::inputs();
    i.members[0].snapshot.as_mut().unwrap().report.cash_total = Some("999".parse().unwrap());
    assert!(
        aggregate(&fixture::request(), &i).unwrap().members[0]
            .issues
            .iter()
            .any(|s| s == "account_snapshot_invalid")
    );
    let mut i = fixture::inputs();
    let r = &mut i.members[0].snapshot.as_mut().unwrap().report;
    let mut inputs = r.inputs.clone();
    inputs.cash[0].spec.opening.as_mut().unwrap().amount = "101".parse().unwrap();
    let mut q = r.request.clone();
    q.cash[0] = inputs.cash[0].spec.clone();
    *r = nanfeng_core::fx_reporting::report(&q, &inputs).unwrap();
    let r = aggregate(&fixture::request(), &i).unwrap();
    assert!(
        r.members[0]
            .issues
            .iter()
            .any(|s| s == "closing_valuation_does_not_match_account_assets")
    );
    assert!(r.money_pnl.is_none());
}
