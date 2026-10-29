use nanfeng_core::{
    auth::AuthenticatedSession,
    cash_projection::BusinessPoint,
    events::{AccountContext, Evidence},
    liabilities::{
        LiabilityAction, LiabilityEvent, LiabilityFact, LiabilityHistory, LiabilityKind,
    },
    trade_executions::TradeSide,
};
use nanfeng_storage::{
    credentials::{CredentialError, KeyId, KeyRepository},
    financial_recovery,
    identity_workspace::{ADAPTER, IdentityCache, Profile},
    ledger_workflow::{
        Input, Ledger, LiabilityCashPairDraft, LiabilityCashRevokeDraft, LiabilityDraft,
        LiabilityHistoryDraft, LiabilityHistoryWithdrawDraft, LiabilityReverseDraft,
        TradeCashPairDraft, TradeCashRevokeDraft,
    },
    liabilities,
    managed::ManagedVault,
    vault::DatabaseKey,
};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

fn zero_history(recorded_ms: i64) -> LiabilityHistory {
    LiabilityHistory {
        flat_at: BusinessPoint {
            effective_ms: 900,
            order: 0,
            order_domain: "identity-liability-sequence".into(),
        },
        recorded_ms,
        evidence: Evidence {
            source: "human liability baseline".into(),
            natural_key: "explicit-zero-liability-baseline".into(),
            version: "1".into(),
            raw: b"confirmed no liability before fixture events".to_vec(),
        },
    }
}

fn draft(account: &str, kind: LiabilityKind, amount: &str, evidence: &str) -> LiabilityDraft {
    LiabilityDraft {
        account: account.into(),
        kind,
        amount: amount.parse().unwrap(),
        effective_ms: 1_100,
        order: 3,
        evidence: evidence.into(),
        history: Some(zero_history(2_500)),
    }
}

#[derive(Default)]
struct TestKeys(Mutex<HashMap<String, [u8; 32]>>);

impl KeyRepository for TestKeys {
    fn create_random(&self, id: &KeyId) -> Result<DatabaseKey, CredentialError> {
        let mut keys = self.0.lock().unwrap();
        if keys.contains_key(&id.to_string()) {
            return Err(CredentialError::AlreadyExists);
        }
        let mut bytes = [0; 32];
        getrandom::fill(&mut bytes).unwrap();
        keys.insert(id.to_string(), bytes);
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

fn id(n: u32) -> String {
    format!("{n:032x}")
}

fn profile() -> Profile {
    Profile {
        authority: id(1),
        user_id: id(2),
        username: "liability-recovery".into(),
        email: "liability-recovery@example.test".into(),
        device_id: id(3),
        device_label: "test".into(),
        verified_ms: 100,
        expires_ms: 10_000,
    }
}

fn session(profile: &Profile) -> AuthenticatedSession {
    AuthenticatedSession::new(
        profile.user_id.clone(),
        ADAPTER.into(),
        profile.device_id.clone(),
        profile.verified_ms,
    )
    .unwrap()
}

fn liability(
    n: u32,
    context: &AccountContext,
    kind: LiabilityKind,
    amount: &str,
) -> LiabilityEvent {
    LiabilityEvent {
        id: id(100 + n),
        context: context.clone(),
        evidence: Evidence {
            source: "identity liability recovery fixture".into(),
            natural_key: format!("identity-liability-{n}"),
            version: "1".into(),
            raw: format!("synthetic identity liability {n}").into_bytes(),
        },
        action: LiabilityAction::Record {
            fact: LiabilityFact {
                kind,
                amount: amount.parse().unwrap(),
                at: BusinessPoint {
                    effective_ms: 1_000 + i64::from(n),
                    order: n,
                    order_domain: "identity-liability-sequence".into(),
                },
            },
        },
        recorded_ms: 2_000 + i64::from(n),
    }
}

#[test]
fn identity_finance_migrates_counts_and_restores_liability_facts() {
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let finance_root = root.path().join("finance");
    std::fs::create_dir(&finance_root).unwrap();
    let p = profile();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let grant = cache
        .save_verified(&p, "fixture-token", &session(&p))
        .unwrap();
    let mut ledger = Ledger::open_identity(&finance_root, keys.clone(), &grant).unwrap();
    let account_preview = ledger
        .preview(
            Input::Account {
                label: "Liability scope".into(),
                opening: "0".parse().unwrap(),
                opening_ms: 10,
                evidence: "explicit zero cash opening for liability recovery".into(),
            },
            200,
        )
        .unwrap();
    let account = ledger
        .confirm(&account_preview.token, 201)
        .unwrap()
        .result
        .account;
    let context = AccountContext {
        owner: p.user_id.clone(),
        account: account.id,
        currency: account.currency,
    };
    drop(ledger);

    let active_path = finance_root.join(p.key());
    let mut vault = ManagedVault::open(&active_path, keys.clone()).unwrap();
    assert!(
        vault
            .database()
            .read(|connection| {
                connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='liability_events')",
        [],
        |row| row.get::<_, bool>(0),
    )
            })
            .unwrap()
    );
    liabilities::save(
        vault.database(),
        &liability(1, &context, LiabilityKind::Borrow, "1000"),
    )
    .unwrap();
    liabilities::save(
        vault.database(),
        &liability(2, &context, LiabilityKind::InterestAccrual, "20"),
    )
    .unwrap();
    let frozen = liabilities::list(vault.database(), &context).unwrap();
    drop(vault);

