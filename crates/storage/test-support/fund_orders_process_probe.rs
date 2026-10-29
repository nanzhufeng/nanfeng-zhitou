use nanfeng_core::fund_orders::{FundOrder, FundOrderConfirmation, FundOrderKind};
use nanfeng_storage::{
    fund_orders::{confirm, save_order},
    vault::{DatabaseKey, EncryptedDatabase},
};

fn id(n: u32) -> String {
    format!("{n:032x}")
}

fn order() -> FundOrder {
    FundOrder {
        id: id(10),
        owner: id(1),
        account: id(2),
        catalog: id(3),
        fund: id(4),
        currency: "CNY".into(),
        profile_id: None,
        profile_capability: None,
        kind: FundOrderKind::Subscribe,
        requested_amount: Some("100".parse().unwrap()),
        requested_shares: Some("10".parse().unwrap()),
        estimated_value: Some("101".parse().unwrap()),
        estimate_as_of_ms: Some(101),
        order_date_ms: 100,
        disclosure_date_ms: Some(101),
        source: "process-fixture".into(),
        source_dedup: "one".into(),
        source_fingerprint: "a".repeat(64),
        reverses: None,
    }
}

fn confirmation() -> Result<FundOrderConfirmation, Box<dyn std::error::Error>> {
    Ok(FundOrderConfirmation {
        id: id(11),
        order_id: id(10),
        confirmed_shares: Some("10".parse().unwrap()),
        confirmed_value: Some("100".parse().unwrap()),
        confirmed_nav: Some("10".parse().unwrap()),
        confirmation_date_ms: 110,
        nav_date_ms: Some(105),
        disclosure_date_ms: 120,
        evidence_fingerprint: "b".repeat(64),
        official: true,
        reviewer: None,
    })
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
        Some(&DatabaseKey::from_bytes([9; 32])),
    )?;
    if mode == "before" {
        db.write(|tx| {
            tx.execute(
                "INSERT INTO fund_orders
                 (id,owner,account,source,source_dedup,reverses,order_json,order_sha256)
                 VALUES(?1,?2,?3,?4,?5,NULL,X'7B7D',?6)",
                [
                    id(10),
                    id(1),
                    id(2),
                    "process-fixture".into(),
                    "one".into(),
                    "0".repeat(64),
                ],
            )?;
            std::process::exit(151);
        })?;
    } else if mode == "after" {
        let order = order();
        save_order(&mut db, &order)?;
        confirm(&mut db, &confirmation()?)?;
        std::process::exit(152);
    } else if mode == "read" {
        let counts: (i64, i64) = db.read(|cn| {
            cn.query_row(
                "SELECT
                    (SELECT count(*) FROM fund_orders),
                    (SELECT count(*) FROM fund_order_confirmations)",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
        })?;
        println!("{}:{}", counts.0, counts.1);
    } else {
        return Err("mode".into());
    }
    Ok(())
}
