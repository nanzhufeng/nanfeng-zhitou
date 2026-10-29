use nanfeng_core::fund_orders::{
    FundOrderTermination as T, OrderLifecycle as S, TerminationKind as K, lifecycle,
};
use nanfeng_storage::fund_orders as store;
#[path = "../test-support/fund_reconciliation_fixture.rs"]
mod fixture;
use fixture::*;
fn term(o: &nanfeng_core::fund_orders::FundOrder, n: u32) -> T {
    T {
        id: id(n),
        order_id: o.id.clone(),
        owner: o.owner.clone(),
        account: o.account.clone(),
        catalog: o.catalog.clone(),
        fund: o.fund.clone(),
        currency: o.currency.clone(),
        order_source_fingerprint: o.source_fingerprint.clone(),
        kind: K::SourceFailed,
        reason: "synthetic failed order".into(),
        source: "synthetic platform".into(),
        source_ref: "batch-1".into(),
        effective_ms: 120,
        recorded_ms: 130,
        evidence_fingerprint: "d".repeat(64),
        reviewer: o.owner.clone(),
    }
}
fn install(db: &mut nanfeng_storage::vault::EncryptedDatabase) {
    db.write(|tx| tx.execute_batch(store::TERMINATION_SCHEMA))
        .unwrap();
}
#[test]
fn confirmation_and_termination_are_mutually_exclusive_in_both_orders() {
    for confirmation_first in [false, true] {
        let (_dir, mut db) = database();
        install(&mut db);
        let o = order(20);
        store::save_order(&mut db, &o).unwrap();
        let t = term(&o, 30);
        let c = confirmation(20);
        if confirmation_first {
            store::confirm(&mut db, &c).unwrap();
            assert!(store::terminate(&mut db, &t).is_err());
            assert!(store::terminations(&db).unwrap().is_empty());
        } else {
            store::terminate(&mut db, &t).unwrap();
            store::terminate(&mut db, &t).unwrap();
            assert!(store::confirm(&mut db, &c).is_err());
            assert_eq!(store::terminations(&db).unwrap(), vec![t.clone()]);
            let (orders, confirmations) = store::list(&db).unwrap();
            assert!(matches!(
                lifecycle(&orders, &confirmations, &[t.clone()], 119, 999)
                    .unwrap()
                    .get(&o.id),
                Some(S::Pending)
            ));
            assert!(matches!(
                lifecycle(&orders, &confirmations, &[t.clone()], 120, 129)
                    .unwrap()
                    .get(&o.id),
                Some(S::Pending)
            ));
            assert!(matches!(
                lifecycle(&orders, &confirmations, &[t], 120, 130)
                    .unwrap()
                    .get(&o.id),
                Some(S::Terminated(_))
            ));
        }
    }
}
#[test]
fn replace_with_new_id_cannot_remove_existing_termination() {
    use sha2::{Digest, Sha256};
    let (_dir, mut db) = database();
    install(&mut db);
    let o = order(20);
    store::save_order(&mut db, &o).unwrap();
    let t = term(&o, 30);
    store::terminate(&mut db, &t).unwrap();
    let before_row: i64 = db
        .read(|cn| {
            cn.query_row("SELECT rowid FROM fund_order_terminations", [], |r| {
                r.get(0)
            })
        })
        .unwrap();
    let before: Vec<u8> = db
        .read(|cn| cn.query_row("SELECT body FROM fund_order_terminations", [], |r| r.get(0)))
        .unwrap();
    let mut replacement = t.clone();
    replacement.id = id(31);
    replacement.reason = "must not replace".into();
    let bytes = serde_json::to_vec(&replacement).unwrap();
    let h = format!("{:x}", Sha256::digest(&bytes));
    let result = db.write(|tx| {
        tx.execute(
            "INSERT OR REPLACE INTO fund_order_terminations VALUES(?1,?2,?3,?4,?5,?6,?7)",
            rusqlite::params![
                replacement.id,
                replacement.order_id,
                replacement.owner,
                replacement.source,
                replacement.source_ref,
                bytes,
                h
            ],
        )
    });
    assert!(
        result.is_err(),
        "new id plus existing order must not replace immutable terminal fact"
    );
    let after: Vec<u8> = db
        .read(|cn| cn.query_row("SELECT body FROM fund_order_terminations", [], |r| r.get(0)))
        .unwrap();
    assert_eq!(before, after);
    assert_eq!(
        db.read(
            |cn| cn.query_row("SELECT rowid FROM fund_order_terminations", [], |r| r
                .get::<_, i64>(0))
        )
        .unwrap(),
        before_row
    );
    assert_eq!(store::terminations(&db).unwrap(), vec![t]);
}
#[test]
fn batch_source_reference_is_scoped_to_its_exact_order() {
    let (_dir, mut db) = database();
    install(&mut db);
    let a = order(20);
    let b = order(21);
    store::save_order(&mut db, &a).unwrap();
    store::save_order(&mut db, &b).unwrap();
    store::terminate(&mut db, &term(&a, 30)).unwrap();
    store::terminate(&mut db, &term(&b, 31))
        .expect("a batch notice may legitimately cover another exact order");
    assert_eq!(store::terminations(&db).unwrap().len(), 2);
}

#[test]
fn termination_invalidates_current_reconciliation_cache_without_changing_positions() {
    use nanfeng_storage::fund_reconciliation as r;
    let (_dir, mut db) = database();
    install(&mut db);
    populate(&mut db);
    let o = order(21);
    store::save_order(&mut db, &o).unwrap();
    let before = r::refresh(&mut db, &id(10)).unwrap();
    store::terminate(&mut db, &term(&o, 31)).unwrap();
    assert!(
        r::load(&db, &id(10)).is_err(),
        "current cache must not ignore new terminal inputs"
    );
    let after = r::refresh(&mut db, &id(10)).unwrap();
    assert_eq!(before.projection, after.projection);
    assert_eq!(before.result, after.result);
    assert_ne!(before.input_fingerprint, after.input_fingerprint);
    assert_eq!(after.termination_end, 1);
}

#[test]
fn foreign_identity_and_source_cannot_terminate_saved_order() {
    let (_dir, mut db) = database();
    install(&mut db);
    let o = order(20);
    store::save_order(&mut db, &o).unwrap();
    for field in 0..6 {
        let mut t = term(&o, 30);
        match field {
            0 => t.owner = id(99),
            1 => t.account = id(99),
            2 => t.catalog = id(99),
            3 => t.fund = id(99),
            4 => t.order_source_fingerprint = "e".repeat(64),
            _ => t.reviewer = id(99),
        }
        assert!(store::terminate(&mut db, &t).is_err());
    }
    assert!(store::terminations(&db).unwrap().is_empty());
}
