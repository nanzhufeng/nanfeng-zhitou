//! One real public Runtime EUR cashflow contract; identity/OS fixtures only.
use super::*;
use crate::ledger::{Request as F,Response as Finance};
use nanfeng_storage::ledger_workflow::Input;

fn wire(r:&mut Runtime<Keys>,s:&mut Service,a:&str,op:Value)->Finance{
 let req:Request=serde_json::from_value(json!({"action":"finance","key":profile().key(),"access_id":a,"operation":op})).unwrap();
 let out=r.dispatch(req,s).unwrap();assert!(out.error.is_none(),"{:?}",out.error);*out.finance.unwrap()
}
fn send(r:&mut Runtime<Keys>,s:&mut Service,a:&str,op:F)->Finance{
 let out=r.dispatch(Request::Finance{key:profile().key(),access_id:a.into(),operation:Box::new(op)},s).unwrap();
 assert!(out.error.is_none(),"{:?}",out.error);*out.finance.unwrap()
}
fn checkpoint(r:&mut Runtime<Keys>,s:&mut Service,a:&str,op:Value)->Value{
 let req:Request=serde_json::from_value(json!({"action":"private_task_draft","key":profile().key(),"access_id":a,"operation":op})).unwrap();
 let out=r.dispatch(req,s).unwrap();assert!(out.error.is_none(),"{:?}",out.error);serde_json::to_value(out.private_economic_pending.unwrap()).unwrap()
}
fn normalize(mut v:Value)->Value{v.as_object_mut().unwrap().remove("as_of_ms");v}
pub(super) fn run(){std::thread::Builder::new().name("native-eur-cashflow".into()).stack_size(8*1024*1024).spawn(||{
 let root=tempfile::tempdir().unwrap();let base=root.path().join("identity");let keys=Arc::new(Keys::default());
 let mut r=Runtime::open(base.clone(),keys.clone()).unwrap();let mut s=Service{mismatch:false,offline:false};
 let mut a=r.dispatch(login(),&mut s).unwrap().access_id;
 let mut accounts=vec![];
 for (currency,opening) in [("USD","1000"),("EUR","10")]{
  let p=send(&mut r,&mut s,&a,F::Preview{input:Input::Account{label:format!("Isolated EUR route {currency}"),opening:opening.parse().unwrap(),opening_ms:1,evidence:"Synthetic original public account creation".into()},currency:Some(currency.into()),listing:None}).preview.unwrap();
  accounts.push(send(&mut r,&mut s,&a,F::Confirm{token:p.token}).snapshot.unwrap().account.id);
 }
 let usd=accounts[0].clone();let eur=accounts[1].clone();
 let usd_original=normalize(serde_json::to_value(send(&mut r,&mut s,&a,F::Read{account:usd.clone()}).snapshot.unwrap()).unwrap());
 let reference=BrokerCredentialRef{owner:profile().user_id,id:"d".repeat(32),version:1};
 r.broker_credentials(&profile().key(),&a,Command::Set{reference:reference.clone(),secret:SecretInput::new(Zeroizing::new("SYNTHETIC_EUR_NOT_REAL".into())),confirmed:true},&Platform::default(),&mut s).unwrap();
 let mut source=r.broker_month_view(&profile().key(),&a).unwrap().source;
 let request=months::Request{id:"e".repeat(32),account:"U_SYN_EUR".into(),period:"2026-09".into(),query_id:"900001".into(),credential:reference,requested_ms:1};
 let lease=r.broker_month_begin_bound(&profile().key(),&a,request,&source,true).unwrap();
 r.broker_month_callback(&lease,Operation::Start).unwrap();r.broker_month_callback(&lease,Operation::Reference("123456789")).unwrap();
 let raw=br#"<FlexQueryResponse type="AF"><FlexStatements count="1"><FlexStatement accountId="U_SYN_EUR" fromDate="20260901" toDate="20260930"><AccountInformation accountId="U_SYN_EUR" currency="USD"/><ChangeInNAV accountId="U_SYN_EUR" fromDate="20260901" toDate="20260930" startingValue="1000" endingValue="1000"/><CashReport/><Trades/><OpenPositions/><CashTransactions><CashTransaction accountId="U_SYN_EUR" transactionID="EUR_DEP" type="Deposits/Withdrawals" currency="EUR" amount="25.5" dateTime="20260909;120000" description="ISOLATED EUR deposit"/><CashTransaction accountId="U_SYN_EUR" transactionID="EUR_WITH" type="Deposits/Withdrawals" currency="EUR" amount="-4.25" dateTime="20260910;120000" description="ISOLATED EUR withdrawal"/></CashTransactions><CorporateActions/></FlexStatement></FlexStatements></FlexQueryResponse>"#;
 r.broker_month_callback(&lease,Operation::Archive(raw)).unwrap();
 let raw_before=serde_json::to_value(&r.broker_month_view(&profile().key(),&a).unwrap().raw).unwrap();
 let raw_id=raw_before[0]["id"].as_str().unwrap().to_owned();
 let parsed=send(&mut r,&mut s,&a,F::BrokerMonthParsedRebuild{raw_id:raw_id.clone(),source:source.clone(),confirmed:true}).broker_month_parsed.unwrap();
 assert_eq!(parsed.source.cash_flows.len(),2);let parsed_json=serde_json::to_value(&parsed).unwrap();
 let mut cases=vec![];
 for (i,row) in parsed.source.cash_flows.iter().enumerate(){
  assert_eq!(row.money.currency,"EUR");assert_eq!(row.money.amount.to_string(),["25.5","-4.25"][i]);
  let mapping=json!({"account":eur,"offset_minutes":0,"boundary":"external","security":null,"evidence":"Human selected original EUR account and External; explicit UTC; no FX"});
  let before=send(&mut r,&mut s,&a,F::Read{account:eur.clone()}).snapshot.unwrap();
  let mut wrong=mapping.clone();wrong["account"]=json!(usd);
  let denied:Request=serde_json::from_value(json!({"action":"finance","key":profile().key(),"access_id":a,"operation":{"action":"broker_economic_preview","source":source,"raw_id":raw_id,"kind":"capital_flow","stable_id":row.stable_id,"mapping":wrong}})).unwrap();
  let denied=r.dispatch(denied,&mut s).unwrap();assert_eq!(denied.error.as_deref(),Some("BROKER_ECONOMIC_ACCOUNT_CURRENCY_TIME_MISMATCH"));assert!(denied.finance.is_none());
  a=r.dispatch(Request::Offline{key:profile().key()},&mut s).unwrap().access_id;source=r.broker_month_view(&profile().key(),&a).unwrap().source;
  let op=json!({"action":"broker_economic_preview","source":source,"raw_id":raw_id,"kind":"capital_flow","stable_id":row.stable_id,"mapping":mapping});
  let cancelled=wire(&mut r,&mut s,&a,op.clone()).broker_economic_preview.unwrap();
  assert_eq!(cancelled.provenance.record,*row);
  wire(&mut r,&mut s,&a,json!({"action":"broker_economic_cancel","source":source,"token":cancelled.token}));
  let after_cancel=send(&mut r,&mut s,&a,F::Read{account:eur.clone()}).snapshot.unwrap();
  assert_eq!(normalize(serde_json::to_value(&after_cancel).unwrap()),normalize(serde_json::to_value(&before).unwrap()));
  let p=wire(&mut r,&mut s,&a,op).broker_economic_preview.unwrap();
  let pending=json!({"owner":profile().user_id,"source":source,"preview":p});
  let sealed=checkpoint(&mut r,&mut s,&a,json!({"action":"save_economic_pending","expected_revision":i*2,"pending":pending}));
  assert_eq!(sealed["pending"],pending);
  let receipt=wire(&mut r,&mut s,&a,json!({"action":"broker_economic_confirm","source":source,"token":p.token,"confirmed":true})).broker_economic_receipt.unwrap();
  let duplicate=wire(&mut r,&mut s,&a,json!({"action":"broker_economic_confirm","source":source,"token":p.token,"confirmed":true})).broker_economic_receipt.unwrap();
  assert_eq!(serde_json::to_value(&receipt).unwrap(),serde_json::to_value(&duplicate).unwrap());
  let after=send(&mut r,&mut s,&a,F::Read{account:eur.clone()}).snapshot.unwrap();
  assert_eq!(after.view.cash.to_string(),["35.5","31.25"][i]);assert_eq!(after.cash_events.len(),before.cash_events.len()+1);
  let usd_after=normalize(serde_json::to_value(send(&mut r,&mut s,&a,F::Read{account:usd.clone()}).snapshot.unwrap()).unwrap());assert_eq!(usd_after,usd_original);
  drop(r);r=Runtime::open(base.clone(),keys.clone()).unwrap();a=r.dispatch(Request::Offline{key:profile().key()},&mut s).unwrap().access_id;source=r.broker_month_view(&profile().key(),&a).unwrap().source;
  let cold=wire(&mut r,&mut s,&a,json!({"action":"broker_economic_receipt","source":source,"event_id":p.token})).broker_economic_receipt.unwrap();assert_eq!(serde_json::to_value(&cold).unwrap(),serde_json::to_value(&receipt).unwrap());
  let cold_pending=checkpoint(&mut r,&mut s,&a,json!({"action":"read_economic_pending"}));assert_eq!(cold_pending["pending"],pending);
  let cold_after=send(&mut r,&mut s,&a,F::Read{account:eur.clone()}).snapshot.unwrap();assert_eq!(normalize(serde_json::to_value(&cold_after).unwrap()),normalize(serde_json::to_value(&after).unwrap()));
  let cold_parsed=send(&mut r,&mut s,&a,F::BrokerMonthParsedRead{raw_id:raw_id.clone(),source:source.clone()}).broker_month_parsed.unwrap();assert_eq!(serde_json::to_value(&cold_parsed).unwrap(),parsed_json);
  assert_eq!(serde_json::to_value(r.broker_month_view(&profile().key(),&a).unwrap().raw).unwrap(),raw_before);
  checkpoint(&mut r,&mut s,&a,json!({"action":"save_economic_pending","expected_revision":i*2+1,"pending":null}));
  cases.push(json!({"cash_preview":p,"receipt":receipt,"cold_receipt":cold,"pending_checkpoint":sealed,"cold_pending":cold_pending,"before":before,"after":after,"cold_after":cold_after,"usd_before":usd_original,"usd_after":usd_after,"cancelled_financial_exact":true}));
 }
 let dto=json!({"source_layer":"actual public Runtime wire / encrypted vault / cold EUR cashflow","source":source,"owner":profile().user_id,"parsed":parsed,"raw":raw_before,"accounts":send(&mut r,&mut s,&a,F::Accounts).accounts,"cases":cases,"fx_generated":false});
 if let Ok(path)=std::env::var("NANFENG_M3_STANDARD_NATIVE_FIXTURE_OUT"){std::fs::write(path,serde_json::to_vec_pretty(&dto).unwrap()).unwrap();}
 }).unwrap().join().unwrap();}
