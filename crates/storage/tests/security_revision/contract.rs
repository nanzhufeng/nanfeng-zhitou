use super::*;
use nanfeng_core::{securities::InstrumentKind, trade_executions::TradeSide};
use nanfeng_storage::{
    financial_recovery,
    ledger_workflow::{Input, Ledger},
    security_revision::{ChangeKind, Draft},
};

#[test]
fn symbol_and_exchange_revision_preserve_instrument_and_financial_facts() {
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let profile = profile("11111111111111111111111111111111");
    let grant = cache
        .save_verified(&profile, "synthetic-token", &session(&profile))
        .unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let opening = ledger
        .preview(
            Input::Account {
                label: "USD synthetic".into(),
                opening: "1000".parse().unwrap(),
                opening_ms: 1,
                evidence: "explicit synthetic opening".into(),
            },
            2,
        )
        .unwrap();
    let account = ledger.confirm(&opening.token, 3).unwrap().result.account.id;
    let security = ledger
        .define_security(
            "OLD",
            "XNAS",
            "USD",
            "Synthetic issuer",
            "explicit synthetic identity",
            InstrumentKind::Stock,
            "UTC",
            10,
            20,
        )
        .unwrap();
    let trade = ledger
        .preview_mapped(
            Input::Trade {
                account: account.clone(),
                side: TradeSide::Buy,
                quantity: "2".parse().unwrap(),
                price: "10".parse().unwrap(),
                fee: "1".parse().unwrap(),
                tax: "0".parse().unwrap(),
                trade_ms: 30,
                settlement_ms: 30,
                evidence: "synthetic trade".into(),
            },
            31,
            None,
            Some(security.listing.clone()),
        )
        .unwrap();
    ledger.confirm(&trade.token, 32).unwrap();
    let financial_before = serde_json::to_value(&ledger.read(&account, 90).unwrap().view).unwrap();

    let symbol = ledger
        .prepare_security_revision(
            Draft {
                listing: security.listing.clone(),
                expected_revision: 1,
                symbol: "NEW".into(),
                venue: "XNAS".into(),
                currency: "USD".into(),
                timezone: "UTC".into(),
                effective_ms: 50,
                evidence: "issuer notice: symbol only".into(),
                reason: "synthetic symbol change".into(),
            },
            90,
        )
        .unwrap();
    assert_eq!(symbol.change, ChangeKind::Symbol);
    assert_eq!(symbol.before.instrument, symbol.after.instrument);
    assert_eq!(symbol.before.listing, symbol.after.listing);
    assert_eq!(symbol.before.symbol, "OLD");
    assert_eq!(symbol.after.symbol, "NEW");
    assert_eq!(
        ledger
            .securities()
            .unwrap()
            .into_iter()
            .find(|value| value.listing == security.listing)
            .unwrap()
            .symbol,
        "OLD",
        "preview must not publish identity changes"
    );
    ledger
        .finish_security_revision(&symbol.token, true, true, 91)
        .unwrap();
    assert_eq!(
        serde_json::to_value(&ledger.read(&account, 90).unwrap().view).unwrap(),
        financial_before
    );

    assert_eq!(
        ledger
            .resolve_user_security("XNAS", "USD", "OLD", 49)
            .unwrap()
            .unwrap()
            .instrument,
        security.instrument
    );
    assert!(
        ledger
            .resolve_user_security("XNAS", "USD", "OLD", 50)
            .unwrap()
            .is_none()
    );
    assert_eq!(
        ledger
            .resolve_user_security("XNAS", "USD", "NEW", 50)
            .unwrap()
            .unwrap()
            .instrument,
        security.instrument
    );

    let exchange = ledger
        .prepare_security_revision(
            Draft {
                listing: security.listing.clone(),
                expected_revision: 2,
                symbol: "NEW".into(),
                venue: "XNYS".into(),
                currency: "USD".into(),
                timezone: "America/New_York".into(),
                effective_ms: 70,
                evidence: "issuer notice: venue transfer".into(),
                reason: "synthetic venue change".into(),
            },
            92,
        )
        .unwrap();
    assert_eq!(exchange.change, ChangeKind::Listing);
    assert_eq!(exchange.before.instrument, exchange.after.instrument);
    assert_ne!(exchange.before.listing, exchange.after.listing);
    ledger
        .finish_security_revision(&exchange.token, true, true, 93)
        .unwrap();
    assert_eq!(
        serde_json::to_value(&ledger.read(&account, 90).unwrap().view).unwrap(),
        financial_before
    );

    drop(ledger);
    let mut reopened = Ledger::open_identity(&parent, keys, &grant).unwrap();
    let current = reopened
        .securities()
        .unwrap()
        .into_iter()
        .filter(|value| value.instrument == security.instrument)
        .collect::<Vec<_>>();
    assert_eq!(
        current.len(),
        1,
        "only the active listing belongs in selectors"
    );
    assert_eq!(current[0].listing, exchange.after.listing);
    assert_eq!(current[0].instrument, security.instrument);
    assert_eq!(current[0].venue, "XNYS");
    assert_eq!(current[0].symbol, "NEW");
    assert_eq!(
        serde_json::to_value(&reopened.read(&account, 90).unwrap().view).unwrap(),
        financial_before
    );
}

