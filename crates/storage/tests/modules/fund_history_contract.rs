//! Public, encrypted source history; no real accounts or external providers.
use super::*;
use nanfeng_core::fund_platforms::FundPlatform;
use nanfeng_storage::ledger_workflow::Ledger;

#[test]
fn fund_history_over_thirty_exposes_more_and_keeps_old_receipt() {
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let owner = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&owner, "fixture", &session(&owner)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let p = ledger.configure_fund_account(FundPlatform::Southern, None, "isolated account".into(),
        true, "synthetic history".into(), true, 100).unwrap();
    let mut files = Vec::new();
    let mut old_receipt = None;
    for i in 0..65 {
        let raw = serde_json::to_vec(&serde_json::json!({"version":1,"fund_code":"HISTORY001","currency":"CNY",
            "scope":"single_fund_position","shares":"10","nav":"2","as_of_ms":150,
            "nav_date_ms":140,"disclosure_date_ms":160,"status":"confirmed","source":format!("isolated source {i}")})).unwrap();
        let f = ledger.archive_fund(&p.id, format!("history-{i}.json"), raw, true, 170+i).unwrap();
        if i == 0 { old_receipt = Some(serde_json::to_value(ledger.confirm_fund(&f.id, &f.raw_sha256, true, 180).unwrap()).unwrap()); }
        files.push(f);
    }
    let first = ledger.fund_view().unwrap();
    assert_eq!(first.files.len(), 30);
    assert!(!first.files.iter().any(|i| i.file.id == files[0].id));
    let wire = serde_json::to_value(&first).unwrap();
    assert!(wire.get("next_cursor").is_some_and(|v| v.is_string()),
        "65 archived sources must explicitly expose a bounded next page, not silently hide old receipts");
    let mut seen: Vec<String> = first.files.iter().map(|i|i.file.id.clone()).collect();
    let cursor = first.next_cursor.unwrap();
    // Insert above the cursor between requests: old sources must neither skip nor repeat.
    let newest = ledger.archive_fund(&p.id, "late.json".into(), b"late invalid synthetic source".to_vec(), true, 240).unwrap();
    let second = ledger.fund_history_page(Some(&cursor)).unwrap();
    assert_eq!(second.files.len(),30);
    assert!(!second.files.iter().any(|i| i.file.id == newest.id));
    seen.extend(second.files.iter().map(|i|i.file.id.clone()));
    let third = ledger.fund_history_page(second.next_cursor.as_deref()).unwrap();
    assert_eq!(third.files.len(),5);
    assert!(third.next_cursor.is_none());
    seen.extend(third.files.iter().map(|i|i.file.id.clone()));
    assert_eq!(seen,files.iter().rev().map(|f|f.id.clone()).collect::<Vec<_>>());
    let exact = ledger.fund_file_by_id(&files[0].id).unwrap();
    assert!(exact.complete);
    assert_eq!(serde_json::to_value(exact.item.unwrap().receipt.unwrap()).unwrap(),old_receipt.clone().unwrap());
    let matched = ledger.fund_file_match(&p.id,&files[0].raw_sha256).unwrap();
    assert_eq!(matched.item.unwrap().file.raw,files[0].raw);
    assert!(ledger.fund_history_page(Some("unknown-cursor")).is_err());
    assert!(ledger.fund_file_match(&p.id,"bad-hash").is_err());
    assert!(ledger.fund_file_match(&p.id,&"a".repeat(64)).unwrap().item.is_none());
    drop(ledger);
    let mut ledger = Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();
    assert_eq!(serde_json::to_value(ledger.fund_file_by_id(&files[0].id).unwrap().item.unwrap().receipt.unwrap()).unwrap(),old_receipt.unwrap());
    let backup=ledger.backup_finance(&root.path().join("backup")).unwrap();
    let code=ledger.reveal_recovery(&backup.id).unwrap();
    let recovered=root.path().join("recovered");
    let (pending,preview)=nanfeng_storage::financial_recovery::prepare(&recovered,&grant,&std::fs::read(backup.package_path).unwrap(),&code,250).unwrap();
    let (mut copy,workspace)=pending.confirm(&preview.token,&grant,keys.clone(),251).unwrap();
    assert_eq!(copy.fund_history_page(Some(&cursor)).unwrap().files.len(),30);
    assert_eq!(copy.fund_file_match(&p.id,&files[0].raw_sha256).unwrap().item.unwrap().file.raw,files[0].raw);
    assert!(copy.archive_fund(&p.id,"readonly.json".into(),b"readonly".to_vec(),true,260).is_err());
    drop(copy);
    let mut copy=nanfeng_storage::financial_recovery::open(&recovered,&workspace.id,&grant,keys.clone(),270).unwrap();
    assert!(copy.fund_file_by_id(&files[0].id).unwrap().item.unwrap().receipt.is_some());
    drop(copy);
    let other = profile("22222222222222222222222222222222");
    let other_grant = cache.save_verified(&other,"fixture",&session(&other)).unwrap();
    drop(ledger);
    let mut other_ledger = Ledger::open_identity(&parent,keys,&other_grant).unwrap();
    assert!(other_ledger.fund_history_page(Some(&cursor)).is_err());
    assert!(other_ledger.fund_file_match(&p.id,&files[0].raw_sha256).is_err());
    assert!(other_ledger.fund_file_by_id(&files[0].id).unwrap().item.is_none());
}
