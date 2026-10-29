use nanfeng_core::{
    fund_orders::{FundOrder, FundOrderConfirmation, FundOrderKind},
    fund_position_projection::{
        FundPositionProjectionResult, FundProjectionBlocked, FundProjectionUnknown,
    },
};
use nanfeng_storage::{
    fund_orders::{confirm, save_order},
    fund_position_projection::{load, refresh},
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
        estimated_value: Some("999".parse().unwrap()),
        estimate_as_of_ms: Some(99),
        order_date_ms: i64::from(n),
        disclosure_date_ms: Some(i64::from(n)),
        source: "projection-fixture".into(),
        source_dedup: format!("source-{n}"),
        source_fingerprint: "a".repeat(64),
        reverses: None,
    }
}

fn confirmation(
    n: u32,
    order: &FundOrder,
    shares: &str,
    value: &str,
    nav: Option<&str>,
) -> FundOrderConfirmation {
    FundOrderConfirmation {
        id: id(n),
        order_id: order.id.clone(),
        confirmed_shares: Some(shares.parse().unwrap()),
        confirmed_value: Some(value.parse().unwrap()),
        confirmed_nav: nav.map(|value| value.parse().unwrap()),
        confirmation_date_ms: i64::from(n),
        nav_date_ms: nav.map(|_| i64::from(n) - 1),
        disclosure_date_ms: i64::from(n),
        evidence_fingerprint: "b".repeat(64),
        official: true,
        reviewer: None,
    }
}

fn db() -> EncryptedDatabase {
    let path = tempfile::tempdir()
        .unwrap()
        .keep()
        .join("fund-projection.db");
    let mut db = EncryptedDatabase::create(&path, Some(&DatabaseKey::from_bytes([4; 32]))).unwrap();
    db.migrate(&[
        Migration {
            version: 1,
            name: "fund orders",
            sql: nanfeng_storage::fund_orders::SCHEMA,
        },
        Migration {
            version: 2,
            name: "fund projection",
            sql: nanfeng_storage::fund_position_projection::SCHEMA,
        },
    ])
    .unwrap();
    db
}

fn add(
    db: &mut EncryptedDatabase,
    order: FundOrder,
    confirmation: Option<FundOrderConfirmation>,
) -> FundOrder {
    save_order(db, &order).unwrap();
    if let Some(confirmation) = confirmation {
        confirm(db, &confirmation).unwrap();
    }
    order
}

#[test]
fn confirmed_only_moving_average_projection_ignores_estimate_and_pending_orders() {
    let mut db = db();
    let subscribe = order(10, FundOrderKind::Subscribe);
    add(
        &mut db,
        subscribe.clone(),
        Some(confirmation(20, &subscribe, "10", "100", Some("10"))),
    );
    let reinvest = order(11, FundOrderKind::ReinvestDividend);
    add(
        &mut db,
        reinvest.clone(),
        Some(confirmation(21, &reinvest, "10", "100", Some("12"))),
    );
    let dividend = order(12, FundOrderKind::CashDividend);
    add(
        &mut db,
        dividend.clone(),
        Some(FundOrderConfirmation {
            id: id(22),
            order_id: dividend.id.clone(),
            confirmed_shares: None,
            confirmed_value: Some("8".parse().unwrap()),
            confirmed_nav: None,
            confirmation_date_ms: 22,
            nav_date_ms: None,
            disclosure_date_ms: 22,
            evidence_fingerprint: "c".repeat(64),
            official: true,
            reviewer: None,
        }),
    );
    let redeem = order(13, FundOrderKind::Redeem);
    add(
        &mut db,
        redeem.clone(),
        Some(confirmation(23, &redeem, "5", "60", Some("12"))),
    );
    add(&mut db, order(14, FundOrderKind::Subscribe), None);

    let result = refresh(&mut db, &id(1), &id(2), &id(3), &id(4), 50).unwrap();
    let FundPositionProjectionResult::Ready { projection } = result else {
        panic!("must be ready")
    };
    assert_eq!(projection.confirmed_shares.to_string(), "15");
    assert_eq!(projection.book_cost.to_string(), "150");
    assert_eq!(projection.average_cost.unwrap().to_string(), "10");
    assert_eq!(projection.realized_pnl.to_string(), "10");
    assert_eq!(projection.cash_dividend_entitlement.to_string(), "8");
    assert_eq!(projection.confirmed_nav.to_string(), "12");
    assert_eq!(projection.estimated_value.to_string(), "180");
    assert_ne!(projection.estimated_value.to_string(), "999");
    assert_eq!(
        load(&db, &id(1), &id(2), &id(3), &id(4), 50).unwrap(),
        FundPositionProjectionResult::Ready { projection }
    );
    let additional = order(15, FundOrderKind::Subscribe);
    add(
        &mut db,
        additional.clone(),
        Some(confirmation(24, &additional, "1", "10", Some("10"))),
    );
    assert!(load(&db, &id(1), &id(2), &id(3), &id(4), 50).is_err());
}

