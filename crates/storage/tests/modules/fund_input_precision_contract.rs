//! Declared local JSON/manual inputs, not real provider statement formats.
use super::*;
use nanfeng_core::{fund_platforms::FundPlatform, fund_reconciliation::FundReconciliation};
use nanfeng_storage::{fund_statement_snapshots, ledger_workflow::{Input, Ledger}, managed::ManagedVault};

#[test]
fn same_local_code_on_five_platforms_has_distinct_source_identity_and_reopens() {
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let owner = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&owner, "fixture", &session(&owner)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let mut receipts = Vec::new();
    let mut legacy_proof = None;
    for (index, platform) in [FundPlatform::Southern, FundPlatform::Ccb, FundPlatform::Huaan,
        FundPlatform::InvescoGreatWall, FundPlatform::Gf].into_iter().enumerate() {
        let p = ledger.configure_fund_account(platform, None, format!("source account {index}"),
            true, "synthetic independent source".into(), true, 100).unwrap();
        let raw = serde_json::to_vec(&serde_json::json!({"version":1,"fund_code":"SAME001","currency":"CNY",
            "scope":"single_fund_position","shares":"10","nav":"2","as_of_ms":150,
            "nav_date_ms":140,"disclosure_date_ms":160,"status":"confirmed","source":format!("synthetic platform {index}")})).unwrap();
        let file = ledger.archive_fund(&p.id, format!("platform-{index}.json"), raw, true, 170).unwrap();
        assert!(file.issues.is_empty());
        if index == 0 {
            // Seed the historical v1 shape through public repositories in this empty fixture.
            // Hashes identify the existing local protocol; numeric expectations remain literals.
            use nanfeng_core::securities::{LocalCatalog, IdentityEvidence, Instrument, InstrumentKind, ListingVersion, SymbolPeriod};
            let fixture_key = |v: serde_json::Value| nanfeng_core::research::bytes_hash(&serde_json::to_vec(&v).unwrap())[..32].to_string();
            let catalog = fixture_key(serde_json::json!([file.owner, "local-fund-catalog"]));
            let fund = fixture_key(serde_json::json!([platform, "SAME001"]));
            let listing = fixture_key(serde_json::json!([catalog, fund, "identity-fund-listing-v1"]));
            let evidence = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa1".to_string();
            drop(ledger);
            let mut vault = ManagedVault::open(&parent.join(owner.key()), keys.clone()).unwrap();
            nanfeng_storage::securities::create_catalog(vault.database(), LocalCatalog {id:catalog.clone(),label:"本地基金声明证券身份（未联网核验）".into()}).unwrap();
            nanfeng_storage::securities::save_evidence(vault.database(), IdentityEvidence {catalog:catalog.clone(),id:evidence.clone(),source:"identity-fund-statement".into(),record_key:file.id.clone(),source_version:"v1".into(),raw:file.raw.clone(),recorded_ms:180}).unwrap();
            nanfeng_storage::securities::save_instrument(vault.database(), Instrument {catalog:catalog.clone(),id:fund.clone(),kind:InstrumentKind::FundUnit,name:"基金份额 SAME001".into(),evidence:evidence.clone(),recorded_ms:180}).unwrap();
            let legacy = ListingVersion {catalog:catalog.clone(),id:listing,instrument:fund,venue:"FUND".into(),currency:"CNY".into(),timezone:"Asia/Shanghai".into(),revision:1,periods:vec![SymbolPeriod {symbol:"SAME001".into(),from_ms:150,to_ms:None}],evidence,reason:"已确认本地基金声明；未联网核验基金身份或行情。".into(),recorded_ms:180};
            nanfeng_storage::securities::save_listing(vault.database(), legacy).unwrap();
            let frozen = nanfeng_storage::securities::read_book(vault.database(), &catalog).unwrap().snapshot();
            legacy_proof = Some((catalog, frozen));
            drop(vault);
            ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
        }
        let receipt = ledger.confirm_fund(&file.id, &file.raw_sha256, true, 180).unwrap();
        assert_eq!(serde_json::to_value(ledger.confirm_fund(&file.id, &file.raw_sha256, true, 181).unwrap()).unwrap(), serde_json::to_value(&receipt).unwrap());
        receipts.push(serde_json::to_value(receipt).unwrap());
        if index == 0 {
            let raw = serde_json::to_vec(&serde_json::json!({"version":1,"fund_code":"SAME001","currency":"CNY",
                "scope":"single_fund_position","shares":"10","nav":"2","as_of_ms":150,
                "nav_date_ms":140,"disclosure_date_ms":160,"status":"confirmed","source":"synthetic same-platform reuse"})).unwrap();
            let reused = ledger.archive_fund(&p.id, "legacy-reuse.json".into(), raw, true, 185).unwrap();
            receipts.push(serde_json::to_value(ledger.confirm_fund(&reused.id, &reused.raw_sha256, true, 190).unwrap()).unwrap());
        }
    }
    assert!(ledger.fund_order_view(200).unwrap().rows.is_empty());
    drop(ledger);
    let mut vault = ManagedVault::open(&parent.join(owner.key()), keys.clone()).unwrap();
    let (catalog, frozen) = legacy_proof.unwrap();
    let after = nanfeng_storage::securities::read_book(vault.database(), &catalog).unwrap().snapshot();
    for listing in frozen.listing_versions {assert!(after.listing_versions.contains(&listing));}
    for evidence in frozen.evidence {assert!(after.evidence.contains(&evidence));}
    let mut funds = std::collections::BTreeSet::new();
    for receipt in &receipts {
        let s = fund_statement_snapshots::load(vault.database(), receipt["snapshot_id"].as_str().unwrap()).unwrap();
        assert_eq!(s.shares.to_string(), "10");
        funds.insert(s.fund);
    }
    assert_eq!(funds.len(), 5, "same source code must not guess common security identity");
    drop(vault);
    let mut reopened = Ledger::open_identity(&parent, keys, &grant).unwrap();
    let view = reopened.fund_view().unwrap();
    assert_eq!(view.files.len(), 6);
    for receipt in receipts {
        let row = view.files.iter().find(|r| r.file.id == receipt["file_id"].as_str().unwrap()).unwrap();
        assert_eq!(row.file.parsed.as_ref().unwrap().fund_code, "SAME001");
        assert_eq!(serde_json::to_value(row.receipt.as_ref().unwrap()).unwrap(), receipt);
    }
}

