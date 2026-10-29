use nanfeng_storage::{
    fund_cash_effects::refresh,
    vault::{DatabaseKey, EncryptedDatabase},
};
fn main() {
    if run().is_err() {
        std::process::exit(1);
    }
}
fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let mode = args[0].to_str().ok_or("mode")?;
    let mut db = EncryptedDatabase::open(
        std::path::Path::new(&args[1]),
        Some(&DatabaseKey::from_bytes([12; 32])),
    )?;
    if mode == "before" {
        db.write(|tx| {
            tx.execute(
                "INSERT INTO fund_cash_effect_view_cache VALUES(100,X'7B7D',?1)",
                ["0".repeat(64)],
            )?;
            std::process::exit(171)
        })?;
    } else if mode == "after" {
        refresh(&mut db, 100)?;
        std::process::exit(172);
    } else if mode == "read" {
        let n: i64 = db.read(|cn| {
            cn.query_row(
                "SELECT count(*) FROM fund_cash_effect_view_cache",
                [],
                |r| r.get(0),
            )
        })?;
        println!("{n}");
    } else {
        return Err("mode".into());
    }
    Ok(())
}
