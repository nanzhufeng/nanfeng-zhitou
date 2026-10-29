use nanfeng_core::{
    cash_reconciliation::{BalanceConfidence, DeclaredCashBalance},
    events::{AccountContext, Evidence},
    import_sessions::{SyntheticTradeTemplate, preview},
    trade_executions::{TradeExecution, TradeSide},
};
use nanfeng_storage::{
    declared_cash_balances, import_sessions, position_projection, trade_cash_effects,
    trade_executions, trade_ledger, vault::*,
};
fn id(n: u32) -> String {
    format!("{n:032x}")
}
fn trade() -> TradeExecution {
    TradeExecution {
        id: id(11),
        owner: id(1),
        account: id(2),
        catalog: id(3),
        instrument: id(5),
        listing: id(6),
        listing_revision: 1,
        side: TradeSide::Buy,
        quantity: "1".parse().unwrap(),
        execution_price: "10".parse().unwrap(),
        fee: "0".parse().unwrap(),
        tax: "0".parse().unwrap(),
        currency: "USD".into(),
        trade_ms: 10,
        settlement_ms: 11,
        recorded_ms: 20,
        source: "synthetic".into(),
        dedup_id: "process-order".into(),
        source_version: "v1".into(),
        reverses: None,
    }
}
fn opening() -> DeclaredCashBalance {
    DeclaredCashBalance {
        id: id(50),
        context: AccountContext {
            owner: id(1),
            account: id(2),
            currency: "USD".into(),
        },
        amount: "100".parse().unwrap(),
        effective_ms: 1,
        recorded_ms: 2,
        evidence: Evidence {
            source: "synthetic".into(),
            natural_key: "opening".into(),
            version: "v1".into(),
            raw: vec![1],
        },
        confidence: BalanceConfidence::Confirmed,
    }
}
fn stated() -> DeclaredCashBalance {
    DeclaredCashBalance {
        id: id(51),
        context: AccountContext {
            owner: id(1),
            account: id(2),
            currency: "USD".into(),
        },
        amount: "90".parse().unwrap(),
        effective_ms: 30,
        recorded_ms: 31,
        evidence: Evidence {
            source: "synthetic".into(),
            natural_key: "stated".into(),
            version: "v1".into(),
            raw: vec![2],
        },
        confidence: BalanceConfidence::Confirmed,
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
        Some(&DatabaseKey::from_bytes([9; 32])),
    )?;
    match mode {
        "before" => db.write(|tx| { tx.execute("INSERT INTO trade_executions VALUES('0000000000000000000000000000000a','00000000000000000000000000000001','00000000000000000000000000000002','00000000000000000000000000000003','00000000000000000000000000000005','00000000000000000000000000000006',1,'buy','1','10','0','0','USD',10,11,20,'synthetic','crash-order','v1',NULL,X'7B7D',?1)",[&"0".repeat(64)])?; std::process::exit(103) })?,
        "after" => { let c=AccountContext{owner:id(1),account:id(2),currency:"USD".into()}; trade_executions::save(&mut db,&trade())?; position_projection::refresh(&mut db,&id(1),&id(2),&id(3),&id(5),"USD",30)?; trade_cash_effects::refresh(&mut db,&c,30,"100".parse()?)?; declared_cash_balances::save(&mut db,&opening())?; declared_cash_balances::save(&mut db,&stated())?; trade_ledger::refresh(&mut db,&c,30,&id(50),&id(51))?; std::process::exit(104) }
        "read" => { let c=AccountContext{owner:id(1),account:id(2),currency:"USD".into()}; match (declared_cash_balances::list(&db,&c),trade_cash_effects::load(&db,&c,30,"100".parse()?),trade_ledger::load(&db,&c,30,&id(50),&id(51))) { (Ok(b),Ok(e),Ok(l))=>println!("{}:{}:{}",b.len(),e.effects.len(),l.positions.len()),_=>println!("0:0:0") } }
        "import-before" => db.write(|tx| { tx.execute("INSERT INTO trade_executions VALUES('00000000000000000000000000000031','00000000000000000000000000000001','00000000000000000000000000000002','00000000000000000000000000000003','00000000000000000000000000000005','00000000000000000000000000000006',1,'buy','1','10','0','0','USD',20,21,22,'synthetic-import','import-31','v1',NULL,X'7B7D',?1)",[&"0".repeat(64)])?; tx.execute("INSERT INTO import_session_facts VALUES('session-1',1,?1,'needs_review',X'7B7D',?1)",[&"0".repeat(64)])?; std::process::exit(105) })?,
        "import-after" => { let raw=b"id,side,quantity,execution_price,fee,tax,trade_ms,settlement_ms,dedup_id,recorded_ms\n00000000000000000000000000000031,buy,1,10,0,0,20,21,import-31,22"; let preview=preview("session-1".into(),"synthetic.csv".into(),raw)?; import_sessions::save_preview(&mut db,&preview)?; let t=SyntheticTradeTemplate{owner:id(1),account:id(2),catalog:id(3),instrument:id(5),listing:id(6),listing_revision:1,currency:"USD".into(),source:"synthetic-import".into(),source_version:"v1".into()}; import_sessions::confirm_session(&mut db,"session-1",&preview.fingerprint,raw,&t)?; std::process::exit(106) }
        "import-read" => { let counts:(i64,i64)=db.read(|cn|cn.query_row("SELECT (SELECT count(*) FROM trade_executions),(SELECT count(*) FROM import_session_facts)",[],|r|Ok((r.get(0)?,r.get(1)?))))?;println!("{}:{}",counts.0,counts.1); }
        _ => return Err("mode".into()),
    };
    Ok(())
}
