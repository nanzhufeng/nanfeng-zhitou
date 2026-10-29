use nanfeng_core::fund_platforms::{FundPlatform, FundPlatformCapability, FundPlatformProfile};
use nanfeng_storage::{
    fund_platform_profiles::save,
    vault::{DatabaseKey, EncryptedDatabase},
};
fn id(n: u32) -> String {
    format!("{n:032x}")
}
fn profile() -> FundPlatformProfile {
    FundPlatformProfile {
        id: id(1),
        platform: FundPlatform::Southern,
        account_reference: id(2),
        capabilities: vec![FundPlatformCapability::ImportFile],
        enabled: true,
        consent_version: "v1".into(),
        recorded_ms: 1,
        source_summary: "process fixture".into(),
    }
}
fn main() {
    if run().is_err() {
        std::process::exit(1)
    }
}
fn run() -> Result<(), Box<dyn std::error::Error>> {
    let a: Vec<_> = std::env::args_os().skip(1).collect();
    let mode = a[0].to_str().ok_or("mode")?;
    let mut db = EncryptedDatabase::open(
        std::path::Path::new(&a[1]),
        Some(&DatabaseKey::from_bytes([14; 32])),
    )?;
    match mode {
        "before" => db.write(|tx| {
            tx.execute(
                "INSERT INTO fund_platform_profiles VALUES(?1,X'7B7D',?2,1)",
                [id(1), "0".repeat(64)],
            )?;
            std::process::exit(191)
        })?,
        "after" => {
            save(&mut db, &profile())?;
            std::process::exit(192)
        }
        "count" => println!(
            "{}",
            db.read(|cn| cn
                .query_row("SELECT count(*) FROM fund_platform_profiles", [], |r| r
                    .get::<_, i64>(0)))?
        ),
        _ => return Err("mode".into()),
    };
    Ok(())
}
