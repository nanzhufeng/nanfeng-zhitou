#![allow(dead_code, unused_imports)]
#[path = "../../core/tests/support/market_intake_fixture.rs"]
mod core_fixture;
pub use core_fixture::*;
use nanfeng_core::market_intake::*;
use nanfeng_storage::{
    accounts, events, fund_nav, market_intake as store, market_prices, market_sessions, securities,
    trade_executions,
    vault::{DatabaseKey, EncryptedDatabase, Migration},
};
pub fn populate_identity(db: &mut EncryptedDatabase) {
    let b = book();
    securities::create_catalog(db, b.catalog).unwrap();
    for v in b.evidence {
        securities::save_evidence(db, v).unwrap();
    }
    for v in b.instruments {
        securities::save_instrument(db, v).unwrap();
    }
    for v in b.listing_versions {
        securities::save_listing(db, v).unwrap();
    }
}
pub fn prepare(db: &mut EncryptedDatabase) {
    for r in records() {
        store::archive_input(db, &r.request, &r.raw).unwrap();
    }
}
pub fn populate(db: &mut EncryptedDatabase) -> MarketSnapshot {
    prepare(db);
    let v = store::inspect(db, &query()).unwrap();
    store::confirm_snapshot(db, &command(&v), &human()).unwrap()
}
pub fn late(db: &mut EncryptedDatabase) {
    let mut r = input(15110, DataKind::Quote);
    r.source.name = "other-local-source".into();
    let mut w = quote();
    if let WireObservation::Quote { ref mut price, .. } = w {
        *price = Some("13".parse().unwrap())
    };
    store::archive_input(db, &r, &serde_json::to_vec(&w).unwrap()).unwrap();
}
pub fn counts(db: &EncryptedDatabase) -> Vec<i64> {
    db.read(|cn|cn.query_row("SELECT (SELECT COUNT(*) FROM market_intake_facts),(SELECT COUNT(*) FROM market_price_observations),(SELECT COUNT(*) FROM market_session_observations),(SELECT COUNT(*) FROM fund_nav_observations),(SELECT COUNT(*) FROM cash_events),(SELECT COUNT(*) FROM trade_executions)",[],|r|Ok(vec![r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?]))).unwrap()
}
pub fn database() -> (tempfile::TempDir, EncryptedDatabase) {
    let dir = tempfile::tempdir().unwrap();
    let mut db = EncryptedDatabase::create(
        &dir.path().join("market.db"),
        Some(&DatabaseKey::from_bytes([26; 32])),
    )
    .unwrap();
    db.migrate(&migrations()).unwrap();
    populate_identity(&mut db);
    (dir, db)
}

pub fn migrations() -> Vec<Migration<'static>> {
    vec![
        Migration {
            version: 1,
            name: "cash",
            sql: events::SCHEMA,
        },
        Migration {
            version: 2,
            name: "accounts",
            sql: accounts::SCHEMA,
        },
        Migration {
            version: 3,
            name: "identity",
            sql: securities::SCHEMA,
        },
        Migration {
            version: 4,
            name: "prices",
            sql: market_prices::SCHEMA,
        },
        Migration {
            version: 5,
            name: "sessions",
            sql: market_sessions::SCHEMA,
        },
        Migration {
            version: 6,
            name: "nav",
            sql: fund_nav::SCHEMA,
        },
        Migration {
            version: 7,
            name: "trades",
            sql: trade_executions::SCHEMA,
        },
        Migration {
            version: 8,
            name: "market input facts",
            sql: store::FACT_SCHEMA,
        },
        Migration {
            version: 9,
            name: "market preview cache",
            sql: store::CACHE_SCHEMA,
        },
    ]
}
