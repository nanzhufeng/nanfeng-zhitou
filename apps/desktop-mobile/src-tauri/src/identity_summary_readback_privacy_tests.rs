// Disposable identity and encrypted database; no platform keys or real records.
#[test]
fn native_summary_dividend_net_worth_history_privacy_public_chain() {
    use crate::ledger::Request as F;
    use nanfeng_storage::financial_summary as s;
    use nanfeng_core::research::bytes_hash;
    eprintln!("G16_SUMMARY_STAGE=runtime");let (_temp,mut r,p)=runtime();r.mode="offline".into();let now=clock();
    // Existing synthetic securities and canonical ledger setup, followed by public operations.
    let l=r.finance.as_mut().unwrap();
    let opening=l.preview_mapped(Input::Account{label:"synthetic summary dividend".into(),opening:"20000".parse().unwrap(),opening_ms:10,evidence:"synthetic opening".into()},100,Some("USD".into()),None).unwrap();
    let account=l.confirm(&opening.token,101).unwrap().result.account.id;
    let sec=l.securities().unwrap().into_iter().find(|s|s.symbol=="SYN").unwrap();
    let buy=l.preview_mapped(Input::Trade{account:account.clone(),side:nanfeng_core::trade_executions::TradeSide::Buy,quantity:"100".parse().unwrap(),price:"100".parse().unwrap(),fee:"10".parse().unwrap(),tax:"0".parse().unwrap(),trade_ms:110,settlement_ms:110,evidence:"synthetic trade".into()},111,None,Some(sec.listing.clone())).unwrap();l.confirm(&buy.token,112).unwrap();
    eprintln!("G16_SUMMARY_STAGE=source_prepare");send_finance(&mut r,&p,F::CorporateSourcePrepare{input:Box::new(nanfeng_core::corporate_action_sources::Input{listing:sec.listing,source:"synthetic dividend original".into(),source_namespace:"g16-summary-dividend".into(),version:"1".into(),from_ms:104,to_ms:now,coverage:nanfeng_core::corporate_action_sources::Coverage::Complete,raw:br#"{"events":[{"event_key":"cash-dividend-one","kind":"cash_dividend","state":"pending","terms":{"ratio_numerator":null,"ratio_denominator":null,"cash_per_unit":"1","cash_in_lieu_per_fractional_successor_unit":null,"successor_instrument":null,"successors":[]},"effective_ms":130,"order":1,"date_basis":"ex_entitlement","payment_ms":140,"cash_currency":"USD"}]}"#.to_vec(),reason:"synthetic human archive".into()})}).unwrap();
    let token=r.corporate_source_pending.as_ref().unwrap().token.clone();
    eprintln!("G16_SUMMARY_STAGE=source_finish");send_finance(&mut r,&p,F::CorporateSourceFinish{token,publish:true,confirmed:true}).unwrap();
    eprintln!("G16_SUMMARY_STAGE=application_prepare");let archive=r.finance_result.as_ref().unwrap().corporate_source_frozen.clone().unwrap();
    send_finance(&mut r,&p,F::CorporateApplicationPrepare{draft:nanfeng_storage::corporate_application_workflow::Draft{spin_off:None,source_id:archive.body.context.id,event_key:"cash-dividend-one".into(),account:account.clone(),flat_at_ms:104,history_through_ms:now,history_evidence:"synthetic complete history".into(),withholding_tax:Some("0".parse().unwrap()),reason:"explicit human review".into()}}).unwrap();
    let token=r.finance_result.as_ref().unwrap().corporate_application_preview.as_ref().unwrap().token.clone();
    eprintln!("G16_SUMMARY_STAGE=application_finish");send_finance(&mut r,&p,F::CorporateApplicationFinish{token,confirmed:true}).unwrap();
    let application_id=r.finance_result.as_ref().unwrap().corporate_application_saved.as_ref().unwrap().record.id.clone();
    let l=r.finance.as_mut().unwrap();let cash=l.preview(Input::Cash{account:account.clone(),amount:"100".parse().unwrap(),effective_ms:140,order:1,evidence:"synthetic received dividend cash".into()},253).unwrap();let cash_root=l.confirm(&cash.token,254).unwrap().result.cash_events.last().unwrap().root.clone();
    eprintln!("G16_SUMMARY_STAGE=dividend_view");send_finance(&mut r,&p,F::DividendReceiptView{account:account.clone(),business_ms:now}).unwrap();
    let view=r.finance_result.as_ref().unwrap().dividend_receipt_view.as_ref().unwrap();assert_eq!(view.choices[0].cash[0].root,cash_root);
    send_finance(&mut r,&p,F::DividendReceiptPrepare{draft:nanfeng_storage::dividend_cash_receipts::Draft{account:account.clone(),business_ms:now,application_id,cash_root,evidence:"explicit dividend cash association".into()}}).unwrap();
    let receipt_token=r.finance_result.as_ref().unwrap().dividend_receipt_preview.as_ref().unwrap().token.clone();
    send_finance(&mut r,&p,F::DividendReceiptFinish{token:receipt_token.clone(),confirmed:true}).unwrap();
    let saved_receipt=serde_json::to_value(r.finance_result.as_ref().unwrap().dividend_receipt_saved.as_ref().unwrap()).unwrap();
    let query=s::Query{currency:"USD".into(),at_ms:now,known_ms:0,market_offset:0,market_max_age:86400000,fx_max_age:86400000,valuation_policy:s::ValuationPolicy::TradeDateV2,fund_scope:None};
    eprintln!("G16_SUMMARY_STAGE=summary_read");send_finance(&mut r,&p,F::SummaryRead{query}).unwrap();
    let normal_read=serde_json::to_value(r.finance_result.as_ref().unwrap()).unwrap();
    let report=r.finance_result.as_ref().unwrap().summary.as_ref().unwrap().as_ref().clone();let net=r.finance_result.as_ref().unwrap().summary_net_worth_preview.clone().unwrap();
    // Missing market quotes stay unknown; the frozen report must preserve this fact.
    assert!(report.total.is_none());assert!(net.report.net_assets.is_none());
    send_finance(&mut r,&p,F::SummaryFreeze{query:report.query.clone(),expected:report.fingerprint.clone(),expected_net_worth:Some(net.fingerprint.clone()),confirmed:true}).unwrap();
    let frozen=r.finance_result.as_ref().unwrap().summary_frozen.clone().unwrap();assert!(frozen.net_worth.is_some());
    send_finance(&mut r,&p,F::SummaryHistory).unwrap();let normal=serde_json::to_value(r.finance_result.as_ref().unwrap()).unwrap();
    assert_eq!(normal["summary_history"][0],serde_json::to_value(&frozen).unwrap());
    r.lock();assert!(send_finance(&mut r,&p,F::SummaryHistory).is_err());r.act(Request::Offline{key:p.key()}).unwrap();
    send_finance(&mut r,&p,F::SummaryHistory).unwrap();assert_eq!(serde_json::to_value(r.finance_result.as_ref().unwrap()).unwrap()["summary_history"],normal["summary_history"]);
    send_finance(&mut r,&p,F::DividendReceiptRead{token:receipt_token.clone()}).unwrap();assert_eq!(serde_json::to_value(r.finance_result.as_ref().unwrap().dividend_receipt_saved.as_ref().unwrap()).unwrap(),saved_receipt);
    let grant=r.cache.offline(&p.key()).unwrap();let root=r.finance_root.join(p.key());drop(r.finance.take());
    let mut vault=nanfeng_storage::managed::ManagedVault::open(&root,r.keys.clone()).unwrap();
    let snapshot=|vault:&mut nanfeng_storage::managed::ManagedVault<Keys>|vault.database().read(|cn|{
        let names=cn.prepare("SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%' ORDER BY name")?.query_map([],|row|row.get::<_,String>(0))?.collect::<Result<Vec<_>,_>>()?;
        let mut result=std::collections::BTreeMap::new();
        for name in names{let mut statement=cn.prepare(&format!("SELECT * FROM \"{}\"",name.replace('"',"\"\"")))?;let columns=statement.column_count();let rows=statement.query_map([],|row|(0..columns).map(|i|row.get_ref(i).map(|v|format!("{v:?}"))).collect::<Result<Vec<_>,_>>())?.collect::<Result<Vec<_>,_>>()?;result.insert(name,rows);}Ok(result)
    }).unwrap();
    let original_tables=snapshot(&mut vault);
    let original=vault.database().read(|cn|cn.query_row("SELECT body,sha256 FROM financial_summary_snapshots WHERE id=?1",[&frozen.id],|row|Ok((row.get::<_,Vec<u8>>(0)?,row.get::<_,String>(1)?)))).unwrap();assert_eq!(original.0,serde_json::to_vec(&frozen).unwrap());
    let bad_id="d".repeat(32);let private="synthetic-private-summary-C:/private/token-account";
    let mut damaged:serde_json::Value=serde_json::from_slice(&original.0).unwrap();damaged["id"]=bad_id.clone().into();damaged["created_ms"]=private.into();let body=serde_json::to_vec(&damaged).unwrap();let hash=bytes_hash(&body);
    vault.database().write(|tx|{tx.execute("INSERT INTO financial_summary_snapshots(id,owner,body,sha256) VALUES(?1,?2,?3,?4)",(&bad_id,&p.user_id,&body,&hash))?;Ok(())}).unwrap();drop(vault);
    r.finance=Some(Box::new(nanfeng_storage::ledger_workflow::Ledger::open_identity(&r.finance_root,r.keys.clone(),&grant).unwrap()));
    let requests=vec![serde_json::json!({"action":"summary_history"})];let mut errors=vec![];for request in &requests{errors.push(send_finance(&mut r,&p,serde_json::from_value(request.clone()).unwrap()).unwrap_err());}
    drop(r.finance.take());let mut vault=nanfeng_storage::managed::ManagedVault::open(&root,r.keys.clone()).unwrap();
    let all=vault.database().read(|cn|cn.prepare("SELECT id,body,sha256 FROM financial_summary_snapshots ORDER BY rowid")?.query_map([],|row|Ok((row.get::<_,String>(0)?,row.get::<_,Vec<u8>>(1)?,row.get::<_,String>(2)?)))?.collect::<Result<Vec<_>,_>>()).unwrap();assert_eq!(all,vec![(frozen.id.clone(),original.0,original.1),(bad_id,body,hash)]);
    let mut after=snapshot(&mut vault);let summaries=after.get_mut("financial_summary_snapshots").unwrap();assert_eq!(summaries.len(),2);summaries.pop();assert_eq!(after,original_tables,"every original SQLite value must be retained");
    for error in &errors{assert!(!error.contains(private),"public history leaked private value: {error}");assert!(error.contains("第1行，第"));}
    println!("G16_SUMMARY_FEEDBACK={}",serde_json::json!({"normal":normal,"normalRead":normal_read,"normalReceipt":saved_receipt,"receiptToken":receipt_token,"requests":requests,"errors":errors,"originalAndBadSnapshotBytesPreserved":true,"allOriginalTableValuesPreserved":true}));
}
