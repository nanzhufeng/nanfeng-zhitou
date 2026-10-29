use nanfeng_core::fund_orders::{FundOrder, FundOrderConfirmation, FundOrderKind};
use nanfeng_storage::{
    events::audit_cash_store,
    fund_orders::{confirm, load_confirmation, load_order, save_order},
    vault::{DatabaseKey, EncryptedDatabase, Migration},
};

fn id(n: u32) -> String {
    format!("{n:032x}")
}

fn order(n: u32, kind: FundOrderKind) -> FundOrder {
    FundOrder {
        id: id(n),
        owner: id(1),
        account: id(2),
        catalog: id(3),
        fund: id(4),
        currency: "CNY".into(),
        profile_id: None,
        profile_capability: None,
        kind,
        requested_amount: Some("100".parse().unwrap()),
        requested_shares: Some("10".parse().unwrap()),
        estimated_value: Some("101".parse().unwrap()),
        estimate_as_of_ms: Some(101),
        order_date_ms: 100,
        disclosure_date_ms: Some(101),
        source: "official-export".into(),
        source_dedup: format!("source-{n}"),
        source_fingerprint: "a".repeat(64),
        reverses: None,
    }
}

fn confirmation(n: u32, order: &FundOrder) -> FundOrderConfirmation {
    FundOrderConfirmation {
        id: id(n),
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
    }
}

fn database() -> EncryptedDatabase {
    let path = tempfile::tempdir().unwrap().keep().join("fund.db");
    let mut db = EncryptedDatabase::create(&path, Some(&DatabaseKey::from_bytes([7; 32]))).unwrap();
    db.migrate(&[
        Migration {
            version: 1,
            name: "cash_journal",
            sql: nanfeng_storage::events::SCHEMA,
        },
        Migration {
            version: 2,
            name: "account_registry",
            sql: nanfeng_storage::accounts::SCHEMA,
        },
        Migration {
            version: 3,
            name: "fund_orders",
            sql: nanfeng_storage::fund_orders::SCHEMA,
        },
    ])
    .unwrap();
    db
}

#[test]
fn pending_orders_are_facts_only_until_source_bound_confirmation() {
    let mut db = database();
    let request = order(10, FundOrderKind::Subscribe);
    save_order(&mut db, &request).unwrap();

    assert_eq!(
        db.read(
            |cn| cn.query_row("SELECT count(*) FROM cash_events", [], |r| r
                .get::<_, i64>(0))
        )
        .unwrap(),
        0
    );
    assert_eq!(load_order(&db, &request.id).unwrap(), request);

    let confirmation = confirmation(11, &request);
    confirm(&mut db, &confirmation).unwrap();
    assert_eq!(
        load_confirmation(&db, &confirmation.id).unwrap(),
        confirmation
    );
    assert_eq!(
        db.read(|cn| {
            cn.query_row("SELECT count(*) FROM fund_order_confirmations", [], |r| {
                r.get::<_, i64>(0)
            })
        })
        .unwrap(),
        1
    );
    // This increment only records confirmation evidence. It still has no ledger writer.
    assert_eq!(
        db.read(
            |cn| cn.query_row("SELECT count(*) FROM cash_events", [], |r| r
                .get::<_, i64>(0))
        )
        .unwrap(),
        0
    );
    let audit = audit_cash_store(&db).unwrap();
    assert_eq!(
        (
            audit.audit_version,
            audit.fund_orders,
            audit.fund_order_confirmations
        ),
        (24, 1, 1)
    );
}

#[test]
fn rejects_guessed_qdii_nav_dates_duplicate_sources_and_unbound_confirmations() {
    let mut db = database();
    let request = order(20, FundOrderKind::Redeem);
    save_order(&mut db, &request).unwrap();

    let no_nav_date = FundOrderConfirmation {
        nav_date_ms: None,
        ..confirmation(21, &request)
    };
    assert!(confirm(&mut db, &no_nav_date).is_err());

    let absent_order = FundOrderConfirmation {
        id: id(22),
        order_id: id(999),
        ..confirmation(21, &request)
    };
    assert!(confirm(&mut db, &absent_order).is_err());

    let duplicate = FundOrder {
        id: id(23),
        source_fingerprint: "c".repeat(64),
        ..request.clone()
    };
    assert!(save_order(&mut db, &duplicate).is_err());

    let no_estimate_date = FundOrder {
        id: id(24),
        source_dedup: "separate".into(),
        estimate_as_of_ms: None,
        ..request
    };
    assert!(save_order(&mut db, &no_estimate_date).is_err());
}

#[test]
fn dividend_and_reversal_are_new_append_only_facts() {
    let mut db = database();
    let original = order(30, FundOrderKind::Subscribe);
    save_order(&mut db, &original).unwrap();

    let reversal = FundOrder {
        id: id(31),
        source_dedup: "reversal-31".into(),
        source_fingerprint: "d".repeat(64),
        reverses: Some(original.id.clone()),
        ..original.clone()
    };
    save_order(&mut db, &reversal).unwrap();

    let cross_fund_reversal = FundOrder {
        id: id(32),
        fund: id(40),
        source_dedup: "reversal-32".into(),
        source_fingerprint: "e".repeat(64),
        reverses: Some(original.id.clone()),
        ..original.clone()
    };
    assert!(save_order(&mut db, &cross_fund_reversal).is_err());

    let dividend = FundOrder {
        id: id(33),
        kind: FundOrderKind::CashDividend,
        requested_amount: Some("8".parse().unwrap()),
        requested_shares: None,
        source_dedup: "dividend-33".into(),
        source_fingerprint: "f".repeat(64),
        ..original
    };
    save_order(&mut db, &dividend).unwrap();
    let cash_dividend_confirmation = FundOrderConfirmation {
        id: id(34),
        order_id: dividend.id.clone(),
        confirmed_shares: None,
        confirmed_value: Some("8".parse().unwrap()),
        confirmed_nav: None,
        confirmation_date_ms: 110,
        nav_date_ms: None,
        disclosure_date_ms: 120,
        evidence_fingerprint: "0".repeat(64),
        official: false,
        reviewer: Some(id(5)),
    };
    confirm(&mut db, &cash_dividend_confirmation).unwrap();

    assert!(
        db.write(|tx| tx.execute(
            "UPDATE fund_orders SET source='mutated' WHERE id=?1",
            [&id(30)]
        ))
        .is_err()
    );
    assert!(
        db.write(|tx| tx.execute(
            "DELETE FROM fund_order_confirmations WHERE id=?1",
            [&id(34)]
        ))
        .is_err()
    );
}
