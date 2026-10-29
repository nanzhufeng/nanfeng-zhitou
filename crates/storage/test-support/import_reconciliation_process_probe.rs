use nanfeng_core::{
    accounts::AccountState,
    events::AccountContext,
    import_sessions::{SyntheticTradeTemplate, preview},
    securities::{
        IdentityEvidence, Instrument, InstrumentKind, ListingVersion, LocalCatalog, SymbolPeriod,
    },
};
use nanfeng_storage::{
    accounts::*, import_reconciliation, import_sessions, securities::*, vault::*,
};

const RAW: &[u8] = b"id,side,quantity,execution_price,fee,tax,trade_ms,settlement_ms,dedup_id,recorded_ms\n00000000000000000000000000000031,buy,1,10,0,0,20,21,process-31,22";

fn id(n: u32) -> String {
    format!("{n:032x}")
}

fn template() -> SyntheticTradeTemplate {
    SyntheticTradeTemplate {
        owner: id(1),
        account: id(2),
        catalog: id(3),
        instrument: id(5),
        listing: id(6),
        listing_revision: 1,
        currency: "USD".into(),
        source: "process".into(),
        source_version: "v1".into(),
    }
}

fn initialize(db: &mut EncryptedDatabase) -> Result<(), Box<dyn std::error::Error>> {
    register_currency(db, &id(1), "USD", 2, 1)?;
    set_currency_enabled(db, &id(1), "USD", 1, true, 2)?;
    open_account(db, &id(1), &id(2), "USD", 3)?;
    set_account_state(db, &id(1), &id(2), 1, AccountState::Active, 4)?;
    create_catalog(
        db,
        LocalCatalog {
            id: id(3),
            label: "process".into(),
        },
    )?;
    save_evidence(
        db,
        IdentityEvidence {
            catalog: id(3),
            id: id(4),
            source: "process".into(),
            record_key: "trade".into(),
            source_version: "v1".into(),
            raw: vec![1],
            recorded_ms: 1,
        },
    )?;
    save_instrument(
        db,
        Instrument {
            catalog: id(3),
            id: id(5),
            kind: InstrumentKind::Stock,
            name: "process".into(),
            evidence: id(4),
            recorded_ms: 1,
        },
    )?;
    save_listing(
        db,
        ListingVersion {
            catalog: id(3),
            id: id(6),
            instrument: id(5),
            venue: "XSYN".into(),
            currency: "USD".into(),
            timezone: "Asia/Shanghai".into(),
            revision: 1,
            periods: vec![SymbolPeriod {
                symbol: "SYN".into(),
                from_ms: 1,
                to_ms: None,
            }],
            evidence: id(4),
            reason: "process".into(),
            recorded_ms: 2,
        },
    )?;
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("{error:?}");
        std::process::exit(1)
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let mode = args[0].to_str().ok_or("mode")?;
    let mut db = EncryptedDatabase::open(
        std::path::Path::new(&args[1]),
        Some(&DatabaseKey::from_bytes([4; 32])),
    )?;
    let context = AccountContext {
        owner: id(1),
        account: id(2),
        currency: "USD".into(),
    };
    match mode {
        "before" => db.write(|tx| {
            tx.execute(
                "INSERT INTO import_reconciliation_cache VALUES('s',30,X'7B7D',?1)",
                [&"0".repeat(64)],
            )?;
            std::process::exit(117)
        })?,
        "after" => {
            initialize(&mut db)?;
            let p = preview("s".into(), "process.csv".into(), RAW)?;
            import_sessions::save_preview(&mut db, &p)?;
            import_sessions::confirm_session(&mut db, "s", &p.fingerprint, RAW, &template())?;
            let report = import_reconciliation::refresh(
                &mut db,
                &context,
                "s",
                RAW,
                &template(),
                30,
                &id(50),
                &id(51),
            )?;
            println!("{}", report.input_fingerprint);
            std::process::exit(118)
        }
        "read" => {
            let report = import_reconciliation::load(
                &db,
                &context,
                "s",
                RAW,
                &template(),
                30,
                &id(50),
                &id(51),
            )?;
            println!("{}", report.input_fingerprint);
        }
        "count" => println!(
            "{}",
            db.read(|cn| cn.query_row(
                "SELECT count(*) FROM import_reconciliation_cache",
                [],
                |r| r.get::<_, i64>(0)
            ))?
        ),
        _ => return Err("mode".into()),
    }
    Ok(())
}
