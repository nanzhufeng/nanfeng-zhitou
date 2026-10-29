use super::*;
use nanfeng_core::liabilities::LiabilityKind;
use nanfeng_storage::{financial_summary as summary, ledger_workflow::{Input, Ledger, LiabilityDraft, LiabilityHistoryDraft}};

#[path = "frozen.rs"]
mod frozen;

fn query(currency: &str, at_ms: i64) -> summary::Query {
    summary::Query { currency: currency.into(), at_ms, known_ms: at_ms, market_offset: 0,
        market_max_age: 0, fx_max_age: 0, valuation_policy: summary::ValuationPolicy::TradeDateV2,
        fund_scope: None }
}

#[test]
fn identity_cross_currency_net_worth_late_interest_reversal_and_readonly_recovery() {
    use nanfeng_storage::{financial_recovery, ledger_workflow::LiabilityReverseDraft};
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let person = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&person, "cross currency fixture", &session(&person)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let d = |value: &str| value.parse::<nanfeng_core::decimal::DecimalValue>().unwrap();
    let mut accounts = Vec::new();
    for (currency, opening, principal, interest) in [("USD", "1000", "100", "10"), ("EUR", "200", "20", "5")] {
        let preview = ledger.preview_mapped(Input::Account { label: currency.into(),
            opening: d(opening), opening_ms: 1, evidence: "independent cash opening".into() },
            100, Some(currency.into()), None).unwrap();
        let account = ledger.confirm(&preview.token, 101).unwrap().result.account.id;
        let baseline = ledger.preview_liability_history(LiabilityHistoryDraft {
            account: account.clone(), effective_ms: 1, order: 1,
            evidence: "independent zero-debt opening".into(), target: None, reason: None,
        }, 110).unwrap();
        ledger.confirm_liability_history(&baseline.token, 111).unwrap();
        for (kind, amount, effective_ms) in [(LiabilityKind::Borrow, principal, 120),
            (LiabilityKind::InterestAccrual, interest, 140)] {
            let preview = ledger.preview_liability(LiabilityDraft { account: account.clone(), kind,
                amount: d(amount), effective_ms, order: 1,
                evidence: "independent debt statement; cash matching separate".into(), history: None }, 145).unwrap();
            ledger.confirm_liability(&preview.token, 146).unwrap();
        }
        accounts.push(account);
    }
    let q = summary::Query { at_ms: 200, known_ms: 300, fx_max_age: 1000, ..query("EUR", 300) };
    let raw = br#"{"base":"USD","quote":"EUR","rate":"0.9","effective_ms":150,"source":"independent synthetic direct rate","status":"official","timezone":"UTC","offset":0,"market_date":"1970-01-01","session":"trading"}"#;
    let missing = ledger.reporting_summary(&q).unwrap();
    assert!(ledger.reporting_net_worth(&missing).unwrap().net_assets.is_none());
    assert!(ledger.archive_fx_file(raw, "fixture local use".into(), false, 220).is_err());
    assert!(ledger.reporting_summary(&q).unwrap().total.is_none(), "denied permission must not archive FX");
    let context = ledger.archive_fx_file(raw, "fixture local use".into(), true, 220).unwrap();
    let assets = ledger.reporting_summary(&q).unwrap();
    let net = ledger.reporting_net_worth(&assets).unwrap();
    // Independent golden: 1000*0.9+200=1100; (100+10)*0.9+20+5=124; net=976.
    assert_eq!(assets.total, Some(d("1100")));
    assert_eq!(net.asset_fingerprint, assets.fingerprint);
    assert_eq!(net.asset_total, Some(d("1100")));
    assert_eq!(net.liability_total, Some(d("124")));
    assert_eq!(net.net_assets, Some(d("976")));
    assert_eq!(net.status, "book_estimate");
    let usd = net.rows.iter().find(|r| r.currency == "USD").unwrap();
    assert_eq!(usd.outstanding_principal, Some(d("100")));
    assert_eq!(usd.accrued_interest, Some(d("10")));
    assert_eq!(usd.converted_liability.as_ref().unwrap().amount, Some(d("99")));
    assert_eq!(usd.converted_liability.as_ref().unwrap().context_ids, vec![context.id.clone()]);
    assert_eq!(usd.converted_liability.as_ref().unwrap().observation_ids, vec![context.observation_id.clone()]);
    let source = ledger.summary_fx_sources(&assets).unwrap();
    assert_eq!(source.len(), 1);
    assert_eq!(source[0].context_id, context.id);
    assert_eq!(source[0].observation_id, context.observation_id);
    assert!(source[0].local_use_declared);
    let initial_net_bytes = serde_json::to_vec(&net).unwrap();
    let frozen = ledger.freeze_summary(&q, &assets.fingerprint, 300).unwrap();
    let frozen_bytes = serde_json::to_vec(&frozen).unwrap();
    // This legacy asset snapshot has no frozen liability payload. Never infer one from its assets.
    assert!(serde_json::to_value(&frozen).unwrap().get("net_worth").is_none());

    let late = ledger.preview_liability(LiabilityDraft { account: accounts[0].clone(),
        kind: LiabilityKind::InterestAccrual, amount: d("5"), effective_ms: 150, order: 1,
        evidence: "late independent interest statement".into(), history: None }, 310).unwrap();
    ledger.confirm_liability(&late.token, 311).unwrap();
    let old_assets = ledger.reporting_summary(&q).unwrap();
    assert_eq!(serde_json::to_vec(&ledger.reporting_net_worth(&old_assets).unwrap()).unwrap(), initial_net_bytes,
        "later knowledge must not change the old debt projection");
    let current_q = summary::Query { known_ms: 315, ..q.clone() };
    let current_assets = ledger.reporting_summary(&current_q).unwrap();
    let current_net = ledger.reporting_net_worth(&current_assets).unwrap();
    assert_eq!(current_net.liability_total, Some(d("128.5")));
    assert_eq!(current_net.net_assets, Some(d("971.5")), "late USD 5 interest adds EUR 4.5 debt");
    let business_q = summary::Query { at_ms: 145, ..current_q.clone() };
    let early_assets = ledger.reporting_summary(&business_q).unwrap();
    assert!(ledger.reporting_net_worth(&early_assets).unwrap().net_assets.is_none(),
        "the FX effective at 150 cannot value business time 145");
    let knowledge_q = summary::Query { known_ms: 219, ..q.clone() };
    let unknown_assets = ledger.reporting_summary(&knowledge_q).unwrap();
    assert!(ledger.reporting_net_worth(&unknown_assets).unwrap().net_assets.is_none(),
        "FX recorded at 220 must not leak into knowledge time 219");
    let stale_q = summary::Query { fx_max_age: 10, ..q.clone() };
    let stale_assets = ledger.reporting_summary(&stale_q).unwrap();
    assert!(ledger.reporting_net_worth(&stale_assets).unwrap().net_assets.is_none());
    let reversal = ledger.preview_liability_reverse(LiabilityReverseDraft {
        account: accounts[0].clone(), target: late.token,
        reason: "independent correction of late interest".into(), history: None }, 320).unwrap();
    ledger.confirm_liability(&reversal.token, 321).unwrap();
    let final_q = summary::Query { known_ms: 330, ..q.clone() };
    let final_assets = ledger.reporting_summary(&final_q).unwrap();
    let final_net = ledger.reporting_net_worth(&final_assets).unwrap();
    assert_eq!(final_net.net_assets, Some(d("976")));
    assert_eq!(final_net.liability_total, Some(d("124")));
    let final_bytes = serde_json::to_vec(&final_net).unwrap();
    assert_eq!(serde_json::to_vec(&ledger.summary_history().unwrap()[0]).unwrap(), frozen_bytes);
    assert_eq!(ledger.read(&accounts[0], 330).unwrap().view.cash, d("1000"));
    assert_eq!(ledger.read(&accounts[1], 330).unwrap().view.cash, d("200"));
    let backup = ledger.backup_finance(&root.path().join("backup")).unwrap();
    let code = ledger.reveal_recovery(&backup.id).unwrap();
    let package = std::fs::read(&backup.package_path).unwrap();
    drop(ledger);
    let mut reopened = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let reopened_assets = reopened.reporting_summary(&final_q).unwrap();
    assert_eq!(serde_json::to_vec(&reopened.reporting_net_worth(&reopened_assets).unwrap()).unwrap(), final_bytes);
    assert_eq!(serde_json::to_vec(&reopened.summary_history().unwrap()[0]).unwrap(), frozen_bytes);
    drop(reopened);
    let recovery_root = root.path().join("recovered");
    let (pending, preview) = financial_recovery::prepare(&recovery_root, &grant, &package, &code, 340).unwrap();
    let (mut restored, workspace) = pending.confirm(&preview.token, &grant, keys.clone(), 341).unwrap();
    let recovered_assets = restored.reporting_summary(&final_q).unwrap();
    assert_eq!(serde_json::to_vec(&restored.reporting_net_worth(&recovered_assets).unwrap()).unwrap(), final_bytes);
    assert_eq!(serde_json::to_vec(&restored.summary_history().unwrap()[0]).unwrap(), frozen_bytes);
    let fx_before = serde_json::to_vec(&restored.fx_archive_history(0, 342).unwrap()).unwrap();
    assert!(restored.freeze_summary(&final_q, &recovered_assets.fingerprint, 342).is_err());
    assert!(restored.archive_fx_file(raw, "blocked recovery".into(), true, 342)
        .unwrap_err().contains("恢复工作区只读"));
    assert_eq!(serde_json::to_vec(&restored.fx_archive_history(0, 342).unwrap()).unwrap(), fx_before);
    assert!(restored.preview_liability(LiabilityDraft { account: accounts[0].clone(),
        kind: LiabilityKind::Borrow, amount: d("1"), effective_ms: 200, order: 2,
        evidence: "blocked read-only debt".into(), history: None }, 342).is_err());
    drop(restored);
    let mut restored = financial_recovery::open(&recovery_root, &workspace.id, &grant, keys, 350).unwrap();
    let recovered_assets = restored.reporting_summary(&final_q).unwrap();
    assert_eq!(serde_json::to_vec(&restored.reporting_net_worth(&recovered_assets).unwrap()).unwrap(), final_bytes);
    assert_eq!(serde_json::to_vec(&restored.summary_history().unwrap()[0]).unwrap(), frozen_bytes);
}

