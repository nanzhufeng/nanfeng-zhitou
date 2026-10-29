#[test]
fn native_research_published_history_privacy() {
    use crate::ledger::Request as F;
    let (_temp, mut r, p) = runtime();
    r.mode = "offline".into();
    send_finance(&mut r, &p, F::Open { create: true }).unwrap();
    let (selection, original) = seed_published_thesis(&mut r, &p);
    let mut inventory_selection = selection.clone();
    inventory_selection.thesis_id = "0".repeat(32);
    send_finance(&mut r, &p, F::ResearchView { selection: inventory_selection.clone() }).unwrap();
    let inventory_response = serde_json::to_value(r.finance_result.as_ref().unwrap()).unwrap();
    send_finance(&mut r, &p, F::ResearchView { selection: selection.clone() }).unwrap();
    let normal_response = serde_json::to_value(r.finance_result.as_ref().unwrap()).unwrap();
    let view = r.finance_result.as_ref().unwrap().research_view.as_ref().unwrap();
    assert_eq!(view.report.publications.len(), 1);
    assert!(view.facts.iter().any(|f| matches!(f,nanfeng_core::research::ResearchFact::Original(v) if v==&original)));
    let private = "synthetic-private-research-C:/private/token-account";
    let body = serde_json::to_vec(&serde_json::json!({"kind":private})).unwrap();
    let hash = nanfeng_core::research::bytes_hash(&body);
    let id = "dddddddddddddddddddddddddddddddd";
    drop(r.finance.take());
    let root = r.finance_root.join(p.key());
    let mut vault = nanfeng_storage::managed::ManagedVault::open(&root,r.keys.clone()).unwrap();
    let read_rows = |vault: &mut nanfeng_storage::managed::ManagedVault<Keys>| {
        vault.database().read(|cn| {
            cn.prepare("SELECT id,fact_json,fact_sha256 FROM research_facts ORDER BY seq")?
                .query_map([],|row|Ok((row.get::<_,String>(0)?,row.get::<_,Vec<u8>>(1)?,row.get::<_,String>(2)?)))?
                .collect::<Result<Vec<_>,_>>()
        }).unwrap()
    };
    let before = read_rows(&mut vault);
    assert_eq!(before.len(),4);
    vault.database().write(|tx| {
        tx.execute("INSERT INTO research_facts(id,kind,owner,catalog,entity,recorded_ms,dedup_key,fact_json,fact_sha256) VALUES(?1,'original',?2,?3,?4,5,'synthetic-bad-history',?5,?6)",(id,&p.user_id,&selection.catalog,&selection.entity,&body,&hash))?;
        Ok(())
    }).unwrap();
    drop(vault);
    let grant = r.cache.offline(&p.key()).unwrap();
    r.finance = Some(Box::new(nanfeng_storage::ledger_workflow::Ledger::open_identity(&r.finance_root,r.keys.clone(),&grant).unwrap()));
    let request = F::ResearchView { selection: selection.clone() };
    let error = send_finance(&mut r,&p,request).expect_err("damaged published research history must be rejected");
    assert!(!error.contains(private),"normal research read echoed private input: {error}");
    assert!(error.contains("行") && error.contains("列"),"location missing: {error}");
    drop(r.finance.take());
    let mut vault = nanfeng_storage::managed::ManagedVault::open(&root,r.keys.clone()).unwrap();
    let mut after = read_rows(&mut vault);
    assert_eq!(after.pop().unwrap(),(id.into(),body,hash));
    assert_eq!(after,before,"original, evidence, candidate and publication bytes must remain unchanged");
    if std::env::var("NF_G16_RESEARCH_WIRE").as_deref()==Ok("1") {
        println!("G16_RESEARCH_FEEDBACK={}",serde_json::json!({"error":error,"selection":selection,"inventorySelection":inventory_selection,"inventoryResponse":inventory_response,"normalResponse":normal_response,"originalBytesPreserved":true,"publishedHistoryBytesPreserved":true}));
    }
}
