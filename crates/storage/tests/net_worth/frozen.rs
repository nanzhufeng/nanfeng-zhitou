use super::*;
use nanfeng_storage::{financial_recovery, ledger_workflow::LiabilityReverseDraft};

#[test]
fn versioned_net_worth_freeze_rejects_debt_only_stale_preview_and_replays() {
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let person = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&person, "frozen net worth fixture", &session(&person)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let d = |s: &str| s.parse::<nanfeng_core::decimal::DecimalValue>().unwrap();
    let p = ledger.preview_mapped(Input::Account { label: "USD debt freeze".into(), opening: d("1000"),
        opening_ms: 1, evidence: "independent cash statement".into() }, 100, Some("USD".into()), None).unwrap();
    let account = ledger.confirm(&p.token, 101).unwrap().result.account.id;
    let p = ledger.preview_liability_history(LiabilityHistoryDraft { account: account.clone(),
        effective_ms: 1, order: 1, evidence: "independent zero-debt starting point".into(),
        target: None, reason: None }, 110).unwrap();
    ledger.confirm_liability_history(&p.token, 111).unwrap();
    for (kind, amount, effective_ms) in [(LiabilityKind::Borrow, "100", 120), (LiabilityKind::InterestAccrual, "10", 140)] {
        let p = ledger.preview_liability(LiabilityDraft { account: account.clone(), kind, amount: d(amount),
            effective_ms, order: 1, evidence: "independent debt statement".into(), history: None }, 145).unwrap();
        ledger.confirm_liability(&p.token, 146).unwrap();
    }
    let q = summary::Query { at_ms: 200, known_ms: 300, fx_max_age: 1000, ..query("EUR", 300) };
    let raw = br#"{"base":"USD","quote":"EUR","rate":"0.9","effective_ms":150,"source":"independent direct FX fixture","status":"official","timezone":"UTC","offset":0,"market_date":"1970-01-01","session":"trading"}"#;
    let fx = ledger.archive_fx_file(raw, "fixture local permission".into(), true, 220).unwrap();
    let (assets, preview) = ledger.net_worth_preview(&q).unwrap();
    assert_eq!(assets.total, Some(d("900")));
    assert_eq!(preview.report.liability_total, Some(d("99")));
    assert_eq!(preview.report.net_assets, Some(d("801")));
    assert_eq!(preview.report.rows[0].converted_liability.as_ref().unwrap().context_ids, vec![fx.id]);
    let legacy = ledger.freeze_summary(&q, &assets.fingerprint, 300).unwrap();
    let legacy_bytes = serde_json::to_vec(&legacy).unwrap();
    assert!(serde_json::to_value(&legacy).unwrap().get("net_worth").is_none());
    let frozen = ledger.freeze_net_worth(&q, &assets.fingerprint, &preview.fingerprint, 300).unwrap();
    let frozen_bytes = serde_json::to_vec(&frozen).unwrap();
    assert_eq!(frozen.net_worth.as_ref().unwrap().report.net_assets, Some(d("801")));
    assert_eq!(serde_json::to_vec(&ledger.summary_by_id(&frozen.id).unwrap()).unwrap(), frozen_bytes);
    // Same-millisecond append is outside the saved rowid prefix and invalidates its preview.
    let late = ledger.preview_liability(LiabilityDraft { account: account.clone(), kind: LiabilityKind::InterestAccrual,
        amount: d("5"), effective_ms: 150, order: 2, evidence: "late interest statement".into(), history: None }, 300).unwrap();
    ledger.confirm_liability(&late.token, 300).unwrap();
    let (unchanged_assets, changed_net) = ledger.net_worth_preview(&q).unwrap();
    assert_eq!(unchanged_assets.fingerprint, assets.fingerprint);
    assert_ne!(changed_net.fingerprint, preview.fingerprint);
    assert_eq!(changed_net.report.net_assets, Some(d("796.5")));
    assert!(ledger.freeze_net_worth(&q, &assets.fingerprint, &preview.fingerprint, 301).is_err());
    assert_eq!(serde_json::to_vec(&ledger.summary_by_id(&frozen.id).unwrap()).unwrap(), frozen_bytes);
    assert_eq!(serde_json::to_vec(&ledger.summary_by_id(&legacy.id).unwrap()).unwrap(), legacy_bytes);
    let reverse = ledger.preview_liability_reverse(LiabilityReverseDraft { account: account.clone(), target: late.token,
        reason: "independent interest correction".into(), history: None }, 310).unwrap();
    ledger.confirm_liability(&reverse.token, 311).unwrap();
    let current_q = summary::Query { known_ms: 315, ..q.clone() };
    let (_, current) = ledger.net_worth_preview(&current_q).unwrap();
    assert_eq!(current.report.net_assets, Some(d("801")));
    assert_eq!(ledger.read(&account, 315).unwrap().view.cash, d("1000"));
    let backup = ledger.backup_finance(&root.path().join("backup")).unwrap();
    let code = ledger.reveal_recovery(&backup.id).unwrap();
    let package = std::fs::read(&backup.package_path).unwrap();
    drop(ledger);
    let mut reopened = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    assert_eq!(serde_json::to_vec(&reopened.summary_by_id(&frozen.id).unwrap()).unwrap(), frozen_bytes);
    assert_eq!(serde_json::to_vec(&reopened.summary_by_id(&legacy.id).unwrap()).unwrap(), legacy_bytes);
    drop(reopened);
    let recovery_root = root.path().join("recovered");
    let (pending, p) = financial_recovery::prepare(&recovery_root, &grant, &package, &code, 340).unwrap();
    let (mut restored, workspace) = pending.confirm(&p.token, &grant, keys.clone(), 341).unwrap();
    assert_eq!(serde_json::to_vec(&restored.summary_by_id(&frozen.id).unwrap()).unwrap(), frozen_bytes);
    let history_before = serde_json::to_vec(&restored.summary_history().unwrap()).unwrap();
    let (restored_assets, restored_preview) = restored.net_worth_preview(&current_q).unwrap();
    assert!(restored.freeze_net_worth(&current_q, &restored_assets.fingerprint, &restored_preview.fingerprint, 342)
        .unwrap_err().contains("恢复工作区只读"));
    assert_eq!(serde_json::to_vec(&restored.summary_history().unwrap()).unwrap(), history_before);
    drop(restored);
    let mut restored = financial_recovery::open(&recovery_root, &workspace.id, &grant, keys, 350).unwrap();
    assert_eq!(serde_json::to_vec(&restored.summary_by_id(&frozen.id).unwrap()).unwrap(), frozen_bytes);
    assert_eq!(serde_json::to_vec(&restored.summary_by_id(&legacy.id).unwrap()).unwrap(), legacy_bytes);
}

