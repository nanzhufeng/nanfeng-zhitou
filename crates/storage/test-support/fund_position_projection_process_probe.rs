use nanfeng_storage::{
    fund_position_projection::refresh,
    vault::{DatabaseKey, EncryptedDatabase},
};

fn id(n: u32) -> String {
    format!("{n:032x}")
}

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
        Some(&DatabaseKey::from_bytes([6; 32])),
    )?;
    if mode == "before" {
        db.write(|tx| {
            tx.execute(
                "INSERT INTO fund_position_projection_cache
                 VALUES(?1,?2,?3,?4,?5,X'7B7D',?6)",
                [id(1), id(2), id(3), id(4), "100".into(), "0".repeat(64)],
            )?;
            std::process::exit(161);
        })?;
    } else if mode == "after" {
        refresh(&mut db, &id(1), &id(2), &id(3), &id(4), 100)?;
        std::process::exit(162);
    } else if mode == "read" {
        let count: i64 = db.read(|cn| {
            cn.query_row(
                "SELECT count(*) FROM fund_position_projection_cache",
                [],
                |row| row.get(0),
            )
        })?;
        println!("{count}");
    } else {
        return Err("mode".into());
    }
    Ok(())
}