    let mut ledger = Ledger::open_identity(&finance_root, keys.clone(), &grant).unwrap();
    let without_history = ledger
        .liability_view(&context.account, None, 3_000)
        .unwrap();
    assert_eq!(without_history.events, frozen);
    assert!(without_history.projection.is_none());
    assert_eq!(
        without_history.blocked_reason.as_deref(),
        Some("缺少本人明确提供的零负债历史起点，余额不可计算")
    );
    let view = ledger
        .liability_view(&context.account, Some(zero_history(2_500)), 3_000)
        .unwrap();
    let projection = view.projection.unwrap();
    assert_eq!(projection.outstanding_principal.to_string(), "1000");
    assert_eq!(projection.accrued_interest.to_string(), "20");
    assert_eq!(projection.interest_expense.to_string(), "20");
    assert_eq!(projection.cash_effect.to_string(), "1000");
    let backup_root = root.path().join("backups");
    std::fs::create_dir(&backup_root).unwrap();
    let backup = ledger.backup_finance(&backup_root).unwrap();
    let recovery_code = ledger.reveal_recovery(&backup.id).unwrap();
    let raw = std::fs::read(&backup.package_path).unwrap();
    let recovery_root = root.path().join("recovered");
    let (pending, preview) =
        financial_recovery::prepare(&recovery_root, &grant, &raw, &recovery_code, 300).unwrap();
    assert_eq!(preview.liability_events, 2);
    let (mut recovered, workspace) = pending
        .confirm(&preview.token, &grant, keys.clone(), 301)
        .unwrap();
    assert_eq!(
        recovered
            .liability_view(&context.account, Some(zero_history(2_500)), 3_000)
            .unwrap()
            .events
            .len(),
        2
    );
    assert!(
        recovered
            .preview_liability(
                draft(
                    &context.account,
                    LiabilityKind::InterestPayment,
                    "1",
                    "must remain read only",
                ),
                3_000,
            )
            .unwrap_err()
            .contains("只读")
    );
    drop(recovered);

    let mut recovered_vault =
        ManagedVault::open(std::path::Path::new(&workspace.location), keys).unwrap();
    assert_eq!(
        liabilities::list(recovered_vault.database(), &context).unwrap(),
        frozen
    );
    assert_eq!(liabilities::audit(recovered_vault.database()).unwrap().0, 2);
}