#[test]
fn versioned_net_worth_unknown_debt_or_fx_never_becomes_zero() {
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let person = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&person, "unknown freeze fixture", &session(&person)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let p = ledger.preview_mapped(Input::Account { label: "unknown debt".into(), opening: "1000".parse().unwrap(),
        opening_ms: 1, evidence: "independent opening".into() }, 100, Some("USD".into()), None).unwrap();
    ledger.confirm(&p.token, 101).unwrap();
    let q = query("USD", 200);
    let (assets, net) = ledger.net_worth_preview(&q).unwrap();
    assert_eq!(assets.total, Some("1000".parse().unwrap()));
    assert!(net.report.liability_total.is_none());assert!(net.report.net_assets.is_none());
    let debt = ledger.freeze_net_worth(&q, &assets.fingerprint, &net.fingerprint, 200).unwrap();
    let q = query("EUR", 201);
    let (assets, net) = ledger.net_worth_preview(&q).unwrap();
    assert!(assets.total.is_none());assert!(net.report.asset_total.is_none());assert!(net.report.net_assets.is_none());
    let fx = ledger.freeze_net_worth(&q, &assets.fingerprint, &net.fingerprint, 201).unwrap();
    let debt_bytes=serde_json::to_vec(&debt).unwrap();let fx_bytes=serde_json::to_vec(&fx).unwrap();
    drop(ledger);
    let mut ledger=Ledger::open_identity(&parent,keys,&grant).unwrap();
    assert_eq!(serde_json::to_vec(&ledger.summary_by_id(&debt.id).unwrap()).unwrap(),debt_bytes);
    assert_eq!(serde_json::to_vec(&ledger.summary_by_id(&fx.id).unwrap()).unwrap(),fx_bytes);
}
