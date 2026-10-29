use super::*;
use std::time::Instant;

fn measure<T>(rows: &mut Vec<(String,u128)>, name: &str, run: impl FnOnce()->T) -> T {
    let start=Instant::now();let value=run();rows.push((name.into(),start.elapsed().as_micros()));value
}

#[test]
fn actual_source_small_public_latency_segments_query_original_recovery_reopen() {
    latency_segments(3,"1294.25");
}

#[test]
fn actual_source_eight_public_latency_segments_query_original_recovery_reopen() {
    latency_segments(8,"1784.25");
}

#[test]
fn actual_source_public_reads_see_later_publication_without_changing_old_bytes() {
    let (mut f,d)=actual_fixture();
    let p=f.ledger.prepare_fund_settlement_source(d.clone(),200).unwrap();
    let first=f.ledger.confirm_fund_settlement_source(&p,true,200).unwrap();
    let frozen=serde_json::to_vec(&first).unwrap();
    let old_original=f.ledger.fund_settlement_source_original(&d.profile_id,&d.account,&first.id,201).unwrap();
    assert_eq!(f.ledger.fund_settlement_source_profiles(&d.account,None,201).unwrap().rows.len(),1);
    let later=actual_profile_page_source(&mut f,1);
    // Reading before the source review must not make the later publication invisible.
    assert_eq!(f.ledger.fund_settlement_source_profiles(&d.account,None,601).unwrap().rows.len(),1);
    let p=f.ledger.prepare_fund_settlement_source(later.clone(),601).unwrap();
    let second=f.ledger.confirm_fund_settlement_source(&p,true,601).unwrap();
    let profiles=f.ledger.fund_settlement_source_profiles(&d.account,None,602).unwrap();
    assert_eq!(profiles.rows.len(),2);
    assert!(profiles.rows.iter().all(|r|r.review_count==1));
    assert_eq!(f.ledger.fund_settlement_source_profiles(&d.account,None,200).unwrap().rows.len(),1);
    let old=f.ledger.fund_settlement_source_by_id(&d.profile_id,&d.account,&first.id,602).unwrap();
    assert_eq!(serde_json::to_vec(&old.item.unwrap().receipt).unwrap(),frozen);
    assert_eq!(serde_json::to_vec(&f.ledger.fund_settlement_source_original(&d.profile_id,&d.account,&first.id,602).unwrap()).unwrap(),serde_json::to_vec(&old_original).unwrap());
    let page=f.ledger.fund_settlement_source_page(&later.profile_id,&later.account,None,602).unwrap();
    assert_eq!(page.rows.len(),1);assert_eq!(page.rows[0].receipt,second);
    assert_eq!(f.ledger.read(&f.cash,602).unwrap().view.cash.to_string(),"1196.25");
}

