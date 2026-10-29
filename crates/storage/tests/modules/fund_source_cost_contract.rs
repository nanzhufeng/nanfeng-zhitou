//! Independent source cost is evidence, never a new ledger balance.
use super::*;
use nanfeng_core::fund_platforms::FundPlatform;
use nanfeng_storage::{ledger_workflow::{Input, Ledger}, identity_fund_orders::{Draft, Preview}};
use nanfeng_core::{fund_orders::FundOrderKind, fund_reconciliation::{FundCostComparison, FundReconciliation}};

#[test]
fn source_cost_survives_confirmation_and_identity_reopen_without_posting() {
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let owner = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&owner, "fixture", &session(&owner)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let opening = ledger.preview(Input::Account { label: "independent cash sentinel".into(),
        opening: "1000.25".parse().unwrap(), opening_ms: 1, evidence: "synthetic cash source".into() }, 10).unwrap();
    let cash_account = ledger.confirm(&opening.token, 11).unwrap().result.account.id;
    let cash_state = |ledger: &mut Ledger<TestKeys>| {
        let r = ledger.read(&cash_account, 600).unwrap();
        assert_eq!(r.view.cash.to_string(), "1000.25");
        serde_json::to_vec(&(&r.view.cash, &r.cash_events, &r.trades)).unwrap()
    };
    let cash_before = cash_state(&mut ledger);
    let p = ledger.configure_fund_account(FundPlatform::Southern, None, "synthetic account".into(),
        true, "synthetic source".into(), true, 100).unwrap();
    let raw = serde_json::to_vec(&serde_json::json!({"version":4,"source_method":"manual_transcription",
        "fund_code":"COST001","currency":"CNY","scope":"single_fund_position",
        "shares":"10","nav":"2","book_cost":"17.50","cost_basis":"remaining_book_cost",
        "as_of_ms":150,"nav_date_ms":140,"disclosure_date_ms":160,
        "status":"confirmed","source":"synthetic statement page 1 cost column"})).unwrap();
    let f = ledger.archive_fund(&p.id, "cost.json".into(), raw.clone(), true, 170).unwrap();
    assert!(f.issues.is_empty(), "source cost cannot reach review: {:?}", f.issues);
    let receipt = ledger.confirm_fund(&f.id, &f.raw_sha256, true, 180).unwrap();
    let bytes = serde_json::to_vec(&receipt).unwrap();
    assert_eq!(serde_json::to_value(&receipt).unwrap()["report"]["snapshot"]["book_cost"], "17.5");
    // Confirmation archives a statement; it must not invent opening, orders or cash.
    assert!(ledger.fund_order_view(180).unwrap().rows.is_empty());
    assert_eq!(cash_state(&mut ledger), cash_before);
    let review = |ledger: &mut Ledger<TestKeys>, amount: &str, corrects: Option<String>, now: i64| {
        let preview = ledger.prepare_fund_order(Draft { statement_id: f.id.clone(),
            kind: FundOrderKind::OpeningPosition, currency: "CNY".into(),
            amount: Some(amount.parse().unwrap()), shares: Some("10".parse().unwrap()),
            order_ms: 150, estimate: None, estimate_ms: None,
            reason: "independent synthetic cost review".into(), distribution_ref: None, corrects }, now).unwrap();
        let id = match &preview { Preview::Candidate(c) => c.order.id.clone(), _ => panic!("candidate") };
        ledger.finish_fund_order_preview(&preview, true, now + 1).unwrap();
        let raw = serde_json::to_vec(&serde_json::json!({"order_id":id,"shares":"10","value":amount,
            "nav":"2","confirmation_ms":150,"nav_ms":140,"disclosure_ms":160,"status":"confirmed"})).unwrap();
        let file = ledger.archive_fund_confirmation(&id, "reviewed-cost.json".into(), raw, true, now + 2).unwrap();
        assert!(file.issues.is_empty(), "{:?}", file.issues);
        let preview = ledger.prepare_fund_confirmation(&file.id, now + 3).unwrap();
        ledger.finish_fund_order_preview(&preview, true, now + 4).unwrap();
        id
    };
    let first = review(&mut ledger, "18", None, 190);
    let item = ledger.fund_view().unwrap().files.into_iter().find(|i| i.file.id == f.id).unwrap();
    assert_eq!(item.current.as_ref().unwrap().result, FundReconciliation::Matched);
    assert_eq!(item.cost_comparison, Some(FundCostComparison::Compared {
        source_cost: "17.5".parse().unwrap(), local_cost: "18".parse().unwrap(),
        difference: "-0.5".parse().unwrap(), shares_match: true }));
    assert_eq!(serde_json::to_vec(item.receipt.as_ref().unwrap()).unwrap(), bytes);
    // The existing event correction changes the current projection, never the source receipt.
    review(&mut ledger, "17.5", Some(first), 210);
    let item = ledger.fund_view().unwrap().files.into_iter().find(|i| i.file.id == f.id).unwrap();
    assert_eq!(item.cost_comparison, Some(FundCostComparison::Compared {
        source_cost: "17.5".parse().unwrap(), local_cost: "17.5".parse().unwrap(),
        difference: "0".parse().unwrap(), shares_match: true }));
    assert_eq!(serde_json::to_vec(item.receipt.as_ref().unwrap()).unwrap(), bytes);
    assert_eq!(cash_state(&mut ledger), cash_before);
    drop(ledger);
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let item = ledger.fund_view().unwrap().files.into_iter().find(|i| i.file.id == f.id).unwrap();
    assert_eq!(item.file.raw, raw);
    assert_eq!(serde_json::to_vec(item.receipt.as_ref().unwrap()).unwrap(), bytes);
    assert_eq!(cash_state(&mut ledger), cash_before);
    assert!(matches!(item.cost_comparison, Some(FundCostComparison::Compared { difference, .. }) if difference.to_string() == "0"));
    for (version, amount, basis) in [(4, "-1", "remaining_book_cost"),
        (4, "17.5", "lifetime_contributions"), (3, "17.5", "remaining_book_cost")] {
        let mut wire: serde_json::Value = serde_json::from_slice(&raw).unwrap();
        wire["version"] = serde_json::json!(version); wire["book_cost"] = serde_json::json!(amount);
        wire["cost_basis"] = serde_json::json!(basis);
        match ledger.archive_fund(&p.id, "invalid-cost.json".into(), serde_json::to_vec(&wire).unwrap(), true, 300) {
            Ok(bad) => {
                assert!(!bad.issues.is_empty());
                assert!(ledger.confirm_fund(&bad.id, &bad.raw_sha256, true, 310).is_err());
            }
            Err(error) => assert!(error.contains("成本") || error.contains("数值") || error.contains("版本"), "unexpected failure: {error}"),
        }
    }
    assert_eq!(cash_state(&mut ledger), cash_before);
    let backup = ledger.backup_finance(&root.path().join("backup")).unwrap();
    let code = ledger.reveal_recovery(&backup.id).unwrap();
    let recovered = root.path().join("recovered");
    let (pending, preview) = nanfeng_storage::financial_recovery::prepare(&recovered, &grant,
        &std::fs::read(backup.package_path).unwrap(), &code, 400).unwrap();
    let (mut copy, workspace) = pending.confirm(&preview.token, &grant, keys.clone(), 401).unwrap();
    let restored = copy.fund_file_by_id(&f.id).unwrap().item.unwrap();
    assert_eq!(serde_json::to_vec(restored.receipt.as_ref().unwrap()).unwrap(), bytes);
    assert!(matches!(restored.cost_comparison, Some(FundCostComparison::Compared { difference, .. }) if difference.to_string() == "0"));
    assert_eq!(cash_state(&mut copy), cash_before);
    assert!(copy.archive_fund(&p.id, "readonly.json".into(), raw.clone(), true, 410).is_err());
    drop(copy);
    let mut copy = nanfeng_storage::financial_recovery::open(&recovered, &workspace.id, &grant, keys, 420).unwrap();
    assert_eq!(serde_json::to_vec(copy.fund_file_by_id(&f.id).unwrap().item.unwrap().receipt.as_ref().unwrap()).unwrap(), bytes);
    assert_eq!(cash_state(&mut copy), cash_before);
}
