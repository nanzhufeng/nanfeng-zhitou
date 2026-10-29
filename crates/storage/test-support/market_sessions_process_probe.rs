use nanfeng_core::market_sessions::{MarketSessionObservation, MarketSessionStatus};
use nanfeng_storage::{
    market_sessions::{list, save},
    vault::{DatabaseKey, EncryptedDatabase},
};

fn observation() -> MarketSessionObservation {
    MarketSessionObservation {
        id: "0000000000000000000000000000000b".into(),
        catalog: "00000000000000000000000000000001".into(),
        listing: "00000000000000000000000000000004".into(),
        listing_revision: 1,
        timezone: "America/New_York".into(),
        utc_offset_minutes: -240,
        market_date: "2026-03-08".into(),
        effective_ms: 1_772_953_200_000,
        recorded_ms: 1_772_953_201_000,
        source: "synthetic".into(),
        semantic_version: "v1".into(),
        tzdb_ruleset: nanfeng_core::market_sessions::CURRENT_TZDB_RULESET.into(),
        status: MarketSessionStatus::Holiday,
    }
}
fn main() {
    if run().is_err() {
        std::process::exit(1)
    }
}
fn run() -> Result<(), Box<dyn std::error::Error>> {
    let arguments: Vec<_> = std::env::args_os().skip(1).collect();
    let mode = arguments[0].to_str().ok_or("mode")?;
    let mut db = EncryptedDatabase::open(
        std::path::Path::new(&arguments[1]),
        Some(&DatabaseKey::from_bytes([4; 32])),
    )?;
    match mode {
  "before" => db.write(|tx| { tx.execute("INSERT INTO market_session_observations VALUES('0000000000000000000000000000000a','00000000000000000000000000000001','00000000000000000000000000000004',1,'America/New_York',-240,'2026-03-08',1772953200000,1772953201000,'synthetic','v1','holiday',X'7B7D',?1)", [&"0".repeat(64)])?; std::process::exit(99) })?,
  "after" => { save(&mut db,&observation())?; std::process::exit(100) },
  "read" => println!("{}",list(&db,"00000000000000000000000000000001","00000000000000000000000000000004",1)?.len()),
  _ => return Err("mode".into()),
 };
    Ok(())
}
