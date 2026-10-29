#[path = "../test-support/identity_fixture.rs"]
mod shared_identity_fixture;
use shared_identity_fixture::{TestKeys, profile, session};
use nanfeng_storage::{
    broker_credentials::BrokerCredentialRef, broker_months::Request, financial_recovery,
    financial_summary::{Query, ValuationPolicy}, identity_workspace::IdentityCache,
    ledger_workflow::{Input, Ledger}, managed::ManagedVault,
};
use std::sync::Arc;

#[test]
fn old_v2_missing_source_changed_cold_read_and_readonly_backup_preserve_originals() {
    std::thread::Builder::new().name("legacy-month-restoration".into())
        .stack_size(8 * 1024 * 1024).spawn(|| {
        let root = tempfile::tempdir().unwrap();
        let keys = Arc::new(TestKeys::default());
        let mut cache = IdentityCache::open(&root.path().join("identity"), keys.clone()).unwrap();
        let person = profile(&"1".repeat(32));
        let grant = cache.save_verified(&person, "ISOLATED SYNTHETIC LEGACY", &session(&person)).unwrap();
        let parent = root.path().join("finance");
        std::fs::create_dir(&parent).unwrap();
        let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
        let preview = ledger.preview_mapped(Input::Account {
            label: "Legacy archive original account".into(), opening: "1000".parse().unwrap(),
            opening_ms: 1, evidence: "Independent original opening 1000".into(),
        }, 100, Some("USD".into()), None).unwrap();
        let account = ledger.confirm(&preview.token, 101).unwrap().result.account.id;
        let before = serde_json::to_value(ledger.read(&account, 150).unwrap()).unwrap();
        let query = Query {currency:"USD".into(),at_ms:150,known_ms:150,market_offset:0,
            market_max_age:0,fx_max_age:0,valuation_policy:ValuationPolicy::TradeDateV2,fund_scope:None};
        let report = ledger.reporting_summary(&query).unwrap();
        assert_eq!(report.total.unwrap().to_string(), "1000");
        let frozen = ledger.freeze_summary(&query, &report.fingerprint, 150).unwrap();
        let frozen_bytes = serde_json::to_vec(&frozen).unwrap();
        let raw1 = br#"<FlexQueryResponse type="AF"><FlexStatements count="1"><FlexStatement accountId="U_LEGACY_M3" fromDate="20260901" toDate="20260930"><AccountInformation accountId="U_LEGACY_M3" currency="USD"/><ChangeInNAV accountId="U_LEGACY_M3" fromDate="20260901" toDate="20260930" startingValue="1000" endingValue="1001.25"/><CashReport/><Trades/><OpenPositions/><CashTransactions/><CorporateActions/></FlexStatement></FlexStatements></FlexQueryResponse>"#;
        let raw2 = String::from_utf8(raw1.to_vec()).unwrap().replace("1001.25", "1002.75").into_bytes();
        let mut metadata = Vec::new();
        for (index, raw) in [raw1.as_slice(), raw2.as_slice()].into_iter().enumerate() {
            let request = Request{id:(index+2).to_string().repeat(32),account:"U_LEGACY_M3".into(),
                period:"2026-09".into(),query_id:"900001".into(),
                credential:BrokerCredentialRef{owner:person.user_id.clone(),id:"4".repeat(32),version:1},
                requested_ms:110+index as i64};
            ledger.broker_month_prepare(request.clone()).unwrap();
            ledger.broker_month_start_send(&request.id).unwrap();
            ledger.broker_month_save_reference(&request.id, "123456789").unwrap();
            metadata.push(ledger.broker_month_archive(&request.id, raw, 120+index as i64).unwrap());
        }
        assert_eq!(metadata[0].version, 1);assert_eq!(metadata[1].version, 2);
        assert_ne!(metadata[0].sha256, metadata[1].sha256);
        drop(ledger);
        // Synthetic legacy storage fixture through the public encrypted repository.
        // No production database, AVD, Raw bytes, owner, version or digest is edited.
        let mut vault = ManagedVault::open(&parent.join(person.key()), keys.clone()).unwrap();
        let mut historical_json = Vec::new();
        for meta in &metadata {
            let mut legacy = serde_json::to_value(meta).unwrap();
            assert!(legacy.as_object_mut().unwrap().remove("source_changed").is_some());
            let json = serde_json::to_string(&legacy).unwrap();
            vault.database().write(|tx| {
                assert_eq!(tx.execute("UPDATE broker_month_raw SET metadata=?1 WHERE owner=?2 AND id=?3",
                    rusqlite::params![json, person.user_id, meta.id])?, 1);
                Ok(())
            }).unwrap();
            historical_json.push(json);
        }
        drop(vault);
        let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
        for (index, meta) in metadata.iter().enumerate() {
            let restored = ledger.broker_month_metadata(&meta.id).unwrap().unwrap();
            assert_eq!(restored.version, (index+1) as u32);
            assert_eq!(restored.source_changed, index==1);
            assert_eq!(restored.sha256, meta.sha256);
            assert_eq!(restored.id, meta.id);
            assert_eq!(ledger.broker_month_raw(&meta.id).unwrap().as_slice(),
                if index==0 {raw1.as_slice()} else {raw2.as_slice()});
        }
        assert_eq!(serde_json::to_value(ledger.read(&account,150).unwrap()).unwrap(), before);
        assert_eq!(serde_json::to_vec(&ledger.summary_by_id(&frozen.id).unwrap()).unwrap(), frozen_bytes);
        let backups = root.path().join("backups");std::fs::create_dir(&backups).unwrap();
        let backup = ledger.backup_finance(&backups).unwrap();
        let material = ledger.reveal_recovery(&backup.id).unwrap();
        let package = std::fs::read(&backup.package_path).unwrap();
        let other = profile(&"8".repeat(32));
        let other_grant = cache.save_verified(&other, "ISOLATED OTHER OWNER", &session(&other)).unwrap();
        assert!(financial_recovery::prepare(&root.path().join("wrong-owner"),
            &other_grant, &package, &material, 150).is_err());
        let (pending, preview) = financial_recovery::prepare(&root.path().join("recovery"),
            &grant, &package, &material, 150).unwrap();
        let (mut readonly, _) = pending.confirm(&preview.token, &grant, Arc::new(TestKeys::default()),151).unwrap();
        assert_eq!(serde_json::to_value(readonly.read(&account,150).unwrap()).unwrap(), before);
        assert_eq!(serde_json::to_vec(&readonly.summary_by_id(&frozen.id).unwrap()).unwrap(), frozen_bytes);
        for (index, meta) in metadata.iter().enumerate() {
            let restored = readonly.broker_month_metadata(&meta.id).unwrap().unwrap();
            assert_eq!(restored, metadata[index]);
            assert_eq!(restored.source_changed, index==1);
            assert_eq!(readonly.broker_month_raw(&meta.id).unwrap().as_slice(),
                if index==0 {raw1.as_slice()} else {raw2.as_slice()});
        }
        assert!(readonly.broker_month_rebuild_parsed(&metadata[1].id).unwrap_err().contains("READONLY"));
        drop(readonly);drop(ledger);
        // Cold reads and recovery must not silently migrate immutable metadata.
        let mut original = ManagedVault::open(&parent.join(person.key()), keys).unwrap();
        for (index, meta) in metadata.iter().enumerate() {
            let stored:String=original.database().read(|cn|cn.query_row(
                "SELECT metadata FROM broker_month_raw WHERE owner=?1 AND id=?2",
                rusqlite::params![person.user_id,meta.id],|r|r.get(0))).unwrap();
            assert_eq!(stored,historical_json[index]);
            assert!(serde_json::from_str::<serde_json::Value>(&stored).unwrap().get("source_changed").is_none());
        }
    }).unwrap().join().unwrap();
}
