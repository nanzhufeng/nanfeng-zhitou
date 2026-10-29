use nanfeng_core::{
    decimal::DecimalValue,
    import_duplicate_review::{
        DuplicateReviewRecord, NearDuplicateSignals, ReviewDecision, SIGNAL_VERSION,
    },
    import_sessions::preview,
};
use nanfeng_storage::{import_duplicate_reviews::*, import_sessions, vault::*};
fn r() -> DuplicateReviewRecord {
    DuplicateReviewRecord {
        id: "r1".into(),
        session_id: "s".into(),
        candidate_id: "a".into(),
        against_candidate_id: "b".into(),
        signals: NearDuplicateSignals {
            same_identity: true,
            trade_time_delta_ms: 1,
            quantity_delta: "0".parse::<DecimalValue>().unwrap(),
            price_delta: "0".parse().unwrap(),
            near: true,
            version: SIGNAL_VERSION.into(),
        },
        decision: ReviewDecision::Import,
        reviewer_reason: "synthetic".into(),
        recorded_ms: 1,
        supersedes: None,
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
        Some(&DatabaseKey::from_bytes([3; 32])),
    )?;
    match mode{"before"=>db.write(|tx|{tx.execute("INSERT INTO import_duplicate_review_history VALUES('x','s','a','b','import',1,NULL,X'7B7D',?1)",[&"0".repeat(64)])?;std::process::exit(107)})?,"after"=>{let p=preview("s".into(),"synthetic.txt".into(),b"a
b")?;import_sessions::save_preview(&mut db,&p)?;let mut v=r();v.candidate_id=p.candidates[0].id.clone();v.against_candidate_id=p.candidates[1].id.clone();save(&mut db,&v)?;std::process::exit(108)},"read"=>println!("{}",db.read(|cn|cn.query_row("SELECT count(*) FROM import_duplicate_review_history",[],|r|r.get::<_,i64>(0)))?),_=>return Err("mode".into())};
    Ok(())
}
