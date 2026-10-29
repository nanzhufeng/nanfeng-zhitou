use super::*;
use crate::ledger::Request as F;
use crate::broker_flex_http::Failure;
fn send(open:&mut public_source_fixture::Opened,operation:F)->Value{
 let response=open.runtime.dispatch(Request::Finance{key:profile().key(),access_id:open.access.clone(),operation:Box::new(operation)},&mut open.service).unwrap();
 assert!(response.error.is_none(),"public finance operation failed");serde_json::to_value(response.finance.unwrap()).unwrap()
}
fn finance(open:&mut public_source_fixture::Opened)->Value{
 let account=open.account.clone();let mut value=send(open,F::Read{account});
 assert!(value["snapshot"]["as_of_ms"].is_i64());value["snapshot"]["as_of_ms"]=json!(0);
 // recent_receipt(now) reprojects the committed account at the read clock too;
 // its token/committed state and all projected financial fields remain exact.
 assert!(value["receipt"]["result"]["as_of_ms"].is_i64());value["receipt"]["result"]["as_of_ms"]=json!(0);value
}
fn view(open:&mut public_source_fixture::Opened)->Value{serde_json::to_value(open.runtime.broker_month_view(&profile().key(),&open.access).unwrap()).unwrap()}
fn page(open:&mut public_source_fixture::Opened,cursor:&str,source:&str)->Value{serde_json::to_value(open.runtime.broker_month_history(&profile().key(),&open.access,cursor,source).unwrap()).unwrap()}
fn exact(a:&Value,b:&Value){assert_eq!(a["jobs"],b["jobs"]);assert_eq!(a["raw"],b["raw"]);assert_eq!(a["has_more"],b["has_more"]);}
pub(super) fn run(){
 let mut open=public_source_fixture::open();let key=profile().key();
 let auto=nanfeng_storage::broker_auto::Config{enabled:true,account:"U_SYN_NATIVE_REVIEW".into(),query_id:"900001".into(),credential:open.reference.clone()};
 assert!(open.runtime.broker_auto_settings(&key,&open.access,Some((0,auto.clone()))).is_err(),"auto cannot start before a successful parsed connection");
 let original=br#"<FlexQueryResponse type="AF"><FlexStatements count="1"><FlexStatement accountId="U_SYN_NATIVE_REVIEW" fromDate="20260901" toDate="20260930"><AccountInformation accountId="U_SYN_NATIVE_REVIEW" currency="USD"/><ChangeInNAV accountId="U_SYN_NATIVE_REVIEW" fromDate="20260901" toDate="20260930" startingValue="1000" endingValue="999.5"/><CashReport/><Trades/><OpenPositions/><CashTransactions><CashTransaction accountId="U_SYN_NATIVE_REVIEW" transactionID="OLD_FEE" type="Other Fees" currency="USD" amount="0.25" dateTime="20260910;120000" description="ISOLATED synthetic legacy fee refund"/><CashTransaction accountId="U_SYN_NATIVE_REVIEW" transactionID="NEXT_FEE" type="Other Fees" currency="USD" amount="-0.75" dateTime="20260910;120000" description="ISOLATED synthetic distinct fee"/></CashTransactions><CorporateActions/></FlexStatement></FlexStatements></FlexQueryResponse>"#;
 let versions=[original.to_vec(),String::from_utf8(original.to_vec()).unwrap().replace("-0.75","-0.70").into_bytes(),String::from_utf8(original.to_vec()).unwrap().replace("-0.75","-0.65").into_bytes()];
 let mut inserted=Vec::new();
 for i in 0..205{
  let request=months::Request{id:format!("{:032x}",i+1000),account:"U_SYN_NATIVE_REVIEW".into(),period:"2026-09".into(),query_id:"900001".into(),credential:open.reference.clone(),requested_ms:1};
  inserted.push(request.id.clone());
  let lease=open.runtime.broker_month_begin_bound(&key,&open.access,request,&open.source,true).unwrap();
  open.runtime.broker_month_callback(&lease,Operation::Start).unwrap();
  open.runtime.broker_month_callback(&lease,Operation::Reference("123456789")).unwrap();
  open.runtime.broker_month_callback(&lease,Operation::Archive(&versions[if i<3{i}else{0}])).unwrap();
 }
 assert!(open.runtime.broker_auto_settings(&key,"wrong",Some((0,auto.clone()))).is_err());
 let mut wrong=auto.clone();wrong.query_id="999999".into();assert!(open.runtime.broker_auto_settings(&key,&open.access,Some((0,wrong))).is_err(),"another query is not a verified connection");
 assert_eq!(open.runtime.broker_auto_settings(&key,&open.access,Some((0,auto))).unwrap().revision,1);
 let initial=view(&mut open);open.source=initial["source"].as_str().unwrap().to_string();assert_eq!(initial["jobs"].as_array().unwrap().len(),100);assert_eq!(initial["has_more"],true);
 let source=initial["source"].as_str().unwrap().to_string();
 let cursor=initial["jobs"][99]["request"]["id"].as_str().unwrap().to_string();
 let middle=page(&mut open,&cursor,&source);assert_eq!(middle["jobs"].as_array().unwrap().len(),100);assert_eq!(middle["has_more"],true);
 let next=middle["jobs"][99]["request"]["id"].as_str().unwrap().to_string();
 let oldest=page(&mut open,&next,&source);assert_eq!(oldest["jobs"].as_array().unwrap().len(),5);assert_eq!(oldest["has_more"],false);
 let last=oldest["jobs"][4]["request"]["id"].as_str().unwrap().to_string();let empty=page(&mut open,&last,&source);assert_eq!(empty["jobs"],json!([]));assert_eq!(empty["raw"],json!([]));assert_eq!(empty["has_more"],false);
 let observed:Vec<String>=[&initial,&middle,&oldest].into_iter().flat_map(|v|v["jobs"].as_array().unwrap().iter().map(|j|j["request"]["id"].as_str().unwrap().to_string())).collect();
 inserted.reverse();assert_eq!(observed,inserted,"same millisecond and legal identical requests must not disappear");
 assert_eq!(initial["raw"].as_array().unwrap().len(),1,"shared same-Hash Raw stays deduplicated");
 assert_eq!(oldest["raw"].as_array().unwrap().len(),3);
 let mut archived=Vec::new();
 for raw in oldest["raw"].as_array().unwrap(){
  let id=raw["id"].as_str().unwrap().to_string();
  let display=send(&mut open,F::BrokerMonthStatementRead{raw_id:id.clone(),source:source.clone()});
  assert_eq!(display["broker_statement"]["raw_sha256"],raw["sha256"]);
  assert!(send(&mut open,F::BrokerMonthParsedRead{raw_id:id.clone(),source:source.clone()})["broker_month_parsed"].is_null());
  let parsed=send(&mut open,F::BrokerMonthParsedRebuild{raw_id:id.clone(),source:source.clone(),confirmed:true});
  let read=send(&mut open,F::BrokerMonthParsedRead{raw_id:id.clone(),source:source.clone()});
  assert_eq!(parsed["broker_month_parsed"],read["broker_month_parsed"]);assert_eq!(read["broker_month_parsed"]["raw_sha256"],raw["sha256"]);
  archived.push(read["broker_month_parsed"].clone());
 }
 let before=finance(&mut open);
 assert!(matches!(open.runtime.broker_month_history(&key,&open.access,&"f".repeat(32),&source),Err(Failure::InvalidCursor)));
 assert!(matches!(open.runtime.broker_month_history(&key,&open.access,"bad",&source),Err(Failure::InvalidCursor)));
 assert!(matches!(open.runtime.broker_month_history(&key,"wrong",&cursor,&source),Err(Failure::CancelledOrStale)));
 assert!(matches!(open.runtime.broker_month_history(&"f".repeat(32),&open.access,&cursor,&source),Err(Failure::CancelledOrStale)));
 assert!(matches!(open.runtime.broker_month_history(&key,&open.access,&cursor,&"0".repeat(64)),Err(Failure::CancelledOrStale)));
 // Create a real other-owner task through the same public authentication/journal.
 struct Other;
 impl Transport for Other{fn post(&mut self,path:&str,_:Value,_:Option<&str>)->Result<Value,String>{let mut p=profile();p.user_id="e".repeat(32);let mut v=serde_json::to_value(p).unwrap();if path=="/login"{v["token"]=json!("other-synthetic-only")}Ok(v)}}
 let mut other=Other;let other_reply=open.runtime.dispatch(login(),&mut other).unwrap();assert!(other_reply.error.is_none());
 let other_key="1".repeat(32)+"-"+&"e".repeat(32);let other_access=other_reply.access_id;
 let other_ref=BrokerCredentialRef{owner:"e".repeat(32),id:"a".repeat(32),version:1};
 open.runtime.broker_credentials(&other_key,&other_access,Command::Set{reference:other_ref.clone(),secret:SecretInput::new(Zeroizing::new("OTHER_SYNTHETIC_ONLY".into())),confirmed:true},&Platform::default(),&mut other).unwrap();
 let other_source=open.runtime.broker_month_view(&other_key,&other_access).unwrap().source;
 let foreign="b".repeat(32);
 open.runtime.broker_month_begin_bound(&other_key,&other_access,months::Request{id:foreign.clone(),account:"U_OTHER".into(),period:"2026-09".into(),query_id:"900001".into(),credential:other_ref,requested_ms:1},&other_source,true).unwrap();
 let own_reply=open.runtime.dispatch(login(),&mut open.service).unwrap();assert!(own_reply.error.is_none());open.access=own_reply.access_id;
 let own_source=view(&mut open)["source"].as_str().unwrap().to_string();
 assert!(matches!(open.runtime.broker_month_history(&key,&open.access,&foreign,&own_source),Err(Failure::InvalidCursor)));
 assert_eq!(finance(&mut open),before,"history and owner switch must not mutate financial records");
 let same=page(&mut open,&next,&own_source);exact(&oldest,&same);
 open.runtime.dispatch(Request::Logout,&mut open.service).unwrap();
 assert!(open.runtime.broker_month_history(&key,&open.access,&cursor,&own_source).is_err());
 drop(open.runtime);
 open.runtime=Runtime::open(open.base.clone(),open.keys.clone()).unwrap();
 let login_reply=open.runtime.dispatch(login(),&mut open.service).unwrap();assert!(login_reply.error.is_none());open.access=login_reply.access_id;
 let cold_initial=view(&mut open);let cold_source=cold_initial["source"].as_str().unwrap().to_string();exact(&initial,&cold_initial);
 let cold_oldest=page(&mut open,&next,&cold_source);exact(&oldest,&cold_oldest);assert_eq!(finance(&mut open),before);
 for parsed in &archived{let read=send(&mut open,F::BrokerMonthParsedRead{raw_id:parsed["raw_id"].as_str().unwrap().into(),source:cold_source.clone()});assert_eq!(&read["broker_month_parsed"],parsed);}
 // Raw bytes are checked in the actual storage reader before parsing; all version
 // hashes and immutable task/Raw DTOs are exact across pages and cold reopen.
 let dto=json!({"owner":profile().user_id,"initial":initial,"middle":middle,"oldest":oldest,"empty":empty,"cold_initial":cold_initial,"cold_oldest":cold_oldest,"parsed":archived,"finance":before,"sameMillisecondDistinctTasks":205,"foreignCursorDenied":true,"oldGrantDenied":true,"sourceDenied":true,"providerInvokedByHistory":false,"observedTimeExcludedOnly":true});
 let path=std::env::var("NANFENG_M3_STANDARD_NATIVE_FIXTURE_OUT").unwrap();std::fs::write(path,serde_json::to_vec_pretty(&dto).unwrap()).unwrap();
 println!("Native bounded monthly history: 205 tasks, 100/100/5/0 pages, owner/source/grant/cold/immutable Raw and financial preservation passed; no Android IPC or real IBKR.");
}
