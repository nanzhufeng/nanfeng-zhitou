#![allow(dead_code)]
use nanfeng_core::{
    fund_orders::{FundOrder, FundOrderConfirmation, FundOrderKind},
    fund_platforms::{FundPlatform, FundPlatformCapability, FundPlatformProfile},
    fund_reconciliation::{FundSnapshotStatus, FundStatementSnapshot},
};
use nanfeng_storage::{
    fund_orders, fund_platform_profiles, fund_statement_snapshots,
    vault::{DatabaseKey, EncryptedDatabase, Migration},
};
pub fn id(n: u32) -> String {
    format!("{n:032x}")
}
pub fn profile() -> FundPlatformProfile {
    FundPlatformProfile {
        id: id(1),
        platform: FundPlatform::Southern,
        account_reference: id(3),
        capabilities: vec![
            FundPlatformCapability::ImportFile,
            FundPlatformCapability::ManualConfirmation,
        ],
        enabled: true,
        consent_version: "v1".into(),
        recorded_ms: 1,
        source_summary: "合成离线样本".into(),
    }
}
pub fn snapshot() -> FundStatementSnapshot {
    FundStatementSnapshot {
        id: id(10),
        owner: id(2),
        account: id(3),
        catalog: id(4),
        fund: id(5),
        currency: "CNY".into(),
        profile_id: id(1),
        capability: FundPlatformCapability::ImportFile,
        reviewer: None,
        source: "synthetic-statement".into(),
        source_dedup: "line-1".into(),
        evidence_fingerprint: "a".repeat(64),
        as_of_ms: 200,
        shares: "10".parse().unwrap(),
        book_cost: None,
        nav: "2".parse().unwrap(),
        nav_date_ms: 105,
        disclosure_date_ms: 210,
        recorded_ms: 220,
        status: FundSnapshotStatus::Confirmed,
    }
}
pub fn order(n: u32) -> FundOrder {
    FundOrder {
        id: id(n),
        owner: id(2),
        account: id(3),
        catalog: id(4),
        fund: id(5),
        currency: "CNY".into(),
        profile_id: Some(id(1)),
        profile_capability: Some(FundPlatformCapability::ImportFile),
        kind: FundOrderKind::Subscribe,
        requested_amount: Some("20".parse().unwrap()),
        requested_shares: Some("10".parse().unwrap()),
        estimated_value: None,
        estimate_as_of_ms: None,
        order_date_ms: 100,
        disclosure_date_ms: Some(101),
        source: "synthetic-order".into(),
        source_dedup: format!("order-{n}"),
        source_fingerprint: "b".repeat(64),
        reverses: None,
    }
}
pub fn confirmation(n: u32) -> FundOrderConfirmation {
    FundOrderConfirmation {
        id: id(n + 1000),
        order_id: id(n),
        confirmed_shares: Some("10".parse().unwrap()),
        confirmed_value: Some("20".parse().unwrap()),
        confirmed_nav: Some("2".parse().unwrap()),
        confirmation_date_ms: 110,
        nav_date_ms: Some(105),
        disclosure_date_ms: 120,
        evidence_fingerprint: "c".repeat(64),
        official: true,
        reviewer: None,
    }
}
pub fn migrate(db: &mut EncryptedDatabase) {
    db.migrate(&[
        Migration {
            version: 1,
            name: "profiles",
            sql: fund_platform_profiles::SCHEMA,
        },
        Migration {
            version: 2,
            name: "orders",
            sql: fund_orders::SCHEMA,
        },
        Migration {
            version: 3,
            name: "statements",
            sql: fund_statement_snapshots::SCHEMA,
        },
        Migration {
            version: 4,
            name: "reconciliation cache",
            sql: nanfeng_storage::fund_reconciliation::SCHEMA,
        },
    ])
    .unwrap();
}
pub fn database() -> (tempfile::TempDir, EncryptedDatabase) {
    let dir = tempfile::tempdir().unwrap();
    let mut db = EncryptedDatabase::create(
        &dir.path().join("fund.db"),
        Some(&DatabaseKey::from_bytes([17; 32])),
    )
    .unwrap();
    migrate(&mut db);
    fund_platform_profiles::save(&mut db, &profile()).unwrap();
    (dir, db)
}
pub fn populate(db: &mut EncryptedDatabase) {
    fund_orders::save_order(db, &order(20)).unwrap();
    fund_orders::confirm(db, &confirmation(20)).unwrap();
    fund_statement_snapshots::save(db, &snapshot()).unwrap();
}