#[test]
fn security_revision_requires_explicit_confirmation_and_rejects_stale_or_invalid_time() {
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let profile = profile("22222222222222222222222222222222");
    let grant = cache
        .save_verified(&profile, "token", &session(&profile))
        .unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let security = ledger
        .define_security(
            "OLD",
            "XNAS",
            "USD",
            "Synthetic issuer",
            "fixture",
            InstrumentKind::Stock,
            "UTC",
            10,
            20,
        )
        .unwrap();
    let draft = Draft {
        listing: security.listing.clone(),
        expected_revision: 1,
        symbol: "NEW".into(),
        venue: "XNAS".into(),
        currency: "USD".into(),
        timezone: "UTC".into(),
        effective_ms: 50,
        evidence: "explicit notice".into(),
        reason: "synthetic change".into(),
    };
    assert!(
        ledger
            .prepare_security_revision(
                Draft {
                    effective_ms: 10,
                    ..draft.clone()
                },
                90
            )
            .unwrap_err()
            .contains("生效")
    );
    assert!(
        ledger
            .prepare_security_revision(
                Draft {
                    effective_ms: 91,
                    ..draft.clone()
                },
                90
            )
            .unwrap_err()
            .contains("生效")
    );
    let preview = ledger.prepare_security_revision(draft.clone(), 90).unwrap();
    assert!(
        ledger
            .finish_security_revision(&preview.token, true, false, 91)
            .unwrap_err()
            .contains("确认")
    );
    assert_eq!(
        ledger
            .securities()
            .unwrap()
            .into_iter()
            .find(|value| value.listing == security.listing)
            .unwrap()
            .symbol,
        "OLD"
    );

    assert!(
        ledger
            .prepare_security_revision(
                Draft {
                    expected_revision: 2,
                    evidence: "stale synthetic notice".into(),
                    ..draft.clone()
                },
                90
            )
            .unwrap_err()
            .contains("已变化")
    );

    let backup = ledger.backup_finance(&root.path().join("backup")).unwrap();
    let code = ledger.reveal_recovery(&backup.id).unwrap();
    let recovered = root.path().join("recovered");
    let (pending, recovery_preview) = financial_recovery::prepare(
        &recovered,
        &grant,
        &std::fs::read(backup.package_path).unwrap(),
        &code,
        93,
    )
    .unwrap();
    let (copy, workspace) = pending
        .confirm(&recovery_preview.token, &grant, keys.clone(), 94)
        .unwrap();
    drop(copy);
    let mut readonly =
        financial_recovery::open(&recovered, &workspace.id, &grant, keys, 95).unwrap();
    assert!(
        readonly
            .prepare_security_revision(
                Draft {
                    listing: security.listing,
                    expected_revision: 1,
                    symbol: "BLOCKED".into(),
                    venue: "XNAS".into(),
                    currency: "USD".into(),
                    timezone: "UTC".into(),
                    effective_ms: 60,
                    evidence: "must not write recovery".into(),
                    reason: "read only gate".into(),
                },
                95
            )
            .unwrap_err()
            .contains("只读")
    );
}
