//! Independently launched synthetic calculation transaction, never an app entry.
#[cfg(target_os = "windows")]
fn main() {
    if run().is_err() {
        eprintln!("cash analysis process rejected");
        std::process::exit(1)
    }
}
#[cfg(not(target_os = "windows"))]
fn main() {
    std::process::exit(1)
}
#[cfg(target_os = "windows")]
fn run() -> Result<(), Box<dyn std::error::Error>> {
    use nanfeng_core::{cash_analysis::CASH_ANALYSIS_VERSION, events::AccountContext};
    use nanfeng_storage::{
        cash_analysis::{read_analysis, save_analysis},
        credentials::{KeyId, WindowsKeyStore},
        events::audit_cash_store,
        vault::EncryptedDatabase,
    };
    use sha2::{Digest, Sha256};
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() != 3 {
        return Err("arguments".into());
    }
    let mode = args[0].to_str().ok_or("mode")?;
    if !["read", "before", "after", "retry"].contains(&mode) {
        return Err("mode".into());
    }
    let key_id: KeyId = args[2].to_str().ok_or("id")?.parse()?;
    let key = WindowsKeyStore::new()?.load(&key_id)?;
    let mut db = EncryptedDatabase::open(std::path::Path::new(&args[1]), Some(&key))?;
    let id = |n: u32| format!("{n:032x}");
    let c = AccountContext {
        owner: id(1),
        account: id(101),
        currency: "USD".into(),
    };
    let original = read_analysis(&db, &c, &id(700))?;
    if mode != "read" {
        let mut next = original.spec.clone();
        next.id = id(701);
        next.recorded_ms = 501;
        if mode == "before" {
            let payload = serde_json::to_vec(&next)?;
            let hash = Sha256::digest(&payload);
            db.write(|tx|{
                tx.execute("INSERT INTO cash_analysis_requests VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",rusqlite::params![c.owner,c.account,next.id,next.balance.known_seq,CASH_ANALYSIS_VERSION,next.recorded_ms,payload,hash.as_slice()])?;
                tx.execute("INSERT INTO cash_analysis_refs SELECT owner,account,?1,event_id,event_seq FROM cash_analysis_refs WHERE analysis=?2",[id(701),id(700)])?;
                assert_eq!(tx.query_row("SELECT COUNT(*) FROM cash_analysis_requests",[],|r|r.get::<_,i64>(0))?,2);std::process::exit(81)
            })?;
        }
        save_analysis(&mut db, next)?;
        if mode == "after" {
            std::process::exit(82)
        }
    }
    println!(
        "{}",
        serde_json::json!({"audit":audit_cash_store(&db)?,"original":read_analysis(&db,&c,&id(700))?.result})
    );
    Ok(())
}
