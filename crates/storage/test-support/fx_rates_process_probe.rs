use nanfeng_core::fx_rates::{FxRateObservation, FxStatus};
use nanfeng_storage::{
    fx_rates::{list, save},
    vault::{DatabaseKey, EncryptedDatabase},
};

fn observation() -> FxRateObservation {
    FxRateObservation {
        id: "00000000000000000000000000000002".into(),
        base_currency: "EUR".into(),
        quote_currency: "USD".into(),
        rate: Some("1.2".parse().unwrap()),
        effective_ms: 10,
        recorded_ms: 20,
        source: "fixture".into(),
        semantic_version: "v1".into(),
        status: FxStatus::Official,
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
    let mut database = EncryptedDatabase::open(
        std::path::Path::new(&arguments[1]),
        Some(&DatabaseKey::from_bytes([8; 32])),
    )?;
    match mode {
        "before" => database.write(|tx| {
            tx.execute(
                "INSERT INTO fx_rate_observations VALUES(?1,'EUR','USD',10,20,'fixture','v1','official',X'7B7D',?2)",
                ["00000000000000000000000000000001", &"0".repeat(64)],
            )?;
            std::process::exit(97)
        })?,
        "after" => {
            save(&mut database, &observation())?;
            std::process::exit(98)
        }
        "read" => println!("{}", list(&database)?.len()),
        _ => return Err("mode".into()),
    };
    Ok(())
}
