#[path = "../test-support/portfolio_returns_fixture.rs"]
mod fixture;
use fixture::*;
use nanfeng_core::{
    portfolio_projection::ProjectionActor, portfolio_returns::PortfolioReturnStatus,
};
use nanfeng_storage::{events::audit_cash_store, portfolio_returns as store};

#[test]
fn account_contribution_reads_only_a_certified_frozen_return_snapshot_and_reconciles_to_it() {
    let (dir, mut db) = database();
    prepare(&mut db);
    let transfer = transfer_command(&db);
    store::confirm_transfer(&mut db, &transfer, &human()).unwrap();
    let request = request();
    let command = command(&db, &request, 51400);
    let frozen = store::save_snapshot(&mut db, &command, &human()).unwrap();
    let before = counts(&db);

    let contribution =
        store::account_money_contribution(&db, &id(15000), &frozen.command.id).unwrap();
    assert_eq!(
        contribution.total_money_contribution,
        frozen.report.money_pnl
    );
    assert!(
        contribution
            .components
            .iter()
            .all(|component| component.issue.is_none())
    );
    assert_eq!(counts(&db), before);
    assert!(store::account_money_contribution(&db, &id(15001), &frozen.command.id).is_err());

    drop(db);
    let db = nanfeng_storage::vault::EncryptedDatabase::open(
        &dir.path().join("fx.db"),
        Some(&nanfeng_storage::vault::DatabaseKey::from_bytes([29; 32])),
    )
    .unwrap();
    assert_eq!(
        store::account_money_contribution(&db, &id(15000), &frozen.command.id).unwrap(),
        contribution
    );
}
#[test]
fn nonzero_fee_tax_confirmation_and_revision_replay_one_auditable_debit_cost() {
    let (_dir, mut db) = database();
    prepare_fee_tax(&mut db);
    let before = counts(&db);
    let command = fee_tax_transfer_command(&db);
    let approval = store::confirm_transfer(&mut db, &command, &human()).unwrap();
    let legs = approval.command.pair.fee_tax_legs.as_ref().unwrap();
    assert_eq!(approval.matched.debit.step.amount.to_string(), "-105");
    assert_eq!(approval.matched.credit.step.amount.to_string(), "100");
    assert_eq!(legs.debit_fee.to_string(), "-2");
    assert_eq!(legs.debit_tax.to_string(), "-3");
    assert_eq!(legs.account_total.to_string(), "-5");
    assert_eq!(&counts(&db)[..3], &before[..3]);
    assert_eq!(
        store::confirm_transfer(&mut db, &command, &human()).unwrap(),
        approval
    );
    assert_eq!(
        store::load_transfer(&db, &id(15000), &command.id).unwrap(),
        approval
    );

    let mut duplicate = command.clone();
    duplicate.id = id(51301);
    duplicate.confirmed_ms = KNOWN + 3;
    assert!(store::confirm_transfer(&mut db, &duplicate, &human()).is_err());
    for kind in 0..3 {
        let mut bad = command.clone();
        bad.id = id(51302);
        match kind {
            0 => bad.pair.fee_tax_legs.as_mut().unwrap().currency = "EUR".into(),
            1 => bad.pair.fee_tax_legs.as_mut().unwrap().debit_fee = "2".parse().unwrap(),
            _ => bad.pair.fee_tax_legs.as_mut().unwrap().debit_tax = "-2".parse().unwrap(),
        }
        assert!(store::confirm_transfer(&mut db, &bad, &human()).is_err());
    }

    let mut replacement = command.clone();
    replacement.id = id(51302);
    replacement.confirmed_ms = KNOWN + 3;
    replacement.reason = "Human kept the one explicit debit fee and tax decomposition".into();
    let request = nanfeng_core::portfolio_returns::TransferRevisionRequest {
        owner: id(15000),
        revoke_approval_id: command.id.clone(),
        replacement: Some(replacement),
    };
    let preview = store::preview_transfer_revision(&db, &request).unwrap();
    let revision_command = nanfeng_core::portfolio_returns::ConfirmTransferRevision {
        id: id(51310),
        expected_fingerprint: preview.input_fingerprint,
        request,
        confirmed_ms: KNOWN + 3,
        reason: "Human atomically replaced the binding without a second fee or tax cash fact"
            .into(),
    };
    let revision = store::confirm_transfer_revision(&mut db, &revision_command, &human()).unwrap();
    let replacement = revision.preview.replacement.as_ref().unwrap();
    assert_eq!(
        replacement.command.pair.fee_tax_legs,
        approval.command.pair.fee_tax_legs
    );
    assert_eq!(&counts(&db)[..3], &before[..3]);
    assert_eq!(
        audit_cash_store(&db).unwrap().portfolio_transfer_approvals,
        2
    );
}
#[test]
fn fee_tax_v4_snapshot_cache_and_replacement_replay_one_portfolio_cost() {
    let (_dir, mut db) = database();
    prepare_fee_tax(&mut db);
    let transfer = fee_tax_transfer_command(&db);
    store::confirm_transfer(&mut db, &transfer, &human()).unwrap();
    let q = fee_tax_request();
    let current = store::inspect(&db, &q).unwrap();
    assert_eq!(
        current.status,
        PortfolioReturnStatus::Certified,
        "{:?}",
        current.issues
    );
    assert_eq!(
        current.version,
        nanfeng_core::portfolio_returns::FEE_TAX_VERSION
    );
    assert_eq!(current.money_pnl.unwrap().to_string(), "725");
    let freeze_command = command(&db, &q, 51400);
    let frozen = store::save_snapshot(&mut db, &freeze_command, &human()).unwrap();
    assert_eq!(
        store::refresh(&mut db, &id(51450), &q).unwrap(),
        frozen.report
    );

    let revision = fee_tax_revision_command(&db);
    store::confirm_transfer_revision(&mut db, &revision, &human()).unwrap();
    assert_eq!(
        store::inspect(&db, &q).unwrap().status,
        PortfolioReturnStatus::NotAvailable
    );
    assert_eq!(
        store::load_snapshot(&db, &id(15000), &id(51400)).unwrap(),
        frozen
    );

    let revised_q = fee_tax_revised_request();
    let revised = store::inspect(&db, &revised_q).unwrap();
    assert_eq!(
        revised.status,
        PortfolioReturnStatus::Certified,
        "{:?}",
        revised.issues
    );
    assert_eq!(
        revised.version,
        nanfeng_core::portfolio_returns::FEE_TAX_VERSION
    );
    assert_eq!(revised.money_pnl, frozen.report.money_pnl);
    assert_eq!(revised.twr, frozen.report.twr);
    assert_eq!(revised.xirr, frozen.report.xirr);
    let revised_command = command(&db, &revised_q, 51401);
    let revised_snapshot = store::save_snapshot(&mut db, &revised_command, &human()).unwrap();
    assert_eq!(
        store::refresh(&mut db, &id(51450), &revised_q).unwrap(),
        revised_snapshot.report
    );
    assert_eq!(
        store::load_snapshot(&db, &id(15000), &id(51401)).unwrap(),
        revised_snapshot
    );
    let audit = audit_cash_store(&db);
    assert!(audit.is_ok(), "{audit:?}");
}
#[test]
fn legacy_zero_fee_tax_confirmation_body_replays_after_storage_roundtrip() {
    let (_dir, mut db) = database();
    prepare(&mut db);
    let command = transfer_command(&db);
    let mut approval = store::confirm_transfer(&mut db, &command, &human()).unwrap();
    approval.command.pair.fee_tax_legs = None;
    approval.command.expected_fingerprint = store::preview_transfer(&db, &approval.command.pair)
        .unwrap()
        .input_fingerprint;
    approval.matched = store::preview_transfer(&db, &approval.command.pair).unwrap();
    replace_approval(&mut db, approval.clone());
    let loaded = store::load_transfer(&db, &id(15000), &command.id).unwrap();
    assert_eq!(loaded, approval);
    assert!(loaded.command.pair.fee_tax_legs.is_none());
    assert!(audit_cash_store(&db).is_ok());
}
#[test]
fn append_only_revision_stales_old_binding_and_activates_one_replacement() {
    let (_dir, mut db) = database();
    prepare(&mut db);
    let original_command = transfer_command(&db);
    let original = store::confirm_transfer(&mut db, &original_command, &human()).unwrap();
    let old_q = request();
    let old_save = command(&db, &old_q, 51400);
    let old_snapshot = store::save_snapshot(&mut db, &old_save, &human()).unwrap();
    store::refresh(&mut db, &id(51450), &old_q).unwrap();

    let mut replacement = transfer_command(&db);
    replacement.id = id(51301);
    replacement.confirmed_ms = KNOWN + 3;
    replacement.reason = "Human confirmed corrected replacement binding".into();
    let request = nanfeng_core::portfolio_returns::TransferRevisionRequest {
        owner: id(15000),
        revoke_approval_id: original.command.id.clone(),
        replacement: Some(replacement),
    };
    let preview = store::preview_transfer_revision(&db, &request).unwrap();
    let revision_command = nanfeng_core::portfolio_returns::ConfirmTransferRevision {
        id: id(51310),
        request,
        expected_fingerprint: preview.input_fingerprint,
        confirmed_ms: KNOWN + 3,
        reason: "Human revoked the old binding and replaced it atomically".into(),
    };
    assert!(
        store::confirm_transfer_revision(&mut db, &revision_command, &ProjectionActor::Automated)
            .is_err()
    );
    let revision = store::confirm_transfer_revision(&mut db, &revision_command, &human()).unwrap();
    assert_eq!(
        revision,
        store::confirm_transfer_revision(&mut db, &revision_command, &human()).unwrap()
    );
    assert_eq!(
        store::load_transfer_revision(&db, &id(15000), &id(51310)).unwrap(),
        revision
    );
    assert!(store::load_cache(&db, &id(15000), &id(51450)).is_err());
    assert_eq!(
        store::load_snapshot(&db, &id(15000), &id(51400)).unwrap(),
        old_snapshot
    );
    assert_eq!(
        store::inspect(&db, &old_q).unwrap().status,
        PortfolioReturnStatus::NotAvailable
    );

    let mut new_q = old_q;
    new_q.approval_ids = vec![id(51301)];
    for flow in &mut new_q.flows[..2] {
        flow.kind = nanfeng_core::portfolio_returns::BoundaryKind::Internal {
            approval_id: id(51301),
        };
    }
    let current = store::inspect(&db, &new_q).unwrap();
    assert_eq!(current.status, PortfolioReturnStatus::Certified);
    assert_eq!(
        current.version,
        nanfeng_core::portfolio_returns::REVISION_VERSION
    );
    assert_eq!(current.money_pnl.unwrap().to_string(), "720");
    let new_save = command(&db, &new_q, 51401);
    store::save_snapshot(&mut db, &new_save, &human()).unwrap();
    store::refresh(&mut db, &id(51450), &new_q).unwrap();
    let audit = audit_cash_store(&db).unwrap();
    assert_eq!(audit.portfolio_transfer_approvals, 2);
    assert_eq!(audit.portfolio_return_snapshots, 2);
}
#[test]
fn forged_or_bypassed_revision_cannot_reactivate_or_rebind_a_leg() {
    let (_dir, mut db) = database();
    prepare(&mut db);
    let original = transfer_command(&db);
    store::confirm_transfer(&mut db, &original, &human()).unwrap();
    let revision = revision_command(&db);
    let mut cyclic = revision.clone();
    cyclic.id = id(51301);
    assert!(store::confirm_transfer_revision(&mut db, &cyclic, &human()).is_err());
    store::confirm_transfer_revision(&mut db, &revision, &human()).unwrap();
    let mut bypass = transfer_command(&db);
    bypass.id = id(51302);
    bypass.confirmed_ms = KNOWN + 4;
    assert!(store::confirm_transfer(&mut db, &bypass, &human()).is_err());
    assert!(store::preview_transfer_revision(&db, &revision.request).is_err());

    forge_revision_actor(&mut db);
    assert!(store::load_transfer_revision(&db, &id(15000), &id(51310)).is_err());
    assert!(audit_cash_store(&db).is_err());
}
#[test]
fn cross_day_transit_approval_snapshot_and_cache_are_immutable_and_stale_safely() {
    let (_dir, mut db) = database();
    prepare_cross_day(&mut db);
    let before = counts(&db);
    let transfer = cross_day_transfer_command(&db);
    let approval = store::confirm_transfer(&mut db, &transfer, &human()).unwrap();
    assert_eq!(
        approval.command.pair.transit.as_ref().unwrap().points.len(),
        6
    );
    let q = cross_day_request();
    let save = command(&db, &q, 51400);
    let snapshot = store::save_snapshot(&mut db, &save, &human()).unwrap();
    assert_eq!(snapshot.report.status, PortfolioReturnStatus::Certified);
    assert_eq!(
        snapshot.report.version,
        nanfeng_core::portfolio_returns::TRANSIT_VERSION
    );
    assert_eq!(snapshot.report.money_pnl.unwrap().to_string(), "720");
    assert_eq!(&counts(&db)[..3], &before[..3]);
    let cached = store::refresh(&mut db, &id(51450), &q).unwrap();
    assert_eq!(cached, snapshot.report);
    late_fx(&mut db);
    assert!(store::load_cache(&db, &id(15000), &id(51450)).is_err());
    assert_eq!(
        store::load_transfer(&db, &id(15000), &id(51300)).unwrap(),
        approval
    );
    assert_eq!(
        store::load_snapshot(&db, &id(15000), &id(51400)).unwrap(),
        snapshot
    );
    let current = store::refresh(&mut db, &id(51450), &q).unwrap();
    assert_eq!(current.status, PortfolioReturnStatus::NotAvailable);
    assert!(current.money_pnl.is_none());
    assert!(audit_cash_store(&db).is_ok());
}
#[test]
fn human_pair_and_strict_portfolio_snapshot_roundtrip_without_financial_writes() {
    let (_dir, mut db) = database();
    prepare(&mut db);
    let before = counts(&db);
    let c = transfer_command(&db);
    assert!(store::confirm_transfer(&mut db, &c, &ProjectionActor::Automated).is_err());
    let a = store::confirm_transfer(&mut db, &c, &human()).unwrap();
    assert_eq!(a, store::confirm_transfer(&mut db, &c, &human()).unwrap());
    assert!(store::load_transfer(&db, &id(42), &c.id).is_err());
    let q = request();
    let c = command(&db, &q, 51400);
    assert!(store::save_snapshot(&mut db, &c, &ProjectionActor::Automated).is_err());
    let old = store::save_snapshot(&mut db, &c, &human()).unwrap();
    assert_eq!(
        old.report.status,
        PortfolioReturnStatus::Certified,
        "{:?}",
        old.report.issues
    );
    assert_eq!(old.report.money_pnl.unwrap().to_string(), "720");
    assert_eq!(old, store::save_snapshot(&mut db, &c, &human()).unwrap());
    assert_eq!(&counts(&db)[..3], &before[..3]);
    store::refresh(&mut db, &id(51450), &q).unwrap();
    let audit = audit_cash_store(&db).unwrap();
    assert_eq!(
        (
            audit.audit_version,
            audit.portfolio_transfer_approvals,
            audit.portfolio_return_snapshots,
            audit.portfolio_return_caches
        ),
        (57, 1, 1, 1)
    );
}
#[test]
fn late_fx_stales_current_cache_and_new_confirmation_but_preserves_both_frozen_records() {
    let (_dir, mut db) = database();
    let old = populate(&mut db);
    let approval = store::load_transfer(&db, &id(15000), &id(51300)).unwrap();
    store::refresh(&mut db, &id(51450), &request()).unwrap();
    late_fx(&mut db);
    assert!(store::load_cache(&db, &id(15000), &id(51450)).is_err());
    assert_eq!(
        store::load_transfer(&db, &id(15000), &id(51300)).unwrap(),
        approval
    );
    assert_eq!(
        store::load_snapshot(&db, &id(15000), &id(51400)).unwrap(),
        old
    );
    let mut retry = approval.command.clone();
    retry.id = id(51301);
    assert!(store::confirm_transfer(&mut db, &retry, &human()).is_err());
    let r = store::refresh(&mut db, &id(51450), &request()).unwrap();
    assert_eq!(r.status, PortfolioReturnStatus::NotAvailable);
    assert!(r.money_pnl.is_none());
    assert!(audit_cash_store(&db).is_ok());
}
#[test]
fn source_and_confirmation_appends_stale_cache_without_expanding_membership() {
    let (_dir, mut db) = database();
    let old = populate(&mut db);
    store::refresh(&mut db, &id(51450), &request()).unwrap();
    append_account(&mut db);
    assert!(store::load_cache(&db, &id(15000), &id(51450)).is_err());
    assert_eq!(store::inspect(&db, &request()).unwrap(), old.report);
    store::refresh(&mut db, &id(51450), &request()).unwrap();
    let mut c = transfer_command(&db);
    c.id = id(51301);
    store::confirm_transfer(&mut db, &c, &human()).unwrap();
    assert!(store::load_cache(&db, &id(15000), &id(51450)).is_err());
    assert_eq!(store::inspect(&db, &request()).unwrap(), old.report);
    store::refresh(&mut db, &id(51450), &request()).unwrap();
    assert!(audit_cash_store(&db).is_ok());
}
#[test]
fn unknown_grid_or_missing_transfer_approval_is_frozen_as_unavailable() {
    let (_dir, mut db) = database();
    prepare(&mut db);
    let q = request();
    let c = command(&db, &q, 51400);
    let old = store::save_snapshot(&mut db, &c, &human()).unwrap();
    assert_eq!(old.report.status, PortfolioReturnStatus::NotAvailable);
    let c = transfer_command(&db);
    store::confirm_transfer(&mut db, &c, &human()).unwrap();
    assert_eq!(
        store::load_snapshot(&db, &id(15000), &id(51400)).unwrap(),
        old
    );
    assert_eq!(
        store::inspect(&db, &q).unwrap().status,
        PortfolioReturnStatus::Certified
    );
    let mut q = q;
    q.grid.clear();
    let c = command(&db, &q, 51401);
    assert_eq!(
        store::save_snapshot(&mut db, &c, &human())
            .unwrap()
            .report
            .status,
        PortfolioReturnStatus::NotAvailable
    );
    assert!(audit_cash_store(&db).is_ok());
}
#[test]
fn forged_approval_result_omission_and_cache_fail_source_replay_even_with_new_hash() {
    for kind in ["approval", "snapshot", "omission", "cache"] {
        let (_dir, mut db) = database();
        populate(&mut db);
        store::refresh(&mut db, &id(51450), &request()).unwrap();
        forge(&mut db, kind);
        assert!(audit_cash_store(&db).is_err(), "{kind}");
        if kind == "cache" {
            assert!(store::load_cache(&db, &id(15000), &id(51450)).is_err());
            store::refresh(&mut db, &id(51450), &request()).unwrap();
            assert!(audit_cash_store(&db).is_ok());
        } else {
            assert!(store::load_snapshot(&db, &id(15000), &id(51400)).is_err());
        }
    }
}
#[test]
fn confirmation_records_are_immutable_and_commands_cannot_change_on_retry() {
    let (_dir, mut db) = database();
    let old = populate(&mut db);
    let mut c = old.command;
    c.reason = "different".into();
    assert!(store::save_snapshot(&mut db, &c, &human()).is_err());
    let mut c = transfer_command(&db);
    c.reason = "different".into();
    assert!(store::confirm_transfer(&mut db, &c, &human()).is_err());
    for table in ["portfolio_transfer_approvals", "portfolio_return_snapshots"] {
        for sql in [
            format!("DELETE FROM {table}"),
            format!("UPDATE {table} SET recorded_ms=0"),
            format!("INSERT OR REPLACE INTO {table} SELECT * FROM {table}"),
        ] {
            assert!(db.write(|tx| tx.execute(&sql, [])).is_err());
        }
    }
    assert!(audit_cash_store(&db).is_ok());
}
#[test]
fn appended_cash_requires_new_account_snapshot_and_old_report_survives_reopen() {
    let (dir, mut db) = database();
    let old = populate(&mut db);
    store::refresh(&mut db, &id(51450), &request()).unwrap();
    use nanfeng_core::events::{Action, CashFact, Command, NewEvent};
    nanfeng_storage::events::append(
        &mut db,
        &Command {
            context: context(0),
            id: id(51991),
            events: vec![NewEvent {
                id: id(51992),
                evidence: evidence(51992),
                action: Action::Record {
                    fact: CashFact {
                        amount: "1".parse().unwrap(),
                        currency: "USD".into(),
                        effective_ms: END - 50,
                        order: 1,
                        order_domain: "confirmed".into(),
                    },
                },
            }],
        },
        || Ok(KNOWN - 1),
    )
    .unwrap();
    drop(db);
    let db = nanfeng_storage::vault::EncryptedDatabase::open(
        &dir.path().join("fx.db"),
        Some(&nanfeng_storage::vault::DatabaseKey::from_bytes([29; 32])),
    )
    .unwrap();
    assert_eq!(
        store::load_snapshot(&db, &id(15000), &id(51400)).unwrap(),
        old
    );
    assert!(store::load_cache(&db, &id(15000), &id(51450)).is_err());
    assert_eq!(
        store::inspect(&db, &request()).unwrap().status,
        PortfolioReturnStatus::NotAvailable
    );
}
