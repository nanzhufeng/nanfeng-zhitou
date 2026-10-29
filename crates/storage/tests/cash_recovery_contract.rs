// Independent versioned fixtures deliberately reuse the same synthetic research helpers.
#![allow(clippy::duplicate_mod)]
use nanfeng_core::events::*;
use nanfeng_storage::{
    cash_recovery::VerifiedCashBackup,
    credentials::{CredentialError, KeyId, KeyRepository},
    events::*,
    managed::ManagedVault,
    recovery::{BackupPolicy, VerifiedBackup},
    vault::{DatabaseKey, EncryptedDatabase},
};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};
#[derive(Default)]
struct Keys(Mutex<HashMap<String, [u8; 32]>>);
impl KeyRepository for Keys {
    fn create_random(&self, id: &KeyId) -> Result<DatabaseKey, CredentialError> {
        let mut bytes = [0; 32];
        getrandom::fill(&mut bytes).unwrap();
        assert!(
            self.0
                .lock()
                .unwrap()
                .insert(id.to_string(), bytes)
                .is_none()
        );
        Ok(DatabaseKey::from_bytes(bytes))
    }
    fn load(&self, id: &KeyId) -> Result<DatabaseKey, CredentialError> {
        self.0
            .lock()
            .unwrap()
            .get(&id.to_string())
            .copied()
            .map(DatabaseKey::from_bytes)
            .ok_or(CredentialError::Missing)
    }
}
#[path = "../test-support/cash_recovery_fixture.rs"]
mod fixture;
use fixture::{catalog, command, context, populate};
#[path = "../test-support/action_application_fixture.rs"]
mod action_fixture;
#[path = "../test-support/portfolio_aggregation_fixture.rs"]
mod aggregate_fixture;
#[path = "../test-support/import_batches_fixture.rs"]
mod batch_fixture;
#[path = "../test-support/fx_reporting_fixture.rs"]
mod fx_report_fixture;
#[path = "../test-support/market_intake_fixture.rs"]
mod market_fixture;
#[path = "../test-support/fund_overlap_fixture.rs"]
mod overlap_fixture;
#[path = "../test-support/portfolio_projection_fixture.rs"]
mod portfolio_fixture;
#[path = "../test-support/portfolio_returns_fixture.rs"]
mod portfolio_return_fixture;
#[path = "../test-support/research_fixture.rs"]
mod research_fixture;
#[path = "../test-support/strict_returns_fixture.rs"]
mod strict_fixture;
#[path = "../test-support/valuation_fixture.rs"]
mod valuation_fixture;
#[path = "../test-support/watch_jobs_fixture.rs"]
mod watch_fixture;
#[path = "../test-support/ai_workflow_fixture.rs"]
mod workflow_fixture;
#[test]
fn full_store_audit_is_independent_of_heads_and_sensitive_values_are_not_exported() {
    let dir = tempfile::tempdir().unwrap();
    let key = DatabaseKey::generate().unwrap();
    let mut db = EncryptedDatabase::create(&dir.path().join("audit.db"), Some(&key)).unwrap();
    populate(&mut db);
    let before = audit_cash_store(&db).unwrap();
    assert_eq!((before.accounts, before.commands, before.events), (2, 4, 4));
    assert_eq!(before.cash_analyses, 1);
    assert_eq!(
        (
            before.audit_version,
            before.identity_catalogs,
            before.instruments,
            before.listing_versions,
            before.mapping_versions
        ),
        (5, 1, 2, 2, 2)
    );
    let json = serde_json::to_string(&before).unwrap();
    assert!(!json.contains("9007199254740993"));
    assert!(!json.contains("cash-recovery-fixture"));
    db.write(|tx| tx.execute("DELETE FROM cash_heads", []))
        .unwrap();
    assert_eq!(audit_cash_store(&db).unwrap(), before);
    rebuild_heads(&mut db, &context(1)).unwrap();
    assert_eq!(audit_cash_store(&db).unwrap(), before);
}
#[test]
fn audit_rejects_valid_sql_with_inconsistent_command_receipt_or_ownership() {
    for corruption in [
        "UPDATE cash_commands SET receipt=X'7B7D' WHERE owner='00000000000000000000000000000001'",
        "UPDATE cash_commands SET command=(SELECT command FROM cash_commands WHERE owner='00000000000000000000000000000002' LIMIT 1) WHERE owner='00000000000000000000000000000001'",
    ] {
        let dir = tempfile::tempdir().unwrap();
        let key = DatabaseKey::generate().unwrap();
        let mut db = EncryptedDatabase::create(&dir.path().join("audit.db"), Some(&key)).unwrap();
        populate(&mut db);
        // Isolated deliberate corruption: retain schema after tampering so the
        // generic SQLCipher/schema verifier alone cannot detect this error.
        db.write(|tx| {tx.execute_batch("DROP TRIGGER cash_commands_no_update;")?;tx.execute_batch(corruption)?;tx.execute_batch("CREATE TRIGGER cash_commands_no_update BEFORE UPDATE ON cash_commands BEGIN SELECT RAISE(ABORT,'immutable cash command'); END;")}).unwrap();
        db.verify_integrity().unwrap();
        assert!(read_journal(&db, &context(1)).is_ok());
        assert!(audit_cash_store(&db).is_err());
    }
}
#[test]
fn cash_backup_requires_audit_and_preserves_complete_fact_fingerprint_on_restore() {
    let dir = tempfile::tempdir().unwrap();
    let keys = Arc::new(Keys::default());
    let mut source = ManagedVault::create(&dir.path().join("source"), keys.clone()).unwrap();
    populate(source.database());
    let expected = audit_cash_store(source.database()).unwrap();
    let catalog = catalog();
    let policy = BackupPolicy {
        data_version: 5,
        algorithm_version: 1,
        catalog: &catalog,
    };
    let package = dir.path().join("cash.nfzbackup");
    let (_, code) = source.create_recovery_backup(&package, &policy).unwrap();
    let verified =
        VerifiedCashBackup::new(VerifiedBackup::open(&package, &code, &policy).unwrap()).unwrap();
    assert_eq!(verified.audit(), &expected);
    let target = dir.path().join("restored");
    let mut restored = verified.restore_to_new(&target, keys.clone()).unwrap();
    assert_eq!(audit_cash_store(restored.database()).unwrap(), expected);
    assert_eq!(
        nanfeng_storage::accounts::read_account(
            restored.database(),
            &context(1).owner,
            &context(1).account
        )
        .unwrap()
        .state,
        nanfeng_core::accounts::AccountState::Closed
    );
    assert!(
        !nanfeng_storage::accounts::read_currency(restored.database(), &context(2).owner, "USD")
            .unwrap()
            .enabled
    );
    assert_eq!(
        append(restored.database(), &command(1), || panic!(
            "restored retry"
        ))
        .unwrap()
        .sequences,
        vec!["1"]
    );
    drop(restored);
    let mut reopened = ManagedVault::open(&target, keys).unwrap();
    assert_eq!(audit_cash_store(reopened.database()).unwrap(), expected);
    assert_eq!(audit_cash_store(source.database()).unwrap(), expected);
}

#[test]
fn a_schema_valid_but_inconsistent_backup_is_rejected_before_target_creation() {
    let dir = tempfile::tempdir().unwrap();
    let keys = Arc::new(Keys::default());
    let mut source = ManagedVault::create(&dir.path().join("source"), keys).unwrap();
    populate(source.database());
    source.database().write(|tx| {tx.execute_batch("DROP TRIGGER cash_commands_no_update; UPDATE cash_commands SET receipt=X'7B7D'; CREATE TRIGGER cash_commands_no_update BEFORE UPDATE ON cash_commands BEGIN SELECT RAISE(ABORT,'immutable cash command'); END;")}).unwrap();
    let catalog = catalog();
    let policy = BackupPolicy {
        data_version: 5,
        algorithm_version: 1,
        catalog: &catalog,
    };
    let package = dir.path().join("bad.nfzbackup");
    let (_, code) = source.create_recovery_backup(&package, &policy).unwrap();
    let transport = VerifiedBackup::open(&package, &code, &policy).unwrap();
    let target = dir.path().join("must-not-exist");
    assert!(VerifiedCashBackup::new(transport).is_err());
    assert!(!target.exists());
}

#[derive(Clone, Copy)]
enum CandidateChange {
    Cash,
    Identity,
    Calculation,
}
struct ChangedCandidateKeys {
    inner: Keys,
    target: std::path::PathBuf,
    changed: std::sync::atomic::AtomicBool,
    change: CandidateChange,
}
impl KeyRepository for ChangedCandidateKeys {
    fn create_random(&self, id: &KeyId) -> Result<DatabaseKey, CredentialError> {
        self.inner.create_random(id)
    }
    fn load(&self, id: &KeyId) -> Result<DatabaseKey, CredentialError> {
        let key = self.inner.load(id)?;
        if !self.changed.swap(true, std::sync::atomic::Ordering::SeqCst) {
            let path = self.target.join(format!("data-{id}.db"));
            let mut db = EncryptedDatabase::open(&path, Some(&key)).unwrap();
            let before = audit_cash_store(&db).unwrap();
            if matches!(self.change, CandidateChange::Calculation) {
                let bytes: Vec<u8> = db
                    .read(|cn| {
                        cn.query_row(
                            "SELECT payload FROM cash_analysis_requests LIMIT 1",
                            [],
                            |r| r.get(0),
                        )
                    })
                    .unwrap();
                let mut spec: nanfeng_core::cash_analysis::CashAnalysisSpec =
                    serde_json::from_slice(&bytes).unwrap();
                spec.balance.opening.as_mut().unwrap().evidence.raw = vec![9, 8, 7];
                let bytes = serde_json::to_vec(&spec).unwrap();
                let sha = Sha256::digest(&bytes);
                db.write(|tx| {tx.execute_batch("DROP TRIGGER cash_analysis_requests_no_update;")?;tx.execute("UPDATE cash_analysis_requests SET payload=?1,payload_sha=?2",rusqlite::params![bytes,sha.as_slice()])?;tx.execute_batch("CREATE TRIGGER cash_analysis_requests_no_update BEFORE UPDATE ON cash_analysis_requests BEGIN SELECT RAISE(ABORT,'immutable calculation input'); END;")}).unwrap();
                let after = audit_cash_store(&db).unwrap();
                assert_eq!(before.cash_analyses, after.cash_analyses);
                assert_ne!(before.facts_sha256, after.facts_sha256);
                return Ok(key);
            }
            if matches!(self.change, CandidateChange::Identity) {
                // Deliberate mutation of this isolated restoration candidate.
                // Keep valid schema and identical row counts, change history only.
                db.write(|tx|tx.execute_batch("DROP TRIGGER identity_mappings_no_update; UPDATE identity_mappings SET reason='different valid review history' WHERE revision=2; CREATE TRIGGER identity_mappings_no_update BEFORE UPDATE ON identity_mappings BEGIN SELECT RAISE(ABORT,'immutable identity record'); END;")).unwrap();
                let after = audit_cash_store(&db).unwrap();
                assert_eq!(before.mapping_versions, after.mapping_versions);
                assert_ne!(before.facts_sha256, after.facts_sha256);
                return Ok(key);
            }
            let bytes: Vec<u8> = db
                .read(|cn| {
                    cn.query_row("SELECT payload FROM cash_events WHERE seq=1", [], |r| {
                        r.get(0)
                    })
                })
                .unwrap();
            let mut record: RecordedEvent = serde_json::from_slice(&bytes).unwrap();
            record.event.evidence.raw = vec![1, 2, 3];
            let mut changed = command(1);
            changed.events[0] = record.event.clone();
            let payload = serde_json::to_vec(&record).unwrap();
            let hash = Sha256::digest(&payload);
            let command_bytes = serde_json::to_vec(&changed).unwrap();
            db.write(|tx| {
                tx.execute_batch("DROP TRIGGER cash_events_no_update; DROP TRIGGER cash_commands_no_update;")?;
                tx.execute("UPDATE cash_events SET payload=?1,payload_sha=?2 WHERE seq=1",rusqlite::params![payload,hash.as_slice()])?;
                tx.execute("UPDATE cash_commands SET command=?1 WHERE owner=?2 AND account=?3 AND id=?4",rusqlite::params![command_bytes,changed.context.owner,changed.context.account,changed.id])?;
                tx.execute_batch("CREATE TRIGGER cash_events_no_update BEFORE UPDATE ON cash_events BEGIN SELECT RAISE(ABORT,'immutable cash event'); END; CREATE TRIGGER cash_commands_no_update BEFORE UPDATE ON cash_commands BEGIN SELECT RAISE(ABORT,'immutable cash command'); END;")
            }).unwrap();
            let after = audit_cash_store(&db).unwrap();
            assert_eq!(
                (before.accounts, before.commands, before.events),
                (after.accounts, after.commands, after.events)
            );
            assert_ne!(before.facts_sha256, after.facts_sha256);
        }
        Ok(key)
    }
}
#[test]
fn valid_but_changed_candidate_cannot_be_published_as_the_frozen_backup() {
    for change in [
        CandidateChange::Cash,
        CandidateChange::Identity,
        CandidateChange::Calculation,
    ] {
        let dir = tempfile::tempdir().unwrap();
        let mut source =
            ManagedVault::create(&dir.path().join("source"), Arc::new(Keys::default())).unwrap();
        populate(source.database());
        let expected = audit_cash_store(source.database()).unwrap();
        let catalog = catalog();
        let policy = BackupPolicy {
            data_version: 5,
            algorithm_version: 1,
            catalog: &catalog,
        };
        let package = dir.path().join("backup");
        let (_, code) = source.create_recovery_backup(&package, &policy).unwrap();
        let verified =
            VerifiedCashBackup::new(VerifiedBackup::open(&package, &code, &policy).unwrap())
                .unwrap();
        let target = dir.path().join("unpublished");
        let keys = Arc::new(ChangedCandidateKeys {
            inner: Keys::default(),
            target: target.clone(),
            changed: std::sync::atomic::AtomicBool::new(false),
            change,
        });
        assert!(verified.restore_to_new(&target, keys.clone()).is_err());
        assert_eq!(std::fs::read_dir(target.join("heads")).unwrap().count(), 0);
        assert!(!target.join("initialized.json").exists());
        assert!(ManagedVault::open(&target, keys).is_err());
        assert_eq!(audit_cash_store(source.database()).unwrap(), expected);
    }
}