#[test]
fn identity_liability_preview_cancel_confirm_retry_and_reopen_are_exact() {
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let finance_root = root.path().join("finance");
    std::fs::create_dir(&finance_root).unwrap();
    let p = profile();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let grant = cache
        .save_verified(&p, "fixture-token", &session(&p))
        .unwrap();
    let mut ledger = Ledger::open_identity(&finance_root, keys.clone(), &grant).unwrap();
    let account_preview = ledger
        .preview(
            Input::Account {
                label: "Liability writer".into(),
                opening: "0".parse().unwrap(),
                opening_ms: 10,
                evidence: "explicit zero cash opening".into(),
            },
            200,
        )
        .unwrap();
    let account = ledger
        .confirm(&account_preview.token, 201)
        .unwrap()
        .result
        .account;

    let cancelled = ledger
        .preview_liability(
            LiabilityDraft {
                effective_ms: 1_000,
                order: 1,
                ..draft(
                    &account.id,
                    LiabilityKind::Borrow,
                    "1000",
                    "signed synthetic loan statement",
                )
            },
            3_000,
        )
        .unwrap();
    assert_eq!(cancelled.after.outstanding_principal.to_string(), "1000");
    assert!(
        ledger
            .liability_view(&account.id, Some(zero_history(2_500)), 3_000)
            .unwrap()
            .events
            .is_empty()
    );
    ledger.cancel_liability(&cancelled.token).unwrap();
    assert!(ledger.confirm_liability(&cancelled.token, 3_001).is_err());

    let preview = ledger
        .preview_liability(
            LiabilityDraft {
                effective_ms: 1_000,
                order: 1,
                ..draft(
                    &account.id,
                    LiabilityKind::Borrow,
                    "1000",
                    "signed synthetic loan statement",
                )
            },
            3_002,
        )
        .unwrap();
    let first = ledger.confirm_liability(&preview.token, 3_003).unwrap();
    assert!(!first.already_confirmed);
    assert_eq!(first.view.events.len(), 1);
    assert_eq!(
        first
            .view
            .projection
            .as_ref()
            .unwrap()
            .outstanding_principal
            .to_string(),
        "1000"
    );
    let retry = ledger.confirm_liability(&preview.token, 3_004).unwrap();
    assert!(retry.already_confirmed);
    assert_eq!(retry.view.events.len(), 1);
    let cash = ledger.read(&account.id, 3_004).unwrap();
    assert!(cash.cash_events.is_empty());
    assert_eq!(cash.view.cash.to_string(), "0");
    drop(ledger);

    let mut reopened = Ledger::open_identity(&finance_root, keys.clone(), &grant).unwrap();
    let view = reopened
        .liability_view(&account.id, Some(zero_history(2_500)), 3_005)
        .unwrap();
    assert_eq!(view.events.len(), 1);
    assert_eq!(view.projection.unwrap().cash_effect.to_string(), "1000");
    for (kind, amount, effective_ms, order) in [
        (LiabilityKind::InterestAccrual, "30", 1_100, 2),
        (LiabilityKind::InterestPayment, "10", 1_200, 3),
        (LiabilityKind::PrincipalRepayment, "250", 1_300, 4),
    ] {
        let next = reopened
            .preview_liability(
                LiabilityDraft {
                    effective_ms,
                    order,
                    ..draft(&account.id, kind, amount, "signed liability statement")
                },
                3_100 + i64::from(order),
            )
            .unwrap();
        reopened
            .confirm_liability(&next.token, 3_200 + i64::from(order))
            .unwrap();
    }
    let final_view = reopened
        .liability_view(&account.id, Some(zero_history(2_500)), 3_300)
        .unwrap();
    assert_eq!(final_view.events.len(), 4);
    let payment = final_view
        .events
        .iter()
        .find(|event| {
            matches!(
                &event.action,
                LiabilityAction::Record { fact }
                    if fact.kind == LiabilityKind::InterestPayment
            )
        })
        .unwrap()
        .id
        .clone();
    let final_projection = final_view.projection.unwrap();
    assert_eq!(final_projection.outstanding_principal.to_string(), "750");
    assert_eq!(final_projection.accrued_interest.to_string(), "20");
    assert_eq!(final_projection.interest_expense.to_string(), "30");
    assert_eq!(final_projection.cash_effect.to_string(), "740");
    assert!(
        reopened
            .read(&account.id, 3_300)
            .unwrap()
            .cash_events
            .is_empty()
    );
    let reversal = reopened
        .preview_liability_reverse(
            LiabilityReverseDraft {
                account: account.id.clone(),
                target: payment,
                reason: "duplicate interest payment in synthetic statement".into(),
                history: Some(zero_history(2_500)),
            },
            3_301,
        )
        .unwrap();
    assert_eq!(reversal.before.cash_effect.to_string(), "740");
    assert_eq!(reversal.after.cash_effect.to_string(), "750");
    assert_eq!(reversal.after.accrued_interest.to_string(), "30");
    let reversed = reopened.confirm_liability(&reversal.token, 3_302).unwrap();
    assert_eq!(reversed.view.events.len(), 5);
    assert_eq!(
        reversed.view.projection.unwrap().cash_effect.to_string(),
        "750"
    );
    assert!(
        reopened
            .confirm_liability(&reversal.token, 3_303)
            .unwrap()
            .already_confirmed
    );
    drop(reopened);

    let mut reopened_again = Ledger::open_identity(&finance_root, keys, &grant).unwrap();
    let final_reopened = reopened_again
        .liability_view(&account.id, Some(zero_history(2_500)), 3_304)
        .unwrap();
    assert_eq!(final_reopened.events.len(), 5);
    assert_eq!(
        final_reopened.projection.unwrap().cash_effect.to_string(),
        "750"
    );
}

