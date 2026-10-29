use nanfeng_storage::{
    fund_nav::refresh_resolution,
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
        Some(&DatabaseKey::from_bytes([13; 32])),
    )?;
    let id = |n: u32| format!("{n:032x}");
    if mode == "before" {
        db.write(|tx| {
            tx.execute(
                "INSERT INTO fund_nav_resolution_cache VALUES(?1,?2,'CNY',100,X'7B7D',?3)",
                [id(1), id(2), "0".repeat(64)],
            )?;
            std::process::exit(181)
        })?;
    } else if mode == "after" {
        refresh_resolution(&mut db, &id(1), &id(2), "CNY", 100)?;
        std::process::exit(182);
    } else if mode == "read" {
        let n: i64 = db.read(|cn| {
            cn.query_row("SELECT count(*) FROM fund_nav_resolution_cache", [], |r| {
                r.get(0)
            })
        })?;
        println!("{n}");
    } else {
        return Err("mode".into());
    }
    Ok(())
}
