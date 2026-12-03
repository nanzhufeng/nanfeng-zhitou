//! Independent ordinary-account contract: no fund scope, real nonzero holdings.
use super::*;
use nanfeng_storage::{ledger_workflow::Input, financial_summary::{Query, ValuationPolicy}};
use nanfeng_core::{trade_executions::TradeSide, securities::InstrumentKind,
    market_intake::{SourceContract, DataKind, Permission, Coverage, WireObservation},
    market_sessions::MarketSessionStatus as Status};
const DAY: i64 = 86_400_000;
fn day(s: &str) -> i64 { chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap().and_hms_opt(0,0,0).unwrap().and_utc().timestamp_millis() }
pub(super) fn run() -> Value {
    let mut open = public_source_fixture::open();
    drop(open.runtime);
    let mut cache = nanfeng_storage::identity_workspace::IdentityCache::open(&open.base.join("cache"), open.keys.clone()).unwrap();
    let grant = cache.offline(&profile().key()).unwrap(); drop(cache);
    let mut l = nanfeng_storage::ledger_workflow::Ledger::open_identity(&open.base.join("finance"), open.keys.clone(), &grant).unwrap();
    let mut clock = day("2026-02-01");
    let p = l.preview_mapped(Input::Account { label:"普通证券独立样本".into(), opening:"1000".parse().unwrap(), opening_ms:day("2026-01-01"), evidence:"ISOLATED SYNTHETIC ONLY".into() }, clock, Some("USD".into()), None).unwrap(); clock += 1;
    let account = l.confirm(&p.token, clock).unwrap().result.account.id;
    clock += 1;
    let security = l.define_security("ORDINARY_NY", "XNAS", "USD", "普通纽约证券", "independent exact source", InstrumentKind::Stock, "America/New_York", day("2026-01-01"), clock).unwrap();
    let at = day("2026-01-02") + 20 * 3_600_000;
    clock += 1;
    let p = l.preview_mapped(Input::Trade { account:account.clone(), side:TradeSide::Buy, quantity:"2".parse().unwrap(), price:"10".parse().unwrap(), fee:"1".parse().unwrap(), tax:"0".parse().unwrap(), trade_ms:at-3_600_000, settlement_ms:at-3_600_000, evidence:"independent execution".into() }, clock, None, Some(security.listing.clone())).unwrap(); clock += 1;
    l.confirm(&p.token, clock).unwrap();
    let archive = |l: &mut nanfeng_storage::ledger_workflow::Ledger<_>, clock: &mut i64, kind, observation: WireObservation| {
        *clock += 1;
        l.archive_market_file(&security.listing, -300, "2026-01-02".into(), SourceContract { name:"independent ordinary NY source".into(), version:"1".into(), kind, permission:Permission::LocalUseDeclared, allows_cache:true, allows_display:true, coverage:Coverage::Complete, from_ms:day("2026-01-02"), to_ms:day("2026-01-03")+DAY-1, delay_ms:Some(50) }, serde_json::to_vec(&observation).unwrap(), *clock).unwrap();
    };
    archive(&mut l, &mut clock, DataKind::Quote, WireObservation::Quote { effective_ms:at, price:Some("12".parse().unwrap()), status:nanfeng_core::market_prices::PriceStatus::OfficialDelayed, interval:nanfeng_core::market_prices::Interval::Daily });
    archive(&mut l, &mut clock, DataKind::Session, WireObservation::Session { effective_ms:at-3_600_000, status:Status::Trading });
    let mut q = Query { currency:"USD".into(), at_ms:at, known_ms:clock+1, market_offset:-300, market_max_age:DAY, fx_max_age:DAY, valuation_policy:ValuationPolicy::TradeDateV2, fund_scope:None };
    let mut old = vec![];
    let mut frozen = vec![];
    for policy in [ValuationPolicy::LegacyV1, ValuationPolicy::TradeDateV2] {
        let mut legacy_q = q.clone(); legacy_q.valuation_policy = policy;
        let (r,n) = l.net_worth_preview(&legacy_q).unwrap();
        assert_eq!(r.total.unwrap().to_string(), "2003");
        frozen.push(l.freeze_net_worth(&legacy_q, &r.fingerprint, &n.fingerprint, clock+2).unwrap());
        old.push(r);
    }
    // Same listing date, but this observation becomes effective AFTER valuation.
    archive(&mut l, &mut clock, DataKind::Session, WireObservation::Session { effective_ms:at+3_600_000, status:Status::Closed });
    q.known_ms = clock+1;
    let legacy_after = l.reporting_summary(&q).unwrap();
    assert!(legacy_after.total.is_none(), "V2 historical behavior is preserved and explicitly reproduced");
    for f in &frozen { assert_eq!(serde_json::to_vec(&l.summary_by_id(&f.id).unwrap()).unwrap(), serde_json::to_vec(f).unwrap()); }
    drop(l);
    open.runtime = Runtime::open(open.base.clone(), open.keys.clone()).unwrap();
    open.access = open.runtime.dispatch(login(), &mut open.service).unwrap().access_id;
    let current = send(&mut open, F::SummaryRead { query:q.clone() });
    let mut out = json!({"synthetic_only":true,"account":account,"old":old,"legacy_after":legacy_after,"frozen":frozen,"current":current});
    std::fs::write(std::env::var("NANFENG_ACCOUNT_ANALYSIS_FIXTURE_OUT").unwrap(), serde_json::to_vec_pretty(&out).unwrap()).unwrap();
    assert_eq!(current["summary"]["total"], "2003", "A later effective Closed must not erase earlier ordinary-account valuation");
    assert!(current["summary"]["query"]["fund_scope"].is_null());
    assert_eq!(current["summary"]["query"]["valuation_policy"], "trade_session_instant_v6");
    let report:nanfeng_storage::financial_summary::Report = serde_json::from_value(current["summary"].clone()).unwrap();
    drop(open.runtime);
    let mut l = nanfeng_storage::ledger_workflow::Ledger::open_identity(&open.base.join("finance"), open.keys.clone(), &grant).unwrap();
    assert_eq!(serde_json::to_value(l.reporting_summary(&report.query).unwrap()).unwrap(), current["summary"], "Public Ledger and Native must agree exactly");
    let mut closed_query = report.query.clone(); closed_query.at_ms = at+3_600_000;
    assert!(l.reporting_summary(&closed_query).unwrap().total.is_none(), "Closed becomes applicable at its actual effective instant");
    let baseline = l.ledger_security_account_analysis_with_benchmarks(&report, &[account.clone()], "", "2026-01-02", &[]).unwrap();
    let saved = l.freeze_net_worth(&report.query, &report.fingerprint, current["summary_net_worth_preview"]["fingerprint"].as_str().unwrap(), report.query.known_ms+1).unwrap();
    drop(l);
    open.runtime = Runtime::open(open.base.clone(), open.keys.clone()).unwrap();
    open.access = open.runtime.dispatch(login(), &mut open.service).unwrap().access_id;
    let analysis = send(&mut open, F::LedgerSecurityAccountAnalysis { summary:Box::new(report.clone()), accounts:vec![account.clone()], from_date:None, to_date:None, benchmark_histories:vec![], risk_reference:None })["ledger_security_account_analysis"].clone();
    assert_eq!(analysis, serde_json::to_value(baseline).unwrap());
    assert_eq!(analysis["allocation"]["net_assets"], "1003");
    let history = send(&mut open, F::SummaryHistory);
    assert!(history["summary_history"].as_array().unwrap().contains(&serde_json::to_value(&saved).unwrap()));
    for f in &frozen { assert!(history["summary_history"].as_array().unwrap().contains(&serde_json::to_value(f).unwrap())); }
    drop(open.runtime); open.runtime = Runtime::open(open.base.clone(), open.keys.clone()).unwrap();
    open.access = open.runtime.dispatch(login(), &mut open.service).unwrap().access_id;
    assert_eq!(send(&mut open, F::SummaryHistory)["summary_history"], history["summary_history"], "Frozen history bytes after Runtime reopen");
    assert_eq!(send(&mut open, F::LedgerSecurityAccountAnalysis { summary:Box::new(report), accounts:vec![account], from_date:None, to_date:None, benchmark_histories:vec![], risk_reference:None })["ledger_security_account_analysis"], analysis);
    out["analysis"] = analysis; out["new_frozen"] = serde_json::to_value(saved).unwrap(); out["runtime_reopen_equal"] = json!(true);
    out
}