#[test]
fn cash_gate_rejects_unsupported_domain_versions_even_if_transport_policy_accepts() {
    let dir = tempfile::tempdir().unwrap();
    let mut source =
        ManagedVault::create(&dir.path().join("source"), Arc::new(Keys::default())).unwrap();
    populate(source.database());
    let catalog = catalog();
    for (data_version, algorithm_version) in [(6, 1), (5, 2), (1, 1), (2, 1), (3, 1)] {
        let policy = BackupPolicy {
            data_version,
            algorithm_version,
            catalog: &catalog,
        };
        let path = dir
            .path()
            .join(format!("version-{data_version}-{algorithm_version}"));
        let (_, code) = source.create_recovery_backup(&path, &policy).unwrap();
        let transport = VerifiedBackup::open(&path, &code, &policy).unwrap();
        assert!(VerifiedCashBackup::new(transport).is_err());
    }
}

#[test]
fn legacy_v2_cash_restores_without_inventing_an_identity_catalog() {
    let dir = tempfile::tempdir().unwrap();
    let keys = Arc::new(Keys::default());
    let mut source = ManagedVault::create(&dir.path().join("legacy"), keys.clone()).unwrap();
    let migrations = catalog();
    let legacy = &migrations[..2];
    source.database().migrate(legacy).unwrap();
    let c = context(1);
    use nanfeng_storage::accounts as registry;
    registry::register_currency(source.database(), &c.owner, "USD", 2, 100).unwrap();
    registry::set_currency_enabled(source.database(), &c.owner, "USD", 1, true, 100).unwrap();
    registry::open_account(source.database(), &c.owner, &c.account, "USD", 100).unwrap();
    registry::set_account_state(
        source.database(),
        &c.owner,
        &c.account,
        1,
        nanfeng_core::accounts::AccountState::Active,
        100,
    )
    .unwrap();
    append(source.database(), &command(1), || Ok(200)).unwrap();
    let expected = audit_cash_store(source.database()).unwrap();
    assert_eq!(expected.audit_version, 2);
    assert_eq!(expected.identity_catalogs, 0);
    let policy = BackupPolicy {
        data_version: 2,
        algorithm_version: 1,
        catalog: legacy,
    };
    let package = dir.path().join("legacy-backup");
    let (_, code) = source.create_recovery_backup(&package, &policy).unwrap();
    let verified =
        VerifiedCashBackup::new(VerifiedBackup::open(&package, &code, &policy).unwrap()).unwrap();
    let mut restored = verified
        .restore_to_new(&dir.path().join("restored-v2"), keys)
        .unwrap();
    assert_eq!(audit_cash_store(restored.database()).unwrap(), expected);
    assert!(
        !restored
            .database()
            .read(|cn| cn.query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='security_catalogs')",
                [],
                |r| r.get::<_, bool>(0)
            ))
            .unwrap()
    );
    let false_upgrade = BackupPolicy {
        data_version: 4,
        algorithm_version: 1,
        catalog: legacy,
    };
    let package = dir.path().join("false-upgrade");
    let (_, code) = source
        .create_recovery_backup(&package, &false_upgrade)
        .unwrap();
    assert!(
        VerifiedCashBackup::new(VerifiedBackup::open(&package, &code, &false_upgrade).unwrap())
            .is_err()
    );
}

#[test]
fn legacy_v3_identity_store_restores_without_inventing_calculations() {
    use nanfeng_core::securities::{IdentityEvidence, Instrument, InstrumentKind, LocalCatalog};
    use nanfeng_storage::securities::{create_catalog, save_evidence, save_instrument};
    let dir = tempfile::tempdir().unwrap();
    let keys = Arc::new(Keys::default());
    let mut source = ManagedVault::create(&dir.path().join("v3-source"), keys.clone()).unwrap();
    let full = catalog();
    let legacy = &full[..3];
    source.database().migrate(legacy).unwrap();
    let id = |n: u32| format!("{n:032x}");
    create_catalog(
        source.database(),
        LocalCatalog {
            id: id(1),
            label: "synthetic legacy".into(),
        },
    )
    .unwrap();
    save_evidence(
        source.database(),
        IdentityEvidence {
            catalog: id(1),
            id: id(2),
            source: "fixture".into(),
            record_key: "one".into(),
            source_version: "1".into(),
            raw: vec![0, 255],
            recorded_ms: 100,
        },
    )
    .unwrap();
    save_instrument(
        source.database(),
        Instrument {
            catalog: id(1),
            id: id(3),
            kind: InstrumentKind::Stock,
            name: "Synthetic legacy instrument".into(),
            evidence: id(2),
            recorded_ms: 100,
        },
    )
    .unwrap();

    let expected = audit_cash_store(source.database()).unwrap();
    assert_eq!(
        (
            expected.audit_version,
            expected.instruments,
            expected.cash_analyses
        ),
        (3, 1, 0)
    );
    let policy = BackupPolicy {
        data_version: 3,
        algorithm_version: 1,
        catalog: legacy,
    };
    let package = dir.path().join("legacy-backup");
    let (_, code) = source.create_recovery_backup(&package, &policy).unwrap();
    let backup =
        VerifiedCashBackup::new(VerifiedBackup::open(&package, &code, &policy).unwrap()).unwrap();
    let mut restored = backup
        .restore_to_new(&dir.path().join("v3-restored"), keys)
        .unwrap();
    assert_eq!(audit_cash_store(restored.database()).unwrap(), expected);
    assert!(
        !restored
            .database()
            .read(|cn| cn.query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='cash_analysis_requests')",
                [],
                |r| r.get::<_, bool>(0)
            ))
            .unwrap()
    );
}

