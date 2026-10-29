#[test]
fn native_journal_decision_history_privacy() {
    journal_readback_privacy("decision");
}

#[test]
fn native_journal_review_history_privacy() {
    journal_readback_privacy("review");
}

fn journal_readback_privacy(kind: &str) {
    use crate::ledger::Request as F;
    use nanfeng_core::research::*;
    use nanfeng_storage::research::decisions::{self as d, links as e};
    let (_temp, mut r, p) = runtime();
    r.mode = "offline".into();
    send_finance(&mut r, &p, F::Open { create: true }).unwrap();
    let now = clock();
    let l = r.finance.as_mut().unwrap();
    let a = l.preview(Input::Account { label: "G16 journal synthetic account".into(), opening: "100".parse().unwrap(), opening_ms: 1, evidence: "synthetic independent USD100".into() }, 100).unwrap();
    let account = l.confirm(&a.token, 101).unwrap().result.account.id;
    let t = l.preview(Input::Trade { account: account.clone(), side: nanfeng_core::trade_executions::TradeSide::Buy, quantity: "2".parse().unwrap(), price: "10".parse().unwrap(), fee: "1".parse().unwrap(), tax: "0".parse().unwrap(), trade_ms: 110, settlement_ms: 110, evidence: "synthetic retrospective buy".into() }, 120).unwrap();
    let trade = l.confirm(&t.token, 121).unwrap().result.trades[0].clone();
    let offset = freeze_current_market_quote(l, &trade.listing, now);
    let (selection, _) = seed_published_thesis(&mut r, &p);
    send_finance(&mut r, &p, F::ResearchView { selection: selection.clone() }).unwrap();
    let publication = r.finance_result.as_ref().unwrap().research_view.as_ref().unwrap().report.publications[0].id.clone();
    let body = serde_json::from_value(serde_json::json!({"currency":"USD","listing":trade.listing,"listing_revision":trade.listing_revision,"title":"G16 original research decision","stage":"decision","action":"buy","planned_price":"10","planned_quantity":"2","planned_amount":"20","target_weight":null,"missing_values":"No target weight declared","reason":"Retain original evidence","assumptions":"growth","risks":"cost","invalidation":"decline","alternatives":"wait","opportunity_cost":"cash","validation_ms":(now/86400000+1)*86400000,"validation_metric":"next report","confidence":60,"revision_reason":"human first record"})).unwrap();
    send_finance(&mut r, &p, F::TypedDecisionPrepare { draft: Box::new(d::Draft { parent: None, opportunity_id: None, account: account.clone(), catalog: trade.catalog.clone(), instrument: trade.instrument.clone(), decision_ms: None, research_ids: vec![publication], valuation_ids: vec![], snapshot_policy: d::SnapshotPolicy { market_offset: offset, market_max_age: 86400000, fx_max_age: 86400000 }, body }) }).unwrap();
    let token = r.typed_decision_pending.as_ref().unwrap().token.clone();
    send_finance(&mut r, &p, F::TypedDecisionFinish { token, publish: true, confirmed: true }).unwrap();
    let decision = r.finance_result.as_ref().unwrap().typed_decision_frozen.as_ref().unwrap().clone();
    send_finance(&mut r, &p, F::ExecutionLinkPrepare { draft: Box::new(e::Draft { decision_id: decision.id.clone(), kind: e::Kind::Attach { trade_ids: vec![trade.id.clone()] }, retrospective: true, purchase_tranche: None, reason: "Explicit retrospective association".into() }) }).unwrap();
    let token = r.execution_link_pending.as_ref().unwrap().token.clone();
    send_finance(&mut r, &p, F::ExecutionLinkFinish { token, publish: true, confirmed: true }).unwrap();
    let (_, _, review_saved) = g12_prepare_and_save_review(&mut r, &p, &account, &decision.id, now, offset);
    let review = review_saved.investment_review_frozen.as_ref().unwrap();
    assert_eq!(serde_json::to_vec(&review.sources.decisions[0].decision).unwrap(), serde_json::to_vec(&decision).unwrap());
    r.lock();
    r.act(Request::Offline { key: p.key() }).unwrap();
    send_finance(&mut r, &p, F::Open { create: false }).unwrap();
    send_finance(&mut r, &p, F::TypedDecisionView).unwrap();
    let normal_decision_response = serde_json::to_value(r.finance_result.as_ref().unwrap()).unwrap();
    assert_eq!(r.finance_result.as_ref().unwrap().typed_decision_view.as_ref().unwrap().decisions.len(), 1);
    send_finance(&mut r, &p, F::InvestmentReviewView).unwrap();
    let normal_review_response = serde_json::to_value(r.finance_result.as_ref().unwrap()).unwrap();
    assert_eq!(r.finance_result.as_ref().unwrap().investment_review_view.as_ref().unwrap().history.len(), 1);
    send_finance(&mut r, &p, F::ResearchView { selection: selection.clone() }).unwrap();
    let normal_research_response = serde_json::to_value(r.finance_result.as_ref().unwrap()).unwrap();
    drop(r.finance.take());
    let root = r.finance_root.join(p.key());
    let mut vault = nanfeng_storage::managed::ManagedVault::open(&root, r.keys.clone()).unwrap();
    let read_rows = |vault: &mut nanfeng_storage::managed::ManagedVault<Keys>| {
        vault.database().read(|cn| {
            cn.prepare("SELECT 'research',id,fact_json,fact_sha256 FROM research_facts UNION ALL SELECT 'decision',id,body,sha256 FROM investment_decisions UNION ALL SELECT 'link',id,body,sha256 FROM investment_execution_links UNION ALL SELECT 'review',id,body,sha256 FROM investment_reviews ORDER BY 1,2")?
                .query_map([], |row| Ok((row.get::<_,String>(0)?,row.get::<_,String>(1)?,row.get::<_,Vec<u8>>(2)?,row.get::<_,String>(3)?)))?
                .collect::<Result<Vec<_>,_>>()
        }).unwrap()
    };
    let before = read_rows(&mut vault);
    assert_eq!(before.len(), 7);
    let id = "ddddddddddddddddddddddddddddddde";
    let private = "synthetic-private-journal-C:/private/token-account";
    let (table, mut bad) = if kind == "decision" { ("investment_decisions",serde_json::to_value(&decision).unwrap()) } else { ("investment_reviews",serde_json::to_value(review).unwrap()) };
    bad["id"] = id.into();
    bad["root"] = id.into();
    if kind == "decision" { bad["draft"]["body"]["stage"] = private.into(); }
    else { bad["draft"]["body"]["actions"][0]["state"] = private.into(); }
    let body = serde_json::to_vec(&bad).unwrap();
    let hash = bytes_hash(&body);
    vault.database().write(|tx| {
        let sql = format!("INSERT INTO {table}(id,owner,root,version,parent,body,sha256) VALUES(?1,?2,?1,1,NULL,?3,?4)");
        tx.execute(&sql, (id, &p.user_id, &body, &hash))?;
        Ok(())
    }).unwrap();
    drop(vault);
    let grant = r.cache.offline(&p.key()).unwrap();
    r.finance = Some(Box::new(nanfeng_storage::ledger_workflow::Ledger::open_identity(&r.finance_root, r.keys.clone(), &grant).unwrap()));
    let direct = if kind == "decision" { F::TypedDecisionView } else { F::InvestmentReviewView };
    let error = send_finance(&mut r, &p, direct).expect_err("damaged journal must be rejected");
    let research_error = send_finance(&mut r, &p, F::ResearchView { selection: selection.clone() }).expect_err("research audit must reject damaged journal");
    drop(r.finance.take());
    let mut vault = nanfeng_storage::managed::ManagedVault::open(&root, r.keys.clone()).unwrap();
    let mut after = read_rows(&mut vault);
    let pos = after.iter().position(|row| row.1==id).unwrap();
    assert_eq!(after.remove(pos), (kind.into(),id.into(),body,hash));
    assert_eq!(after,before,"published research, decision, execution link and review bytes must remain unchanged");
    if std::env::var("NF_G16_JOURNAL_WIRE").as_deref()==Ok("1") {
        println!("G16_JOURNAL_FEEDBACK={}",serde_json::json!({"kind":kind,"error":error,"researchError":research_error,"selection":selection,"normalDecisionResponse":normal_decision_response,"normalReviewResponse":normal_review_response,"normalResearchResponse":normal_research_response,"allOriginalBytesPreserved":true,"badHistoryBytesPreserved":true}));
    }
    for feedback in [&error,&research_error] {
        assert!(!feedback.contains(private),"public {kind} read echoed private input: {feedback}");
        assert!(feedback.contains("行") && feedback.contains("列"),"location missing: {feedback}");
    }
}