#[test]
fn five_platform_declared_inputs_keep_precision_and_reject_coercion_without_financial_writes() {
    for (platform_index, platform) in [FundPlatform::Southern, FundPlatform::Ccb, FundPlatform::Huaan,
        FundPlatform::InvescoGreatWall, FundPlatform::Gf].into_iter().enumerate() {
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let owner = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&owner, "fixture", &session(&owner)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let opening = ledger.preview(Input::Account {label:"isolated cash sentinel".into(),
        opening:"1000.25".parse().unwrap(),opening_ms:1,evidence:"synthetic independent cash sentinel".into()}, 10).unwrap();
    let cash_account = ledger.confirm(&opening.token, 11).unwrap().result.account.id;
    let cash_before = ledger.read(&cash_account, 200).unwrap();
    assert_eq!(cash_before.view.cash.to_string(), "1000.25");
    let cash_before = serde_json::to_value((&cash_before.view.cash, &cash_before.cash_events, &cash_before.trades)).unwrap();
    let mut expected = Vec::new();
        let account = ledger.configure_fund_account(platform, None, "isolated precision account".into(),
            true, "synthetic input precision review".into(), true, 100).unwrap();
        let orders = serde_json::to_value(ledger.fund_order_view(200).unwrap()).unwrap();
        for (version, shares, nav) in [(1, "9007199254740993.12345678", "0.0000000000000000000000000001"),
            (2, "79228162514264337593543950335", "1.2345678901234567890123456789")] {
            let mut wire = serde_json::json!({"version":version,"fund_code":format!("SYN{platform_index:03}"),"currency":"CNY",
                "scope":"single_fund_position","shares":shares,"nav":nav,"as_of_ms":150,
                "nav_date_ms":140,"disclosure_date_ms":160,"status":"confirmed","source":"synthetic precision statement"});
            if version == 2 {wire["source_method"] = serde_json::json!("manual_transcription");}
            let raw = serde_json::to_vec(&wire).unwrap();
            let file = ledger.archive_fund(&account.id, format!("precision-v{version}.json"), raw.clone(), true, 170).unwrap();
            assert!(file.issues.is_empty(), "{:?}", file.issues);
            assert_eq!(file.raw, raw);
            let parsed = file.parsed.as_ref().unwrap();
            assert_eq!(parsed.shares.to_string(), shares);
            assert_eq!(parsed.nav.to_string(), nav);
            let receipt = ledger.confirm_fund(&file.id, &file.raw_sha256, true, 180).unwrap();
            assert!(matches!(receipt.report.result, FundReconciliation::Unknown { .. }));
            assert_eq!(serde_json::to_value(ledger.confirm_fund(&file.id, &file.raw_sha256, true, 181).unwrap()).unwrap(),
                serde_json::to_value(&receipt).unwrap());
            expected.push((file.id.clone(), receipt.snapshot_id.clone(), shares, nav, raw));
            for (field, invalid) in [
                ("shares", serde_json::json!(9007199254740993_u64)),
                ("shares", serde_json::json!("79228162514264337593543950336")),
                ("shares", serde_json::json!("0.00000000000000000000000000001")),
                ("shares", serde_json::json!("-1")),
                ("nav", serde_json::json!("1.23456789012345678901234567891")),
                ("nav", serde_json::json!("1e-4")),
                ("nav", serde_json::json!("1,234.5")),
                ("nav", serde_json::json!("0")),
            ] {
                let mut rejected = wire.clone();
                rejected[field] = invalid;
                let rejected = ledger.archive_fund(&account.id, format!("invalid-{field}-v{version}.json"),
                    serde_json::to_vec(&rejected).unwrap(), true, 170).unwrap();
                assert!(!rejected.issues.is_empty(), "accepted {field} input without exact representation");
                assert!(ledger.confirm_fund(&rejected.id, &rejected.raw_sha256, true, 180).is_err());
            }
        }
        assert_eq!(serde_json::to_value(ledger.fund_order_view(200).unwrap()).unwrap(), orders);
    let cash_after = ledger.read(&cash_account, 200).unwrap();
    assert_eq!(serde_json::to_value((&cash_after.view.cash, &cash_after.cash_events, &cash_after.trades)).unwrap(), cash_before);
    assert!(ledger.fund_view().unwrap().platforms.iter().all(|p| !p.connected && !p.verified));
    drop(ledger);
    let mut vault = ManagedVault::open(&parent.join(owner.key()), keys.clone()).unwrap();
    for (_, snapshot, shares, nav, _) in &expected {
        let saved = fund_statement_snapshots::load(vault.database(), snapshot).unwrap();
        assert_eq!(saved.shares.to_string(), *shares);
        assert_eq!(saved.nav.to_string(), *nav);
    }
    for (table, count) in [("fund_statement_snapshots", 2), ("identity_fund_receipts", 2),
        ("fund_orders", 0), ("fund_order_confirmations", 0)] {
        assert_eq!(vault.database().read(|cn| cn.query_row(&format!("SELECT count(*) FROM {table}"), [],
            |row| row.get::<_, i64>(0))).unwrap(), count);
    }
    drop(vault);
    let mut reopened = Ledger::open_identity(&parent, keys, &grant).unwrap();
    let cash_reopened = reopened.read(&cash_account, 200).unwrap();
    assert_eq!(serde_json::to_value((&cash_reopened.view.cash, &cash_reopened.cash_events, &cash_reopened.trades)).unwrap(), cash_before);
    let view = reopened.fund_view().unwrap();
    for (id, _, shares, nav, raw) in &expected {
        let row = view.files.iter().find(|row| &row.file.id == id).unwrap();
        assert_eq!(&row.file.raw, raw);
        let parsed = row.file.parsed.as_ref().unwrap();
        assert_eq!(parsed.shares.to_string(), *shares);
        assert_eq!(parsed.nav.to_string(), *nav);
        assert!(row.receipt.is_some());
    }
    }
}