#[test]
fn v29_fund_platform_profile_backup_remains_compatible() {
    fund_backup_contract(29, None);
}
#[test]
fn v30_fund_statement_backup_restores_with_the_same_audit() {
    fund_backup_contract(30, None);
}
#[test]
fn v31_fund_reconciliation_backup_restores_with_the_same_audit() {
    fund_backup_contract(31, None);
}
#[test]
fn v31_recovery_gate_rejects_stale_reconciliation_before_target_creation() {
    fund_backup_contract(31, Some("stale"));
}
#[test]
fn v31_recovery_gate_rejects_schema_valid_forged_report_before_target_creation() {
    fund_backup_contract(31, Some("tamper"));
}
#[test]
fn v32_overlap_facts_backup_restores_with_same_audit() {
    fund_backup_contract(32, None);
}
#[test]
fn v33_overlap_report_backup_restores_with_same_audit() {
    fund_backup_contract(33, None);
}
#[test]
fn v33_overlap_stale_cache_is_rejected_before_restore_target() {
    fund_backup_contract(33, Some("overlap_stale"));
}
#[test]
fn v33_overlap_forged_cache_is_rejected_before_restore_target() {
    fund_backup_contract(33, Some("overlap_tamper"));
}
#[test]
fn v33_overlap_tampered_fact_is_rejected_before_restore_target() {
    fund_backup_contract(33, Some("overlap_fact"));
}
#[test]
fn v34_research_chain_backup_restores_with_same_audit() {
    fund_backup_contract(34, None);
}
#[test]
fn v35_research_report_backup_restores_with_same_audit() {
    fund_backup_contract(35, None);
}
#[test]
fn v35_research_stale_cache_is_rejected_before_restore_target() {
    fund_backup_contract(35, Some("research_stale"));
}
#[test]
fn v35_research_forged_cache_is_rejected_before_restore_target() {
    fund_backup_contract(35, Some("research_cache"));
}
#[test]
fn v35_research_origin_metadata_tampering_is_rejected_before_restore_target() {
    fund_backup_contract(35, Some("research_fact"));
}
#[test]
fn v36_valuation_facts_restore_with_same_audit() {
    fund_backup_contract(36, None);
}
#[test]
fn v37_opportunity_cache_restores_with_same_audit() {
    fund_backup_contract(37, None);
}
#[test]
fn v37_stale_opportunity_cache_rejected_before_target() {
    fund_backup_contract(37, Some("valuation_stale"));
}
#[test]
fn v37_forged_opportunity_cache_rejected_before_target() {
    fund_backup_contract(37, Some("valuation_cache"));
}
#[test]
fn v37_forged_calculation_rejected_before_target() {
    fund_backup_contract(37, Some("valuation_fact"));
}
#[test]
fn v38_ai_workflow_restores_with_same_audit() {
    fund_backup_contract(38, None);
}
#[test]
fn v38_unresolved_attempt_restores_without_blind_retry() {
    fund_backup_contract(38, Some("workflow_unresolved"));
}
#[test]
fn v39_ai_report_restores_with_same_audit() {
    fund_backup_contract(39, None);
}
#[test]
fn v39_stale_ai_report_rejected_before_target() {
    fund_backup_contract(39, Some("workflow_stale"));
}
#[test]
fn v39_forged_ai_report_rejected_before_target() {
    fund_backup_contract(39, Some("workflow_cache"));
}
#[test]
fn v39_forged_ai_candidate_rejected_before_target() {
    fund_backup_contract(39, Some("workflow_fact"));
}
#[test]
fn v40_watch_facts_restore_with_same_audit() {
    fund_backup_contract(40, None);
}
#[test]
fn v41_watch_report_restores_with_same_audit() {
    fund_backup_contract(41, None);
}
#[test]
fn v40_unresolved_watch_attempt_restores_without_blind_retry() {
    fund_backup_contract(40, Some("watch_unresolved"));
}
#[test]
fn v41_stale_watch_report_rejected_before_target() {
    fund_backup_contract(41, Some("watch_stale"));
}
#[test]
fn v41_forged_watch_report_rejected_before_target() {
    fund_backup_contract(41, Some("watch_cache"));
}
#[test]
fn v41_forged_watch_snapshot_or_notification_rejected_before_target() {
    for kind in ["watch_snapshot", "watch_notification"] {
        fund_backup_contract(41, Some(kind));
    }
}
#[test]
fn v42_reviewed_import_restores_with_same_financial_receipt() {
    fund_backup_contract(42, None);
}
#[test]
fn v43_import_report_restores_with_same_audit() {
    fund_backup_contract(43, None);
}
#[test]
fn v42_unconfirmed_import_restores_without_automatic_financial_writes() {
    fund_backup_contract(42, Some("batch_unconfirmed"));
}
#[test]
fn v43_stale_import_preview_rejected_before_target() {
    fund_backup_contract(43, Some("batch_stale"));
}
#[test]
fn v43_forged_import_cache_rejected_before_target() {
    fund_backup_contract(43, Some("batch_cache"));
}
#[test]
fn v43_forged_import_candidate_receipt_or_financial_source_rejected_before_target() {
    for kind in ["batch_candidate", "batch_receipt", "batch_trade"] {
        fund_backup_contract(43, Some(kind));
    }
}
#[test]
fn v44_market_snapshot_restores_with_same_sources() {
    fund_backup_contract(44, None);
}
#[test]
fn v45_market_preview_restores_with_same_audit() {
    fund_backup_contract(45, None);
}
#[test]
fn v44_pending_market_inputs_restore_without_publishing() {
    fund_backup_contract(44, Some("market_pending"));
}
#[test]
fn v45_stale_market_preview_rejected_before_target() {
    fund_backup_contract(45, Some("market_stale"));
}
#[test]
fn v45_forged_market_preview_rejected_before_target() {
    fund_backup_contract(45, Some("market_cache"));
}
#[test]
fn v45_forged_market_source_or_omitted_input_prefix_rejected_before_target() {
    for kind in ["market_source", "market_prefix"] {
        fund_backup_contract(45, Some(kind));
    }
}
#[test]
fn v46_portfolio_snapshot_restores_same_cost_and_sources() {
    fund_backup_contract(46, None);
}
#[test]
fn v47_portfolio_report_restores_same_audit() {
    fund_backup_contract(47, None);
}
#[test]
fn v46_unknown_history_stays_unknown_after_restore() {
    fund_backup_contract(46, Some("portfolio_unknown"));
}
#[test]
fn v47_correction_stales_cache_before_restore_target() {
    fund_backup_contract(47, Some("portfolio_stale"));
}
#[test]
fn v47_forged_cost_cache_rejected_before_restore_target() {
    fund_backup_contract(47, Some("portfolio_cache"));
}
#[test]
fn v47_forged_source_or_omitted_trade_rejected_before_restore_target() {
    for kind in ["portfolio_source", "portfolio_omission"] {
        fund_backup_contract(47, Some(kind));
    }
}
#[test]
fn v48_strict_return_report_restores_exact_inputs() {
    fund_backup_contract(48, None);
}
#[test]
fn v49_strict_return_cache_restores_certified_intervals() {
    fund_backup_contract(49, None);
}
#[test]
fn v48_unsupported_return_scope_stays_unavailable() {
    fund_backup_contract(48, Some("strict_unknown"));
}
#[test]
fn v49_forged_strict_cache_rejected_before_target() {
    fund_backup_contract(49, Some("strict_cache"));
}
#[test]
fn v49_forged_return_or_omitted_cash_reference_rejected_before_target() {
    for kind in ["strict_result", "strict_records"] {
        fund_backup_contract(49, Some(kind));
    }
}
#[test]
fn v49_later_cash_revision_preserves_old_return_after_restore() {
    fund_backup_contract(49, Some("strict_later"));
}
#[test]
fn v50_action_application_and_frozen_position_restore() {
    fund_backup_contract(50, None);
}
#[test]
fn v51_action_projection_cache_restores_same_cost() {
    fund_backup_contract(51, None);
}
#[test]
fn v50_action_unknown_history_remains_unknown() {
    fund_backup_contract(50, Some("action_unknown"));
}
#[test]
fn v51_forged_action_cache_rejected_before_target() {
    fund_backup_contract(51, Some("action_cache"));
}
#[test]
fn v51_forged_permission_result_or_omitted_trade_rejected_before_target() {
    for kind in ["action_record", "action_result", "action_records"] {
        fund_backup_contract(51, Some(kind));
    }
}
#[test]
fn v51_revocation_restores_blocked_current_and_frozen_old_position() {
    fund_backup_contract(51, Some("action_revoked"));
}
#[test]
fn v52_fx_native_balances_and_historical_returns_restore() {
    fund_backup_contract(52, None);
}
#[test]
fn v53_fx_current_cache_restores_same_separate_totals() {
    fund_backup_contract(53, None);
}
#[test]
fn v52_missing_fx_context_remains_unknown_after_restore() {
    fund_backup_contract(52, Some("fx_unknown"));
}
#[test]
fn v52_shanghai_fixed_offset_context_restores_exact_report() {
    fund_backup_contract(52, Some("fx_shanghai"));
}
#[test]
fn v53_forged_fx_cache_is_rejected_before_target() {
    fund_backup_contract(53, Some("fx_cache"));
}
#[test]
fn v53_forged_fx_context_snapshot_and_omission_are_rejected_before_target() {
    for kind in ["fx_context", "fx_snapshot", "fx_omission"] {
        fund_backup_contract(53, Some(kind));
    }
}
#[test]
fn v53_late_fx_preserves_old_snapshot_and_changes_current_report() {
    fund_backup_contract(53, Some("fx_later"));
}
#[test]
fn v53_explicit_multi_hop_path_restores_exact_legs_snapshot_and_cache() {
    fund_backup_contract(53, Some("fx_path"));
}
#[test]
fn v54_explicit_account_portfolio_restores_same_separate_totals() {
    fund_backup_contract(54, None);
}
#[test]
fn v55_portfolio_cache_restores_complete_membership() {
    fund_backup_contract(55, None);
}
#[test]
fn v54_missing_foreign_and_uncertain_boundary_remain_blocked() {
    for kind in [
        "aggregate_missing",
        "aggregate_foreign",
        "aggregate_boundary",
    ] {
        fund_backup_contract(54, Some(kind));
    }
}
#[test]
fn v55_forged_portfolio_cache_rejected_before_target() {
    fund_backup_contract(55, Some("aggregate_cache"));
}
#[test]
fn v55_forged_portfolio_result_member_or_omission_rejected_before_target() {
    for kind in [
        "aggregate_snapshot",
        "aggregate_member",
        "aggregate_omission",
    ] {
        fund_backup_contract(55, Some(kind));
    }
}
#[test]
fn v55_appended_account_and_fx_preserve_old_portfolio_and_block_new_totals() {
    fund_backup_contract(55, Some("aggregate_later"));
}
#[test]
fn v56_matched_transfers_and_strict_portfolio_returns_restore() {
    fund_backup_contract(56, None);
}
#[test]
fn v57_strict_portfolio_cache_restores() {
    fund_backup_contract(57, None);
}
#[test]
fn v56_unknown_portfolio_grid_remains_unavailable_after_restore() {
    fund_backup_contract(56, Some("portfolio_return_unknown"));
}
#[test]
fn v57_forged_portfolio_transfer_snapshot_and_omission_rejected() {
    for kind in [
        "portfolio_return_approval",
        "portfolio_return_snapshot",
        "portfolio_return_omission",
    ] {
        fund_backup_contract(57, Some(kind));
    }
}
#[test]
fn v57_forged_strict_portfolio_cache_rejected() {
    fund_backup_contract(57, Some("portfolio_return_cache"));
}
#[test]
fn v57_late_fx_keeps_frozen_transfer_and_portfolio_but_blocks_current() {
    fund_backup_contract(57, Some("portfolio_return_later"));
}
#[test]
fn v57_cross_day_transit_approval_snapshot_and_cache_restore_exactly() {
    fund_backup_contract(57, Some("portfolio_return_transit"));
}
#[test]
fn v57_transfer_revision_and_only_active_replacement_restore_exactly() {
    fund_backup_contract(57, Some("portfolio_return_revision"));
}
fn fund_backup_contract(data_version: u32, corruption: Option<&str>) {
    let fx_shanghai = corruption == Some("fx_shanghai");
    let fx_path = corruption == Some("fx_path");
    let portfolio_return_unknown = corruption == Some("portfolio_return_unknown");
    let portfolio_return_later = corruption == Some("portfolio_return_later");
    let portfolio_return_transit = corruption == Some("portfolio_return_transit");
    let portfolio_return_revision = corruption == Some("portfolio_return_revision");
    let aggregate_state = corruption.filter(|k| {
        matches!(
            *k,
            "aggregate_missing" | "aggregate_foreign" | "aggregate_boundary"
        )
    });
    let aggregate_later = corruption == Some("aggregate_later");
    let fx_unknown = corruption == Some("fx_unknown");
    let fx_later = corruption == Some("fx_later");
    let action_unknown = corruption == Some("action_unknown");
    let action_revoked = corruption == Some("action_revoked");
    let strict_unknown = corruption == Some("strict_unknown");
    let strict_later = corruption == Some("strict_later");
    let portfolio_unknown = corruption == Some("portfolio_unknown");
    let market_pending = corruption == Some("market_pending");
    let workflow_unresolved = corruption == Some("workflow_unresolved");
    let watch_unresolved = corruption == Some("watch_unresolved");
    let batch_unconfirmed = matches!(corruption, Some("batch_unconfirmed" | "batch_stale"));
    let corruption = corruption.filter(|v| {
        *v != "portfolio_return_unknown"
            && *v != "portfolio_return_later"
            && *v != "portfolio_return_transit"
            && *v != "portfolio_return_revision"
            && *v != "workflow_unresolved"
            && *v != "watch_unresolved"
            && *v != "batch_unconfirmed"
            && *v != "market_pending"
            && *v != "portfolio_unknown"
            && *v != "strict_unknown"
            && *v != "strict_later"
            && *v != "action_unknown"
            && *v != "action_revoked"
            && *v != "fx_unknown"
            && *v != "fx_shanghai"
            && *v != "fx_path"
            && *v != "fx_later"
            && !matches!(
                *v,
                "aggregate_missing"
                    | "aggregate_foreign"
                    | "aggregate_boundary"
                    | "aggregate_later"
            )
    });
    use nanfeng_core::fx_rates::{FxRateObservation, FxStatus};
    use nanfeng_storage::{fx_rates, vault::Migration};

    let directory = tempfile::tempdir().unwrap();
    let keys = Arc::new(Keys::default());
    let mut source =
        ManagedVault::create(&directory.path().join("v13-source"), keys.clone()).unwrap();
    populate(source.database());
    let catalog = [
        Migration {
            version: 1,
            name: "cash_recovery_fixture",
            sql: nanfeng_storage::events::SCHEMA,
        },
        Migration {
            version: 2,
            name: "account_registry",
            sql: nanfeng_storage::accounts::SCHEMA,
        },
        Migration {
            version: 3,
            name: "security_identity",
            sql: nanfeng_storage::securities::SCHEMA,
        },
        Migration {
            version: 4,
            name: "cash_analysis",
            sql: nanfeng_storage::cash_analysis::SCHEMA,
        },
        Migration {
            version: 5,
            name: "local_identity_access",
            sql: nanfeng_storage::identity_access::SCHEMA,
        },
        Migration {
            version: 6,
            name: "cloud privacy",
            sql: nanfeng_storage::cloud_privacy::SCHEMA,
        },
        Migration {
            version: 7,
            name: "ai routing",
            sql: nanfeng_storage::ai_routing::SCHEMA,
        },
        Migration {
            version: 8,
            name: "market prices",
            sql: nanfeng_storage::market_prices::SCHEMA,
        },
        Migration {
            version: 9,
            name: "fx",
            sql: fx_rates::SCHEMA,
        },
        Migration {
            version: 10,
            name: "market sessions",
            sql: nanfeng_storage::market_sessions::SCHEMA,
        },
        Migration {
            version: 11,
            name: "corporate actions",
            sql: nanfeng_storage::corporate_actions::SCHEMA,
        },
        Migration {
            version: 12,
            name: "trade executions",
            sql: nanfeng_storage::trade_executions::SCHEMA,
        },
        Migration {
            version: 13,
            name: "position projection",
            sql: nanfeng_storage::position_projection::SCHEMA,
        },
        Migration {
            version: 14,
            name: "trade cash effects",
            sql: nanfeng_storage::trade_cash_effects::SCHEMA,
        },
        Migration {
            version: 15,
            name: "declared balances",
            sql: nanfeng_storage::declared_cash_balances::SCHEMA,
        },
        Migration {
            version: 16,
            name: "trade ledger",
            sql: nanfeng_storage::trade_ledger::SCHEMA,
        },
        Migration {
            version: 17,
            name: "corporate action proposals",
            sql: nanfeng_storage::corporate_action_proposals::SCHEMA,
        },
        Migration {
            version: 18,
            name: "import sessions",
            sql: nanfeng_storage::import_sessions::SCHEMA,
        },
        Migration {
            version: 19,
            name: "import duplicate reviews",
            sql: nanfeng_storage::import_duplicate_reviews::SCHEMA,
        },
        Migration {
            version: 20,
            name: "import reconciliation",
            sql: nanfeng_storage::import_reconciliation::SCHEMA,
        },
        Migration {
            version: 21,
            name: "connector capabilities",
            sql: nanfeng_storage::connector_capabilities::SCHEMA,
        },
        Migration {
            version: 22,
            name: "corporate action reviews",
            sql: nanfeng_storage::corporate_action_reviews::SCHEMA,
        },
        Migration {
            version: 23,
            name: "corporate action apply authorizations",
            sql: nanfeng_storage::corporate_action_apply_authorizations::SCHEMA,
        },
        Migration {
            version: 24,
            name: "fund orders",
            sql: nanfeng_storage::fund_orders::SCHEMA,
        },
        Migration {
            version: 25,
            name: "fund position projection",
            sql: nanfeng_storage::fund_position_projection::SCHEMA,
        },
        Migration {
            version: 26,
            name: "fund cash effects",
            sql: nanfeng_storage::fund_cash_effects::SCHEMA,
        },
        Migration {
            version: 27,
            name: "fund nav observations",
            sql: nanfeng_storage::fund_nav::SCHEMA,
        },
        Migration {
            version: 28,
            name: "fund nav resolution cache",
            sql: nanfeng_storage::fund_nav::RESOLUTION_SCHEMA,
        },
        Migration {
            version: 29,
            name: "fund platform profiles",
            sql: nanfeng_storage::fund_platform_profiles::SCHEMA,
        },
        Migration {
            version: 30,
            name: "fund statement snapshots",
            sql: nanfeng_storage::fund_statement_snapshots::SCHEMA,
        },
        Migration {
            version: 31,
            name: "fund reconciliation cache",
            sql: nanfeng_storage::fund_reconciliation::SCHEMA,
        },
        Migration {
            version: 32,
            name: "fund overlap facts",
            sql: nanfeng_storage::fund_overlap::FACT_SCHEMA,
        },
        Migration {
            version: 33,
            name: "fund overlap cache",
            sql: nanfeng_storage::fund_overlap::CACHE_SCHEMA,
        },
        Migration {
            version: 34,
            name: "research evidence chain",
            sql: nanfeng_storage::research::FACT_SCHEMA,
        },
        Migration {
            version: 35,
            name: "research reports",
            sql: nanfeng_storage::research::CACHE_SCHEMA,
        },
        Migration {
            version: 36,
            name: "valuation facts",
            sql: nanfeng_storage::valuation::FACT_SCHEMA,
        },
        Migration {
            version: 37,
            name: "valuation reports",
            sql: nanfeng_storage::valuation::CACHE_SCHEMA,
        },
        Migration {
            version: 38,
            name: "AI workflow",
            sql: nanfeng_storage::ai_workflow::FACT_SCHEMA,
        },
        Migration {
            version: 39,
            name: "AI workflow reports",
            sql: nanfeng_storage::ai_workflow::CACHE_SCHEMA,
        },
        Migration {
            version: 40,
            name: "watch job facts",
            sql: nanfeng_storage::watch_jobs::FACT_SCHEMA,
        },
        Migration {
            version: 41,
            name: "watch job reports",
            sql: nanfeng_storage::watch_jobs::CACHE_SCHEMA,
        },
        Migration {
            version: 42,
            name: "reviewed import facts",
            sql: nanfeng_storage::import_batches::FACT_SCHEMA,
        },
        Migration {
            version: 43,
            name: "reviewed import reports",
            sql: nanfeng_storage::import_batches::CACHE_SCHEMA,
        },
        Migration {
            version: 44,
            name: "market intake facts",
            sql: nanfeng_storage::market_intake::FACT_SCHEMA,
        },
        Migration {
            version: 45,
            name: "market intake previews",
            sql: nanfeng_storage::market_intake::CACHE_SCHEMA,
        },
        Migration {
            version: 46,
            name: "portfolio snapshots",
            sql: nanfeng_storage::portfolio_projection::FACT_SCHEMA,
        },
        Migration {
            version: 47,
            name: "portfolio reports",
            sql: nanfeng_storage::portfolio_projection::CACHE_SCHEMA,
        },
        Migration {
            version: 48,
            name: "strict return reports",
            sql: nanfeng_storage::strict_returns::FACT_SCHEMA,
        },
        Migration {
            version: 49,
            name: "strict return cache",
            sql: nanfeng_storage::strict_returns::CACHE_SCHEMA,
        },
        Migration {
            version: 50,
            name: "corporate action applications and snapshots",
            sql: nanfeng_storage::action_application::FACT_SCHEMA,
        },
        Migration {
            version: 51,
            name: "corporate action projection cache",
            sql: nanfeng_storage::action_application::CACHE_SCHEMA,
        },
        Migration {
            version: 52,
            name: "FX contexts and reports",
            sql: nanfeng_storage::fx_reporting::FACT_SCHEMA,
        },
        Migration {
            version: 53,
            name: "FX current cache",
            sql: nanfeng_storage::fx_reporting::CACHE_SCHEMA,
        },
        Migration {
            version: 54,
            name: "explicit account portfolio snapshots",
            sql: nanfeng_storage::portfolio_aggregation::FACT_SCHEMA,
        },
        Migration {
            version: 55,
            name: "explicit account portfolio cache",
            sql: nanfeng_storage::portfolio_aggregation::CACHE_SCHEMA,
        },
        Migration {
            version: 56,
            name: "matched portfolio return facts",
            sql: nanfeng_storage::portfolio_returns::FACT_SCHEMA,
        },
        Migration {
            version: 57,
            name: "matched portfolio return cache",
            sql: nanfeng_storage::portfolio_returns::CACHE_SCHEMA,
        },
    ];
    source.database().migrate(&catalog[..29]).unwrap();
    fx_rates::save(
        source.database(),
        &FxRateObservation {
            id: format!("{:032x}", 999),
            base_currency: "EUR".into(),
            quote_currency: "USD".into(),
            rate: Some("1.2".parse().unwrap()),
            effective_ms: 10,
            recorded_ms: 20,
            source: "fixture".into(),
            semantic_version: "v1".into(),
            status: FxStatus::Official,
        },
    )
    .unwrap();
    nanfeng_storage::fund_platform_profiles::save(
        source.database(),
        &nanfeng_core::fund_platforms::FundPlatformProfile {
            id: format!("{:032x}", 1003),
            platform: nanfeng_core::fund_platforms::FundPlatform::Southern,
            account_reference: format!("{:032x}", 101),
            capabilities: vec![
                nanfeng_core::fund_platforms::FundPlatformCapability::ImportFile,
                nanfeng_core::fund_platforms::FundPlatformCapability::OfficialNav,
            ],
            enabled: true,
            consent_version: "v1".into(),
            recorded_ms: 122,
            source_summary: "recovery fixture profile".into(),
        },
    )
    .unwrap();
    let order = nanfeng_core::fund_orders::FundOrder {
        id: format!("{:032x}", 1000),
        owner: format!("{:032x}", 1),
        account: format!("{:032x}", 101),
        catalog: format!("{:032x}", 2),
        fund: format!("{:032x}", 3),
        currency: "CNY".into(),
        profile_id: Some(format!("{:032x}", 1003)),
        profile_capability: Some(nanfeng_core::fund_platforms::FundPlatformCapability::ImportFile),
        kind: nanfeng_core::fund_orders::FundOrderKind::Subscribe,
        requested_amount: Some("100".parse().unwrap()),
        requested_shares: Some("10".parse().unwrap()),
        estimated_value: Some("101".parse().unwrap()),
        estimate_as_of_ms: Some(101),
        order_date_ms: 100,
        disclosure_date_ms: Some(101),
        source: "recovery-fixture".into(),
        source_dedup: "fund-1000".into(),
        source_fingerprint: "a".repeat(64),
        reverses: None,
    };
    nanfeng_storage::fund_orders::save_order(source.database(), &order).unwrap();
    nanfeng_storage::fund_orders::confirm(
        source.database(),
        &nanfeng_core::fund_orders::FundOrderConfirmation {
            id: format!("{:032x}", 1001),
            order_id: order.id.clone(),
            confirmed_shares: Some("10".parse().unwrap()),
            confirmed_value: Some("100".parse().unwrap()),
            confirmed_nav: Some("10".parse().unwrap()),
            confirmation_date_ms: 110,
            nav_date_ms: Some(105),
            disclosure_date_ms: 120,
            evidence_fingerprint: "b".repeat(64),
            official: true,
            reviewer: None,
        },
    )
    .unwrap();
    nanfeng_storage::fund_position_projection::refresh(
        source.database(),
        &order.owner,
        &order.account,
        &order.catalog,
        &order.fund,
        200,
    )
    .unwrap();
    nanfeng_storage::fund_cash_effects::refresh(source.database(), 200).unwrap();
    let nav = nanfeng_core::fund_nav::FundNavObservation {
        id: format!("{:032x}", 1002),
        catalog: order.catalog.clone(),
        fund: order.fund.clone(),
        currency: order.currency.clone(),
        kind: nanfeng_core::fund_nav::FundNavKind::OfficialDisclosed,
        nav: "10".parse().unwrap(),
        nav_date_ms: Some(105),
        disclosure_date_ms: Some(120),
        collected_ms: 121,
        qdii: false,
        source: "recovery-fixture".into(),
        raw_fingerprint: "c".repeat(64),
        confidence: "source".into(),
    };
    nanfeng_storage::fund_nav::save(source.database(), &nav).unwrap();
    nanfeng_storage::fund_nav::refresh_resolution(
        source.database(),
        &nav.catalog,
        &nav.fund,
        &nav.currency,
        200,
    )
    .unwrap();
    assert_eq!(
        audit_cash_store(source.database()).unwrap().audit_version,
        29
    );
    let catalog = &catalog[..data_version as usize];
    source.database().migrate(catalog).unwrap();
    assert_eq!(
        nanfeng_storage::fund_orders::load_order(source.database(), &order.id).unwrap(),
        order
    );
    let statement = nanfeng_core::fund_reconciliation::FundStatementSnapshot {
        id: format!("{:032x}", 1005),
        owner: order.owner.clone(),
        account: order.account.clone(),
        catalog: order.catalog.clone(),
        fund: order.fund.clone(),
        currency: order.currency.clone(),
        profile_id: format!("{:032x}", 1003),
        capability: nanfeng_core::fund_platforms::FundPlatformCapability::ImportFile,
        reviewer: None,
        source: "synthetic recovery statement".into(),
        source_dedup: "statement-1".into(),
        evidence_fingerprint: "d".repeat(64),
        as_of_ms: 200,
        shares: "10".parse().unwrap(),
        book_cost: None,
        nav: "10".parse().unwrap(),
        nav_date_ms: 105,
        disclosure_date_ms: 210,
        recorded_ms: 220,
        status: nanfeng_core::fund_reconciliation::FundSnapshotStatus::Confirmed,
    };
    if data_version >= 30 {
        nanfeng_storage::fund_statement_snapshots::save(source.database(), &statement).unwrap();
    }
    if data_version >= 32 {
        overlap_fixture::populate(source.database());
    }
    let research_publication = if data_version >= 34 {
        Some(research_fixture::populate(source.database()))
    } else {
        None
    };
    if data_version >= 36 {
        valuation_fixture::populate(source.database());
    }
    let valuation_publication = if data_version >= 36 {
        Some(
            nanfeng_storage::valuation::load_fact(source.database(), &valuation_fixture::id(8010))
                .unwrap(),
        )
    } else {
        None
    };
    if data_version >= 38 {
        if workflow_unresolved {
            nanfeng_storage::ai_workflow::create_task(source.database(), &workflow_fixture::task())
                .unwrap();
            nanfeng_storage::ai_workflow::begin(
                source.database(),
                &workflow_fixture::start_command(0),
            )
            .unwrap();
        } else {
            workflow_fixture::populate(source.database());
        }
    }
    let workflow_history = if data_version >= 38 {
        Some(
            nanfeng_storage::ai_workflow::load_history(
                source.database(),
                &workflow_fixture::task().id,
            )
            .unwrap(),
        )
    } else {
        None
    };
    let watch_history = if data_version >= 40 {
        use nanfeng_storage::watch_jobs as store;
        watch_fixture::add_calendar(source.database());
        let mut j = watch_fixture::job();
        j.opportunity_observation = Some(watch_fixture::id(8020));
        store::create_job(source.database(), &j).unwrap();
        if watch_unresolved {
            store::open(source.database(), &watch_fixture::open(0)).unwrap();
            store::begin(source.database(), &watch_fixture::start(0)).unwrap();
        } else {
            watch_fixture::run(source.database(), 0);
        }
        Some(store::load_history(source.database(), &j.id).unwrap())
    } else {
        None
    };
    let batch_before = if data_version >= 42 {
        use nanfeng_storage::import_batches as store;
        batch_fixture::populate_identity(source.database());
        batch_fixture::prepare(source.database());
        if !batch_unconfirmed {
            let p = store::inspect(source.database(), &batch_fixture::request().id)
                .unwrap()
                .preview;
            store::confirm_import(
                source.database(),
                &batch_fixture::command(&p),
                &batch_fixture::human(),
            )
            .unwrap();
        }
        Some(store::inspect(source.database(), &batch_fixture::request().id).unwrap())
    } else {
        None
    };
    let market_before = if data_version >= 44 {
        use nanfeng_storage::market_intake as store;
        market_fixture::populate_identity(source.database());
        market_fixture::prepare(source.database());
        let v = store::inspect(source.database(), &market_fixture::query()).unwrap();
        let snap = if market_pending {
            None
        } else {
            Some(
                store::confirm_snapshot(
                    source.database(),
                    &market_fixture::command(&v),
                    &market_fixture::human(),
                )
                .unwrap(),
            )
        };
        Some((v, snap))
    } else {
        None
    };
    let portfolio_before = if data_version >= 46 {
        use nanfeng_storage::portfolio_projection as store;
        portfolio_fixture::populate_account(source.database());
        portfolio_fixture::prepare(source.database());
        let mut q = portfolio_fixture::request();
        if portfolio_unknown {
            q.history = None;
        }
        let r = store::inspect(source.database(), &q).unwrap();
        Some(
            store::save_snapshot(
                source.database(),
                &portfolio_fixture::command(&r),
                &portfolio_fixture::human(),
            )
            .unwrap(),
        )
    } else {
        None
    };
    let strict_before = if data_version >= 48 {
        use nanfeng_storage::strict_returns as store;
        let mut s = strict_fixture::prepare(source.database());
        if strict_unknown {
            s.capital_regime = nanfeng_core::strict_returns::CapitalRegime::Unknown;
        }
        let old = store::save(source.database(), &s).unwrap();
        assert_eq!(old.records.len(), 3);
        if !strict_unknown {
            assert!(matches!(
                old.twr,
                nanfeng_core::strict_returns::StrictTwrStatus::Certified { .. }
            ));
        }
        let newer = if strict_later {
            let s = strict_fixture::correct(source.database());
            let report = store::save(source.database(), &s).unwrap();
            assert_eq!(report.records.len(), 4);
            assert_eq!(report.cash.as_ref().unwrap().closing.to_string(), "2360");
            Some(report)
        } else {
            None
        };
        Some((old, newer))
    } else {
        None
    };
    let action_before = if data_version >= 50 {
        use nanfeng_storage::action_application as store;
        let old = if action_unknown {
            action_fixture::prepare(source.database());
            let mut q = action_fixture::current_request();
            q.scope.history = None;
            let c = action_fixture::snapshot_command(source.database(), &q, 1);
            store::save_snapshot(source.database(), &c, &action_fixture::human()).unwrap()
        } else {
            action_fixture::populate(source.database())
        };
        assert_eq!(old.report.inputs.trades.len(), 2);
        if !action_unknown {
            assert_eq!(
                old.report.position.as_ref().unwrap().book_cost.to_string(),
                "8008"
            );
        }
        let newer = if action_revoked {
            store::revoke(
                source.database(),
                &action_fixture::revoke_command(),
                &action_fixture::human(),
            )
            .unwrap();
            let c = action_fixture::snapshot_command(
                source.database(),
                &action_fixture::revoked_request(),
                2,
            );
            Some(store::save_snapshot(source.database(), &c, &action_fixture::human()).unwrap())
        } else {
            None
        };
        Some((old, newer))
    } else {
        None
    };
    let fx_before = if data_version >= 52 {
        use fx_report_fixture as f;
        use nanfeng_storage::fx_reporting as store;
        f::prepare_native(source.database());
        for r in if fx_path {
            f::path_fx().rates
        } else {
            f::fx().rates
        } {
            nanfeng_storage::fx_rates::save(source.database(), &r).unwrap();
        }
        if !fx_unknown {
            for c in if fx_path {
                f::path_fx().contexts
            } else if fx_shanghai {
                f::shanghai_fx().contexts
            } else {
                f::fx().contexts
            } {
                store::save_context(source.database(), &c, &f::human()).unwrap();
            }
        }
        let q = if fx_path {
            f::path_request()
        } else {
            f::request()
        };
        let c = f::command(source.database(), &q, 22700);
        let old = store::save_snapshot(source.database(), &c, &f::human()).unwrap();
        let return_q = f::prepare_return(source.database());
        let c = f::command(source.database(), &return_q, 22701);
        let returns = store::save_snapshot(source.database(), &c, &f::human()).unwrap();
        assert_eq!(
            returns.report.returns[0]
                .report_money_pnl
                .unwrap()
                .to_string(),
            "6240"
        );
        if fx_later {
            f::late(source.database());
        }
        let current = store::inspect(source.database(), &q).unwrap();
        assert_eq!(old.report.holdings.len(), 2);
        if fx_unknown || fx_later {
            assert!(current.holding_total.is_none());
        } else {
            assert_eq!(current.holding_total.unwrap().to_string(), "3562.5");
            assert_eq!(current.cash_total.unwrap().to_string(), "590");
        }
        Some((old, returns, current, q))
    } else {
        None
    };
    let aggregate_before = if data_version >= 54 {
        use aggregate_fixture as f;
        use nanfeng_storage::portfolio_aggregation as store;
        f::prepare(source.database());
        let mut q = f::request();
        match aggregate_state {
            Some("aggregate_missing") => q.members[1].fx_snapshot_id = f::id(39999),
            Some("aggregate_foreign") => q.members[1].context.owner = f::id(99999),
            Some("aggregate_boundary") => {
                q.boundary = nanfeng_core::portfolio_aggregation::TransferBoundary::Unknown
            }
            _ => {}
        }
        let c = f::command(source.database(), &q, 31400);
        let old = store::save_snapshot(source.database(), &c, &f::human()).unwrap();
        if aggregate_state.is_none() {
            assert_eq!(old.report.money_pnl.unwrap().to_string(), "352.5");
        } else {
            assert!(
                old.report.holding_total.is_none()
                    && old.report.cash_total.is_none()
                    && old.report.money_pnl.is_none()
            );
        }
        let newer = if aggregate_later {
            f::append_account(source.database());
            f::late_fx(source.database());
            let c = f::command(source.database(), &q, 31401);
            Some(store::save_snapshot(source.database(), &c, &f::human()).unwrap())
        } else {
            None
        };
        Some((old, newer, q))
    } else {
        None
    };
    let portfolio_return_before = if data_version >= 56 {
        use nanfeng_storage::portfolio_returns as store;
        use portfolio_return_fixture as f;
        if portfolio_return_transit {
            f::prepare_cross_day(source.database());
        } else {
            f::prepare(source.database());
        }
        let c = if portfolio_return_transit {
            f::cross_day_transfer_command(source.database())
        } else {
            f::transfer_command(source.database())
        };
        let approval = store::confirm_transfer(source.database(), &c, &f::human()).unwrap();
        let revision = if portfolio_return_revision {
            let command = f::revision_command(source.database());
            Some(
                store::confirm_transfer_revision(source.database(), &command, &f::human()).unwrap(),
            )
        } else {
            None
        };
        let mut q = if portfolio_return_revision {
            f::revised_request()
        } else if portfolio_return_transit {
            f::cross_day_request()
        } else {
            f::request()
        };
        if portfolio_return_unknown {
            q.grid.clear();
        }
        let c = f::command(source.database(), &q, 51400);
        let old = store::save_snapshot(source.database(), &c, &f::human()).unwrap();
        let newer = if portfolio_return_later {
            f::append_account(source.database());
            f::late_fx(source.database());
            let c = f::command(source.database(), &q, 51401);
            Some(store::save_snapshot(source.database(), &c, &f::human()).unwrap())
        } else {
            None
        };
        Some((approval, revision, old, newer, q))
    } else {
        None
    };
    let before_report = audit_cash_store(source.database()).unwrap();
    let report = if data_version >= 31 {
        Some(
            nanfeng_storage::fund_reconciliation::refresh(source.database(), &statement.id)
                .unwrap(),
        )
    } else {
        None
    };
    let overlap_report = if data_version >= 33 {
        Some(
            nanfeng_storage::fund_overlap::refresh(source.database(), &overlap_fixture::request())
                .unwrap(),
        )
    } else {
        None
    };
    let research_report = if data_version >= 35 {
        Some(
            nanfeng_storage::research::refresh_report(
                source.database(),
                &research_fixture::request(),
            )
            .unwrap(),
        )
    } else {
        None
    };
    let valuation_report = if data_version >= 37 {
        Some(
            nanfeng_storage::valuation::refresh_report(
                source.database(),
                &valuation_fixture::request(),
            )
            .unwrap(),
        )
    } else {
        None
    };
    let workflow_report = if data_version >= 39 {
        Some(
            nanfeng_storage::ai_workflow::refresh_report(
                source.database(),
                &workflow_fixture::task().id,
            )
            .unwrap(),
        )
    } else {
        None
    };
    let watch_report = if data_version >= 41 {
        Some(
            nanfeng_storage::watch_jobs::refresh_report(
                source.database(),
                &watch_fixture::job().id,
            )
            .unwrap(),
        )
    } else {
        None
    };
    let batch_report = if data_version >= 43 {
        Some(
            nanfeng_storage::import_batches::refresh_report(
                source.database(),
                &batch_fixture::request().id,
            )
            .unwrap(),
        )
    } else {
        None
    };
    let market_report = if data_version >= 45 {
        Some(
            nanfeng_storage::market_intake::refresh_preview(
                source.database(),
                &market_fixture::query(),
            )
            .unwrap(),
        )
    } else {
        None
    };
    let portfolio_report = if data_version >= 47 {
        Some(
            nanfeng_storage::portfolio_projection::refresh(
                source.database(),
                &portfolio_fixture::request(),
            )
            .unwrap(),
        )
    } else {
        None
    };
    let strict_cache = if data_version >= 49 {
        Some(
            nanfeng_storage::strict_returns::refresh(
                source.database(),
                &strict_fixture::context(),
                &strict_fixture::id(17300),
            )
            .unwrap(),
        )
    } else {
        None
    };
    let action_cache = if data_version >= 51 {
        let q = if action_revoked {
            action_fixture::revoked_request()
        } else {
            action_fixture::current_request()
        };
        Some(
            nanfeng_storage::action_application::refresh(
                source.database(),
                &action_fixture::id(19650),
                &q,
            )
            .unwrap(),
        )
    } else {
        None
    };
    let fx_cache = if data_version >= 53 {
        let q = if fx_path {
            fx_report_fixture::path_request()
        } else {
            fx_report_fixture::request()
        };
        Some(
            nanfeng_storage::fx_reporting::refresh(
                source.database(),
                &fx_report_fixture::id(22750),
                &q,
            )
            .unwrap(),
        )
    } else {
        None
    };
    let aggregate_cache = if data_version >= 55 {
        Some(
            nanfeng_storage::portfolio_aggregation::refresh(
                source.database(),
                &aggregate_fixture::id(31450),
                &aggregate_before.as_ref().unwrap().2,
            )
            .unwrap(),
        )
    } else {
        None
    };
    let portfolio_return_cache = if data_version >= 57 {
        Some(
            nanfeng_storage::portfolio_returns::refresh(
                source.database(),
                &portfolio_return_fixture::id(51450),
                &portfolio_return_before.as_ref().unwrap().4,
            )
            .unwrap(),
        )
    } else {
        None
    };
    let expected = audit_cash_store(source.database()).unwrap();
    assert_eq!(
        (
            expected.portfolio_transfer_approvals,
            expected.portfolio_return_snapshots,
            expected.portfolio_return_caches
        ),
        (
            u64::from(data_version >= 56) + u64::from(portfolio_return_revision),
            u64::from(data_version >= 56) + u64::from(portfolio_return_later),
            u64::from(data_version >= 57)
        )
    );
    assert_eq!(
        (
            expected.portfolio_aggregate_snapshots,
            expected.portfolio_aggregate_caches
        ),
        (
            u64::from(data_version >= 54) + u64::from(aggregate_later),
            u64::from(data_version >= 55)
        )
    );
    assert_eq!(
        (
            expected.fx_reporting_contexts,
            expected.fx_reporting_snapshots,
            expected.fx_reporting_caches
        ),
        (
            if data_version >= 52 {
                4 - u64::from(fx_unknown)
                    + u64::from(fx_path)
                    + u64::from(fx_later)
                    + 2 * u64::from(data_version >= 54)
                    + u64::from(aggregate_later)
                    + 3 * u64::from(data_version >= 56)
                    + u64::from(portfolio_return_transit)
                    + u64::from(portfolio_return_later)
            } else {
                0
            },
            2 * u64::from(data_version >= 52)
                + 2 * u64::from(data_version >= 54)
                + 2 * u64::from(data_version >= 56),
            u64::from(data_version >= 53)
        )
    );
    assert_eq!(
        (
            expected.action_applications,
            expected.action_projection_snapshots,
            expected.action_projection_caches
        ),
        (
            u64::from(data_version >= 50 && !action_unknown) + u64::from(action_revoked),
            u64::from(data_version >= 50) + u64::from(action_revoked),
            u64::from(data_version >= 51)
        )
    );
    assert_eq!(
        (
            expected.strict_return_reports,
            expected.strict_return_caches
        ),
        (
            u64::from(data_version >= 48)
                + u64::from(strict_later)
                + u64::from(data_version >= 52)
                + 2 * u64::from(data_version >= 54)
                + 2 * u64::from(data_version >= 56),
            u64::from(data_version >= 49)
        )
    );
    assert_eq!(
        (
            expected.portfolio_snapshots,
            expected.portfolio_report_caches
        ),
        (
            u64::from(data_version >= 46)
                + 2 * u64::from(data_version >= 52)
                + 2 * u64::from(data_version >= 54)
                + 2 * u64::from(data_version >= 56),
            u64::from(data_version >= 47)
        )
    );
    assert_eq!(
        (
            expected.market_inputs,
            expected.market_snapshots,
            expected.market_preview_caches
        ),
        (
            if data_version >= 44 {
                2 + 4 * u64::from(data_version >= 52) + 4 * u64::from(data_version >= 54)
            } else {
                0
            },
            u64::from(data_version >= 44 && !market_pending)
                + 2 * u64::from(data_version >= 52)
                + 2 * u64::from(data_version >= 54),
            u64::from(data_version >= 45)
        )
    );
    assert_eq!(
        (
            expected.import_batches,
            expected.import_batch_commits,
            expected.import_batch_executions,
            expected.import_batch_report_caches
        ),
        (
            u64::from(data_version >= 42),
            u64::from(data_version >= 42 && !batch_unconfirmed),
            u64::from(data_version >= 42 && !batch_unconfirmed),
            u64::from(data_version >= 43)
        )
    );
    assert_eq!(
        (
            expected.watch_jobs,
            expected.watch_runs,
            expected.watch_attempts,
            expected.watch_notifications,
            expected.watch_report_caches
        ),
        (
            u64::from(data_version >= 40),
            u64::from(data_version >= 40),
            u64::from(data_version >= 40),
            u64::from(data_version >= 40 && !watch_unresolved),
            u64::from(data_version >= 41)
        )
    );
    assert_eq!(
        (
            expected.ai_workflow_tasks,
            expected.ai_workflow_attempts,
            expected.ai_stage_candidates,
            expected.ai_candidate_reviews,
            expected.ai_workflow_report_caches
        ),
        (
            u64::from(data_version >= 38),
            if workflow_unresolved {
                1
            } else {
                3 * u64::from(data_version >= 38)
            },
            if workflow_unresolved {
                0
            } else {
                3 * u64::from(data_version >= 38)
            },
            0,
            u64::from(data_version >= 39)
        )
    );
    assert_eq!(
        (
            expected.valuation_candidates,
            expected.valuation_publications,
            expected.opportunity_observations,
            expected.valuation_report_caches
        ),
        (
            u64::from(data_version >= 36),
            u64::from(data_version >= 36),
            u64::from(data_version >= 36),
            u64::from(data_version >= 37)
        )
    );
    let research_count = u64::from(data_version >= 34);
    assert_eq!(
        (
            expected.research_originals,
            expected.research_evidence,
            expected.research_candidates,
            expected.research_publications,
            expected.research_decisions,
            expected.research_report_caches
        ),
        (
            research_count,
            research_count,
            research_count,
            research_count,
            research_count,
            u64::from(data_version >= 35)
        )
    );
    assert_eq!(
        (
            expected.fund_holding_disclosures,
            expected.direct_holding_snapshots,
            expected.fund_overlap_caches
        ),
        (
            if data_version >= 32 { 2 } else { 0 },
            u64::from(data_version >= 32),
            u64::from(data_version >= 33)
        )
    );
    assert_eq!(
        (
            expected.audit_version,
            expected.fx_rate_observations,
            expected.fund_orders,
            expected.fund_order_confirmations,
            expected.fund_position_projection_caches,
            expected.fund_cash_effect_views,
            expected.fund_nav_observations,
            expected.fund_nav_resolution_caches,
            expected.fund_platform_profiles,
            expected.fund_statement_snapshots,
            expected.fund_reconciliation_caches,
        ),
        (
            data_version,
            1 + u64::from(data_version >= 46)
                + 4 * u64::from(data_version >= 52)
                + u64::from(fx_path)
                + u64::from(fx_later)
                + 2 * u64::from(data_version >= 54)
                + u64::from(aggregate_later)
                + 3 * u64::from(data_version >= 56)
                + u64::from(portfolio_return_transit)
                + u64::from(portfolio_return_later),
            1,
            1,
            1,
            1,
            1,
            1,
            1,
            u64::from(data_version >= 30),
            u64::from(data_version >= 31)
        )
    );
    let policy = BackupPolicy {
        data_version,
        algorithm_version: 1,
        catalog,
    };
    assert_eq!(
        (
            expected.events,
            expected.commands,
            expected.fund_orders,
            expected.fund_order_confirmations,
            expected.fund_position_projection_caches,
            expected.fund_cash_effect_views
        ),
        (
            before_report.events,
            before_report.commands,
            before_report.fund_orders,
            before_report.fund_order_confirmations,
            before_report.fund_position_projection_caches,
            before_report.fund_cash_effect_views
        )
    );
    if let Some(kind) = corruption.filter(|k| k.starts_with("portfolio_return_")) {
        portfolio_return_fixture::forge(
            source.database(),
            kind.strip_prefix("portfolio_return_").unwrap(),
        );
        assert!(audit_cash_store(source.database()).is_err());
        let package = directory.path().join("invalid-portfolio-return.nfzbackup");
        let (_, code) = source.create_recovery_backup(&package, &policy).unwrap();
        assert!(
            VerifiedCashBackup::new(VerifiedBackup::open(&package, &code, &policy).unwrap())
                .is_err()
        );
        assert!(
            !directory
                .path()
                .join("invalid-portfolio-return-target")
                .exists()
        );
        return;
    }
    if let Some(kind) = corruption.filter(|k| k.starts_with("aggregate_")) {
        aggregate_fixture::forge(source.database(), kind.strip_prefix("aggregate_").unwrap());
        assert!(audit_cash_store(source.database()).is_err());
        let package = directory.path().join("invalid-aggregate.nfzbackup");
        let (_, code) = source.create_recovery_backup(&package, &policy).unwrap();
        assert!(
            VerifiedCashBackup::new(VerifiedBackup::open(&package, &code, &policy).unwrap())
                .is_err()
        );
        assert!(!directory.path().join("invalid-aggregate-target").exists());
        if kind == "aggregate_cache" {
            nanfeng_storage::portfolio_aggregation::refresh(
                source.database(),
                &aggregate_fixture::id(31450),
                &aggregate_fixture::request(),
            )
            .unwrap();
            assert!(audit_cash_store(source.database()).is_ok());
        }
        return;
    }
    if let Some(kind) = corruption.filter(|k| k.starts_with("fx_")) {
        fx_report_fixture::forge(source.database(), kind.strip_prefix("fx_").unwrap());
        assert!(audit_cash_store(source.database()).is_err());
        let package = directory.path().join("invalid-fx.nfzbackup");
        let (_, code) = source.create_recovery_backup(&package, &policy).unwrap();
        assert!(
            VerifiedCashBackup::new(VerifiedBackup::open(&package, &code, &policy).unwrap())
                .is_err()
        );
        assert!(!directory.path().join("invalid-fx-target").exists());
        if kind == "fx_cache" {
            nanfeng_storage::fx_reporting::refresh(
                source.database(),
                &fx_report_fixture::id(22750),
                &fx_report_fixture::request(),
            )
            .unwrap();
            assert!(audit_cash_store(source.database()).is_ok());
        }
        return;
    }
    if let Some(kind) = corruption.filter(|k| k.starts_with("action_")) {
        action_fixture::forge(source.database(), kind.strip_prefix("action_").unwrap());
        assert!(audit_cash_store(source.database()).is_err());
        let package = directory.path().join("invalid-action.nfzbackup");
        let (_, code) = source.create_recovery_backup(&package, &policy).unwrap();
        assert!(
            VerifiedCashBackup::new(VerifiedBackup::open(&package, &code, &policy).unwrap())
                .is_err()
        );
        assert!(!directory.path().join("invalid-action-target").exists());
        if kind == "action_cache" {
            nanfeng_storage::action_application::refresh(
                source.database(),
                &action_fixture::id(19650),
                &action_fixture::current_request(),
            )
            .unwrap();
            assert!(audit_cash_store(source.database()).is_ok());
        }
        return;
    }
    if let Some(kind) = corruption.filter(|k| k.starts_with("strict_")) {
        strict_fixture::forge(source.database(), kind.strip_prefix("strict_").unwrap());
        assert!(audit_cash_store(source.database()).is_err());
        let package = directory.path().join("invalid-strict-return.nfzbackup");
        let (_, code) = source.create_recovery_backup(&package, &policy).unwrap();
        assert!(
            VerifiedCashBackup::new(VerifiedBackup::open(&package, &code, &policy).unwrap())
                .is_err()
        );
        assert!(
            !directory
                .path()
                .join("invalid-strict-return-target")
                .exists()
        );
        if kind == "strict_cache" {
            nanfeng_storage::strict_returns::refresh(
                source.database(),
                &strict_fixture::context(),
                &strict_fixture::id(17300),
            )
            .unwrap();
            assert!(audit_cash_store(source.database()).is_ok());
        }
        return;
    }
    if let Some(kind) = corruption.filter(|k| k.starts_with("portfolio_")) {
        use nanfeng_storage::portfolio_projection as store;
        if kind == "portfolio_stale" {
            portfolio_fixture::correct(source.database());
        } else if kind == "portfolio_omission" {
            portfolio_fixture::forge_omission(source.database());
        } else if kind == "portfolio_source" {
            source
                .database()
                .write(|tx| {
                    let trigger: String = tx.query_row(
                        "SELECT sql FROM sqlite_schema WHERE name='trade_executions_no_update'",
                        [],
                        |r| r.get(0),
                    )?;
                    tx.execute_batch("DROP TRIGGER trade_executions_no_update")?;
                    tx.execute(
                        "UPDATE trade_executions SET quantity='999' WHERE id=?1",
                        [portfolio_fixture::trades()[0].id.clone()],
                    )?;
                    tx.execute_batch(&trigger)
                })
                .unwrap();
        } else {
            let mut r = portfolio_report.clone().unwrap();
            r.position.as_mut().unwrap().realized_pnl = "999".parse().unwrap();
            let b = serde_json::to_vec(&r).unwrap();
            source
                .database()
                .write(|tx| {
                    tx.execute(
                        "UPDATE portfolio_projection_cache SET report_json=?1,report_sha256=?2",
                        rusqlite::params![b, nanfeng_core::research::bytes_hash(&b)],
                    )?;
                    Ok(())
                })
                .unwrap();
        }
        assert!(audit_cash_store(source.database()).is_err());
        let package = directory.path().join("invalid-portfolio.nfzbackup");
        let (_, code) = source.create_recovery_backup(&package, &policy).unwrap();
        assert!(
            VerifiedCashBackup::new(VerifiedBackup::open(&package, &code, &policy).unwrap())
                .is_err()
        );
        assert!(!directory.path().join("invalid-portfolio-target").exists());
        if matches!(kind, "portfolio_stale" | "portfolio_cache") {
            store::refresh(source.database(), &portfolio_fixture::request()).unwrap();
            assert!(audit_cash_store(source.database()).is_ok());
        }
        return;
    }
    if let Some(kind) = corruption.filter(|k| k.starts_with("market_")) {
        use nanfeng_core::{market_intake::*, research::bytes_hash};
        use nanfeng_storage::market_intake as store;
        if kind == "market_stale" {
            market_fixture::late(source.database());
        } else if kind == "market_cache" {
            let mut v = market_report.clone().unwrap();
            v.verified_external_source = true;
            let b = serde_json::to_vec(&v).unwrap();
            source
                .database()
                .write(|tx| {
                    tx.execute(
                        "UPDATE market_intake_preview_cache SET report_json=?1,report_sha256=?2",
                        rusqlite::params![b, bytes_hash(&b)],
                    )?;
                    Ok(())
                })
                .unwrap();
        } else if kind == "market_source" {
            source.database().write(|tx|{
                let trigger:String=tx.query_row("SELECT sql FROM sqlite_schema WHERE name='market_price_observations_no_update'",[],|r|r.get(0))?;
                tx.execute_batch("DROP TRIGGER market_price_observations_no_update")?;
                tx.execute("UPDATE market_price_observations SET source='forged-local-source' WHERE id=?1",[market_fixture::id(15100)])?;tx.execute_batch(&trigger)
            }).unwrap();
        } else {
            // The forged snapshot is internally consistent, but omits an earlier session input.
            let old = market_before.as_ref().unwrap().1.as_ref().unwrap();
            let only = vec![market_fixture::records().remove(1)];
            let b = market_fixture::book();
            let v = preview(&only, &b, &market_fixture::query()).unwrap();
            let mut c = old.command.clone();
            c.expected_fingerprint = v.input_fingerprint;
            let forged = confirm(&only, &b, &c, &market_fixture::human()).unwrap();
            let bytes = serde_json::to_vec(&MarketFact::Snapshot(Box::new(forged))).unwrap();
            source
                .database()
                .write(|tx| {
                    let trigger: String = tx.query_row(
                        "SELECT sql FROM sqlite_schema WHERE name='market_intake_facts_no_update'",
                        [],
                        |r| r.get(0),
                    )?;
                    tx.execute_batch("DROP TRIGGER market_intake_facts_no_update")?;
                    tx.execute(
                        "UPDATE market_intake_facts SET fact_json=?1,fact_sha256=?2 WHERE id=?3",
                        rusqlite::params![bytes, bytes_hash(&bytes), old.command.id],
                    )?;
                    tx.execute_batch(&trigger)
                })
                .unwrap();
        }
        assert!(store::load_preview(source.database(), &market_fixture::query()).is_err());
        assert!(audit_cash_store(source.database()).is_err());
        let package = directory.path().join("invalid-market.nfzbackup");
        let (_, code) = source.create_recovery_backup(&package, &policy).unwrap();
        assert!(
            VerifiedCashBackup::new(VerifiedBackup::open(&package, &code, &policy).unwrap())
                .is_err()
        );
        assert!(!directory.path().join("invalid-market-target").exists());
        if matches!(kind, "market_stale" | "market_cache") {
            store::refresh_preview(source.database(), &market_fixture::query()).unwrap();
            assert!(audit_cash_store(source.database()).is_ok());
        }
        return;
    }
    if let Some(kind) = corruption.filter(|k| k.starts_with("batch_")) {
        use nanfeng_core::{import_batches::*, research::bytes_hash};
        use nanfeng_storage::import_batches as store;
        if kind == "batch_stale" {
            let t = batch_fixture::request().template;
            nanfeng_storage::accounts::set_currency_enabled(
                source.database(),
                &t.owner,
                "USD",
                2,
                false,
                105,
            )
            .unwrap();
        } else if kind == "batch_cache" {
            let mut r = batch_report.clone().unwrap();
            r.commit = None;
            let bytes = serde_json::to_vec(&r).unwrap();
            source
                .database()
                .write(|tx| {
                    tx.execute(
                        "UPDATE import_batch_report_cache SET report_json=?1,report_sha256=?2",
                        rusqlite::params![bytes, bytes_hash(&bytes)],
                    )
                })
                .unwrap();
        } else if kind == "batch_trade" {
            let mut v = batch_before
                .as_ref()
                .unwrap()
                .commit
                .as_ref()
                .unwrap()
                .imported[0]
                .clone();
            v.quantity = "9".parse().unwrap();
            let bytes = serde_json::to_vec(&v).unwrap();
            source.database().write(|tx|{let trigger:String=tx.query_row("SELECT sql FROM sqlite_schema WHERE name='trade_executions_no_update'",[],|r|r.get(0))?;tx.execute_batch("DROP TRIGGER trade_executions_no_update")?;tx.execute("UPDATE trade_executions SET quantity='9',execution_json=?1,execution_sha256=?2 WHERE id=?3",rusqlite::params![bytes,bytes_hash(&bytes),v.id])?;tx.execute_batch(&trigger)}).unwrap();
        } else {
            let f = if kind == "batch_candidate" {
                let mut b =
                    store::load_batch(source.database(), &batch_fixture::request().id).unwrap();
                b.rows[0].value.as_mut().unwrap().quantity = "9".parse().unwrap();
                ImportFact::Batch(Box::new(b))
            } else {
                let mut c = store::load_commit(source.database(), &batch_fixture::request().id)
                    .unwrap()
                    .unwrap();
                c.imported.clear();
                ImportFact::Commit(Box::new(c))
            };
            let bytes = serde_json::to_vec(&f).unwrap();
            source
                .database()
                .write(|tx| {
                    let trigger: String = tx.query_row(
                        "SELECT sql FROM sqlite_schema WHERE name='import_batch_facts_no_update'",
                        [],
                        |r| r.get(0),
                    )?;
                    tx.execute_batch("DROP TRIGGER import_batch_facts_no_update")?;
                    tx.execute(
                        "UPDATE import_batch_facts SET fact_json=?1,fact_sha256=?2 WHERE id=?3",
                        rusqlite::params![bytes, bytes_hash(&bytes), f.id()],
                    )?;
                    tx.execute_batch(&trigger)
                })
                .unwrap();
        }
        assert!(store::load_report(source.database(), &batch_fixture::request().id).is_err());
        assert!(audit_cash_store(source.database()).is_err());
        let package = directory.path().join("invalid-import.nfzbackup");
        let (_, code) = source.create_recovery_backup(&package, &policy).unwrap();
        assert!(
            VerifiedCashBackup::new(VerifiedBackup::open(&package, &code, &policy).unwrap())
                .is_err()
        );
        assert!(!directory.path().join("invalid-import-target").exists());
        if matches!(kind, "batch_stale" | "batch_cache") {
            store::refresh_report(source.database(), &batch_fixture::request().id).unwrap();
            assert!(audit_cash_store(source.database()).is_ok());
        }
        return;
    }
    if let Some(kind) = corruption.filter(|k| k.starts_with("watch_")) {
        use nanfeng_core::{research::bytes_hash, watch_jobs::*};
        use nanfeng_storage::watch_jobs as store;
        if kind == "watch_stale" {
            store::cancel(
                source.database(),
                &WatchCancellation {
                    id: watch_fixture::id(10990),
                    job_id: watch_fixture::job().id,
                    cancelled_by: watch_fixture::scope().owner,
                    cancelled_ms: 120,
                    reason: "stop local watch".into(),
                },
                &watch_fixture::human(),
            )
            .unwrap();
        } else if kind == "watch_cache" {
            let mut r = watch_report.clone().unwrap();
            r.notifications.clear();
            let bytes = serde_json::to_vec(&r).unwrap();
            source
                .database()
                .write(|tx| {
                    tx.execute(
                        "UPDATE watch_job_report_cache SET report_json=?1,report_sha256=?2",
                        rusqlite::params![bytes, bytes_hash(&bytes)],
                    )
                })
                .unwrap();
        } else {
            let id = if kind == "watch_snapshot" {
                watch_fixture::open(0).id
            } else {
                watch_report.as_ref().unwrap().notifications[0].id.clone()
            };
            let mut f = store::load_fact(source.database(), &id).unwrap();
            match &mut f {
                WatchFact::Run(r) => r.source_fingerprint = "0".repeat(64),
                WatchFact::Notification(n) => n.local_inbox_only = false,
                _ => panic!(),
            }
            let bytes = serde_json::to_vec(&f).unwrap();
            source
                .database()
                .write(|tx| {
                    let trigger: String = tx.query_row(
                        "SELECT sql FROM sqlite_schema WHERE name='watch_job_facts_no_update'",
                        [],
                        |r| r.get(0),
                    )?;
                    tx.execute_batch("DROP TRIGGER watch_job_facts_no_update")?;
                    tx.execute(
                        "UPDATE watch_job_facts SET fact_json=?1,fact_sha256=?2 WHERE id=?3",
                        rusqlite::params![bytes, bytes_hash(&bytes), id],
                    )?;
                    tx.execute_batch(&trigger)
                })
                .unwrap();
        }
        assert!(store::load_report(source.database(), &watch_fixture::job().id).is_err());
        assert!(audit_cash_store(source.database()).is_err());
        let package = directory.path().join("invalid-watch.nfzbackup");
        let (_, code) = source.create_recovery_backup(&package, &policy).unwrap();
        assert!(
            VerifiedCashBackup::new(VerifiedBackup::open(&package, &code, &policy).unwrap())
                .is_err()
        );
        assert!(!directory.path().join("invalid-watch-target").exists());
        if kind == "watch_cache" || kind == "watch_stale" {
            store::refresh_report(source.database(), &watch_fixture::job().id).unwrap();
            assert!(audit_cash_store(source.database()).is_ok());
        }
        return;
    }
    if let Some(kind) = corruption.filter(|k| k.starts_with("workflow_")) {
        use nanfeng_core::{ai_workflow::WorkflowFact, research::bytes_hash};
        use nanfeng_storage::ai_workflow as store;
        if kind == "workflow_stale" {
            let review = workflow_fixture::review(source.database());
            store::review_candidate(source.database(), &review, &workflow_fixture::human())
                .unwrap();
        } else if kind == "workflow_cache" {
            let mut r = workflow_report.clone().unwrap();
            r.known_cost = workflow_fixture::d("0");
            let bytes = serde_json::to_vec(&r).unwrap();
            source
                .database()
                .write(|tx| {
                    tx.execute(
                        "UPDATE ai_workflow_report_cache SET report_json=?1,report_sha256=?2",
                        rusqlite::params![bytes, bytes_hash(&bytes)],
                    )
                })
                .unwrap();
        } else {
            let mut f = store::load_fact(source.database(), &workflow_fixture::id(9400)).unwrap();
            let WorkflowFact::Stage(s) = &mut f else {
                panic!()
            };
            s.candidate_only = false;
            let bytes = serde_json::to_vec(&f).unwrap();
            source
                .database()
                .write(|tx| {
                    let trigger: String = tx.query_row(
                        "SELECT sql FROM sqlite_schema WHERE name='ai_workflow_facts_no_update'",
                        [],
                        |r| r.get(0),
                    )?;
                    tx.execute_batch("DROP TRIGGER ai_workflow_facts_no_update")?;
                    tx.execute(
                        "UPDATE ai_workflow_facts SET fact_json=?1,fact_sha256=?2 WHERE id=?3",
                        rusqlite::params![bytes, bytes_hash(&bytes), workflow_fixture::id(9400)],
                    )?;
                    tx.execute_batch(&trigger)
                })
                .unwrap();
        }
        assert!(store::load_report(source.database(), &workflow_fixture::task().id).is_err());
        assert!(audit_cash_store(source.database()).is_err());
        let package = directory.path().join("invalid-workflow.nfzbackup");
        let (_, code) = source.create_recovery_backup(&package, &policy).unwrap();
        assert!(
            VerifiedCashBackup::new(VerifiedBackup::open(&package, &code, &policy).unwrap())
                .is_err()
        );
        assert!(!directory.path().join("invalid-workflow-target").exists());
        if kind != "workflow_fact" {
            store::refresh_report(source.database(), &workflow_fixture::task().id).unwrap();
            assert!(audit_cash_store(source.database()).is_ok());
        }
        return;
    }
    if let Some(kind) = corruption.filter(|k| k.starts_with("valuation_")) {
        use nanfeng_core::{
            research::bytes_hash,
            valuation::{CalculationStatus, OpportunityStatus, ValuationFact},
        };
        use nanfeng_storage::valuation as store;
        if kind == "valuation_stale" {
            let mut o = valuation_fixture::observation(source.database());
            o.id = valuation_fixture::id(8021);
            o.recorded_ms = 85;
            store::save_observation(source.database(), &o, &valuation_fixture::human()).unwrap();
        } else if kind == "valuation_cache" {
            let mut r = valuation_report.clone().unwrap();
            r.status = OpportunityStatus::Risk;
            let bytes = serde_json::to_vec(&r).unwrap();
            source
                .database()
                .write(|tx| {
                    tx.execute(
                        "UPDATE valuation_report_cache SET report_json=?1,report_sha256=?2",
                        rusqlite::params![bytes, bytes_hash(&bytes)],
                    )
                })
                .unwrap();
        } else {
            let mut f = valuation_publication.clone().unwrap();
            let ValuationFact::Publication(p) = &mut f else {
                panic!()
            };
            let CalculationStatus::Computed(v) = &mut p.calculation.status else {
                panic!()
            };
            v.attractive_price = valuation_fixture::d("999");
            let bytes = serde_json::to_vec(&f).unwrap();
            source
                .database()
                .write(|tx| {
                    let trigger: String = tx.query_row(
                        "SELECT sql FROM sqlite_schema WHERE name='valuation_facts_no_update'",
                        [],
                        |r| r.get(0),
                    )?;
                    tx.execute_batch("DROP TRIGGER valuation_facts_no_update")?;
                    tx.execute(
                        "UPDATE valuation_facts SET fact_json=?1,fact_sha256=?2 WHERE id=?3",
                        rusqlite::params![bytes, bytes_hash(&bytes), valuation_fixture::id(8010)],
                    )?;
                    tx.execute_batch(&trigger)
                })
                .unwrap();
        }
        assert!(store::load_report(source.database(), &valuation_fixture::request()).is_err());
        assert!(audit_cash_store(source.database()).is_err());
        let package = directory.path().join("invalid-valuation.nfzbackup");
        let (_, code) = source.create_recovery_backup(&package, &policy).unwrap();
        assert!(
            VerifiedCashBackup::new(VerifiedBackup::open(&package, &code, &policy).unwrap())
                .is_err()
        );
        assert!(!directory.path().join("invalid-valuation-target").exists());
        if kind != "valuation_fact" {
            store::refresh_report(source.database(), &valuation_fixture::request()).unwrap();
            assert!(audit_cash_store(source.database()).is_ok());
        }
        return;
    }
    if let Some(kind) = corruption.filter(|k| k.starts_with("research_")) {
        if kind == "research_stale" {
            let mut e = research_fixture::evidence(21);
            e.collected_ms = 65;
            nanfeng_storage::research::save_evidence(source.database(), &e).unwrap();
        } else if kind == "research_fact" {
            let mut forged = research_fixture::original();
            forged.canonical_source =
                nanfeng_core::research::SourceReference::Archive("forged/root".into());
            let bytes = serde_json::to_vec(&nanfeng_core::research::ResearchFact::Original(forged))
                .unwrap();
            let hash = nanfeng_core::research::bytes_hash(&bytes);
            source
                .database()
                .write(|tx| {
                    let trigger: String = tx.query_row(
                        "SELECT sql FROM sqlite_schema WHERE name='research_facts_no_update'",
                        [],
                        |r| r.get(0),
                    )?;
                    tx.execute_batch("DROP TRIGGER research_facts_no_update")?;
                    tx.execute(
                        "UPDATE research_facts SET fact_json=?1,fact_sha256=?2 WHERE id=?3",
                        rusqlite::params![bytes, hash, research_fixture::id(10)],
                    )?;
                    tx.execute_batch(&trigger)
                })
                .unwrap();
            assert!(
                nanfeng_storage::research::load_fact(source.database(), &research_fixture::id(40))
                    .is_err()
            );
        } else {
            let mut forged = research_report.clone().unwrap();
            forged.evidence_sets[0].independent_reports = 99;
            let bytes = serde_json::to_vec(&forged).unwrap();
            let hash = nanfeng_core::research::bytes_hash(&bytes);
            source
                .database()
                .write(|tx| {
                    tx.execute(
                        "UPDATE research_report_cache SET report_json=?1,report_sha256=?2",
                        rusqlite::params![bytes, hash],
                    )
                })
                .unwrap();
        }
        assert!(
            nanfeng_storage::research::load_report(source.database(), &research_fixture::request())
                .is_err()
        );
        assert!(audit_cash_store(source.database()).is_err());
        let package = directory.path().join("invalid-research.nfzbackup");
        let (_, code) = source.create_recovery_backup(&package, &policy).unwrap();
        assert!(
            VerifiedCashBackup::new(VerifiedBackup::open(&package, &code, &policy).unwrap())
                .is_err()
        );
        assert!(!directory.path().join("invalid-research-target").exists());
        if kind != "research_fact" {
            nanfeng_storage::research::refresh_report(
                source.database(),
                &research_fixture::request(),
            )
            .unwrap();
            assert!(audit_cash_store(source.database()).is_ok());
        }
        return;
    }
    if let Some(kind) = corruption.filter(|k| k.starts_with("overlap_")) {
        if kind == "overlap_stale" {
            nanfeng_storage::fund_overlap::save_disclosure(
                source.database(),
                &overlap_fixture::disclosure(102, 10, 100),
            )
            .unwrap();
        } else if kind == "overlap_fact" {
            source
                .database()
                .write(|tx| {
                    let trigger: String = tx.query_row(
                        "SELECT sql FROM sqlite_schema WHERE name='fund_overlap_facts_no_update'",
                        [],
                        |r| r.get(0),
                    )?;
                    tx.execute_batch("DROP TRIGGER fund_overlap_facts_no_update")?;
                    tx.execute(
                        "UPDATE fund_overlap_facts SET scope='forged' WHERE id=?1",
                        [overlap_fixture::id(100)],
                    )?;
                    tx.execute_batch(&trigger)
                })
                .unwrap();
            assert!(
                nanfeng_storage::fund_overlap::load_disclosure(
                    source.database(),
                    &overlap_fixture::id(100)
                )
                .is_err()
            );
        } else {
            let mut forged = overlap_report.clone().unwrap();
            forged.funds[0].matched_known_weight = "1".parse().unwrap();
            let b = serde_json::to_vec(&forged).unwrap();
            let h = format!("{:x}", Sha256::digest(&b));
            source
                .database()
                .write(|tx| {
                    tx.execute(
                        "UPDATE fund_overlap_cache SET report_json=?1,report_sha256=?2",
                        rusqlite::params![b, h],
                    )
                })
                .unwrap();
        }
        assert!(
            nanfeng_storage::fund_overlap::load(source.database(), &overlap_fixture::request())
                .is_err()
        );
        assert!(audit_cash_store(source.database()).is_err());
        let package = directory.path().join("invalid-overlap.nfzbackup");
        let (_, code) = source.create_recovery_backup(&package, &policy).unwrap();
        assert!(
            VerifiedCashBackup::new(VerifiedBackup::open(&package, &code, &policy).unwrap())
                .is_err()
        );
        assert!(!directory.path().join("invalid-overlap-target").exists());
        if kind != "overlap_fact" {
            nanfeng_storage::fund_overlap::refresh(source.database(), &overlap_fixture::request())
                .unwrap();
            assert!(audit_cash_store(source.database()).is_ok());
        }
        return;
    }
    if let Some(kind) = corruption {
        if kind == "stale" {
            let mut peer = statement.clone();
            peer.id = format!("{:032x}", 1006);
            peer.source_dedup = "peer-2".into();
            nanfeng_storage::fund_statement_snapshots::save(source.database(), &peer).unwrap();
        } else {
            let mut forged = report.clone().unwrap();
            forged.result = nanfeng_core::fund_reconciliation::FundReconciliation::Unknown {
                reason: "forged".into(),
            };
            let bytes = serde_json::to_vec(&forged).unwrap();
            let digest = format!("{:x}", Sha256::digest(&bytes));
            source
                .database()
                .write(|tx| {
                    tx.execute(
                        "UPDATE fund_reconciliation_cache SET report_json=?1,report_sha256=?2",
                        rusqlite::params![bytes, digest],
                    )
                })
                .unwrap();
        }
        assert!(
            nanfeng_storage::fund_reconciliation::load(source.database(), &statement.id).is_err()
        );
        assert!(audit_cash_store(source.database()).is_err());
        let package = directory.path().join("invalid.nfzbackup");
        let (_, code) = source.create_recovery_backup(&package, &policy).unwrap();
        assert!(
            VerifiedCashBackup::new(VerifiedBackup::open(&package, &code, &policy).unwrap())
                .is_err()
        );
        assert!(!directory.path().join("invalid-target").exists());
        // Cache can be safely rebuilt without editing any immutable fact.
        nanfeng_storage::fund_reconciliation::refresh(source.database(), &statement.id).unwrap();
        assert!(audit_cash_store(source.database()).is_ok());
        return;
    }
    let package = directory.path().join(format!("v{data_version}.nfzbackup"));
    let (_, code) = source.create_recovery_backup(&package, &policy).unwrap();
    let backup =
        VerifiedCashBackup::new(VerifiedBackup::open(&package, &code, &policy).unwrap()).unwrap();
    let mut restored = backup
        .restore_to_new(
            &directory.path().join(format!("v{data_version}-restored")),
            keys,
        )
        .unwrap();
    assert_eq!(audit_cash_store(restored.database()).unwrap(), expected);
    if data_version >= 30 {
        assert_eq!(
            nanfeng_storage::fund_statement_snapshots::load(restored.database(), &statement.id)
                .unwrap(),
            statement
        );
    }
    if let Some(report) = report {
        assert_eq!(
            report.result,
            nanfeng_core::fund_reconciliation::FundReconciliation::Matched
        );
        assert_eq!(
            nanfeng_storage::fund_reconciliation::load(restored.database(), &statement.id).unwrap(),
            report
        );
    }
    if data_version >= 32 {
        assert_eq!(
            nanfeng_storage::fund_overlap::load_direct(
                restored.database(),
                &overlap_fixture::id(200)
            )
            .unwrap(),
            overlap_fixture::direct()
        );
        assert_eq!(
            nanfeng_storage::fund_overlap::load_disclosure(
                restored.database(),
                &overlap_fixture::id(100)
            )
            .unwrap(),
            overlap_fixture::disclosure(100, 10, 100)
        );
    }
    if let Some(report) = overlap_report {
        assert_eq!(
            report.status,
            nanfeng_core::fund_overlap::OverlapStatus::Comparable
        );
        assert_eq!(
            nanfeng_storage::fund_overlap::load(restored.database(), &overlap_fixture::request())
                .unwrap(),
            report
        );
    }
    if let Some(publication) = research_publication {
        assert_eq!(
            nanfeng_storage::research::load_fact(restored.database(), &publication.id).unwrap(),
            nanfeng_core::research::ResearchFact::Publication(publication)
        );
        assert_eq!(
            nanfeng_storage::research::load_fact(restored.database(), &research_fixture::id(20))
                .unwrap(),
            nanfeng_core::research::ResearchFact::Evidence(research_fixture::evidence(20))
        );
    }
    if let Some((approval, revision, old, newer, q)) = portfolio_return_before {
        use nanfeng_storage::portfolio_returns as store;
        use portfolio_return_fixture as f;
        assert_eq!(
            store::load_transfer(restored.database(), &f::id(15000), &f::id(51300)).unwrap(),
            approval
        );
        if let Some(revision) = revision {
            assert_eq!(
                store::load_transfer_revision(restored.database(), &f::id(15000), &f::id(51310))
                    .unwrap(),
                revision
            );
        }
        assert_eq!(
            store::load_snapshot(restored.database(), &f::id(15000), &f::id(51400)).unwrap(),
            old
        );
        let current = store::inspect(restored.database(), &q).unwrap();
        if let Some(newer) = newer {
            assert_eq!(
                store::load_snapshot(restored.database(), &f::id(15000), &f::id(51401)).unwrap(),
                newer
            );
            assert_eq!(current, newer.report);
            assert!(current.money_pnl.is_none());
        } else {
            assert_eq!(current, old.report);
        }
        if portfolio_return_unknown {
            assert!(current.money_pnl.is_none());
        } else if !portfolio_return_later {
            assert_eq!(current.money_pnl.unwrap().to_string(), "720");
            if portfolio_return_transit {
                assert_eq!(
                    current.version,
                    nanfeng_core::portfolio_returns::TRANSIT_VERSION
                );
            }
            if portfolio_return_revision {
                assert_eq!(
                    current.version,
                    nanfeng_core::portfolio_returns::REVISION_VERSION
                );
            }
        }
    }
    if let Some(r) = portfolio_return_cache {
        assert_eq!(
            nanfeng_storage::portfolio_returns::load_cache(
                restored.database(),
                &portfolio_return_fixture::id(15000),
                &portfolio_return_fixture::id(51450)
            )
            .unwrap(),
            r
        );
    }
    if let Some((old, newer, q)) = aggregate_before {
        use aggregate_fixture as f;
        use nanfeng_storage::portfolio_aggregation as store;
        assert_eq!(
            store::load_snapshot(restored.database(), &f::id(15000), &f::id(31400)).unwrap(),
            old
        );
        assert_eq!(old.report.members.len(), 2);
        let current = store::inspect(restored.database(), &q).unwrap();
        if let Some(newer) = newer {
            assert_eq!(
                store::load_snapshot(restored.database(), &f::id(15000), &f::id(31401)).unwrap(),
                newer
            );
            assert_eq!(current, newer.report);
            assert!(current.money_pnl.is_none());
            assert_ne!(old.report.input_fingerprint, current.input_fingerprint);
        } else {
            assert_eq!(current, old.report);
        }
        if aggregate_state.is_some() {
            assert_eq!(
                current.status,
                nanfeng_core::portfolio_aggregation::AggregateStatus::Blocked
            );
        }
    }
    if let Some(r) = aggregate_cache {
        assert_eq!(
            nanfeng_storage::portfolio_aggregation::load_cache(
                restored.database(),
                &aggregate_fixture::id(15000),
                &aggregate_fixture::id(31450)
            )
            .unwrap(),
            r
        );
    }
    if let Some((old, returns, current, q)) = fx_before {
        use fx_report_fixture as f;
        use nanfeng_storage::fx_reporting as store;
        assert_eq!(
            store::load_snapshot(restored.database(), &f::id(15000), &f::id(22700)).unwrap(),
            old
        );
        assert_eq!(
            store::load_snapshot(restored.database(), &f::id(15000), &f::id(22701)).unwrap(),
            returns
        );
        assert_eq!(store::inspect(restored.database(), &q).unwrap(), current);
        assert_eq!(old.report.inputs.holdings.len(), 2);
        if fx_shanghai {
            assert_eq!(
                old.report.status,
                nanfeng_core::fx_reporting::FxReportStatus::Ready
            );
            assert_eq!(old.report.inputs.fx.contexts[0].timezone, "Asia/Shanghai");
            assert_eq!(old.report.inputs.fx.contexts[0].utc_offset_minutes, 480);
        }
        if fx_unknown {
            assert!(old.report.holding_total.is_none());
        }
        if fx_path {
            assert_eq!(old.report.version, nanfeng_core::fx_reporting::PATH_VERSION);
            let conversion = old
                .report
                .cash
                .iter()
                .find(|component| component.native_currency == "USD")
                .unwrap()
                .conversion
                .as_ref()
                .unwrap();
            assert_eq!(conversion.currency_path, vec!["USD", "GBP", "EUR"]);
            assert_eq!(conversion.legs.len(), 2);
        }
        if fx_later {
            assert_ne!(old.report.input_fingerprint, current.input_fingerprint);
            assert!(current.holding_total.is_none());
        }
    }
    if let Some(r) = fx_cache {
        assert_eq!(
            nanfeng_storage::fx_reporting::load_cache(
                restored.database(),
                &fx_report_fixture::id(15000),
                &fx_report_fixture::id(22750)
            )
            .unwrap(),
            r
        );
    }
    if let Some((old, newer)) = action_before {
        use nanfeng_storage::action_application as store;
        let ctx = action_fixture::request().scope.context;
        assert_eq!(
            store::load_snapshot(restored.database(), &ctx, &old.command.id).unwrap(),
            old
        );
        if action_unknown {
            assert_eq!(
                old.report.status,
                nanfeng_core::portfolio_projection::CostStatus::Unknown
            );
        }
        if let Some(newer) = newer {
            assert_eq!(
                newer.report.status,
                nanfeng_core::portfolio_projection::CostStatus::Blocked
            );
            assert_eq!(
                store::load_snapshot(restored.database(), &ctx, &newer.command.id).unwrap(),
                newer
            );
            assert_ne!(old.report.input_fingerprint, newer.report.input_fingerprint);
        }
    }
    if let Some(r) = action_cache {
        assert_eq!(
            nanfeng_storage::action_application::load_cache(
                restored.database(),
                &action_fixture::request().scope.context,
                &action_fixture::id(19650)
            )
            .unwrap(),
            r
        );
    }
    if let Some((old, newer)) = strict_before {
        use nanfeng_storage::strict_returns as store;
        assert_eq!(
            store::load(
                restored.database(),
                &strict_fixture::context(),
                &old.spec.analysis.id
            )
            .unwrap(),
            old
        );
        if strict_unknown {
            assert!(matches!(
                old.twr,
                nanfeng_core::strict_returns::StrictTwrStatus::NotAvailable { .. }
            ));
        }
        if let Some(newer) = newer {
            assert_eq!(
                store::load(
                    restored.database(),
                    &strict_fixture::context(),
                    &newer.spec.analysis.id
                )
                .unwrap(),
                newer
            );
            assert_ne!(old.input_fingerprint, newer.input_fingerprint);
        }
    }
    if let Some(r) = strict_cache {
        assert_eq!(
            nanfeng_storage::strict_returns::load_cache(
                restored.database(),
                &strict_fixture::context(),
                &strict_fixture::id(17300)
            )
            .unwrap(),
            r
        );
    }
    if let Some(s) = portfolio_before {
        use nanfeng_storage::portfolio_projection as store;
        assert_eq!(
            store::load_snapshot(restored.database(), &s.command.id).unwrap(),
            s
        );
        if portfolio_unknown {
            assert_eq!(
                s.report.cost_status,
                nanfeng_core::portfolio_projection::CostStatus::Unknown
            );
            assert!(s.report.position.is_none());
        }
        let before = audit_cash_store(restored.database()).unwrap();
        let r = store::inspect(restored.database(), &s.command.request).unwrap();
        assert_eq!(r, s.report);
        assert_eq!(audit_cash_store(restored.database()).unwrap(), before);
    }
    if let Some(r) = portfolio_report {
        assert_eq!(
            nanfeng_storage::portfolio_projection::load(
                restored.database(),
                &portfolio_fixture::request()
            )
            .unwrap(),
            r
        );
    }
    if let Some((view, snap)) = market_before {
        use nanfeng_storage::market_intake as store;
        assert_eq!(
            store::inspect(restored.database(), &market_fixture::query()).unwrap(),
            view
        );
        for r in market_fixture::records() {
            assert_eq!(
                store::load_input(restored.database(), &r.request.id).unwrap(),
                r
            );
        }
        if let Some(s) = snap {
            assert_eq!(
                store::load_snapshot(restored.database(), &s.command.id).unwrap(),
                s
            );
        } else {
            assert!(store::load_snapshot(restored.database(), &market_fixture::id(15200)).is_err());
            let n: i64 = restored
                .database()
                .read(|cn| {
                    cn.query_row(
                        "SELECT COUNT(*) FROM market_price_observations WHERE catalog=?1",
                        [market_fixture::query().catalog],
                        |r| r.get(0),
                    )
                })
                .unwrap();
            assert_eq!(n, 0);
            assert!(
                store::confirm_snapshot(
                    restored.database(),
                    &market_fixture::command(&view),
                    &nanfeng_core::market_intake::MarketActor::Automated
                )
                .is_err()
            );
            assert_eq!(audit_cash_store(restored.database()).unwrap(), expected);
        }
    }
    if let Some(v) = market_report {
        assert_eq!(
            nanfeng_storage::market_intake::load_preview(
                restored.database(),
                &market_fixture::query()
            )
            .unwrap(),
            v
        );
    }
    if let Some(r) = batch_before {
        use nanfeng_storage::import_batches as store;
        assert_eq!(
            store::inspect(restored.database(), &batch_fixture::request().id).unwrap(),
            r
        );
        if batch_unconfirmed {
            assert!(r.commit.is_none());
            let cmd = batch_fixture::command(&r.preview);
            assert!(
                store::confirm_import(
                    restored.database(),
                    &cmd,
                    &nanfeng_core::import_batches::ImportActor::Automated
                )
                .is_err()
            );
            let c =
                store::confirm_import(restored.database(), &cmd, &batch_fixture::human()).unwrap();
            assert_eq!(c.imported.len(), 1);
        }
    }
    if let Some(r) = batch_report {
        assert_eq!(
            nanfeng_storage::import_batches::load_report(
                restored.database(),
                &batch_fixture::request().id
            )
            .unwrap(),
            r
        );
    }
    if let Some(h) = watch_history {
        use nanfeng_storage::watch_jobs as store;
        assert_eq!(
            store::load_history(restored.database(), &watch_fixture::job().id).unwrap(),
            h
        );
        if watch_unresolved {
            let mut retry = watch_fixture::start(0);
            retry.id = watch_fixture::id(10991);
            retry.request_id = watch_fixture::id(10992);
            retry.started_ms = 120;
            assert!(store::begin(restored.database(), &retry).is_err());
            assert!(store::open(restored.database(), &watch_fixture::open(1)).is_err());
        }
    }
    if let Some(r) = watch_report {
        assert_eq!(
            nanfeng_storage::watch_jobs::load_report(restored.database(), &watch_fixture::job().id)
                .unwrap(),
            r
        );
    }
    if let Some(h) = workflow_history {
        let restored_h = nanfeng_storage::ai_workflow::load_history(
            restored.database(),
            &workflow_fixture::task().id,
        )
        .unwrap();
        assert_eq!(restored_h, h);
        if workflow_unresolved {
            let mut retry = workflow_fixture::start_command(0);
            retry.id = workflow_fixture::id(9199);
            retry.request_id = workflow_fixture::id(9299);
            retry.started_ms = 90;
            assert!(nanfeng_storage::ai_workflow::begin(restored.database(), &retry).is_err());
        }
    }
    if let Some(r) = workflow_report {
        assert_eq!(
            nanfeng_storage::ai_workflow::load_report(
                restored.database(),
                &workflow_fixture::task().id
            )
            .unwrap(),
            r
        );
    }
    if let Some(p) = valuation_publication {
        assert_eq!(
            nanfeng_storage::valuation::load_fact(
                restored.database(),
                &valuation_fixture::id(8010)
            )
            .unwrap(),
            p
        );
    }
    if let Some(r) = valuation_report {
        assert_eq!(
            nanfeng_storage::valuation::load_report(
                restored.database(),
                &valuation_fixture::request()
            )
            .unwrap(),
            r
        );
    }
    if let Some(report) = research_report {
        assert_eq!(
            nanfeng_storage::research::load_report(
                restored.database(),
                &research_fixture::request()
            )
            .unwrap(),
            report
        );
    }
}
