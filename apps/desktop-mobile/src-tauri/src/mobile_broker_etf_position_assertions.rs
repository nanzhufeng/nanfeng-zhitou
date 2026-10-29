//! Original public Runtime ETF comparison with a pre-change authenticated v2 archive.
use super::*;
pub(super) fn run(){std::thread::Builder::new().name("native-position-etf".into()).stack_size(8*1024*1024).spawn(||{
 use nanfeng_core::{securities::InstrumentKind,trade_executions::TradeSide};
 let archive=std::path::PathBuf::from(std::env::var("M3_ETF_LEGACY_ROOT").expect("explicit isolated legacy archive"));
 let mut f=Fixture::new();
 if std::env::args().any(|a|a=="--restore-old-etf"){
  let old:Value=serde_json::from_slice(&std::fs::read(archive.join("old.json")).unwrap()).unwrap();
  let raw=std::fs::read(archive.join("old.nfz")).unwrap();let code=std::fs::read_to_string(archive.join("recovery.txt")).unwrap();
  let preview=f.send(F::RecoveryPrepare{raw,recovery_code:code}).recovery_preview.unwrap();assert!(f.send(F::RecoveryConfirm{token:preview.token}).readonly);
  f.account=old["account"].as_str().unwrap().into();let location=f.send(F::Accounts).location;let workspace=f.send(F::RecoveryList).recovery_workspaces.into_iter().find(|w|w.location==location).unwrap().id;
  let mut f=f.cold();assert!(f.send(F::RecoveryOpen{workspace:Some(workspace.clone())}).readonly);
  let read=f.send(F::BrokerPositionReceipt{source:f.source.clone(),raw_id:old["raw_id"].as_str().unwrap().into(),command_id:Some("a".repeat(32))});let read_response=serde_json::to_value(&read).unwrap();let view=read.broker_position_comparison.unwrap();
  assert_eq!(serde_json::to_value(&view.receipt).unwrap(),old["receipt"]);assert_eq!(view.receipt.status,"unknown");assert_eq!(view.receipt.cost_proof.as_ref().unwrap().version,2);
  let rows=position::position_db(&mut f,|db|db.read(|cn|cn.query_row("SELECT receipt,sha FROM broker_position_comparison WHERE id=?1",["a".repeat(32)],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?)))).unwrap());
  assert_eq!(rows.0,old["receipt_bytes"].as_str().unwrap());assert_eq!(rows.1,old["receipt_sha"].as_str().unwrap());
  assert!(f.send(F::RecoveryOpen{workspace:Some(workspace.clone())}).readonly);
  let request=Request::Finance{key:profile().key(),access_id:f.access.clone(),operation:Box::new(F::Preview{input:Input::Cash{account:f.account.clone(),amount:"1".parse().unwrap(),effective_ms:1790899200000,order:1,evidence:"readonly must refuse".into()},currency:None,listing:None})};
  let denied=f.runtime.dispatch(request,&mut f.service).unwrap();assert!(denied.error.as_deref().is_some_and(|x|x.contains("只读")));
  f.reopen();assert!(f.send(F::RecoveryOpen{workspace:Some(workspace)}).readonly);
  let list=f.send(F::BrokerPositionRecoveredList{after:None});let list_response=serde_json::to_value(list).unwrap();assert_eq!(list_response["broker_position_recovered"]["rows"][0]["receipt"],old["receipt"]);
  if let Ok(path)=std::env::var("M3_NATIVE_POSITION_DTO"){std::fs::write(path,serde_json::to_vec_pretty(&json!({"read_response":read_response,"list_response":list_response})).unwrap()).unwrap();}
  println!("{}",json!({"contract":"native-position-etf","oldV2AuthenticatedRestoreExact":true,"readonly":true}));return;
 }
 let security=f.send(F::DefineSecurity{symbol:"ETF_EXPLICIT".into(),venue:"XNAS".into(),currency:"USD".into(),name:"Explicit synthetic ETF".into(),evidence:"Independent registered ETF identity; not inferred from broker STK or symbol".into(),kind:InstrumentKind::Etf,timezone:"UTC".into(),from_ms:1}).securities.into_iter().find(|s|s.symbol=="ETF_EXPLICIT").unwrap();
 let preview=f.send(F::Preview{input:Input::Trade{account:f.account.clone(),side:TradeSide::Buy,quantity:"2".parse().unwrap(),price:"100".parse().unwrap(),fee:"1".parse().unwrap(),tax:"0".parse().unwrap(),trade_ms:1788955200000,settlement_ms:1788955200000,evidence:"Independent original ETF purchase: 2x100 plus fee1".into()},currency:None,listing:Some(security.listing.clone())}).preview.unwrap();f.send(F::Confirm{token:preview.token});
 let xml=r#"<FlexQueryResponse type="AF"><FlexStatements count="1"><FlexStatement accountId="U_SYN_NATIVE_REVIEW" fromDate="20260901" toDate="20260930"><AccountInformation accountId="U_SYN_NATIVE_REVIEW" currency="USD"/><ChangeInNAV accountId="U_SYN_NATIVE_REVIEW" fromDate="20260901" toDate="20260930" startingValue="1000" endingValue="999"/><CashReport/><Trades/><OpenPositions><OpenPosition accountId="U_SYN_NATIVE_REVIEW" conid="123" symbol="BROKER_LABEL_NOT_IDENTITY" assetCategory="STK" currency="USD" reportDate="20260930" levelOfDetail="SUMMARY" side="Long" position="2" multiplier="1" costBasisMoney="201" markPrice="100" positionValue="200"/></OpenPositions><CashTransactions/><CorporateActions/></FlexStatement></FlexStatements></FlexQueryResponse>"#;
 let mut securities=vec![security.clone()];let mut extra_rows=String::new();
 for (symbol,conid,quantity,cost,side,multiplier,has_trade) in [
  ("ETF_COST_DIFF","124","2","202","Long","1",true),
  ("ETF_QTY_DIFF","125","3","201","Long","1",true),
  ("ETF_MISSING","126","7","70","Long","1",false),
  ("ETF_SHORT","127","-1","10","Short","1",false),
  ("ETF_MULTIPLIER","128","1","10","Long","2",false),
  ("ETF_LOCAL_ONLY","","0","0","Long","1",true)]{
  let s=f.send(F::DefineSecurity{symbol:symbol.into(),venue:"XNAS".into(),currency:"USD".into(),name:symbol.into(),evidence:"Explicit owned synthetic ETF, independent of STK label".into(),kind:InstrumentKind::Etf,timezone:"UTC".into(),from_ms:1}).securities.into_iter().find(|s|s.symbol==symbol).unwrap();
  if has_trade{let p=f.send(F::Preview{input:Input::Trade{account:f.account.clone(),side:TradeSide::Buy,quantity:"2".parse().unwrap(),price:"100".parse().unwrap(),fee:"1".parse().unwrap(),tax:"0".parse().unwrap(),trade_ms:1788955200000,settlement_ms:1788955200000,evidence:"Independent ETF quantity2 cost201, never calibrated from broker".into()},currency:None,listing:Some(s.listing.clone())}).preview.unwrap();f.send(F::Confirm{token:p.token});}
  if !conid.is_empty(){extra_rows.push_str(&format!(r#"<OpenPosition accountId="U_SYN_NATIVE_REVIEW" conid="{conid}" symbol="{symbol}" assetCategory="STK" currency="USD" reportDate="20260930" levelOfDetail="SUMMARY" side="{side}" position="{quantity}" multiplier="{multiplier}" costBasisMoney="{cost}" markPrice="100" positionValue="200"/>"#));}
  securities.push(s);
 }
 extra_rows.push_str(r#"<OpenPosition accountId="U_SYN_NATIVE_REVIEW" conid="129" symbol="NO_INFERRED_ETF" assetCategory="STK" currency="USD" reportDate="20260930" levelOfDetail="SUMMARY" side="Long" position="9" multiplier="1" costBasisMoney="90" markPrice="10" positionValue="90"/>"#);
 let xml=xml.replace("</OpenPositions>",&format!("{extra_rows}</OpenPositions>"));
 let request=months::Request{id:"7".repeat(32),account:"U_SYN_NATIVE_REVIEW".into(),period:"2026-09".into(),query_id:"900001".into(),credential:BrokerCredentialRef{owner:profile().user_id,id:"d".repeat(32),version:1},requested_ms:2};
 let lease=f.runtime.broker_month_begin_bound(&profile().key(),&f.access,request,&f.source,true).unwrap();f.runtime.broker_month_callback(&lease,Operation::Start).unwrap();f.runtime.broker_month_callback(&lease,Operation::Reference("123456780")).unwrap();f.runtime.broker_month_callback(&lease,Operation::Archive(xml.as_bytes())).unwrap();
 f.raw_id=f.runtime.broker_month_view(&profile().key(),&f.access).unwrap().raw.iter().find(|m|m.version==2).unwrap().id.clone();
 let parsed=f.send(F::BrokerMonthParsedRebuild{raw_id:f.raw_id.clone(),source:f.source.clone(),confirmed:true}).broker_month_parsed.unwrap();let record=parsed.source.positions[0].clone();
 let mapping=json!({"account":f.account,"conid":"123","security":security,"report_clock":"230000","offset_minutes":0,"quantity_basis":"settled","coverage":"single_record","evidence":"Explicit Conid and owned ETF identity, original confirmed account relation","cost_policy":"reported_amount_vs_original_book_cost","account_relation":{"broker_account":"U_SYN_NATIVE_REVIEW","ledger_account":f.account}});
 let operation=json!({"action":"broker_position_compare","source":f.source,"raw_id":f.raw_id,"stable_id":record.stable_id,"command_id":"a".repeat(32),"mapping":mapping,"confirmed":true});
 let response=serde_json::to_value(f.wire(operation.clone())).unwrap();let receipt=&response["broker_position_comparison"]["receipt"];
 if std::env::args().any(|a|a=="--save-old-etf"){
  assert_eq!(receipt["status"],"unknown");assert_eq!(receipt["cost_proof"]["version"],2);assert_eq!(receipt["cost_proof"]["local_cost"],Value::Null);
  assert!(!archive.exists());std::fs::create_dir(&archive).unwrap();
  let rows=position::position_db(&mut f,|db|db.read(|cn|cn.query_row("SELECT receipt,sha FROM broker_position_comparison WHERE id=?1",["a".repeat(32)],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?)))).unwrap());
  let backup=f.send(F::Backup).backup.unwrap();std::fs::copy(backup.package_path,archive.join("old.nfz")).unwrap();let code=f.send(F::RevealRecovery{backup_id:backup.id}).recovery_code.unwrap();std::fs::write(archive.join("recovery.txt"),code).unwrap();
  std::fs::write(archive.join("old.json"),serde_json::to_vec_pretty(&json!({"account":f.account,"raw_id":f.raw_id,"receipt":receipt,"receipt_bytes":rows.0,"receipt_sha":rows.1})).unwrap()).unwrap();
 }
 assert_eq!(receipt["cost_proof"]["quantity_status"],"matched","Original owned ETF quantity must compare, legacy policy currently Unknown");
 assert_eq!(receipt["cost_proof"]["cost_status"],"matched");assert_eq!(receipt["local_quantity"],"2");assert_eq!(receipt["cost_proof"]["local_cost"],"201");
 let mut cases=vec![json!({"view":response["broker_position_comparison"],"response":response,"mapping":mapping})];
 for (i,conid,qs,cs) in [(1,"124","matched","difference"),(2,"125","difference","matched"),(3,"126","unknown","unknown"),(4,"127","unknown","unknown"),(5,"128","unknown","unknown")]{
  let r=parsed.source.positions.iter().find(|r|r.conid==conid).unwrap();let mut m=mapping.clone();m["conid"]=json!(conid);m["security"]=json!(securities[i]);
  let v=serde_json::to_value(f.wire(json!({"action":"broker_position_compare","source":f.source,"raw_id":f.raw_id,"stable_id":r.stable_id,"command_id":format!("{:032x}",100+i),"mapping":m,"confirmed":true}))).unwrap();
  assert_eq!(v["broker_position_comparison"]["receipt"]["cost_proof"]["quantity_status"],qs);assert_eq!(v["broker_position_comparison"]["receipt"]["cost_proof"]["cost_status"],cs);cases.push(json!({"view":v["broker_position_comparison"],"response":v,"mapping":m}));
 }
 let scope=json!({"account":f.account,"currency":"USD","report_clock":"230000","offset_minutes":0,"quantity_basis":"settled","mappings":securities.iter().take(6).enumerate().map(|(i,s)|json!({"conid":(123+i).to_string(),"security":s})).collect::<Vec<_>>()});
 let coverage=serde_json::to_value(f.wire(json!({"action":"broker_position_coverage","source":f.source,"raw_id":f.raw_id,"scope":scope}))).unwrap();assert_eq!(coverage["broker_position_coverage"]["rows"][0]["status"],"matched");assert_eq!(coverage["broker_position_coverage"]["source_scope_complete"],false);
 let states:Vec<_>=coverage["broker_position_coverage"]["rows"].as_array().unwrap().iter().map(|r|r["status"].as_str().unwrap()).collect();for state in ["matched","difference","missing_local","missing_source","unmapped","unsupported"]{assert!(states.contains(&state));}
 assert_eq!(coverage["broker_position_coverage"]["comparison_policy_version"],3);
 let mut bad=operation.clone();bad["mapping"]["security"]["kind"]=json!("fund_unit");f.deny(bad.clone(),"BROKER_POSITION_COMMAND_CONFLICT");bad["source"]=json!(f.source);bad["command_id"]=json!("b".repeat(32));f.deny(bad,"BROKER_POSITION_MAPPING_MISMATCH");
 let mut f=f.cold();let mut operation=operation;operation["source"]=json!(f.source);let again=serde_json::to_value(f.wire(operation)).unwrap();assert_eq!(&again["broker_position_comparison"]["receipt"],receipt);
 let account=f.snapshot().account;
 if let Ok(path)=std::env::var("M3_NATIVE_POSITION_DTO"){std::fs::write(path,serde_json::to_vec_pretty(&json!({"parsed":parsed,"securities":securities,"account":account,"owner":profile().user_id,"mapping":mapping,"scope":scope,"response":response,"coverage_response":coverage,"cases":cases})).unwrap()).unwrap();}
 println!("{}",json!({"contract":"native-position-etf","quantity":"2","cost":"201","partial":true}));
}).unwrap().join().unwrap();}