#[test]
fn insufficient_shares_and_confirmed_reversal_chain_block_without_writes() {
    let mut db = db();
    let subscribe = order(30, FundOrderKind::Subscribe);
    add(
        &mut db,
        subscribe.clone(),
        Some(confirmation(40, &subscribe, "1", "10", Some("10"))),
    );
    let redeem = order(31, FundOrderKind::Redeem);
    add(
        &mut db,
        redeem.clone(),
        Some(confirmation(41, &redeem, "2", "20", Some("10"))),
    );
    assert!(matches!(
        refresh(&mut db, &id(1), &id(2), &id(3), &id(4), 50).unwrap(),
        FundPositionProjectionResult::Blocked {
            reason: FundProjectionBlocked::InsufficientShares,
            ..
        }
    ));

    let reversal = FundOrder {
        id: id(32),
        source_dedup: "reversal".into(),
        source_fingerprint: "d".repeat(64),
        reverses: Some(subscribe.id.clone()),
        ..subscribe
    };
    add(
        &mut db,
        reversal.clone(),
        Some(confirmation(42, &reversal, "1", "10", Some("10"))),
    );
    assert!(matches!(
        refresh(&mut db, &id(1), &id(2), &id(3), &id(4), 50).unwrap(),
        FundPositionProjectionResult::Blocked {
            reason: FundProjectionBlocked::ReversalChain,
            ..
        }
    ));
}

#[test]
fn missing_confirmed_nav_is_unknown_and_never_uses_order_estimate() {
    let mut db = db();
    let subscribe = order(50, FundOrderKind::Subscribe);
    add(
        &mut db,
        subscribe.clone(),
        Some(confirmation(60, &subscribe, "10", "100", None)),
    );
    assert!(matches!(
        refresh(&mut db, &id(1), &id(2), &id(3), &id(4), 100).unwrap(),
        FundPositionProjectionResult::Unknown {
            reason: FundProjectionUnknown::MissingConfirmedNav,
            ..
        }
    ));
}

#[test]
fn legacy_cache_all_states_remain_readable_and_refresh_is_v2() {
    use nanfeng_core::fund_position_projection::{
        FUND_POSITION_VERSION as V2, LEGACY_FUND_POSITION_VERSION as V1, project_version,
    };
    use sha2::{Digest, Sha256};
    for state in 0..3 {
        let mut db = db();
        if state > 0 {
            let o = order(
                10,
                if state == 1 {
                    FundOrderKind::Subscribe
                } else {
                    FundOrderKind::Redeem
                },
            );
            let c = confirmation(20, &o, "1", "1", Some("1"));
            save_order(&mut db, &o).unwrap();
            confirm(&mut db, &c).unwrap();
        }
        let (orders, confirmations) = nanfeng_storage::fund_orders::list(&db).unwrap();
        let old = project_version(
            V1,
            &orders,
            &confirmations,
            &id(1),
            &id(2),
            &id(3),
            &id(4),
            30,
        )
        .unwrap();
        let bytes = serde_json::to_vec(&old).unwrap();
        let hash = format!("{:x}", Sha256::digest(&bytes));
        db.write(|tx| {
            tx.execute(
                "INSERT INTO fund_position_projection_cache VALUES(?1,?2,?3,?4,30,?5,?6)",
                rusqlite::params![id(1), id(2), id(3), id(4), bytes, hash],
            )?;
            Ok(())
        })
        .unwrap();
        assert_eq!(load(&db, &id(1), &id(2), &id(3), &id(4), 30).unwrap(), old);
        let persisted: Vec<u8> = db
            .read(|cn| {
                cn.query_row(
                    "SELECT projection_json FROM fund_position_projection_cache",
                    [],
                    |r| r.get(0),
                )
            })
            .unwrap();
        assert_eq!(persisted, bytes);
        let new = refresh(&mut db, &id(1), &id(2), &id(3), &id(4), 30).unwrap();
        assert_eq!(new.version(), V2);
        assert_eq!(load(&db, &id(1), &id(2), &id(3), &id(4), 30).unwrap(), new);
        let mut bad = serde_json::to_value(new).unwrap();
        if state == 1 {
            bad["projection"]["version"] = "future".into()
        } else {
            bad["version"] = "future".into()
        };
        let bytes = serde_json::to_vec(&bad).unwrap();
        let hash = format!("{:x}", Sha256::digest(&bytes));
        db.write(|tx| {
            tx.execute(
                "UPDATE fund_position_projection_cache SET projection_json=?1,projection_sha256=?2",
                rusqlite::params![bytes, hash],
            )?;
            Ok(())
        })
        .unwrap();
        assert!(load(&db, &id(1), &id(2), &id(3), &id(4), 30).is_err());
    }
}
