//! Original Runtime/Ledger source comparison, not a provider or device test.
use super::*;
pub(super) fn position_db<T>(f:&mut Fixture,read:impl FnOnce(&mut nanfeng_storage::vault::EncryptedDatabase)->T)->T{
 let location=f.send(F::Accounts).location;f.send(F::Close);
 let mut vault=nanfeng_storage::managed::ManagedVault::open(std::path::Path::new(&location),f.keys.clone()).unwrap();
 let result=read(vault.database());drop(vault);f.reopen();result
}
fn read_position_rows(db:&nanfeng_storage::vault::EncryptedDatabase)->Vec<(String,String,String,String,String,String)>{db.read(|cn|cn.prepare("SELECT owner,id,raw_id,input_sha,receipt,sha FROM broker_position_comparison ORDER BY owner,id")?.query_map([],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?)))?.collect()).unwrap()}
fn position_rows(f:&mut Fixture)->Vec<(String,String,String,String,String,String)>{position_db(f,|db|read_position_rows(db))}
fn forged_relation_rejected(f:&mut Fixture,other:&str){
 let original=position_rows(f);let row=original.iter().find(|r|r.1=="8".repeat(32)).unwrap();
 let mut receipt:serde_json::Value=serde_json::from_str(&row.4).unwrap();
 receipt["mapping"]["account"]=json!(other);receipt["mapping"]["account_relation"]["ledger_account"]=json!(other);
 receipt["local"]["account"]=json!(other);receipt["cost_proof"]["confirmed_account"]=json!(other);
 let typed:nanfeng_storage::broker_position_comparison::Receipt=serde_json::from_value(receipt).unwrap();
 let body=serde_json::to_string(&typed).unwrap();let sha=nanfeng_core::research::bytes_hash(body.as_bytes());
 let input=nanfeng_core::research::bytes_hash(&serde_json::to_vec(&(&typed.raw_id,&typed.record.stable_id,&typed.mapping)).unwrap());
 position_db(f,|db|db.write(|tx|{tx.execute("UPDATE broker_position_comparison SET receipt=?1,sha=?2,input_sha=?3 WHERE id=?4",[body,sha,input,typed.id])?;Ok(())}).unwrap());
 let denied=f.runtime.dispatch(Request::Finance{key:profile().key(),access_id:f.access.clone(),operation:Box::new(F::Backup)},&mut f.service).unwrap();
 assert_eq!(denied.error.as_deref(),Some("BROKER_POSITION_RECEIPT_ACCOUNT_RELATION_MISMATCH"),"self-consistent rehashed B must not replace original confirmed A");
 f.reopen();
 let loaded=f.runtime.dispatch(Request::Finance{key:profile().key(),access_id:f.access.clone(),operation:Box::new(serde_json::from_value(json!({"action":"broker_position_receipt","source":f.source,"raw_id":typed.raw_id,"command_id":"8".repeat(32)})).unwrap())},&mut f.service).unwrap();
 assert_eq!(loaded.error.as_deref(),Some("BROKER_POSITION_RECEIPT_ACCOUNT_RELATION_MISMATCH"));f.reopen();
 // Seal the self-consistent corrupted database using the original authenticated
 // transport (not an invalid checksum), then submit to the original domain gate.
 let location=f.send(F::Accounts).location;f.send(F::Close);
 let schema=nanfeng_storage::ledger_workflow::financial_migrations();
 let policy=nanfeng_storage::recovery::BackupPolicy{data_version:1,algorithm_version:1,catalog:&schema};
 let package=f._root.path().join("authenticated-forged-account.nfz");
 let mut vault=nanfeng_storage::managed::ManagedVault::open(std::path::Path::new(&location),f.keys.clone()).unwrap();
 let (_,material)=vault.create_recovery_backup(&package,&policy).unwrap();drop(vault);f.reopen();
 let denied=f.runtime.dispatch(Request::Finance{key:profile().key(),access_id:f.access.clone(),operation:Box::new(F::RecoveryPrepare{raw:std::fs::read(package).unwrap(),recovery_code:material.expose().to_string()})},&mut f.service).unwrap();
 assert_eq!(denied.error.as_deref(),Some("BROKER_POSITION_RECEIPT_ACCOUNT_RELATION_MISMATCH"),"authenticated transport must not admit a forged historical relation");
 assert!(denied.finance.is_none());f.reopen();assert!(f.send(F::RecoveryList).recovery_workspaces.is_empty());
 position_db(f,|db|db.write(|tx|{for r in &original{tx.execute("UPDATE broker_position_comparison SET receipt=?1,sha=?2,input_sha=?3 WHERE id=?4",[&r.4,&r.5,&r.3,&r.1])?;}Ok(())}).unwrap());
 assert_eq!(position_rows(f),original);
}
pub(super) fn position_prior_frozen(f:&mut Fixture)->nanfeng_storage::portfolio_returns::scoped::Frozen{
 let scope=f.send(F::SummaryScopePrepare{draft:nanfeng_storage::fund_portfolio::Draft{label:"Synthetic prior cash scope".into(),cash_accounts:vec![f.account.clone()],groups:vec![],reason:"Original cash only before later position facts".into()}}).summary_scope_preview.unwrap();
 let scope=f.send(F::SummaryScopeFinish{token:scope.id,publish:true,confirmed:true}).summary_scope.unwrap();let now=chrono::Utc::now().timestamp_millis();
 let query=nanfeng_storage::portfolio_returns::scoped::Query{summary:nanfeng_storage::financial_summary::Query{currency:"USD".into(),at_ms:1788955199999,known_ms:now,market_offset:0,market_max_age:86400000,fx_max_age:86400000,valuation_policy:nanfeng_storage::financial_summary::ValuationPolicy::FundAssetsV3,fund_scope:Some(nanfeng_storage::financial_summary::FundScopeQuery{id:scope.id,nav_max_age_ms:86400000})},from_ms:2};
 let sources=f.send(F::PortfolioReturnSources{query:query.clone()}).portfolio_return_sources.unwrap();assert!(sources.flows.is_empty());
 let draft=nanfeng_storage::portfolio_returns::scoped::Draft{query,choices:vec![],points:vec![],reviewed:true,approximate_requested:false,reason:"Independent prior cash-only Frozen; never replaced by position comparison".into()};
 let preview=f.send(F::PortfolioReturnPrepare{draft:Box::new(draft)}).portfolio_return_preview.unwrap();
 *f.send(F::PortfolioReturnFinish{token:preview.id,publish:true,confirmed:true,period_coverage:None}).portfolio_return_frozen.unwrap()
}
fn later_confirmation_preserves_unknown(f:&mut Fixture,xml:&str,old:&serde_json::Value){
 let old:nanfeng_storage::broker_position_comparison::View=serde_json::from_value(old["view"].clone()).unwrap();assert!(old.receipt.cost_proof.as_ref().unwrap().confirmed_account.is_none());
 let account=f.send(F::Preview{input:Input::Account{label:"Later original source confirmation".into(),opening:"1000".parse().unwrap(),opening_ms:1,evidence:"Independent later confirmation only, no calibration".into()},currency:Some("USD".into()),listing:None}).preview.unwrap();
 let account=f.send(F::Confirm{token:account.token}).snapshot.unwrap().account.id;
 let cash="<CashTransactions><CashTransaction accountId=\"U_SYN_UNBOUND\" transactionID=\"LATER_RELATION_FEE\" type=\"Other Fees\" currency=\"USD\" amount=\"-1\" dateTime=\"20260911;120000\" description=\"Independent later relationship confirmation\"/></CashTransactions>";
 let xml=xml.replace("U_SYN_NATIVE_REVIEW","U_SYN_UNBOUND").replace("<CashTransactions/>",cash);assert!(xml.contains("LATER_RELATION_FEE"));
 f.source=f.runtime.broker_month_view(&profile().key(),&f.access).unwrap().source;
 let request=months::Request{id:format!("{:032x}",9999),account:"U_SYN_UNBOUND".into(),period:"2026-09".into(),query_id:"900001".into(),credential:BrokerCredentialRef{owner:profile().user_id,id:"d".repeat(32),version:1},requested_ms:chrono::Utc::now().timestamp_millis()};
 let lease=f.runtime.broker_month_begin_bound(&profile().key(),&f.access,request,&f.source,true).unwrap();f.runtime.broker_month_callback(&lease,Operation::Start).unwrap();f.runtime.broker_month_callback(&lease,Operation::Reference("123456799")).unwrap();f.runtime.broker_month_callback(&lease,Operation::Archive(xml.as_bytes())).unwrap();
 let view=f.runtime.broker_month_view(&profile().key(),&f.access).unwrap();let raw=view.jobs.iter().find(|j|j.request.id==format!("{:032x}",9999)).unwrap().raw_id.clone().unwrap();
 let parsed=f.send(F::BrokerMonthParsedRebuild{raw_id:raw.clone(),source:f.source.clone(),confirmed:true}).broker_month_parsed.unwrap();let fee=parsed.source.fees.iter().find(|r|r.external_id.as_deref()==Some("LATER_RELATION_FEE")).unwrap();
 let preview=f.send(F::BrokerEconomicPreview{raw_id:raw,source:f.source.clone(),kind:nanfeng_storage::broker_economic_events::Kind::Fee,stable_id:fee.stable_id.clone(),mapping:nanfeng_storage::broker_economic_events::Mapping{account:account.clone(),offset_minutes:0,boundary:FlowKind::Internal,security:None,evidence:"Human confirms this later source/account relationship".into()}}).broker_economic_preview.unwrap();
 let confirmed=f.send(F::BrokerEconomicConfirm{source:f.source.clone(),token:preview.token,confirmed:true}).broker_economic_receipt.unwrap();
 let loaded=f.send(F::BrokerPositionReceipt{source:f.source.clone(),raw_id:old.receipt.raw_id.clone(),command_id:Some(old.receipt.id.clone())}).broker_position_comparison.unwrap();
 assert_eq!(serde_json::to_value(&loaded.receipt).unwrap(),serde_json::to_value(&old.receipt).unwrap());assert_eq!(loaded.receipt.cost_proof.as_ref().unwrap().cost_status,"unknown");
 // An adversarial copy places the stored cutoff at exactly the later event's
 // millisecond. The real pre-confirmation sequence witness must still exclude
 // it. No sleep, invented clock or original event timestamp rewrite is used.
 let snapshot=f.send(F::Read{account}).snapshot.unwrap();let collision_ms=snapshot.cash_events.iter().find(|e|e.event.id==confirmed.event_id).unwrap().recorded_ms;
 let original=position_rows(f);let row=original.iter().find(|r|r.1==old.receipt.id).unwrap();
 let mut candidate=old.receipt.clone();candidate.known_ms=collision_ms;assert_eq!(candidate.known_ms,collision_ms);
 let body=serde_json::to_string(&candidate).unwrap();let sha=nanfeng_core::research::bytes_hash(body.as_bytes());
 position_db(f,|db|db.write(|tx|{tx.execute("UPDATE broker_position_comparison SET receipt=?1,sha=?2 WHERE id=?3",[body,sha,candidate.id.clone()])?;Ok(())}).unwrap());
 let read=f.send(F::BrokerPositionReceipt{source:f.source.clone(),raw_id:candidate.raw_id.clone(),command_id:Some(candidate.id.clone())}).broker_position_comparison.unwrap();assert_eq!(read.receipt.cost_proof.as_ref().unwrap().confirmed_account,None);assert_eq!(read.receipt.cost_proof.as_ref().unwrap().cost_status,"unknown");
 f.send(F::Backup);
 position_db(f,|db|db.write(|tx|{tx.execute("UPDATE broker_position_comparison SET receipt=?1,sha=?2 WHERE id=?3",[&row.4,&row.5,&row.1])?;Ok(())}).unwrap());assert_eq!(position_rows(f),original);
}
fn all_cost_receipts_restore_exact(f:&mut Fixture)->(nanfeng_storage::broker_position_comparison::RecoveredPage,serde_json::Value){
 let rows=position_rows(f);assert_eq!(rows.len(),9);let stable=f.snapshot();let raw=f.runtime.broker_month_view(&profile().key(),&f.access).unwrap().raw;
 let backup=f.send(F::Backup).backup.unwrap();let bytes=std::fs::read(&backup.package_path).unwrap();let code=f.send(F::RevealRecovery{backup_id:backup.id}).recovery_code.unwrap();
 let preview=f.send(F::RecoveryPrepare{raw:bytes,recovery_code:code}).recovery_preview.unwrap();assert!(f.send(F::RecoveryConfirm{token:preview.token}).readonly);
 let location=f.send(F::Accounts).location;let workspace=f.send(F::RecoveryList).recovery_workspaces.into_iter().find(|w|w.location==location).unwrap().id;f.send(F::Close);
 let mut restored=nanfeng_storage::managed::ManagedVault::open(std::path::Path::new(&location),f.keys.clone()).unwrap();assert_eq!(read_position_rows(restored.database()),rows);drop(restored);f.reopen();assert!(f.send(F::RecoveryOpen{workspace:Some(workspace.clone())}).readonly);
 for row in &rows{let r:nanfeng_storage::broker_position_comparison::Receipt=serde_json::from_str(&row.4).unwrap();let read=f.send(F::BrokerPositionReceipt{source:f.source.clone(),raw_id:r.raw_id.clone(),command_id:Some(r.id)}).broker_position_comparison.unwrap();assert_eq!(serde_json::to_value(read.receipt).unwrap(),serde_json::from_str::<serde_json::Value>(&row.4).unwrap());}
 let listed=f.send(F::BrokerPositionRecoveredList{after:None});let response=serde_json::to_value(&listed).unwrap();let inventory=listed.broker_position_recovered.unwrap();assert_eq!(inventory.rows.len(),9);assert!(inventory.next.is_none());
 for view in &inventory.rows{let saved=rows.iter().find(|r|r.1==view.receipt.id).unwrap();assert_eq!(serde_json::to_value(&view.receipt).unwrap(),serde_json::from_str::<serde_json::Value>(&saved.4).unwrap());}
 let empty=f.send(F::BrokerPositionRecoveredList{after:Some(inventory.rows.last().unwrap().receipt.id.clone())}).broker_position_recovered.unwrap();assert!(empty.rows.is_empty()&&empty.next.is_none());
 for (key,access) in [(format!("{}-{}","a".repeat(32),"b".repeat(32)),f.access.clone()),(profile().key(),"stale-grant".into())]{
  let denied=f.runtime.dispatch(Request::Finance{key,access_id:access,operation:Box::new(F::BrokerPositionRecoveredList{after:None})},&mut f.service).unwrap();assert_eq!(denied.error.as_deref(),Some("IDENTITY_MISMATCH"));assert!(denied.finance.is_none());f.reopen();assert!(f.send(F::RecoveryOpen{workspace:Some(workspace.clone())}).readonly);
 }
 let prior_access=f.access.clone();let out=f.runtime.dispatch(Request::Logout,&mut f.service).unwrap();assert!(out.profile.is_none()&&out.access_id.is_empty());
 let denied=f.runtime.dispatch(Request::Finance{key:profile().key(),access_id:prior_access,operation:Box::new(F::BrokerPositionRecoveredList{after:None})},&mut f.service).unwrap();assert_eq!(denied.error.as_deref(),Some("IDENTITY_MISMATCH"));assert!(denied.finance.is_none());
 let logged=f.runtime.dispatch(login(),&mut f.service).unwrap();assert!(logged.error.is_none());f.access=logged.access_id;f.source=f.runtime.broker_month_view(&profile().key(),&f.access).unwrap().source;assert!(f.send(F::RecoveryOpen{workspace:Some(workspace.clone())}).readonly);
 f.send(F::Close);let denied=f.runtime.dispatch(Request::Finance{key:profile().key(),access_id:f.access.clone(),operation:Box::new(F::BrokerPositionRecoveredList{after:None})},&mut f.service).unwrap();assert_eq!(denied.error.as_deref(),Some("BROKER_POSITION_RECOVERED_READ_REQUIRED"));assert!(denied.finance.is_none());f.reopen();assert!(f.send(F::RecoveryOpen{workspace:Some(workspace)}).readonly);
 let denied=f.runtime.dispatch(Request::Finance{key:profile().key(),access_id:f.access.clone(),operation:Box::new(F::Preview{input:Input::Cash{account:f.account.clone(),amount:"99".parse().unwrap(),effective_ms:1790899200000,order:2,evidence:"must not write restored workspace".into()},currency:None,listing:None})},&mut f.service).unwrap();assert!(denied.error.as_deref().is_some_and(|e|e.contains("只读")));
 f.reopen();assert_eq!(position_rows(f),rows);assert_eq!(f.snapshot().cash_events,stable.cash_events);assert_eq!(f.snapshot().trades,stable.trades);assert_eq!(f.runtime.broker_month_view(&profile().key(),&f.access).unwrap().raw,raw);
 f.deny(json!({"action":"broker_position_recovered_list","after":null}),"BROKER_POSITION_RECOVERED_READ_REQUIRED");
 f.deny(json!({"action":"broker_position_receipt","source":"wrong-source","raw_id":rows[0].2,"command_id":rows[0].1}),"BROKER_MONTH_SOURCE_MISMATCH");
 (inventory,response)
}
fn cost_variant(f:&mut Fixture,xml:&str,n:u32,mapping:serde_json::Value,quantity:&str,cost:&str,general:&str)->serde_json::Value{
 let xml=xml.replace("<OpenPositions>",&format!("<!-- independent current cost case {n} --><OpenPositions>"));
 f.source=f.runtime.broker_month_view(&profile().key(),&f.access).unwrap().source;
 let request=months::Request{id:format!("{n:032x}"),account:if n==206{"U_SYN_UNBOUND"}else{"U_SYN_NATIVE_REVIEW"}.into(),period:"2026-09".into(),query_id:"900001".into(),credential:BrokerCredentialRef{owner:profile().user_id,id:"d".repeat(32),version:1},requested_ms:chrono::Utc::now().timestamp_millis()};
 let lease=f.runtime.broker_month_begin_bound(&profile().key(),&f.access,request,&f.source,true).unwrap();f.runtime.broker_month_callback(&lease,Operation::Start).unwrap();f.runtime.broker_month_callback(&lease,Operation::Reference("123456780")).unwrap();f.runtime.broker_month_callback(&lease,Operation::Archive(xml.as_bytes())).unwrap();
 let archived=f.runtime.broker_month_view(&profile().key(),&f.access).unwrap();f.raw_id=archived.jobs.iter().find(|j|j.request.id==format!("{n:032x}")).unwrap().raw_id.clone().unwrap();
 assert_eq!(archived.raw.iter().find(|r|r.id==f.raw_id).unwrap().sha256,nanfeng_core::research::bytes_hash(xml.as_bytes()));
 let parsed=f.send(F::BrokerMonthParsedRebuild{raw_id:f.raw_id.clone(),source:f.source.clone(),confirmed:true}).broker_month_parsed.unwrap();let row=parsed.source.positions.iter().find(|r|r.conid=="123").unwrap();
 if n==201{assert_eq!(row.quantity.to_string(),"3");assert_eq!(row.cost_basis_money.unwrap().to_string(),"201")}
 if n==202{assert!(row.cost_basis_money.is_none())}
 if n==204{assert_eq!(row.quantity.to_string(),"2")}
 if n==205{assert_eq!(row.quantity.to_string(),"4");assert_eq!(row.cost_basis_money.unwrap().to_string(),"221")}
 let before=f.snapshot();let view=f.wire(json!({"action":"broker_position_compare","source":f.source,"raw_id":f.raw_id,"stable_id":row.stable_id,"command_id":format!("{:032x}",n+1000),"mapping":mapping,"confirmed":true})).broker_position_comparison.unwrap();
 let proof=view.receipt.cost_proof.as_ref().unwrap();assert_eq!(proof.quantity_status,quantity,"case {n}");assert_eq!(proof.cost_status,cost,"case {n}");assert_eq!(view.receipt.status,general,"case {n}");if n==206{assert!(proof.confirmed_account.is_none())}else{assert_eq!(proof.confirmed_account.as_deref(),Some(f.account.as_str()))}
 let after=f.snapshot();assert_eq!(before.cash_events,after.cash_events);assert_eq!(before.trades,after.trades);
 json!({"view":view,"parsed":parsed,"mapping":mapping,"source":f.source})
}
pub(super) fn run(){std::thread::Builder::new().name("native-position-source".into()).stack_size(8*1024*1024).spawn(||{
 use nanfeng_core::{securities::InstrumentKind,trade_executions::TradeSide};
 let mut f=Fixture::new();let frozen=position_prior_frozen(&mut f);let frozen_value=serde_json::to_value(&frozen).unwrap();let migration_before=f.snapshot();let raw_before=f.runtime.broker_month_view(&profile().key(),&f.access).unwrap().raw;
 // Exclusively owned synthetic vault: remove only the empty Schema68 addition
 // and its catalog entry, retaining authentic versions 1..67 and old data.
 position_db(&mut f,|db|db.write(|tx|{assert_eq!(tx.query_row("SELECT count(*) FROM broker_position_comparison",[],|r|r.get::<_,i64>(0))?,0);assert_eq!(tx.query_row("SELECT count(*) FROM broker_nav_comparison",[],|r|r.get::<_,i64>(0))?,0);tx.execute_batch("DROP TABLE broker_nav_comparison; DROP TABLE broker_position_comparison; DELETE FROM __nf_schema_migrations WHERE version>=68;")?;assert_eq!(tx.query_row("SELECT MAX(version) FROM __nf_schema_migrations",[],|r|r.get::<_,i64>(0))?,67);Ok(())}).unwrap());
 position_db(&mut f,|db|db.read(|cn|{assert_eq!(cn.query_row("SELECT MAX(version) FROM __nf_schema_migrations",[],|r|r.get::<_,i64>(0))?,69);assert_eq!(cn.query_row("SELECT count(*) FROM broker_position_comparison",[],|r|r.get::<_,i64>(0))?,0);assert_eq!(cn.query_row("SELECT count(*) FROM broker_nav_comparison",[],|r|r.get::<_,i64>(0))?,0);Ok(())}).unwrap());
 let migrated=f.snapshot();assert_eq!(migrated.cash_events,migration_before.cash_events);assert_eq!(migrated.trades,migration_before.trades);assert_eq!(f.runtime.broker_month_view(&profile().key(),&f.access).unwrap().raw,raw_before);assert_eq!(serde_json::to_value(f.send(F::PortfolioReturnById{id:frozen.id.clone()}).portfolio_return_frozen.unwrap()).unwrap(),frozen_value);
 let security=f.send(F::DefineSecurity{symbol:"SYN_POS".into(),venue:"XNAS".into(),currency:"USD".into(),name:"Synthetic source position".into(),evidence:"Synthetic only".into(),kind:InstrumentKind::Stock,timezone:"UTC".into(),from_ms:1}).securities.into_iter().find(|s|s.symbol=="SYN_POS").unwrap();
 let missing=f.send(F::DefineSecurity{symbol:"SYN_MISSING".into(),venue:"XNAS".into(),currency:"USD".into(),name:"No local position".into(),evidence:"Synthetic only".into(),kind:InstrumentKind::Stock,timezone:"UTC".into(),from_ms:1}).securities.into_iter().find(|s|s.symbol=="SYN_MISSING").unwrap();
 let p=f.send(F::Preview{input:Input::Trade{account:f.account.clone(),side:TradeSide::Buy,quantity:"2".parse().unwrap(),price:"100".parse().unwrap(),fee:"1".parse().unwrap(),tax:"0".parse().unwrap(),trade_ms:1788955200000,settlement_ms:1788955200000,evidence:"Independent synthetic 2 shares".into()},currency:None,listing:Some(security.listing.clone())}).preview.unwrap();f.send(F::Confirm{token:p.token});
 let old_raw=f.raw_id.clone();
 let originals=f.runtime.broker_month_view(&profile().key(),&f.access).unwrap().raw;
 let raw=br#"<FlexQueryResponse type="AF"><FlexStatements count="1"><FlexStatement accountId="U_SYN_NATIVE_REVIEW" fromDate="20260901" toDate="20260930"><AccountInformation accountId="U_SYN_NATIVE_REVIEW" currency="USD"/><ChangeInNAV accountId="U_SYN_NATIVE_REVIEW" fromDate="20260901" toDate="20260930" startingValue="1000" endingValue="999"/><CashReport/><Trades/><OpenPositions><OpenPosition accountId="U_SYN_NATIVE_REVIEW" conid="123" symbol="SYN_POS" assetCategory="STK" currency="USD" reportDate="20260930" levelOfDetail="SUMMARY" side="Long" position="2" multiplier="1" costBasisMoney="201" markPrice="100" positionValue="200"/><OpenPosition accountId="U_SYN_NATIVE_REVIEW" conid="456" symbol="SYN_MISSING" assetCategory="STK" currency="USD" reportDate="20260930" levelOfDetail="SUMMARY" side="Long" position="7" multiplier="1" costBasisMoney="70" markPrice="10" positionValue="70"/></OpenPositions><CashTransactions/><CorporateActions/></FlexStatement></FlexStatements></FlexQueryResponse>"#;
 let reference=BrokerCredentialRef{owner:profile().user_id,id:"d".repeat(32),version:1};let request=months::Request{id:"7".repeat(32),account:"U_SYN_NATIVE_REVIEW".into(),period:"2026-09".into(),query_id:"900001".into(),credential:reference,requested_ms:2};f.source=f.runtime.broker_month_view(&profile().key(),&f.access).unwrap().source;
 let lease=f.runtime.broker_month_begin_bound(&profile().key(),&f.access,request,&f.source,true).unwrap();f.runtime.broker_month_callback(&lease,Operation::Start).unwrap();f.runtime.broker_month_callback(&lease,Operation::Reference("123456780")).unwrap();f.runtime.broker_month_callback(&lease,Operation::Archive(raw)).unwrap();
 f.raw_id=f.runtime.broker_month_view(&profile().key(),&f.access).unwrap().raw.iter().find(|m|m.id!=old_raw).unwrap().id.clone();
 let parsed=f.send(F::BrokerMonthParsedRebuild{raw_id:f.raw_id.clone(),source:f.source.clone(),confirmed:true}).broker_month_parsed.unwrap();assert_eq!(parsed.source.positions.len(),2);
 let before=f.snapshot();assert_eq!(before.view.cash.to_string(),"799.25");let mut cases=vec![];
 // A confirmed source relationship already belongs to A. Even a self-consistent
 // client declaration must not move that source to another same-currency ledger.
 let other=f.send(F::Preview{input:Input::Account{label:"Other isolated USD account".into(),opening:"1000".parse().unwrap(),opening_ms:1,evidence:"Synthetic account isolation".into()},currency:Some("USD".into()),listing:None}).preview.unwrap();
 let other=f.send(F::Confirm{token:other.token}).snapshot.unwrap().account.id;
 let other_trade=f.send(F::Preview{input:Input::Trade{account:other.clone(),side:TradeSide::Buy,quantity:"2".parse().unwrap(),price:"100".parse().unwrap(),fee:"1".parse().unwrap(),tax:"0".parse().unwrap(),trade_ms:1788955200000,settlement_ms:1788955200000,evidence:"Independent identical 2/201 in B".into()},currency:None,listing:Some(security.listing.clone())}).preview.unwrap();f.send(F::Confirm{token:other_trade.token});
 let row=parsed.source.positions.iter().find(|p|p.conid=="123").unwrap();
 let wrong=json!({"account":other,"conid":row.conid,"security":security,"report_clock":"230000","offset_minutes":0,"quantity_basis":"settled","coverage":"single_record","evidence":"Client claims B despite the original confirmed source mapping to A","cost_policy":"reported_amount_vs_original_book_cost","account_relation":{"broker_account":row.account,"ledger_account":other}});
 f.deny(json!({"action":"broker_position_compare","source":f.source,"raw_id":f.raw_id,"stable_id":row.stable_id,"command_id":"ab".repeat(16),"mapping":wrong,"confirmed":true}),"BROKER_POSITION_CONFIRMED_ACCOUNT_MAPPING_MISMATCH");
 for (i,row) in parsed.source.positions.iter().enumerate(){
  let security=if row.conid=="123"{security.clone()}else{missing.clone()};
  let mapping=json!({"account":f.account,"conid":row.conid,"security":security,"report_clock":"230000","offset_minutes":0,"quantity_basis":"settled","coverage":"single_record","cost_policy":"reported_amount_vs_original_book_cost","account_relation":{"broker_account":row.account,"ledger_account":f.account},"evidence":"Human reviewed original confirmed account/Conid/listing/USD/UTC and separate quantity/cost amounts; algorithms not equated, no NAV"});
  let id=if i==0{"8".repeat(32)}else{"9".repeat(32)};
  let op=json!({"action":"broker_position_compare","source":f.source,"raw_id":f.raw_id,"stable_id":row.stable_id,"command_id":id,"mapping":mapping,"confirmed":true});
  let view=f.wire(op.clone()).broker_position_comparison.unwrap();assert_eq!(view.receipt.record,*row);assert_eq!(view.receipt.mapping.conid,row.conid);assert!(view.source_current&&view.local_basis_current);
  if row.conid=="123"{assert_eq!(view.receipt.status,"matched");assert_eq!(view.receipt.local_quantity.unwrap().to_string(),"2")}else{assert_eq!(view.receipt.status,"unknown");assert!(view.receipt.local_quantity.is_none()&&view.receipt.local.is_none())}
  let duplicate=f.wire(op).broker_position_comparison.unwrap();assert_eq!(serde_json::to_value(&duplicate).unwrap(),serde_json::to_value(&view).unwrap());
  let mut bad=mapping.clone();bad["conid"]=json!("WRONG");f.deny(json!({"action":"broker_position_compare","source":f.source,"raw_id":f.raw_id,"stable_id":row.stable_id,"command_id":"a".repeat(32),"mapping":bad,"confirmed":true}),"BROKER_POSITION_MAPPING_MISMATCH");
  f=f.cold();let cold=f.wire(json!({"action":"broker_position_receipt","source":f.source,"raw_id":f.raw_id,"command_id":id})).broker_position_comparison.unwrap();assert_eq!(serde_json::to_value(&cold).unwrap(),serde_json::to_value(&view).unwrap());
  let after=f.snapshot();assert_eq!(after.cash_events,before.cash_events);assert_eq!(after.trades,before.trades);assert_eq!(after.view.cash,before.view.cash);
  cases.push(json!({"view":view,"mapping":mapping,"source":f.source}));
 }
 let old_parsed=parsed.clone();let base=cases.iter().find(|c|c["mapping"]["conid"]=="123").unwrap().clone();let prior_id=base["view"]["receipt"]["id"].as_str().unwrap().to_string();let old_id=f.raw_id.clone();
 let rebuilt=f.send(F::BrokerMonthParsedRebuild{raw_id:old_id.clone(),source:f.source.clone(),confirmed:true}).broker_month_parsed.unwrap();assert_eq!(rebuilt,old_parsed);
 let same=f.wire(json!({"action":"broker_position_receipt","source":f.source,"raw_id":old_id,"command_id":prior_id})).broker_position_comparison.unwrap();assert!(same.source_current&&same.local_basis_current);assert_eq!(serde_json::to_value(&same.receipt).unwrap(),base["view"]["receipt"]);
 let mut conflict=base["mapping"].clone();conflict["evidence"]=json!("Different reviewed mapping under existing id");f.deny(json!({"action":"broker_position_compare","source":f.source,"raw_id":old_id,"stable_id":base["view"]["receipt"]["record"]["stable_id"],"command_id":prior_id,"mapping":conflict,"confirmed":true}),"BROKER_POSITION_COMMAND_CONFLICT");
 let mut currency=base["mapping"].clone();currency["security"]["currency"]=json!("EUR");f.deny(json!({"action":"broker_position_compare","source":f.source,"raw_id":old_id,"stable_id":base["view"]["receipt"]["record"]["stable_id"],"command_id":"d".repeat(32),"mapping":currency,"confirmed":true}),"BROKER_POSITION_MAPPING_MISMATCH");
 let raw3=std::str::from_utf8(raw).unwrap().replace("costBasisMoney=\"201\"","costBasisMoney=\"200\"");let request=months::Request{id:"6".repeat(32),account:"U_SYN_NATIVE_REVIEW".into(),period:"2026-09".into(),query_id:"900001".into(),credential:BrokerCredentialRef{owner:profile().user_id,id:"d".repeat(32),version:1},requested_ms:3};
 let lease=f.runtime.broker_month_begin_bound(&profile().key(),&f.access,request,&f.source,true).unwrap();f.runtime.broker_month_callback(&lease,Operation::Start).unwrap();f.runtime.broker_month_callback(&lease,Operation::Reference("123456781")).unwrap();f.runtime.broker_month_callback(&lease,Operation::Archive(raw3.as_bytes())).unwrap();f.raw_id=f.runtime.broker_month_view(&profile().key(),&f.access).unwrap().raw.iter().find(|m|m.version==3).unwrap().id.clone();
 f.deny(json!({"action":"broker_position_compare","source":f.source,"raw_id":old_id,"stable_id":base["view"]["receipt"]["record"]["stable_id"],"command_id":"b".repeat(32),"mapping":base["mapping"],"confirmed":true}),"BROKER_ECONOMIC_SOURCE_REVISION_REVIEW_REQUIRED");
 let revised=f.send(F::BrokerMonthParsedRebuild{raw_id:f.raw_id.clone(),source:f.source.clone(),confirmed:true}).broker_month_parsed.unwrap();let row=revised.source.positions.iter().find(|r|r.conid=="123").unwrap();let mapping=base["mapping"].clone();
 let op=json!({"action":"broker_position_compare","source":f.source,"raw_id":f.raw_id,"stable_id":row.stable_id,"command_id":"c".repeat(32),"mapping":mapping,"confirmed":true});
 for (key,access) in [(profile().key().replace(&profile().user_id,&"f".repeat(32)),f.access.clone()),(profile().key(),"f".repeat(32))]{let mut denied_op=op.clone();denied_op["source"]=json!(f.source);let r:Request=serde_json::from_value(json!({"action":"finance","key":key,"access_id":access,"operation":denied_op})).unwrap();let denied=f.runtime.dispatch(r,&mut f.service).unwrap();assert!(denied.error.is_some()&&denied.finance.is_none());f.reopen();}
 let mut op=op;op["source"]=json!(f.source);let difference=f.wire(op).broker_position_comparison.unwrap();assert_eq!(difference.receipt.status,"difference");assert_eq!(difference.receipt.record.quantity.to_string(),"2");assert_eq!(difference.receipt.local_quantity.unwrap().to_string(),"2");let old=f.wire(json!({"action":"broker_position_receipt","source":f.source,"raw_id":old_id,"command_id":prior_id})).broker_position_comparison.unwrap();assert!(!old.source_current);assert_eq!(serde_json::to_value(&old.receipt).unwrap(),base["view"]["receipt"]);
 cases.push(json!({"view":difference,"mapping":mapping,"source":f.source,"parsed":revised}));for c in &mut cases{if c.get("parsed").is_none(){c["parsed"]=serde_json::to_value(&old_parsed).unwrap()}}
 let stable=f.snapshot();let rows=position_rows(&mut f);assert_eq!(rows.len(),3);
 forged_relation_rejected(&mut f,&other);
 let backup=f.send(F::Backup).backup.unwrap();let raw_backup=std::fs::read(&backup.package_path).unwrap();let code=f.send(F::RevealRecovery{backup_id:backup.id}).recovery_code.unwrap();let preview=f.send(F::RecoveryPrepare{raw:raw_backup,recovery_code:code}).recovery_preview.unwrap();assert!(f.send(F::RecoveryConfirm{token:preview.token}).readonly);
 assert_eq!(serde_json::to_value(f.send(F::PortfolioReturnById{id:frozen.id.clone()}).portfolio_return_frozen.unwrap()).unwrap(),frozen_value);
 let restored_location=f.send(F::Accounts).location;
 let read=f.runtime.dispatch(serde_json::from_value(json!({"action":"finance","key":profile().key(),"access_id":f.access,"operation":{"action":"broker_position_receipt","source":f.source,"raw_id":f.raw_id,"command_id":null}})).unwrap(),&mut f.service).unwrap();assert!(read.error.is_none(),"Recovered original receipt: {:?}",read.error);assert!(read.finance.unwrap().broker_position_comparison.is_some());
 // Release the recovered handle before independent exact-byte inspection.
 f.send(F::Close);
 let mut restored=nanfeng_storage::managed::ManagedVault::open(std::path::Path::new(&restored_location),f.keys.clone()).unwrap();assert_eq!(read_position_rows(restored.database()),rows);drop(restored);f.reopen();assert_eq!(f.snapshot().cash_events,stable.cash_events);assert_eq!(f.snapshot().trades,stable.trades);
 let valid_sha=rows.iter().find(|r|r.1=="c".repeat(32)).unwrap().5.clone();
 position_db(&mut f,|db|db.write(|tx|{tx.execute("UPDATE broker_position_comparison SET sha=?1 WHERE id=?2",["0".repeat(64),"c".repeat(32)])?;Ok(())}).unwrap());
 let corrupt=f.runtime.dispatch(Request::Finance{key:profile().key(),access_id:f.access.clone(),operation:Box::new(F::Backup)},&mut f.service).unwrap();assert_eq!(corrupt.error.as_deref(),Some("BROKER_POSITION_RECEIPT_INTEGRITY"));
 f.reopen();
 position_db(&mut f,|db|db.write(|tx|{tx.execute("UPDATE broker_position_comparison SET sha=?1 WHERE id=?2",[valid_sha,"c".repeat(32)])?;Ok(())}).unwrap());assert_eq!(position_rows(&mut f),rows);
 let cash=f.send(F::Preview{input:Input::Cash{account:f.account.clone(),amount:"1".parse().unwrap(),effective_ms:1790899200000,order:1,evidence:"Deliberate independent fixture cash change after comparison".into()},currency:None,listing:None}).preview.unwrap();f.send(F::Confirm{token:cash.token});assert_eq!(f.snapshot().view.cash.to_string(),"800.25");f.source=f.runtime.broker_month_view(&profile().key(),&f.access).unwrap().source;
 let changed=f.wire(json!({"action":"broker_position_receipt","source":f.source,"raw_id":f.raw_id,"command_id":"c".repeat(32)})).broker_position_comparison.unwrap();assert!(!changed.local_basis_current&&changed.source_current);assert_eq!(serde_json::to_value(&changed.receipt).unwrap(),cases.last().unwrap()["view"]["receipt"]);
 let current=f.runtime.broker_month_view(&profile().key(),&f.access).unwrap().raw;for m in originals{assert!(current.iter().any(|v|v==&m))}
 assert_eq!(serde_json::to_value(f.send(F::PortfolioReturnById{id:frozen.id.clone()}).portfolio_return_frozen.unwrap()).unwrap(),frozen_value);f=f.cold();assert_eq!(serde_json::to_value(f.send(F::PortfolioReturnById{id:frozen.id.clone()}).portfolio_return_frozen.unwrap()).unwrap(),frozen_value);
 let template=cases[0]["mapping"].clone();
 for (n,xml,q,c,g) in [
  (201,std::str::from_utf8(raw).unwrap().replace("position=\"2\"","position=\"3\""),"difference","matched","difference"),
  (202,std::str::from_utf8(raw).unwrap().replace("costBasisMoney=\"201\"",""),"matched","unknown","unknown"),
  (203,std::str::from_utf8(raw).unwrap().replace("multiplier=\"1\"","multiplier=\"2\""),"unknown","unknown","unknown")
 ]{cases.push(cost_variant(&mut f,&xml,n,template.clone(),q,c,g));}
 let buy_ms=chrono::DateTime::parse_from_rfc3339("2026-09-30T20:00:00Z").unwrap().timestamp_millis();let settle=chrono::DateTime::parse_from_rfc3339("2026-10-01T00:00:00Z").unwrap().timestamp_millis();
 let pending=f.send(F::Preview{input:Input::Trade{account:f.account.clone(),side:TradeSide::Buy,quantity:"2".parse().unwrap(),price:"10".parse().unwrap(),fee:"0".parse().unwrap(),tax:"0".parse().unwrap(),trade_ms:buy_ms,settlement_ms:settle,evidence:"Independent pending 2 shares/20 book cost".into()},currency:None,listing:Some(security.listing.clone())}).preview.unwrap();f.send(F::Confirm{token:pending.token});
 cases.push(cost_variant(&mut f,std::str::from_utf8(raw).unwrap(),204,template.clone(),"matched","unknown","unknown"));
 let mut trade_date=template.clone();trade_date["quantity_basis"]=json!("trade_date");
 let all=std::str::from_utf8(raw).unwrap().replace("position=\"2\"","position=\"4\"").replace("costBasisMoney=\"201\"","costBasisMoney=\"221\"");
 cases.push(cost_variant(&mut f,&all,205,trade_date,"matched","matched","matched"));
 let unbound=std::str::from_utf8(raw).unwrap().replace("U_SYN_NATIVE_REVIEW","U_SYN_UNBOUND");let mut unbound_mapping=template.clone();unbound_mapping["account_relation"]["broker_account"]=json!("U_SYN_UNBOUND");cases.push(cost_variant(&mut f,&unbound,206,unbound_mapping,"matched","unknown","unknown"));
 later_confirmation_preserves_unknown(&mut f,std::str::from_utf8(raw).unwrap(),cases.last().unwrap());let (recovered,recovered_response)=all_cost_receipts_restore_exact(&mut f);
 if let Ok(path)=std::env::var("M3_NATIVE_POSITION_DTO"){assert!(!std::path::Path::new(&path).exists());std::fs::write(path,serde_json::to_vec_pretty(&json!({"recovered_position_receipts":recovered,"recovered_position_response":recovered_response,"parsed":parsed,"cases":cases,"owner":profile().user_id,"account":before.account,"securities":[security,missing],"stale_view":old,"stale_parsed":old_parsed,"stale_source":base["source"],"local_changed_view":changed,"local_changed_parsed":revised})).unwrap()).unwrap();}
 println!("{}",json!({"contract":"native-position-source","matched":1,"difference":1,"ownerAccessDenied":true,"readonlyDenied":true,"actualLocalCashChangeInvalidatesBasis":true,"priorReceiptImmutableAfterCashChange":true,"revisedSourceBlocksOldComparison":true,"oldReceiptPreservedWithStaleSource":true,"missingProjectionUnknown":1,"wrongConidDenied":true,"wrongCurrencyMappingDenied":true,"sameIdChangedMappingConflict":true,"duplicateReceiptExact":true,"coldReceiptExact":true,"originalCashTradesRawPreserved":true,"actualIbkrVerified":false,"fullPositionsScopeComplete":false,"schema67To68SyntheticMigrationPreserved":true,"comparisonRowsExactAfterRestore":3,"corruptComparisonBlocksBackup":true,"priorFrozenExactAfterMigrationRestoreCold":true,"sameRawSameParserRebuildRemainsCurrent":true,"realParserUpgradeVerified":false,"rehashedAccountForgeryBackupDenied":true,"rehashedAccountForgeryColdReadDenied":true,"authenticatedForgedRelationRecoveryDenied":true,"laterConfirmationKeepsOldUnknown":true,"sameMillisecondCutoffUsesOriginalSequence":true,"allV2ReceiptRowsExactAfterRestore":9,"historicalV1VaultRestored":false}));
 }).unwrap().join().unwrap();}
