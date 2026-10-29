use super::*;
use crate::ledger::Request as F;

fn send(runtime: &mut Runtime<Keys>, access: &str, operation: F, service: &mut Service) -> Response {
    runtime.dispatch(Request::Finance {
        key: profile().key(), access_id: access.into(), operation: Box::new(operation),
    }, service).unwrap()
}

#[test]
fn mobile_terminal_reads_original_accounts_without_writes_and_rejects_stale_owner_access() {
    std::thread::Builder::new().name("mobile-terminal-contract".into()).stack_size(8 * 1024 * 1024)
        .spawn(|| {
            let root = tempfile::tempdir().unwrap();
            let base = root.path().join("identity");
            let keys = Arc::new(Keys::default());
            let mut runtime = Runtime::open(base.clone(), keys.clone()).unwrap();
            let mut service = Service { mismatch: false, offline: false };
            let access = runtime.dispatch(login(), &mut service).unwrap().access_id;
            let mut expected = Vec::new();
            for (currency, opening) in [("CNY", "1000.25"), ("USD", "700.75")] {
                let preview = send(&mut runtime, &access, F::Preview {
                    input: nanfeng_storage::ledger_workflow::Input::Account {
                        label: format!("isolated {currency} terminal sentinel"),
                        opening: opening.parse().unwrap(), opening_ms: 1,
                        evidence: "synthetic public-runtime terminal contract".into(),
                    }, currency: Some(currency.into()), listing: None,
                }, &mut service).finance.unwrap().preview.take().unwrap();
                let snapshot = send(&mut runtime, &access, F::Confirm { token: preview.token }, &mut service)
                    .finance.unwrap().snapshot.take().unwrap();
                expected.push((snapshot.account.id, currency, opening));
            }
            let before = send(&mut runtime, &access, F::Accounts, &mut service).finance.unwrap();
            for (id, currency, opening) in &expected {
                let result = send(&mut runtime, &access, F::Terminal {
                    account: id.clone(), offset: 480, max_age: 300_000,
                }, &mut service);
                assert!(result.error.is_none(), "Existing Android Terminal read must succeed: {:?}", result.error);
                let finance = result.finance.unwrap();
                assert!(!finance.readonly);
                let terminal = finance.terminal.unwrap();
                assert_eq!(&terminal.ledger.account.id, id);
                assert_eq!(&terminal.ledger.account.currency, currency);
                assert_eq!(terminal.ledger.view.cash.to_string(), *opening);
                assert!(terminal.ledger.trades.is_empty());
                assert!(terminal.positions.is_empty());
                assert!(terminal.official_account_value.is_none());
            }
            let after = send(&mut runtime, &access, F::Accounts, &mut service).finance.unwrap();
            assert_eq!(serde_json::to_value(before.accounts).unwrap(), serde_json::to_value(after.accounts).unwrap());
            assert_eq!(serde_json::to_value(before.files).unwrap(), serde_json::to_value(after.files).unwrap());
            let denied = send(&mut runtime, &access, F::FxArchiveReceipt {
                command_id: Some("f".repeat(32)),
                raw: vec![], reason: "not authorized by terminal read or market intake".into(), since_ms: 1,
            }, &mut service);
            assert_eq!(denied.error.as_deref(), Some("ANDROID_OPERATION_UNAVAILABLE"));
            assert!(denied.finance.is_none());
            let backup = send(&mut runtime, &access, F::Backup, &mut service).finance.unwrap().backup.unwrap();
            let raw = std::fs::read(&backup.package_path).unwrap();
            let code = send(&mut runtime, &access, F::RevealRecovery { backup_id: backup.id }, &mut service)
                .finance.unwrap().recovery_code.unwrap();
            let prepared = send(&mut runtime, &access, F::RecoveryPrepare {
                raw, recovery_code: code,
            }, &mut service).finance.unwrap().recovery_preview.unwrap();
            let recovery = send(&mut runtime, &access, F::RecoveryConfirm { token: prepared.token }, &mut service);
            assert!(recovery.error.is_none());
            assert!(recovery.finance.unwrap().readonly);
            for (id, currency, opening) in &expected {
                let result = send(&mut runtime, &access, F::Terminal {
                    account: id.clone(), offset: 480, max_age: 300_000,
                }, &mut service);
                assert!(result.error.is_none());
                let finance = result.finance.unwrap();
                assert!(finance.readonly);
                let terminal = finance.terminal.unwrap();
                assert_eq!(&terminal.ledger.account.id, id);
                assert_eq!(&terminal.ledger.account.currency, currency);
                assert_eq!(terminal.ledger.view.cash.to_string(), *opening);
            }
            assert!(!send(&mut runtime, &access, F::RecoveryOpen { workspace: None }, &mut service)
                .finance.unwrap().readonly);
            runtime.lock();
            let locked = send(&mut runtime, &access, F::Terminal {
                account: expected[0].0.clone(), offset: 480, max_age: 300_000,
            }, &mut service);
            assert!(locked.error.is_some());
            assert!(locked.finance.is_none());
            drop(runtime);
            service.offline = true;
            let mut runtime = Runtime::open(base, keys).unwrap();
            let fresh = runtime.dispatch(Request::Offline { key: profile().key() }, &mut service).unwrap().access_id;
            assert_ne!(fresh, access);
            let stale = send(&mut runtime, &access, F::Terminal {
                account: expected[0].0.clone(), offset: 480, max_age: 300_000,
            }, &mut service);
            assert_eq!(stale.error.as_deref(), Some("IDENTITY_MISMATCH"));
            assert!(stale.finance.is_none());
            let fresh = runtime.dispatch(Request::Offline { key: profile().key() }, &mut service).unwrap().access_id;
            let other_owner = runtime.dispatch(Request::Finance {
                key: "4".repeat(65), access_id: fresh,
                operation: Box::new(F::Terminal { account: expected[0].0.clone(), offset: 480, max_age: 300_000 }),
            }, &mut service).unwrap();
            assert_eq!(other_owner.error.as_deref(), Some("IDENTITY_MISMATCH"));
            assert!(other_owner.finance.is_none());
            let fresh = runtime.dispatch(Request::Offline { key: profile().key() }, &mut service).unwrap().access_id;
            for (id, currency, opening) in expected {
                let reopened = send(&mut runtime, &fresh, F::Terminal {
                    account: id.clone(), offset: 480, max_age: 300_000,
                }, &mut service);
                assert!(reopened.error.is_none());
                let terminal = reopened.finance.unwrap().terminal.unwrap();
                assert_eq!(terminal.ledger.account.id, id);
                assert_eq!(terminal.ledger.account.currency, currency);
                assert_eq!(terminal.ledger.view.cash.to_string(), opening);
            }
            for operation in [
                F::Terminal { account: "absent-other-owner-account".into(), offset: 480, max_age: 300_000 },
                F::Terminal { account: "absent".into(), offset: 841, max_age: 300_000 },
                F::Terminal { account: "absent".into(), offset: 480, max_age: -1 },
            ] {
                let access = runtime.dispatch(Request::Offline { key: profile().key() }, &mut service).unwrap().access_id;
                let invalid = send(&mut runtime, &access, operation, &mut service);
                assert!(invalid.error.is_some());
                assert!(invalid.finance.is_none());
            }
        }).unwrap().join().unwrap();
}