#[test]
fn identity_net_worth_requires_liability_baseline_and_exact_fx() {
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let p = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&p, "fixture", &session(&p)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let opening = ledger.preview(Input::Account { label: "USD cash and debt".into(),
        opening: "1000".parse().unwrap(), opening_ms: 1,
        evidence: "independent opening statement".into() }, 100).unwrap();
    let account = ledger.confirm(&opening.token, 101).unwrap().result.account;

    let assets = ledger.reporting_summary(&query("USD", 105)).unwrap();
    assert_eq!(assets.total.unwrap().to_string(), "1000");
    let missing = ledger.reporting_net_worth(&assets).unwrap();
    assert!(missing.net_assets.is_none(), "missing zero-liability history is not zero debt");
    assert_eq!(missing.rows[0].issue.as_deref(), Some("liability_history_missing"));

    let baseline = ledger.preview_liability_history(LiabilityHistoryDraft {
        account: account.id.clone(), effective_ms: 1, order: 1,
        evidence: "confirmed no prior debt".into(), target: None, reason: None,
    }, 110).unwrap();
    ledger.confirm_liability_history(&baseline.token, 111).unwrap();
    let borrow = ledger.preview_liability(LiabilityDraft {
        account: account.id.clone(), kind: LiabilityKind::Borrow,
        amount: "100".parse().unwrap(), effective_ms: 120, order: 1,
        evidence: "confirmed bank borrowing".into(), history: None,
    }, 130).unwrap();
    ledger.confirm_liability(&borrow.token, 131).unwrap();
    let interest = ledger.preview_liability(LiabilityDraft {
        account: account.id.clone(), kind: LiabilityKind::InterestAccrual,
        amount: "10".parse().unwrap(), effective_ms: 140, order: 1,
        evidence: "confirmed accrued interest".into(), history: None,
    }, 145).unwrap();
    ledger.confirm_liability(&interest.token, 146).unwrap();

    let assets = ledger.reporting_summary(&query("USD", 200)).unwrap();
    let net = ledger.reporting_net_worth(&assets).unwrap();
    assert_eq!(net.asset_total.unwrap().to_string(), "1000");
    assert_eq!(net.liability_total.unwrap().to_string(), "110");
    assert_eq!(net.net_assets.unwrap().to_string(), "890");
    assert_eq!(net.rows[0].outstanding_principal.unwrap().to_string(), "100");
    assert_eq!(net.rows[0].accrued_interest.unwrap().to_string(), "10");
    assert_eq!(net.rows[0].history_event_id.as_deref(), Some(baseline.token.as_str()));
    assert_eq!(net.rows[0].liability_event_ids, vec![borrow.token, interest.token]);

    let earlier = ledger.reporting_summary(&summary::Query { at_ms: 125, known_ms: 200, ..query("USD", 200) }).unwrap();
    let earlier_net = ledger.reporting_net_worth(&earlier).unwrap();
    assert_eq!(earlier_net.net_assets.unwrap().to_string(), "900", "later interest must not leak into an earlier business time");
    let then_known = ledger.reporting_summary(&query("USD", 125)).unwrap();
    let then_known_net = ledger.reporting_net_worth(&then_known).unwrap();
    assert_eq!(then_known_net.net_assets.unwrap().to_string(), "1000", "a borrowing recorded after the knowledge cutoff must not leak backward");

    let foreign_assets = ledger.reporting_summary(&query("EUR", 200)).unwrap();
    let foreign = ledger.reporting_net_worth(&foreign_assets).unwrap();
    assert!(foreign.net_assets.is_none(), "missing USD/EUR FX cannot yield net worth");
    assert!(foreign.rows[0].converted_liability.as_ref().unwrap().amount.is_none());

    drop(ledger);
    let grant = cache.save_verified(&p, "reopened fixture", &session(&p)).unwrap();
    let mut reopened = Ledger::open_identity(&parent, keys, &grant).unwrap();
    let assets = reopened.reporting_summary(&query("USD", 200)).unwrap();
    let recovered = reopened.reporting_net_worth(&assets).unwrap();
    assert_eq!(recovered.net_assets.unwrap().to_string(), "890", "confirmed liabilities must survive encrypted vault reopen");
}