#[test]
fn identity_zero_liability_history_drives_writes_and_remains_append_only() {
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let finance_root = root.path().join("finance");
    std::fs::create_dir(&finance_root).unwrap();
    let p = profile();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let grant = cache
        .save_verified(&p, "fixture-token", &session(&p))
        .unwrap();
    let mut ledger = Ledger::open_identity(&finance_root, keys.clone(), &grant).unwrap();
    let account_preview = ledger
        .preview(
            Input::Account {
                label: "Persistent liability history".into(),
                opening: "0".parse().unwrap(),
                opening_ms: 10,
                evidence: "explicit zero cash opening only".into(),
            },
            200,
        )
        .unwrap();
    let account = ledger
        .confirm(&account_preview.token, 201)
        .unwrap()
        .result
        .account;
    assert!(
        ledger
            .liability_view(&account.id, None, 3_000)
            .unwrap()
            .projection
            .is_none()
    );

    let cancelled = ledger
        .preview_liability_history(
            LiabilityHistoryDraft {
                account: account.id.clone(),
                effective_ms: 900,
                order: 1,
                evidence: "signed statement confirms no earlier liability".into(),
                target: None,
                reason: None,
            },
            3_000,
        )
        .unwrap();
    assert!(cancelled.before_history.is_none());
    assert_eq!(
        cancelled
            .after_history
            .as_ref()
            .unwrap()
            .flat_at
            .effective_ms,
        900
    );
    assert!(
        ledger
            .liability_view(&account.id, None, 3_000)
            .unwrap()
            .projection
            .is_none()
    );
    ledger.cancel_liability_history(&cancelled.token).unwrap();
    assert!(
        ledger
            .confirm_liability_history(&cancelled.token, 3_001)
            .is_err()
    );

    let initial = ledger
        .preview_liability_history(
            LiabilityHistoryDraft {
                account: account.id.clone(),
                effective_ms: 900,
                order: 1,
                evidence: "signed statement confirms no earlier liability".into(),
                target: None,
                reason: None,
            },
            3_002,
        )
        .unwrap();
    let initial_id = initial.token.clone();
    let confirmed = ledger
        .confirm_liability_history(&initial.token, 3_003)
        .unwrap();
    assert!(!confirmed.already_confirmed);
    assert_eq!(confirmed.view.history_events.len(), 1);
    assert!(confirmed.view.projection.is_some());
    assert!(
        ledger
            .confirm_liability_history(&initial.token, 3_004)
            .unwrap()
            .already_confirmed
    );

    let borrow = ledger
        .preview_liability(
            LiabilityDraft {
                account: account.id.clone(),
                kind: LiabilityKind::Borrow,
                amount: "100".parse().unwrap(),
                effective_ms: 1_100,
                order: 1,
                evidence: "signed synthetic loan statement".into(),
                history: None,
            },
            3_005,
        )
        .unwrap();
    ledger.confirm_liability(&borrow.token, 3_006).unwrap();
    drop(ledger);

    let mut reopened = Ledger::open_identity(&finance_root, keys.clone(), &grant).unwrap();
    let persisted = reopened.liability_view(&account.id, None, 3_007).unwrap();
    assert_eq!(
        persisted
            .projection
            .as_ref()
            .unwrap()
            .outstanding_principal
            .to_string(),
        "100"
    );
    assert_eq!(
        persisted.active_history_event_id.as_deref(),
        Some(initial_id.as_str())
    );
    let cash_preview = reopened
        .preview(
            Input::Cash {
                account: account.id.clone(),
                amount: "100".parse().unwrap(),
                effective_ms: 1_100,
                order: 2,
                evidence: "synthetic bank credit matching loan proceeds".into(),
            },
            3_007,
        )
        .unwrap();
    let cash = reopened
        .confirm(&cash_preview.token, 3_007)
        .unwrap()
        .result
        .cash_events
        .into_iter()
        .next()
        .unwrap();
    let unpaired = reopened.liability_cash_view(&account.id, 3_007).unwrap();
    assert_eq!(
        (
            unpaired.report.as_ref().unwrap().exact,
            unpaired.report.as_ref().unwrap().unpaired,
        ),
        (0, 1)
    );
    let pairing = reopened
        .preview_liability_cash_pair(
            LiabilityCashPairDraft {
                account: account.id.clone(),
                liability_event: borrow.token.clone(),
                cash_root: cash.root,
                evidence: "same signed loan and bank credit reference".into(),
            },
            3_007,
        )
        .unwrap();
    assert_eq!((pairing.before.exact, pairing.before.unpaired), (0, 1));
    assert_eq!((pairing.after.exact, pairing.after.unpaired), (1, 0));
    let paired = reopened
        .confirm_liability_cash(&pairing.token, 3_007)
        .unwrap();
    assert_eq!(paired.view.report.as_ref().unwrap().exact, 1);
    assert!(
        reopened
            .confirm_liability_cash(&pairing.token, 3_007)
            .unwrap()
            .already_confirmed
    );
    let revision = reopened
        .preview_liability_history(
            LiabilityHistoryDraft {
                account: account.id.clone(),
                effective_ms: 950,
                order: 1,
                evidence: "replacement signed history statement".into(),
                target: Some(initial_id),
                reason: Some("statement closes a later verified date".into()),
            },
            3_008,
        )
        .unwrap();
    assert_eq!(
        revision
            .before_projection
            .as_ref()
            .unwrap()
            .outstanding_principal
            .to_string(),
        "100"
    );
    assert_eq!(
        revision
            .after_projection
            .as_ref()
            .unwrap()
            .outstanding_principal
            .to_string(),
        "100"
    );
    reopened
        .confirm_liability_history(&revision.token, 3_009)
        .unwrap();
    let revoked_pair = reopened
        .preview_liability_cash_revoke(
            LiabilityCashRevokeDraft {
                account: account.id.clone(),
                target: pairing.token,
                reason: "cash credit reference was assigned to another loan".into(),
            },
            3_009,
        )
        .unwrap();
    assert_eq!(
        (revoked_pair.before.exact, revoked_pair.after.unpaired),
        (1, 1)
    );
    reopened
        .confirm_liability_cash(&revoked_pair.token, 3_009)
        .unwrap();
    let trade = reopened
        .preview(
            Input::Trade {
                account: account.id.clone(),
                side: TradeSide::Buy,
                quantity: "2".parse().unwrap(),
                price: "10".parse().unwrap(),
                fee: "1".parse().unwrap(),
                tax: "1".parse().unwrap(),
                trade_ms: 1_200,
                settlement_ms: 1_300,
                evidence: "synthetic execution with explicit fee and tax".into(),
            },
            3_010,
        )
        .unwrap();
    reopened.confirm(&trade.token, 3_010).unwrap();
    let trade_cash = reopened
        .preview(
            Input::Cash {
                account: account.id.clone(),
                amount: "-22".parse().unwrap(),
                effective_ms: 1_300,
                order: 3,
                evidence: "synthetic broker settlement including fee and tax".into(),
            },
            3_011,
        )
        .unwrap();
    let trade_cash_root = reopened
        .confirm(&trade_cash.token, 3_011)
        .unwrap()
        .result
        .cash_events
        .into_iter()
        .find(|event| {
            event
                .event
                .action
                .fact()
                .is_some_and(|fact| fact.amount.to_string() == "-22")
        })
        .unwrap()
        .root;
    let unpaired_trade = reopened.trade_cash_view(&account.id, 3_012).unwrap();
    assert_eq!(
        (unpaired_trade.report.exact, unpaired_trade.report.unpaired),
        (0, 1)
    );
    let trade_pair = reopened
        .preview_trade_cash_pair(
            TradeCashPairDraft {
                account: account.id.clone(),
                trade_event: trade.token.clone(),
                cash_root: trade_cash_root,
                evidence: "same broker execution and settlement reference".into(),
            },
            3_013,
        )
        .unwrap();
    assert_eq!((trade_pair.after.exact, trade_pair.after.unpaired), (1, 0));
    assert_eq!(
        reopened
            .confirm_trade_cash(&trade_pair.token, 3_014)
            .unwrap()
            .view
            .report
            .exact,
        1
    );
    assert!(
        reopened
            .confirm_trade_cash(&trade_pair.token, 3_015)
            .unwrap()
            .already_confirmed
    );
    let trade_pair_revoke = reopened
        .preview_trade_cash_revoke(
            TradeCashRevokeDraft {
                account: account.id.clone(),
                target: trade_pair.token,
                reason: "settlement reference belongs to another execution".into(),
            },
            3_016,
        )
        .unwrap();
    assert_eq!(trade_pair_revoke.after.unpaired, 1);
    reopened
        .confirm_trade_cash(&trade_pair_revoke.token, 3_017)
        .unwrap();
    let withdrawal = reopened
        .preview_liability_history_withdraw(
            LiabilityHistoryWithdrawDraft {
                account: account.id.clone(),
                target: revision.token,
                reason: "replacement statement belongs to another account".into(),
            },
            3_020,
        )
        .unwrap();
    assert!(withdrawal.before_history.is_some());
    assert!(withdrawal.after_history.is_none());
    let withdrawn = reopened
        .confirm_liability_history(&withdrawal.token, 3_021)
        .unwrap();
    assert_eq!(withdrawn.view.history_events.len(), 3);
    assert!(withdrawn.view.active_history.is_none());
    assert!(withdrawn.view.projection.is_none());
    assert_eq!(withdrawn.view.events.len(), 1);

    let backup_root = root.path().join("history-backups");
    std::fs::create_dir(&backup_root).unwrap();
    let backup = reopened.backup_finance(&backup_root).unwrap();
    let recovery_code = reopened.reveal_recovery(&backup.id).unwrap();
    let raw = std::fs::read(&backup.package_path).unwrap();
    let recovery_root = root.path().join("history-recovered");
    let (pending, preview) =
        financial_recovery::prepare(&recovery_root, &grant, &raw, &recovery_code, 3_022).unwrap();
    assert_eq!(preview.liability_events, 1);
    assert_eq!(preview.liability_history_events, 3);
    assert_eq!(preview.liability_cash_binding_events, 2);
    assert_eq!(preview.trade_cash_binding_events, 2);
    let (mut recovered, _) = pending
        .confirm(&preview.token, &grant, keys, 3_023)
        .unwrap();
    let recovered_view = recovered.liability_view(&account.id, None, 3_024).unwrap();
    assert_eq!(recovered_view.events.len(), 1);
    assert_eq!(recovered_view.history_events.len(), 3);
    assert!(recovered_view.projection.is_none());
    assert_eq!(
        recovered
            .liability_cash_view(&account.id, 3_024)
            .unwrap()
            .binding_events
            .len(),
        2
    );
    assert_eq!(
        recovered
            .trade_cash_view(&account.id, 3_024)
            .unwrap()
            .binding_events
            .len(),
        2
    );
    assert!(
        recovered
            .preview_liability_history(
                LiabilityHistoryDraft {
                    account: account.id.clone(),
                    effective_ms: 950,
                    order: 1,
                    evidence: "recovery must remain read only".into(),
                    target: None,
                    reason: None,
                },
                3_025,
            )
            .unwrap_err()
            .contains("只读")
    );
    assert!(
        recovered
            .preview_trade_cash_pair(
                TradeCashPairDraft {
                    account: account.id,
                    trade_event: id(9991),
                    cash_root: id(9992),
                    evidence: "recovery must not append trade cash bindings".into(),
                },
                3_026,
            )
            .unwrap_err()
            .contains("只读")
    );
}
