//! Mixed signed PIL and partial paid corrections through actual Runtime Finance.
use super::*;
use nanfeng_storage::broker_economic_events::{Kind,Mapping};
fn d(v:&str)->nanfeng_core::decimal::DecimalValue{v.parse().unwrap()}
fn archive(r:&mut Runtime<Keys>,a:&str,s:&mut Service,request:&months::Request,index:usize,rows:&str)->(String,months::ParsedMonth){
 let source=r.broker_month_view(&profile().key(),a).unwrap().source;
 let mut request=request.clone();request.id=format!("{:032x}",5100+index);request.requested_ms=chrono::Utc::now().timestamp_millis();
 let lease=r.broker_month_begin_bound(&profile().key(),a,request,&source,true).unwrap();
 r.broker_month_callback(&lease,Operation::Start).unwrap();r.broker_month_callback(&lease,Operation::Reference("123456780")).unwrap();
 let raw=format!(r#"<FlexQueryResponse type="AF"><FlexStatements count="1"><FlexStatement accountId="U_SYN_DIV" fromDate="20260901" toDate="20260930"><AccountInformation accountId="U_SYN_DIV" currency="USD"/><ChangeInNAV accountId="U_SYN_DIV" fromDate="20260901" toDate="20260930" startingValue="1000" endingValue="809.25"/><CashReport/><Trades/><OpenPositions/><CashTransactions>{rows}</CashTransactions><CorporateActions/></FlexStatement></FlexStatements></FlexQueryResponse>"#);
 r.broker_month_callback(&lease,Operation::Archive(raw.as_bytes())).unwrap();
 let raw_id=r.broker_month_view(&profile().key(),a).unwrap().raw[0].id.clone();
 let parsed=send(r,a,F::BrokerMonthParsedRebuild{raw_id,source:source.clone(),confirmed:true},s).broker_month_parsed.unwrap();
 (source,parsed)
}
fn row(id:&str,kind:&str,amount:&str,date:&str)->String{format!(r#"<CashTransaction accountId="U_SYN_DIV" transactionID="{id}" type="{kind}" currency="USD" amount="{amount}" dateTime="{date}" conid="100700" symbol="SYN_DIV" description="ISOLATED SYNTHETIC independently reviewed signed source"/>"#)}
fn read(r:&mut Runtime<Keys>,a:&str,s:&mut Service,f:Box<returns::Frozen>)->Value{
 let declared=send(r,a,F::PortfolioReturnDeclaredDividendCash{id:f.id.clone()},s).portfolio_return_declared_dividend_cash.unwrap();
 let contribution=send(r,a,F::PortfolioReturnContribution{id:f.id.clone()},s).portfolio_return_contribution.unwrap();
 json!({"frozen":f,"declared":declared,"contribution":contribution})
}
fn deny(r:&mut Runtime<Keys>,a:&mut String,s:&mut Service,source:&str,draft:bridge::Draft,expected:Option<&str>){
 let denied=r.dispatch(Request::Finance{key:profile().key(),access_id:a.clone(),operation:Box::new(F::BrokerDividendPrepare{source:source.into(),draft:Box::new(draft)})},s).unwrap();
 assert!(denied.error.is_some()&&denied.finance.is_none());if let Some(expected)=expected{assert_eq!(denied.error.as_deref(),Some(expected));}
 *a=r.dispatch(Request::Offline{key:profile().key()},s).unwrap().access_id;
}
pub(super) fn run(r:&mut Runtime<Keys>,a:&mut String,s:&mut Service,paid:&bridge::Receipt,request:months::Request,account:String,mut query:returns::Query)->Readback{
 let general=std::env::args().any(|v|v=="--dividend-paid-general-period");
 if general{std::thread::scope(|scope|std::thread::Builder::new().name("native-general-fund-fixture".into()).stack_size(8*1024*1024).spawn_scoped(scope,||general_fund(r,a,s,&account,&mut query)).unwrap().join().unwrap());}
 if !general{
 let rows=row("PIL_MIX_CREDIT","Payment In Lieu Of Dividends","12.5","20260910;130000")+&row("PIL_MIX_DEBIT","Payment In Lieu Of Dividends","-2.25","20260911;130000");
 let (source,parsed)=archive(r,a,s,&request,0,&rows);assert_eq!(parsed.source.dividends.len(),2);
 let mapping=Mapping{account:account.clone(),offset_minutes:0,boundary:nanfeng_core::cash_analysis::FlowKind::Internal,security:paid.draft.mapping.security.clone(),evidence:"Human checked signed PIL source and original security, account, currency".into()};
 for record in &parsed.source.dividends{
  let p=send(r,a,F::BrokerEconomicPreview{source:source.clone(),raw_id:parsed.raw_id.clone(),kind:Kind::PaymentInLieu,stable_id:record.stable_id.clone(),mapping:mapping.clone()},s).broker_economic_preview.unwrap();
  drop(send(r,a,F::BrokerEconomicConfirm{source:source.clone(),token:p.token.clone(),confirmed:true},s));
  let receipt=send(r,a,F::BrokerEconomicReceipt{source:source.clone(),event_id:p.token.clone()},s).broker_economic_receipt.unwrap();assert_eq!(receipt.provenance.record,*record);
 }
 }
 query.summary.known_ms=chrono::Utc::now().timestamp_millis();let f=frozen(r,a,s,query.clone());let old=read(r,a,s,f);
 assert_eq!(old["frozen"]["report"]["result"]["money_pnl"],if general{"7.75"}else{"18"});
 let canonical=send(r,a,F::DividendReceiptView{account:account.clone(),business_ms:query.summary.at_ms},s).dividend_receipt_view.unwrap();let canonical=canonical.choices.iter().find_map(|c|c.paid_receipt.as_ref()).unwrap();assert_eq!(canonical.receipt,paid.association);let original_token=canonical.token.clone();
 let mut matrix=json!({"old":old});let mut last_receipt=None;let mut last_token=String::new();let mut last_source=String::new();
   for (index,rows) in [(70,row("PARTIAL_WRONG_CONID","Dividends","-3.25","20260911;120000").replace("conid=\"100700\"","conid=\"100701\"")),(71,row("PARTIAL_WRONG_CURRENCY","Dividends","-3.25","20260911;120000").replace("currency=\"USD\"","currency=\"EUR\""))]{
    let (source,parsed)=archive(r,a,s,&request,index,&rows);let mut wrong=paid.draft.clone();wrong.cash_root=paid.association.cash_root.clone();wrong.net=d("-3.25");wrong.cash_mode=Some(bridge::CashMode::CorrectionOfPaidReceipt{receipt_token:original_token.clone()});wrong.raw_id=parsed.raw_id;wrong.stable_id=parsed.source.dividends[0].stable_id.clone();deny(r,a,s,&source,wrong,None);
   }
 for (i,(amount,date,cash,pnl,dividend)) in [("-3.25","20260911;120000","814.75","14.75","5.5"),("-5.5","20260920;120000","809.25","9.25","0"),("-0.01","20260921;120000","809.25","9.25","0")].into_iter().enumerate(){
  let (source,parsed)=archive(r,a,s,&request,i+1,&row(&format!("PARTIAL_MIX_{i}"),"Dividends",amount,date));
  let mut draft=paid.draft.clone();draft.raw_id=parsed.raw_id.clone();draft.stable_id=parsed.source.dividends[0].stable_id.clone();draft.cash_root=paid.association.cash_root.clone();draft.net=d(amount);draft.cash_mode=Some(bridge::CashMode::CorrectionOfPaidReceipt{receipt_token:original_token.clone()});
  let before=send(r,a,F::Read{account:account.clone()},s).snapshot.unwrap();
  if i==0{
   let mut wrong=draft.clone();wrong.cash_root="f".repeat(32);deny(r,a,s,&source,wrong,Some("BROKER_DIVIDEND_CORRECTION_ORIGINAL_SCOPE_MISMATCH"));
   let mut wrong=draft.clone();wrong.gross=d("11");let fresh=r.broker_month_view(&profile().key(),a).unwrap().source;deny(r,a,s,&fresh,wrong,Some("BROKER_DIVIDEND_CORRECTION_ORIGINAL_PAYMENT_CHANGED"));
   let mut wrong=draft.clone();wrong.cash_mode=Some(bridge::CashMode::CorrectionOfPaidReceipt{receipt_token:"a".repeat(64)});let fresh=r.broker_month_view(&profile().key(),a).unwrap().source;deny(r,a,s,&fresh,wrong,Some("BROKER_DIVIDEND_CORRECTION_ORIGINAL_PAID_RECEIPT_MISSING"));
   let p=send(r,a,F::Preview{input:nanfeng_storage::ledger_workflow::Input::Account{label:"ISOLATED other existing USD account".into(),opening:d("0"),opening_ms:query.from_ms-1,evidence:"Wrong-account refusal fixture only".into()},currency:Some("USD".into()),listing:None},s).preview.unwrap();let other=send(r,a,F::Confirm{token:p.token},s).snapshot.unwrap().account.id;
   let mut wrong=draft.clone();wrong.mapping.account=other;let fresh=r.broker_month_view(&profile().key(),a).unwrap().source;deny(r,a,s,&fresh,wrong,None);
   assert_eq!(send(r,a,F::Read{account:account.clone()},s).snapshot.unwrap().cash_events,before.cash_events);
  }
  let source=r.broker_month_view(&profile().key(),a).unwrap().source;
  if i==2{deny(r,a,s,&source,draft,Some("BROKER_DIVIDEND_CORRECTION_EXCEEDS_ORIGINAL_PAID_NET"));assert_eq!(send(r,a,F::Read{account:account.clone()},s).snapshot.unwrap().cash_events,before.cash_events);break;}
  let p=send(r,a,F::BrokerDividendPrepare{source:source.clone(),draft:Box::new(draft)},s).broker_dividend_preview.unwrap();last_token=p.token.clone();
  assert_eq!(p.association.receipt,paid.association);drop(send(r,a,F::BrokerDividendConfirm{source:source.clone(),token:p.token.clone(),confirmed:true},s));
  let correction=send(r,a,F::BrokerDividendReceipt{source:source.clone(),token:p.token.clone()},s).broker_dividend_receipt.unwrap();assert_eq!(correction.association,paid.association);
  assert_eq!(serde_json::to_value(send(r,a,F::BrokerDividendConfirm{source:source.clone(),token:p.token,confirmed:true},s).broker_dividend_receipt.unwrap()).unwrap(),serde_json::to_value(&correction).unwrap());
  let after=send(r,a,F::Read{account:account.clone()},s).snapshot.unwrap();assert_eq!(after.view.cash,d(if general{if i==0{"804.5"}else{"799"}}else{cash}));assert_eq!(after.cash_events.len(),before.cash_events.len()+1);assert_eq!(&after.cash_events[..before.cash_events.len()],before.cash_events.as_slice());assert_eq!(after.trades,before.trades);
  query.summary.known_ms=chrono::Utc::now().timestamp_millis();let f=frozen(r,a,s,query.clone());let wire=read(r,a,s,f);
  let expected=if general{if i==0{"4.5"}else{"-1"}}else{pnl};
  assert_eq!(wire["frozen"]["report"]["result"]["money_pnl"],expected);assert_eq!(wire["declared"]["total"],dividend);
  let attr=if general{&wire["contribution"]["general_mixed_factors"]["accounts"]}else{&wire["contribution"]["security_attribution"]};assert!(attr["issue"].is_null(),"Selected account attribution issue: {}",attr["issue"]);assert_eq!(attr["version"],"frozen-security-cash-additive-v3-paid-dividend-correction");assert_eq!(attr["dividend"],dividend);assert_eq!(attr["total"],expected);
  if general{let g=&wire["contribution"]["general_mixed_factors"];assert!(g["issue"].is_null(),"General factor issue: {}",g["issue"]);assert_eq!(g["accounts"]["version"],"frozen-security-cash-additive-v3-paid-dividend-correction");assert_eq!(g["total"],expected);assert_eq!(g["accounts"]["paid_dividend_corrections"],attr["paid_dividend_corrections"]);}else{assert_eq!(attr["payment_in_lieu"],"10.25");assert_eq!(attr["payment_in_lieu_items"].as_array().unwrap().len(),2);}
  let proofs=wire["declared"]["paid_dividend_corrections"].as_array().unwrap();assert_eq!(proofs.len(),i+1);for proof in proofs{assert_eq!(proof["paid_receipt"],serde_json::to_value(&paid.association).unwrap());assert_eq!(proof["original_paid_token"],original_token);assert_eq!(proof["cumulative_negative_native_amount"],if i==0{"-3.25"}else{"-8.75"});}
  matrix[if i==0{"first"}else{"full"}]=wire;last_receipt=Some(serde_json::to_value(correction).unwrap());last_source=source;
 }
 let mut narrow=query.clone();narrow.from_ms=nanfeng_core::broker_cash_time::utc_ms("20260912;000000",0).unwrap();narrow.summary.known_ms=chrono::Utc::now().timestamp_millis();let f=frozen(r,a,s,narrow);let selected=read(r,a,s,f);
 assert_eq!(selected["declared"]["total"],"-5.5");assert_eq!(selected["declared"]["items"].as_array().unwrap().len(),1);assert_eq!(selected["declared"]["paid_dividend_corrections"][0]["cumulative_negative_native_amount"],"-5.5");assert_eq!(selected["contribution"]["status"],"not_available");assert!(selected["frozen"]["report"]["result"]["money_pnl"].is_null());matrix["narrow"]=selected;
 let full=matrix["full"].clone();let wire=json!({"producer":"mobile-runtime","valuation_fixture_producer":"storage-ledger-sdk","frozen":full["frozen"],"declared":full["declared"],"contribution":full["contribution"],"mixed_period_matrix":matrix,"general_paid_period":general,"writer_all_history_excess_refused":true});verify(r,a,s,&wire);
 Readback{source:last_source,token:last_token,correction:last_receipt.unwrap(),wire}
}
pub(super) fn verify(r:&mut Runtime<Keys>,a:&str,s:&mut Service,wire:&Value){
 let Some(matrix)=wire.get("mixed_period_matrix") else{return;};
 for name in ["old","first","full","narrow"]{let v=&matrix[name];let id=v["frozen"]["id"].as_str().unwrap().to_string();assert_eq!(serde_json::to_value(send(r,a,F::PortfolioReturnById{id:id.clone()},s).portfolio_return_frozen.unwrap()).unwrap(),v["frozen"]);assert_eq!(serde_json::to_value(send(r,a,F::PortfolioReturnDeclaredDividendCash{id:id.clone()},s).portfolio_return_declared_dividend_cash.unwrap()).unwrap(),v["declared"]);assert_eq!(serde_json::to_value(send(r,a,F::PortfolioReturnContribution{id},s).portfolio_return_contribution.unwrap()).unwrap(),v["contribution"]);}
}
fn general_fund(r:&mut Runtime<Keys>,a:&str,s:&mut Service,account:&str,q:&mut returns::Query){
 use nanfeng_storage::identity_fund_orders::{Draft,Preview};
 let profile=send(r,a,F::FundAccountConfigure{platform:nanfeng_core::fund_platforms::FundPlatform::Southern,account_id:None,label:"ISOLATED unchanged USD fund".into(),enabled:true,reason:"Synthetic complete general scope".into(),confirmed:true},s).fund_profile.unwrap();
 let at=q.from_ms;
 let raw=|at|serde_json::to_vec(&json!({"version":2,"source_method":"manual_transcription","fund_code":"SYNMIX001","currency":"USD","scope":"single_fund_position","shares":"10","nav":"1","as_of_ms":at,"nav_date_ms":at,"disclosure_date_ms":at,"status":"confirmed","source":"Independent unchanged synthetic fund source"})).unwrap();
 let opening=send(r,a,F::FundArchive{profile_id:profile.id.clone(),name:"isolated-opening.json".into(),raw:raw(at),authorized:true},s).fund_file.unwrap();
 let p=send(r,a,F::FundPrepare{file_id:opening.id.clone()},s).fund_preview.unwrap();send(r,a,F::FundConfirm{token:p.token,confirmed:true},s);
 let p=send(r,a,F::FundOrderPrepare{draft:Draft{statement_id:opening.id,kind:nanfeng_core::fund_orders::FundOrderKind::OpeningPosition,currency:"USD".into(),amount:Some(d("10")),shares:Some(d("10")),order_ms:at,estimate:None,estimate_ms:None,reason:"Independent original book cost".into(),distribution_ref:None,corrects:None}},s).fund_order_preview.unwrap();
 let id=match &p{Preview::Candidate(v)=>v.order.id.clone(),_=>panic!("Expected original opening order")};let token=p.id().to_string();
 send(r,a,F::FundOrderFinish{token,publish:true,confirmed:true},s);
 let raw_confirmation=serde_json::to_vec(&json!({"order_id":id,"shares":"10","value":"10","nav":"1","confirmation_ms":at,"nav_ms":at,"disclosure_ms":at,"status":"confirmed"})).unwrap();
 let file=send(r,a,F::FundConfirmationArchive{order_id:id,name:"isolated-opening-confirmation.json".into(),raw:raw_confirmation,authorized:true},s).fund_confirmation_file.unwrap();
 let p=send(r,a,F::FundConfirmationPrepare{file_id:file.id},s).fund_order_preview.unwrap();assert!(matches!(p,Preview::Confirmation(_)));let token=p.id().to_string();
 send(r,a,F::FundOrderFinish{token,publish:true,confirmed:true},s);
 let closing=send(r,a,F::FundArchive{profile_id:profile.id,name:"isolated-closing.json".into(),raw:raw(q.summary.at_ms),authorized:true},s).fund_file.unwrap();let p=send(r,a,F::FundPrepare{file_id:closing.id},s).fund_preview.unwrap();send(r,a,F::FundConfirm{token:p.token,confirmed:true},s);
 let group=send(r,a,F::SummaryScopeView,s).summary_scope_inventory.unwrap().groups[0].group.id.clone();
 let p=send(r,a,F::SummaryScopePrepare{draft:nanfeng_storage::fund_portfolio::Draft{label:"ISOLATED actual general fund and security account".into(),cash_accounts:vec![account.into()],groups:vec![group],reason:"Human selected complete independent fund and account scope".into()}},s).summary_scope_preview.unwrap();
 q.summary.fund_scope.as_mut().unwrap().id=send(r,a,F::SummaryScopeFinish{token:p.id,publish:true,confirmed:true},s).summary_scope.unwrap().id;
}
