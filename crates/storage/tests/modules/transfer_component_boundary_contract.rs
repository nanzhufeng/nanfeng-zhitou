use super::*;
use nanfeng_storage::{financial_summary as s, ledger_workflow::{Input, Ledger}, portfolio_returns::scoped as r};

#[test]
fn paired_transfer_principal_is_component_flow_not_account_profit_and_reopens() {
    run_transfer(true);
}

#[test]
fn zero_fee_transfer_has_zero_principal_contribution_at_each_account_boundary() {
    run_transfer(false);
}

fn run_transfer(costs: bool) {
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let p = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&p, "synthetic", &session(&p)).unwrap();
    let mut l = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let d = |v: &str| v.parse::<nanfeng_core::decimal::DecimalValue>().unwrap();
    let mut accounts = vec![];
    for (label, opening) in [("transfer source", "1000"), ("transfer destination", "500")] {
        let a = l.preview_mapped(Input::Account { label: label.into(), opening: d(opening), opening_ms: 10,
            evidence: "independent synthetic opening".into() }, 100, Some("USD".into()), None).unwrap();
        accounts.push(l.confirm(&a.token, 101).unwrap().result.account.id);
    }
    let sp = l.prepare_fund_portfolio_scope(nanfeng_storage::fund_portfolio::Draft {
        label: "both ends of transfer".into(), cash_accounts: accounts.clone(), groups: vec![],
        reason: "explicit two-account boundary".into() }, 110).unwrap();
    let scope = l.finish_fund_portfolio_scope(&sp, true, 111).unwrap().unwrap();
    let mut recorded = 410;
    for (account, amount, at, evidence) in [(&accounts[0], if costs { "-105" } else { "-100" }, 300, "principal 100 and actual bank debit"),
        (&accounts[1], "100", 300, "same transfer principal credit"), (&accounts[1], "20", 310, "independent actual interest receipt")] {
        let event = l.preview(Input::Cash { account: account.clone(), amount: d(amount), effective_ms: at,
            order: 1, evidence: evidence.into() }, recorded).unwrap();
        l.confirm(&event.token, recorded + 1).unwrap();
        recorded += 2;
    }
    let query = r::Query { summary: s::Query { currency: "USD".into(), at_ms: 400, known_ms: 450,
        market_offset: 0, market_max_age: 1000, fx_max_age: 1000, valuation_policy: s::ValuationPolicy::FundAssetsV3,
        fund_scope: Some(s::FundScopeQuery { id: scope.id, nav_max_age_ms: 1000 }) }, from_ms: 200 };
    let mut draft = r::Draft { query, choices: vec![], points: vec![], reviewed: true,
        approximate_requested: false, reason: "independent principal and actual interest gold".into() };
    let raw = l.prepare_portfolio_return(draft.clone(), 451).unwrap();
    let debit = raw.report.sources.flows.iter().find(|f| f.account == accounts[0]).unwrap();
    let credit = raw.report.sources.flows.iter().find(|f| f.amount == d("100")).unwrap();
    let fee_tax = r::FeeTaxInput { currency: "USD".into(), principal: d("100"), fee: d("2"), tax: d("3"),
        evidence: "synthetic independent paired bank receipts".into() };
    draft.choices = raw.report.sources.flows.iter().map(|f| r::Choice { id: f.id.clone(),
        kind: if f.id == debit.id || f.id == credit.id { r::Kind::Pair {
            other: if f.id == debit.id { credit.id.clone() } else { debit.id.clone() }, zero_fees_confirmed: !costs,
            fee_tax: costs.then_some(fee_tax.clone()) } } else { r::Kind::Within { category: r::IncomeExpense::Interest,
                source_ref: "synthetic actual interest receipt".into(), not_transfer_confirmed: true } },
        reason: "owner reviewed exact transfer and interest identities".into() }).collect();
    let preview = l.prepare_portfolio_return(draft, 452).unwrap();
    // Independent endpoint check precedes any attribution: 1500 -> 1515, external zero.
    assert_eq!(preview.report.sources.opening.total, Some(d("1500")));
    assert_eq!(preview.report.sources.closing.total, Some(d(if costs { "1515" } else { "1520" })));
    assert_eq!(preview.report.result.money_pnl, Some(d(if costs { "15" } else { "20" })));
    let frozen = l.finish_portfolio_return(&preview, true, 453).unwrap().unwrap();
    let frozen_bytes = serde_json::to_vec(&frozen).unwrap();
    let contribution = l.portfolio_return_contribution(&frozen.id).unwrap();
    assert_eq!(contribution.version, "frozen-money-contribution-v3-paired-boundaries");
    assert_eq!(contribution.total_money_contribution, Some(d(if costs { "15" } else { "20" })));
    for (account, gold) in [(&accounts[0], if costs { "-5" } else { "0" }), (&accounts[1], "20")] {
        let item = contribution.components.iter().find(|c| c.component_id == format!("account:{account}")).unwrap();
        assert_eq!(item.money_contribution, Some(d(gold)), "transfer principal is a flow across the component boundary");
    }
    let fx = contribution.account_fx_split.as_ref().unwrap();
    assert!(fx.issue.is_none(), "{:?}", fx.issue);
    assert_eq!(fx.native_change_at_closing_rate, contribution.total_money_contribution);
    assert_eq!(fx.fx_change, Some(d("0")));
    if !costs {
        // Selecting one end makes its principal external, even when the other
        // account exists in this database. Pair is not a scope-wide exemption.
        for (index, gold) in [(0, "0"), (1, "20")] {
            let sp = l.prepare_fund_portfolio_scope(nanfeng_storage::fund_portfolio::Draft {
                label: "single transfer end".into(), cash_accounts: vec![accounts[index].clone()], groups: vec![],
                reason: "independent one-account boundary".into() }, 454).unwrap();
            let scope = l.finish_fund_portfolio_scope(&sp, true, 455).unwrap().unwrap();
            let mut draft = preview.report.draft.clone();
            draft.query.summary.fund_scope.as_mut().unwrap().id = scope.id;
            draft.choices.retain(|c| preview.report.sources.flows.iter().any(|f| f.id == c.id && f.account == accounts[index]));
            for c in &mut draft.choices { if matches!(c.kind, r::Kind::Pair { .. }) { c.kind = r::Kind::External; } }
            let single = l.prepare_portfolio_return(draft, 456).unwrap();
            assert_eq!(single.report.result.money_pnl, Some(d(gold)));
            let sf = l.finish_portfolio_return(&single, true, 457).unwrap().unwrap();
            assert!(sf.contribution_version.is_none());
            let sc = l.portfolio_return_contribution(&sf.id).unwrap();
            assert_eq!(sc.total_money_contribution, Some(d(gold)));
            assert_eq!(sc.components[0].money_contribution, Some(d(gold)));
        }
    }
    let history = serde_json::to_vec(&l.portfolio_return_history().unwrap()).unwrap();
    let backup = l.backup_finance(&root.path().join("backup")).unwrap();
    let code = l.reveal_recovery(&backup.id).unwrap();
    let package = std::fs::read(&backup.package_path).unwrap();
    drop(l);
    let mut l = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    assert_eq!(l.portfolio_return_contribution(&frozen.id).unwrap(), contribution);
    assert_eq!(serde_json::to_vec(&l.portfolio_return_by_id(&frozen.id).unwrap()).unwrap(), frozen_bytes);
    assert_eq!(serde_json::to_vec(&l.portfolio_return_history().unwrap()).unwrap(), history);
    drop(l);
    let recovered = root.path().join("recovered");
    let (pending, rp) = nanfeng_storage::financial_recovery::prepare(&recovered, &grant, &package, &code, 470).unwrap();
    let (mut l, workspace) = pending.confirm(&rp.token, &grant, keys.clone(), 471).unwrap();
    assert_eq!(l.portfolio_return_contribution(&frozen.id).unwrap(), contribution);
    assert_eq!(serde_json::to_vec(&l.portfolio_return_by_id(&frozen.id).unwrap()).unwrap(), frozen_bytes);
    assert!(l.finish_portfolio_return(&preview, true, 472).unwrap_err().contains("恢复工作区只读"));
    drop(l);
    let mut l = nanfeng_storage::financial_recovery::open(&recovered, &workspace.id, &grant, keys, 480).unwrap();
    assert_eq!(l.portfolio_return_contribution(&frozen.id).unwrap(), contribution);
    assert_eq!(serde_json::to_vec(&l.portfolio_return_history().unwrap()).unwrap(), history);
}
