// Disposable authenticated Native fixture; no platform credentials or real financial data.
#[test]
fn native_single_sign_return_wire_confirm_lock_reopen_preserves_frozen_bytes() {
    use crate::ledger::Request as F;
    use nanfeng_core::strict_xirr::{StrictXirrStatus, SINGLE_SIGN_VERSION};
    use nanfeng_storage::{financial_summary as s, fund_portfolio, portfolio_returns::scoped as ret};
    let (_temp, mut r, person) = runtime();
    r.mode = "offline".into();
    let day = 86_400_000i64;
    let d = |value: &str| value.parse::<nanfeng_core::decimal::DecimalValue>().unwrap();
    let l = r.finance.as_mut().unwrap();
    let p = l.preview_mapped(Input::Account { label: "native v3 cash".into(),
        opening: d("100"), opening_ms: 50, evidence: "synthetic independent opening".into() },
        101, Some("CNY".into()), None).unwrap();
    let account = l.confirm(&p.token, 102).unwrap().result.account.id;
    let p = l.prepare_fund_portfolio_scope(fund_portfolio::Draft {
        label: "native v3 scope".into(), cash_accounts: vec![account.clone()], groups: vec![],
        reason: "explicit synthetic cash scope".into() }, 103).unwrap();
    let scope = l.finish_fund_portfolio_scope(&p, true, 104).unwrap().unwrap();
    for (at, evidence) in [(day, "external addition"), (365 * day, "interest original")] {
        let p = l.preview(Input::Cash { account: account.clone(), amount: d("10"),
            effective_ms: at, order: 1, evidence: evidence.into() }, at + 10).unwrap();
        l.confirm(&p.token, at + 11).unwrap();
    }
    let send = |r: &mut Runtime<Keys>, operation: F| {
        let operation = match operation {
            F::PortfolioReturnSources { query } => serde_json::json!({"action":"portfolio_return_sources","query":query}),
            F::PortfolioReturnPrepare { draft } => serde_json::json!({"action":"portfolio_return_prepare","draft":draft}),
            F::PortfolioReturnFinish { token, publish, confirmed, period_coverage } => serde_json::json!({"action":"portfolio_return_finish","token":token,"publish":publish,"confirmed":confirmed,"period_coverage":period_coverage}),
            F::PortfolioReturnById { id } => serde_json::json!({"action":"portfolio_return_by_id","id":id}),
            F::PortfolioReturnHistory => serde_json::json!({"action":"portfolio_return_history"}),
            _ => panic!("outside this Native contract"),
        };
        // Request is intentionally deserialize-only, like actual frontend input.
        let request = serde_json::from_value(serde_json::json!({"action":"finance",
            "key":person.key(),"access_id":r.access_id,"operation":operation})).unwrap();
        r.act(request)
    };
    let query = ret::Query { from_ms: 100, summary: s::Query {
        currency: "CNY".into(), at_ms: 365 * day + 100, known_ms: 0, market_offset: 480,
        market_max_age: day, fx_max_age: day, valuation_policy: s::ValuationPolicy::FundAssetsV3,
        fund_scope: Some(s::FundScopeQuery { id: scope.id, nav_max_age_ms: day }) } };
    send(&mut r, F::PortfolioReturnSources { query }).unwrap();
    let sources = r.finance_result.as_ref().unwrap().portfolio_return_sources.as_ref().unwrap();
    assert_eq!(sources.opening.total, Some(d("100")));
    assert_eq!(sources.closing.total, Some(d("120")));
    let draft = Box::new(ret::Draft { query: ret::Query { from_ms: 100,
        summary: sources.closing.query.clone() }, choices: sources.flows.iter().map(|f| ret::Choice {
            id: f.id.clone(), kind: if f.at_ms == day { ret::Kind::External } else {
                ret::Kind::Within { category: ret::IncomeExpense::Interest,
                    source_ref: "synthetic original interest".into(), not_transfer_confirmed: true } },
            reason: "explicit native source review".into() }).collect(), points: vec![], reviewed: true,
        approximate_requested: false, reason: "native three-date reviewed".into() });
    send(&mut r, F::PortfolioReturnPrepare { draft: draft.clone() }).unwrap();
    let preview = r.finance_result.as_ref().unwrap().portfolio_return_preview.as_ref().unwrap();
    assert_eq!(preview.report.result.xirr.algorithm, SINGLE_SIGN_VERSION);
    assert!(matches!(preview.report.result.xirr.status, StrictXirrStatus::Unique { .. }));
    assert_eq!(preview.report.result.money_pnl, Some(d("10")));
    assert!(preview.report.result.approximate.is_none());
    let token = preview.id.clone();
    assert!(send(&mut r, F::PortfolioReturnFinish { token, publish: true, confirmed: false, period_coverage: None }).is_err());
    send(&mut r, F::PortfolioReturnPrepare { draft }).unwrap();
    let token = r.portfolio_return_pending.as_ref().unwrap().id.clone();
    send(&mut r, F::PortfolioReturnFinish { token: token.clone(), publish: true, confirmed: true, period_coverage: None }).unwrap();
    let frozen = r.finance_result.as_ref().unwrap().portfolio_return_frozen.as_ref().unwrap();
    let id = frozen.id.clone();
    let bytes = serde_json::to_vec(frozen).unwrap();
    println!("G10_NATIVE_FROZEN={}", serde_json::to_string(frozen).unwrap());
    let wire = serde_json::to_value(r.finance_result.as_ref().unwrap()).unwrap();
    assert_eq!(wire["portfolio_return_frozen"]["report"]["result"]["xirr"]["algorithm"], SINGLE_SIGN_VERSION);
    assert!(send(&mut r, F::PortfolioReturnFinish { token, publish: true, confirmed: true, period_coverage: None }).is_err());
    assert_eq!(r.finance.as_mut().unwrap().read(&account, 365 * day + 303).unwrap().view.cash, d("120"));
    r.lock();
    assert!(send(&mut r, F::PortfolioReturnById { id: id.clone() }).is_err());
    r.act(Request::Offline { key: person.key() }).unwrap();
    send(&mut r, F::PortfolioReturnById { id }).unwrap();
    assert_eq!(serde_json::to_vec(r.finance_result.as_ref().unwrap().portfolio_return_frozen.as_ref().unwrap()).unwrap(), bytes);
    send(&mut r, F::PortfolioReturnHistory).unwrap();
    assert!(r.finance_result.as_ref().unwrap().portfolio_return_history.as_ref().unwrap().iter()
        .any(|f| serde_json::to_vec(f).unwrap() == bytes));
    assert_eq!(r.finance.as_mut().unwrap().read(&account, 365 * day + 303).unwrap().view.cash, d("120"));
}