fn latency_segments(configurations:usize,expected_cash:&str) {
    let mut timings=vec![];
    let (mut f,first_draft)=measure(&mut timings,"base_fixture",actual_fixture);
    let mut expected=vec![];
    let p=measure(&mut timings,"first_prepare",||f.ledger.prepare_fund_settlement_source(first_draft.clone(),200).unwrap());
    let first=measure(&mut timings,"first_confirm",||f.ledger.confirm_fund_settlement_source(&p,true,200).unwrap());
    expected.push((first_draft.clone(),first));
    for n in 1..configurations {
        let d=measure(&mut timings,&format!("configuration_{n}_fixture"),||actual_profile_page_source(&mut f,n));
        let at=500+n as i64*100;
        let p=measure(&mut timings,&format!("configuration_{n}_prepare"),||f.ledger.prepare_fund_settlement_source(d.clone(),at).unwrap());
        let receipt=measure(&mut timings,&format!("configuration_{n}_confirm"),||f.ledger.confirm_fund_settlement_source(&p,true,at).unwrap());
        expected.push((d,receipt));
    }
    let now=2000;
    let cash=serde_json::to_vec(&f.ledger.read(&f.cash,now).unwrap().cash_events).unwrap();
    assert_eq!(f.ledger.read(&f.cash,now).unwrap().view.cash.to_string(),expected_cash);
    let profiles=measure(&mut timings,"profiles",||f.ledger.fund_settlement_source_profiles(&first_draft.account,None,now).unwrap());
    assert_eq!(profiles.rows.len(),configurations);assert!(profiles.next_before.is_none());
    assert!(profiles.rows.iter().all(|row|row.review_count==1));
    assert_eq!(profiles.rows.iter().map(|row|row.profile_id.clone()).collect::<std::collections::BTreeSet<_>>(),expected.iter().map(|(d,_)|d.profile_id.clone()).collect());
    let past=measure(&mut timings,"profiles_past",||f.ledger.fund_settlement_source_profiles(&first_draft.account,None,600).unwrap());
    assert_eq!(past.rows.len(),2);
    let (d,receipt)=&expected[2];
    let page=measure(&mut timings,"page",||f.ledger.fund_settlement_source_page(&d.profile_id,&d.account,None,now).unwrap());
    assert_eq!(page.rows.len(),1);assert_eq!(page.rows[0].receipt,*receipt);
    let item=measure(&mut timings,"by_id",||f.ledger.fund_settlement_source_by_id(&d.profile_id,&d.account,&receipt.id,now).unwrap());
    assert!(item.complete);assert_eq!(item.item.unwrap().receipt,*receipt);
    let original=measure(&mut timings,"original",||f.ledger.fund_settlement_source_original(&d.profile_id,&d.account,&receipt.id,now).unwrap());
    assert_eq!(original.document_sha256,d.original_sha256);
    assert_eq!(original.document,b"Synthetic independent original 2: cash CNY 97.75 at 640");
    let backup=measure(&mut timings,"backup",||f.ledger.backup_finance(&f._root.path().join("small-latency-backup")).unwrap());
    let code=f.ledger.reveal_recovery(&backup.id).unwrap();let target=f._root.path().join("small-latency-recovered");
    let package=std::fs::read(backup.package_path).unwrap();
    let (pending,preview)=measure(&mut timings,"recovery_prepare",||nanfeng_storage::financial_recovery::prepare(&target,&f.grant,&package,&code,2100).unwrap());
    let (mut copy,workspace)=measure(&mut timings,"recovery_confirm",||pending.confirm(&preview.token,&f.grant,f.keys.clone(),2101).unwrap());
    let recovered=measure(&mut timings,"recovered_profiles",||copy.fund_settlement_source_profiles(&d.account,None,2102).unwrap());
    assert_eq!(serde_json::to_vec(&recovered).unwrap(),serde_json::to_vec(&profiles).unwrap());
    let recovered_original=measure(&mut timings,"recovered_original",||copy.fund_settlement_source_original(&d.profile_id,&d.account,&receipt.id,2102).unwrap());
    assert_eq!(serde_json::to_vec(&recovered_original).unwrap(),serde_json::to_vec(&original).unwrap());
    assert!(copy.prepare_fund_settlement_source(d.clone(),2102).is_err());
    drop(copy);
    let mut copy=measure(&mut timings,"readonly_reopen",||nanfeng_storage::financial_recovery::open(&target,&workspace.id,&f.grant,f.keys.clone(),2103).unwrap());
    let reopened=measure(&mut timings,"reopened_by_id",||copy.fund_settlement_source_by_id(&d.profile_id,&d.account,&receipt.id,2103).unwrap());
    assert_eq!(serde_json::to_vec(&reopened.item.unwrap().receipt).unwrap(),serde_json::to_vec(receipt).unwrap());
    assert_eq!(copy.read(&f.cash,2103).unwrap().view.cash.to_string(),expected_cash);
    assert_eq!(serde_json::to_vec(&f.ledger.read(&f.cash,2103).unwrap().cash_events).unwrap(),cash);
    println!("G09_LATENCY_CONFIGURATIONS={configurations}");
    println!("G09_SMALL_LATENCY_MICROSECONDS={}",serde_json::to_string(&timings).unwrap());
}
