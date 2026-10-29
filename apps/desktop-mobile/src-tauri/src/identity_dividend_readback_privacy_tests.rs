// Complete synthetic owner chain; only append damaged history in the disposable vault.
#[test]
fn native_dividend_history_receipt_privacy() { dividend_history_privacy(false); }
#[test]
fn native_dividend_history_request_privacy() { dividend_history_privacy(true); }

fn dividend_history_privacy(request_case: bool) {
    use crate::ledger::Request as F;
    use nanfeng_core::research::bytes_hash;
    let (_temp,mut r,p)=runtime();r.mode="offline".into();let now=clock();
    let l=r.finance.as_mut().unwrap();
    let opening=l.preview_mapped(Input::Account{label:"synthetic dividend privacy".into(),opening:"20000".parse().unwrap(),opening_ms:10,evidence:"synthetic opening".into()},100,Some("USD".into()),None).unwrap();
    let account=l.confirm(&opening.token,101).unwrap().result.account.id;
    let sec=l.securities().unwrap().into_iter().find(|s|s.symbol=="SYN").unwrap();
    let buy=l.preview_mapped(Input::Trade{account:account.clone(),side:nanfeng_core::trade_executions::TradeSide::Buy,quantity:"100".parse().unwrap(),price:"100".parse().unwrap(),fee:"10".parse().unwrap(),tax:"0".parse().unwrap(),trade_ms:110,settlement_ms:110,evidence:"synthetic trade".into()},111,None,Some(sec.listing.clone())).unwrap();l.confirm(&buy.token,112).unwrap();
    send_finance(&mut r,&p,F::CorporateSourcePrepare{input:Box::new(nanfeng_core::corporate_action_sources::Input{listing:sec.listing,source:"synthetic dividend original".into(),source_namespace:"g16-dividend-privacy".into(),version:"1".into(),from_ms:104,to_ms:now,coverage:nanfeng_core::corporate_action_sources::Coverage::Complete,raw:br#"{"events":[{"event_key":"cash-dividend-one","kind":"cash_dividend","state":"pending","terms":{"ratio_numerator":null,"ratio_denominator":null,"cash_per_unit":"1","cash_in_lieu_per_fractional_successor_unit":null,"successor_instrument":null,"successors":[]},"effective_ms":130,"order":1,"date_basis":"ex_entitlement","payment_ms":140,"cash_currency":"USD"}]}"#.to_vec(),reason:"synthetic human archive".into()})}).unwrap();
    let token=r.corporate_source_pending.as_ref().unwrap().token.clone();
    send_finance(&mut r,&p,F::CorporateSourceFinish{token,publish:true,confirmed:true}).unwrap();
    let archive=r.finance_result.as_ref().unwrap().corporate_source_frozen.clone().unwrap();
    send_finance(&mut r,&p,F::CorporateApplicationPrepare{draft:nanfeng_storage::corporate_application_workflow::Draft{spin_off:None,source_id:archive.body.context.id,event_key:"cash-dividend-one".into(),account:account.clone(),flat_at_ms:104,history_through_ms:now,history_evidence:"synthetic complete history".into(),withholding_tax:Some("0".parse().unwrap()),reason:"explicit human review".into()}}).unwrap();
    let token=r.finance_result.as_ref().unwrap().corporate_application_preview.as_ref().unwrap().token.clone();
    send_finance(&mut r,&p,F::CorporateApplicationFinish{token,confirmed:true}).unwrap();
    let application=r.finance_result.as_ref().unwrap().corporate_application_saved.as_ref().unwrap().record.id.clone();
    let l=r.finance.as_mut().unwrap();let cash=l.preview(Input::Cash{account:account.clone(),amount:"100".parse().unwrap(),effective_ms:140,order:1,evidence:"synthetic received dividend cash".into()},253).unwrap();let cash_root=l.confirm(&cash.token,254).unwrap().result.cash_events.last().unwrap().root.clone();
    send_finance(&mut r,&p,F::Accounts).unwrap();let normal_accounts=serde_json::to_value(r.finance_result.as_ref().unwrap()).unwrap();
    send_finance(&mut r,&p,F::DividendReceiptView{account:account.clone(),business_ms:now}).unwrap();
    let normal_view=serde_json::to_value(r.finance_result.as_ref().unwrap()).unwrap();assert_eq!(normal_view["dividend_receipt_view"]["choices"][0]["cash"][0]["root"],cash_root);
    let draft=nanfeng_storage::dividend_cash_receipts::Draft{account:account.clone(),business_ms:now,application_id:application.clone(),cash_root,evidence:"explicit dividend cash association".into()};
    send_finance(&mut r,&p,F::DividendReceiptPrepare{draft:draft.clone()}).unwrap();
    let normal_preview=serde_json::to_value(r.finance_result.as_ref().unwrap()).unwrap();
    let token=r.finance_result.as_ref().unwrap().dividend_receipt_preview.as_ref().unwrap().token.clone();
    send_finance(&mut r,&p,F::DividendReceiptFinish{token:token.clone(),confirmed:true}).unwrap();
    let normal_saved=serde_json::to_value(r.finance_result.as_ref().unwrap()).unwrap();
    r.lock();assert!(send_finance(&mut r,&p,F::DividendReceiptRead{token:token.clone()}).is_err());r.act(Request::Offline{key:p.key()}).unwrap();
    send_finance(&mut r,&p,F::DividendReceiptRead{token:token.clone()}).unwrap();assert_eq!(serde_json::to_value(r.finance_result.as_ref().unwrap()).unwrap()["dividend_receipt_saved"],normal_saved["dividend_receipt_saved"]);
    send_finance(&mut r,&p,F::DividendReceiptView{account:account.clone(),business_ms:now}).unwrap();let normal_booked=serde_json::to_value(r.finance_result.as_ref().unwrap()).unwrap();assert_eq!(normal_booked["dividend_receipt_view"]["choices"][0]["entitlement"]["cash_booked"],true);
    let grant=r.cache.offline(&p.key()).unwrap();let root=r.finance_root.join(p.key());drop(r.finance.take());
    let mut vault=nanfeng_storage::managed::ManagedVault::open(&root,r.keys.clone()).unwrap();
    let snapshot=|vault:&mut nanfeng_storage::managed::ManagedVault<Keys>|vault.database().read(|cn|{
        let names=cn.prepare("SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%' ORDER BY name")?.query_map([],|row|row.get::<_,String>(0))?.collect::<Result<Vec<_>,_>>()?;
        let mut result=std::collections::BTreeMap::new();
        for name in names{let mut statement=cn.prepare(&format!("SELECT * FROM \"{}\" ORDER BY rowid",name.replace('"',"\"\"")))?;let columns=statement.column_count();let rows=statement.query_map([],|row|(0..columns).map(|i|row.get_ref(i).map(|v|format!("{v:?}"))).collect::<Result<Vec<_>,_>>())?.collect::<Result<Vec<_>,_>>()?;result.insert(name,rows);}Ok(result)
    }).unwrap();
    let before=snapshot(&mut vault);let private="synthetic-private-dividend-C:/private/token-account";
    let (table,body_column,hash_column,bad_body,bad_hash)=if request_case {
        let original=vault.database().read(|cn|cn.query_row("SELECT body_json FROM corporate_action_applications WHERE id=?1",[&application],|row|row.get::<_,Vec<u8>>(0))).unwrap();
        let mut value:serde_json::Value=serde_json::from_slice(&original).unwrap();value["request"]["business_ms"]=private.into();let body=serde_json::to_vec(&value).unwrap();let hash=bytes_hash(&body);let id="0".repeat(32);
        vault.database().write(|tx|{tx.execute("INSERT INTO corporate_action_applications SELECT ?1,owner,account,catalog,instrument,recorded_ms,NULL,NULL,?2,?3 FROM corporate_action_applications WHERE id=?4",(&id,&body,&hash,&application))?;Ok(())}).unwrap();
        ("corporate_action_applications","body_json","body_sha256",body,hash)
    } else {
        let original=vault.database().read(|cn|cn.query_row("SELECT payload FROM cash_source_bindings WHERE source='corporate-dividend-income-v1' AND natural_key=?1",[&application],|row|row.get::<_,Vec<u8>>(0))).unwrap();
        let mut binding:nanfeng_storage::events::CashSourceBinding=serde_json::from_slice(&original).unwrap();
        let mut receipt:serde_json::Value=serde_json::from_slice(&binding.evidence.raw).unwrap();receipt["recorded_ms"]=private.into();binding.evidence.raw=serde_json::to_vec(&receipt).unwrap();binding.natural_key="0".repeat(32);binding.evidence.natural_key=binding.natural_key.clone();
        let body=serde_json::to_vec(&binding).unwrap();let hash=bytes_hash(&body);
        vault.database().write(|tx|{tx.execute("INSERT INTO cash_source_bindings SELECT owner,account,source,?1,event_id,?2,?3 FROM cash_source_bindings WHERE source='corporate-dividend-income-v1' AND natural_key=?4",(&binding.natural_key,&body,&hash,&application))?;Ok(())}).unwrap();
        ("cash_source_bindings","payload","sha256",body,hash)
    };
    drop(vault);r.finance=Some(Box::new(nanfeng_storage::ledger_workflow::Ledger::open_identity(&r.finance_root,r.keys.clone(),&grant).unwrap()));
    let requests=if request_case{vec![serde_json::json!({"action":"dividend_receipt_view","account":account,"business_ms":now}),serde_json::json!({"action":"dividend_receipt_prepare","draft":draft})]}else{vec![serde_json::json!({"action":"dividend_receipt_read","token":token}),serde_json::json!({"action":"dividend_receipt_view","account":account,"business_ms":now}),serde_json::json!({"action":"dividend_receipt_finish","token":token,"confirmed":true})]};
    let mut errors=vec![];for request in &requests{errors.push(send_finance(&mut r,&p,serde_json::from_value(request.clone()).unwrap()).unwrap_err());}
    drop(r.finance.take());let mut vault=nanfeng_storage::managed::ManagedVault::open(&root,r.keys.clone()).unwrap();
    let last=vault.database().read(|cn|cn.query_row(&format!("SELECT {body_column},{hash_column} FROM {table} ORDER BY rowid DESC LIMIT 1"),[],|row|Ok((row.get::<_,Vec<u8>>(0)?,row.get::<_,String>(1)?)))).unwrap();assert_eq!(last,(bad_body,bad_hash));
    let mut after=snapshot(&mut vault);let rows=after.get_mut(table).unwrap();assert_eq!(rows.len(),before[table].len()+1);rows.pop();assert_eq!(after,before,"every original SQLite value retained before privacy assertion");
    eprintln!("G16_DIVIDEND_ERRORS request_case={request_case} errors={errors:?}");
    for (index,error) in errors.iter().enumerate(){assert!(!error.contains(private),"public dividend history leaked private value: {error}");if request_case{assert!(!error.contains("第0行"));}else if index==0{assert!(error.contains("第1行，第"));}}
    println!("G16_DIVIDEND_FEEDBACK={}",serde_json::json!({"requestCase":request_case,"normalAccounts":normal_accounts,"normalView":normal_view,"normalPreview":normal_preview,"normalSaved":normal_saved,"normalBooked":normal_booked,"requests":requests,"errors":errors,"allOriginalTableValuesPreserved":true,"newBadBytesAndHashPreserved":true}));
}
