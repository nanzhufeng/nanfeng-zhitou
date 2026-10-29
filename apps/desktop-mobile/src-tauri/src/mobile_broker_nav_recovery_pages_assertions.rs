//! Public synthetic month revisions -> real backup -> cold authenticated pages.
use super::*;
use crate::ledger::{Request as F,Response as Finance};
use nanfeng_storage::{broker_economic_events::{Kind,Mapping},ledger_workflow::Input};
use nanfeng_core::cash_analysis::FlowKind;
use sha2::{Digest,Sha256};
fn hash(bytes:&[u8])->String{format!("{:x}",Sha256::digest(bytes))}
fn send(f:&mut public_source_fixture::Opened,operation:F)->Finance{
 let r=f.runtime.dispatch(Request::Finance{key:profile().key(),access_id:f.access.clone(),operation:Box::new(operation)},&mut f.service).unwrap();
 assert!(r.error.is_none(),"public NAV page operation rejected: {:?}",r.error);*r.finance.unwrap()
}
fn snapshot(f:&mut public_source_fixture::Opened)->Value{
 let account=f.account.clone();let s=send(f,F::Read{account}).snapshot.unwrap();assert_eq!(s.view.cash.to_string(),"1000.25");assert_eq!(s.account.opening.to_string(),"1000");
 let mut v=serde_json::to_value(s).unwrap();assert!(v["as_of_ms"].as_i64().is_some());v.as_object_mut().unwrap().remove("as_of_ms");v
}
fn page(f:&mut public_source_fixture::Opened,after:Option<String>)->Finance{
 let op=serde_json::from_value(json!({"action":"broker_nav_recovered_list","after":after})).unwrap();send(f,op)
}
fn persisted(f:&mut public_source_fixture::Opened,workspace:Option<String>)->Vec<Value>{
 // Close the exact selected encrypted database before the SDK read-only audit;
 // then explicitly restore that selection. Never reopen a default vault by accident.
 let location=send(f,F::Accounts).location;assert!(std::path::Path::new(&location).starts_with(f.root.path()));send(f,F::Close);
 let mut vault=nanfeng_storage::managed::ManagedVault::open(std::path::Path::new(&location),f.keys.clone()).unwrap();
 let rows:Vec<(String,String,String,String,String,String)>=vault.database().read(|cn|{
  let mut s=cn.prepare("SELECT owner,id,raw_id,input_sha,receipt,sha FROM broker_nav_comparison ORDER BY owner,id")?;
  let rows=s.query_map([],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?)))?.collect::<Result<Vec<_>,_>>()?;Ok(rows)
 }).unwrap();let mut result=Vec::new();
 for (owner,id,raw_id,input_sha,receipt,sha) in rows{
  assert_eq!(owner,profile().user_id);assert_eq!(hash(receipt.as_bytes()),sha);
  let raw=months::read_raw(vault.database(),&owner,&raw_id).unwrap();let metadata=months::metadata(vault.database(),&owner,&raw_id).unwrap().unwrap();assert_eq!(metadata.sha256,hash(&raw));
  result.push(json!({"owner":owner,"id":id,"raw_id":raw_id,"input_sha":input_sha,"receipt":serde_json::from_str::<Value>(&receipt).unwrap(),"receipt_bytes":receipt,"receipt_sha":sha,"raw":std::str::from_utf8(&raw).unwrap(),"metadata":metadata}));
 }
 drop(vault);authorize(f);let opened=send(f,F::RecoveryOpen{workspace:workspace.clone()});assert_eq!(opened.location,location);assert_eq!(opened.readonly,workspace.is_some());result
}
fn reject(f:&mut public_source_fixture::Opened,key:String,access:String,op:Value,expected:&str)->String{
 let r=f.runtime.dispatch(Request::Finance{key,access_id:access,operation:Box::new(serde_json::from_value(op).unwrap())},&mut f.service).unwrap();
 assert!(r.finance.is_none());assert_eq!(r.error.as_deref(),Some(expected));r.error.unwrap()
}
fn authorize(f:&mut public_source_fixture::Opened){
 let r=f.runtime.dispatch(login(),&mut f.service).unwrap();assert!(r.error.is_none());assert_eq!(r.profile.unwrap().user_id,profile().user_id);f.access=r.access_id;
 f.source=f.runtime.broker_month_view(&profile().key(),&f.access).unwrap().source;
}
fn cold(f:public_source_fixture::Opened)->public_source_fixture::Opened{
 let public_source_fixture::Opened{root,base,keys,runtime,service,access,source,account,reference}=f;
 drop(runtime);let runtime=Runtime::open(base.clone(),keys.clone()).unwrap();
 let mut f=public_source_fixture::Opened{root,base,keys,runtime,service,access,source,account,reference};authorize(&mut f);f
}
struct OtherService;
impl Transport for OtherService{
 fn post(&mut self,path:&str,_body:Value,token:Option<&str>)->Result<Value,String>{
  let mut p=profile();p.user_id="4".repeat(32);p.username="other-isolated".into();p.email="other-isolated@example.test".into();
  if path=="/session"{assert_eq!(token,Some("other-isolated-secret"));}
  let mut v=serde_json::to_value(p).unwrap();if path=="/login"{v["token"]=json!("other-isolated-secret");}Ok(v)
 }
}
fn run_inner(){
 let mut f=public_source_fixture::open();let mut generated=Vec::new();let mut baseline=None;let mut scope_id=String::new();
 let d=|s:&str|s.parse::<nanfeng_core::decimal::DecimalValue>().unwrap();
 for i in 0..101u32{
  let job_id=format!("{:032x}",0x1000+i);let command_id=format!("{:032x}",0x2000+i);
  let request=months::Request{id:job_id.clone(),account:"U_SYN_NATIVE_REVIEW".into(),period:"2026-09".into(),query_id:"900001".into(),credential:f.reference.clone(),requested_ms:chrono::Utc::now().timestamp_millis()};
  let lease=f.runtime.broker_month_begin_bound(&profile().key(),&f.access,request,&f.source,true).unwrap();
  f.runtime.broker_month_callback(&lease,Operation::Start).unwrap();f.runtime.broker_month_callback(&lease,Operation::Reference(&format!("123456{:03}",i))).unwrap();
  // 101 distinct immutable revisions of one historical month, not 101 months.
  // Missing NAV components stay Unknown; no source-completeness checkbox upgrade.
  let ending=format!("{}.{:02}",1000+(i+1)/100,(i+1)%100);
  let raw=format!(r#"<FlexQueryResponse type="AF"><FlexStatements count="1"><FlexStatement accountId="U_SYN_NATIVE_REVIEW" fromDate="20260901" toDate="20260930"><AccountInformation accountId="U_SYN_NATIVE_REVIEW" currency="USD"/><ChangeInNAV accountId="U_SYN_NATIVE_REVIEW" fromDate="20260901" toDate="20260930" startingValue="1000" endingValue="{ending}"/><CashReport/><Trades/><OpenPositions/><CashTransactions><CashTransaction accountId="U_SYN_NATIVE_REVIEW" transactionID="PAGE_MAPPING_FEE" type="Other Fees" currency="USD" amount="0.25" dateTime="20260910;120000" description="ISOLATED synthetic explicitly confirmed mapping fee"/></CashTransactions><CorporateActions/></FlexStatement></FlexStatements></FlexQueryResponse>"#);
  f.runtime.broker_month_callback(&lease,Operation::Archive(raw.as_bytes())).unwrap();
  let view=f.runtime.broker_month_view(&profile().key(),&f.access).unwrap();f.source=view.source;
  let raw_id=view.jobs.iter().find(|j|j.request.id==job_id).unwrap().raw_id.clone().unwrap();
  let current_source=f.source.clone();let parsed=send(&mut f,F::BrokerMonthParsedRebuild{raw_id:raw_id.clone(),source:current_source.clone(),confirmed:true}).broker_month_parsed.unwrap();
  assert_eq!(parsed.source.nav_snapshots.len(),1);let record=parsed.source.nav_snapshots[0].clone();
  assert_eq!(record.starting.amount,d("1000"));assert_eq!(record.ending.amount,d(&ending));assert!(!parsed.source.complete_numeric_schema_verified);
  if i==0{
   let mapping=Mapping{account:f.account.clone(),offset_minutes:0,boundary:FlowKind::Internal,security:None,evidence:"Public synthetic source/account mapping; no SQL relation injection".into()};
   let stable_id=parsed.source.fees[0].stable_id.clone();
   // No legacy same-clock event set exists in this fresh public fixture.
   // Use the original normal first-source economic preview/confirmation path.
   let p=send(&mut f,F::BrokerEconomicPreview{raw_id:raw_id.clone(),source:current_source.clone(),kind:Kind::Fee,stable_id,mapping}).broker_economic_preview.unwrap();assert_eq!(p.projected_cash.to_string(),"1000.25");
   send(&mut f,F::BrokerEconomicConfirm{source:current_source.clone(),token:p.token,confirmed:true});
   let own=f.account.clone();let p=send(&mut f,F::SummaryScopePrepare{draft:nanfeng_storage::fund_portfolio::Draft{label:"Synthetic recovered NAV pages".into(),cash_accounts:vec![own],groups:vec![],reason:"Explicit one-account scope; missing source fields remain Unknown".into()}}).summary_scope_preview.unwrap();
   scope_id=send(&mut f,F::SummaryScopeFinish{token:p.id,publish:true,confirmed:true}).summary_scope.unwrap().id;
   baseline=Some(snapshot(&mut f));
  }
  let mapping=json!({"source_account":record.account,"scope_id":scope_id,"account_links":[{"account":f.account,"source_account":record.account,"evidence":"Original public fee confirmation owns source/account relation"}],"starting_boundary":"period_open","start_local":"20260901;000000","end_local":"20260930;230000","start_offset":0,"end_offset":0,"market_offset":0,"valuation_policy":"fund_assets_v3","market_max_age_ms":86400000,"fx_max_age_ms":86400000,"fund_nav_max_age_ms":86400000,"position_links":[],"full_scope_confirmed":true,"evidence":"Explicit selected local scope only; incomplete Statement stays Unknown"});
  let source=f.source.clone();let comparison=send(&mut f,F::BrokerNavCompare{source,raw_id:raw_id.clone(),stable_id:record.stable_id.clone(),command_id:command_id.clone(),mapping:serde_json::from_value(mapping.clone()).unwrap(),confirmed:true}).broker_nav_comparison.unwrap();
  assert_eq!(comparison.receipt.id,command_id);assert_eq!(comparison.receipt.owner,profile().user_id);assert_eq!(comparison.receipt.raw_id,raw_id);assert_eq!(comparison.receipt.raw_sha256,hash(raw.as_bytes()));assert_eq!(comparison.receipt.status,"unknown");
  assert!(!comparison.receipt.coverage.as_ref().unwrap().nav_components_complete);assert!(serde_json::to_value(&comparison.receipt.mapping).unwrap()==mapping,"original mapping preserved");
  let receipt=serde_json::to_value(&comparison.receipt).unwrap();let receipt_bytes=serde_json::to_vec(&comparison.receipt).unwrap();
  // Original persisted input commitment, independently bound to wire input tuple.
  let input_sha=hash(&serde_json::to_vec(&(raw_id.as_str(),record.stable_id.as_str(),&comparison.receipt.mapping)).unwrap());
  generated.push(json!({"owner":profile().user_id,"id":command_id,"raw_id":raw_id,"raw":raw,"raw_sha":comparison.receipt.raw_sha256,"input_sha":input_sha,"receipt":receipt,"receipt_sha":hash(&receipt_bytes)}));
  assert!(snapshot(&mut f)==*baseline.as_ref().unwrap(),"NAV comparison must not write finance");
 }
 assert_eq!(generated.len(),101);let unique=|key:&str|generated.iter().map(|v|v[key].as_str().unwrap()).collect::<std::collections::BTreeSet<_>>().len();
 for k in ["id","raw_id","raw_sha","receipt_sha"]{assert_eq!(unique(k),101,"distinct {k}");}
 let persisted_before=persisted(&mut f,None);assert_eq!(persisted_before.len(),101);
 for (i,(actual,expected)) in persisted_before.iter().zip(&generated).enumerate(){
  for key in ["owner","id","raw_id","input_sha","receipt","receipt_sha","raw"]{assert!(actual[key]==expected[key],"actual persisted NAV field differs: {key}");}
  assert_eq!(actual["metadata"]["version"].as_u64(),Some((i+1)as u64));assert_eq!(actual["metadata"]["source_changed"].as_bool(),Some(i>0));assert_eq!(actual["metadata"]["complete_numeric_schema_verified"].as_bool(),Some(false));assert!(actual["metadata"]["sha256"]==expected["raw_sha"]);
 }
 let access=f.access.clone();let ordinary_denied=reject(&mut f,profile().key(),access,json!({"action":"broker_nav_recovered_list","after":null}),"BROKER_NAV_RECOVERED_READ_REQUIRED");authorize(&mut f);
 let backup=send(&mut f,F::Backup).backup.unwrap();let code=send(&mut f,F::RevealRecovery{backup_id:backup.id}).recovery_code.unwrap();
 let backup_raw=std::fs::read(backup.package_path).unwrap();let preview=send(&mut f,F::RecoveryPrepare{raw:backup_raw.clone(),recovery_code:code.clone()}).recovery_preview.unwrap();
 assert!(send(&mut f,F::RecoveryConfirm{token:preview.token}).readonly);
 let location=send(&mut f,F::Accounts).location;let workspace=send(&mut f,F::RecoveryList).recovery_workspaces.into_iter().find(|w|w.location==location).unwrap().id;
 f=cold(f);assert!(send(&mut f,F::RecoveryOpen{workspace:Some(workspace.clone())}).readonly);
 let persisted_recovered=persisted(&mut f,Some(workspace.clone()));assert!(persisted_recovered==persisted_before,"cold recovered persisted rows/Raw/versions/input SHA must be exact");
 let first=page(&mut f,None);assert!(first.unlocked&&first.readonly);let p=first.broker_nav_recovered.as_ref().unwrap();assert_eq!(p.rows.len(),100);assert_eq!(p.next.as_deref(),Some(generated[99]["id"].as_str().unwrap()));
 let second=page(&mut f,p.next.clone());let p2=second.broker_nav_recovered.as_ref().unwrap();assert_eq!(p2.rows.len(),1);assert!(p2.next.is_none());
 let third=page(&mut f,Some(p2.rows[0].receipt.id.clone()));let p3=third.broker_nav_recovered.as_ref().unwrap();assert!(p3.rows.is_empty()&&p3.next.is_none());
 let recovered=p.rows.iter().chain(p2.rows.iter()).collect::<Vec<_>>();assert_eq!(recovered.len(),101);
 for (v,g) in recovered.iter().zip(&generated){let bytes=serde_json::to_vec(&v.receipt).unwrap();assert!(serde_json::to_value(&v.receipt).unwrap()==g["receipt"],"original recovered JSON preserved");assert_eq!(hash(&bytes),g["receipt_sha"].as_str().unwrap());}
 assert!(snapshot(&mut f)==*baseline.as_ref().unwrap(),"recovered financial baseline preserved");
 let mut invalid=Vec::new();
 for cursor in ["illegal","0","g0000000000000000000000000000000","000000000000000000000000000000000"]{
  assert_eq!(page(&mut f,None).broker_nav_recovered.unwrap().rows.len(),100);let access=f.access.clone();invalid.push(reject(&mut f,profile().key(),access,json!({"action":"broker_nav_recovered_list","after":cursor}),"BROKER_NAV_RECEIPT_SCOPE"));authorize(&mut f);assert!(send(&mut f,F::RecoveryOpen{workspace:Some(workspace.clone())}).readonly);
 }
 assert_eq!(page(&mut f,None).broker_nav_recovered.unwrap().rows.len(),100);let key=profile().key();let wrong_access=reject(&mut f,key,"not-current-grant".into(),json!({"action":"broker_nav_recovered_list","after":null}),"IDENTITY_MISMATCH");authorize(&mut f);send(&mut f,F::RecoveryOpen{workspace:Some(workspace.clone())});
 let access=f.access.clone();let account=f.account.clone();let denied= f.runtime.dispatch(Request::Finance{key:profile().key(),access_id:access,operation:Box::new(F::Preview{input:Input::Cash{account,amount:d("1"),effective_ms:1790899200000,order:1,evidence:"Recovered pagination never grants finance writes".into()},currency:None,listing:None})},&mut f.service).unwrap();assert!(denied.error.is_some()&&denied.finance.is_none());
 authorize(&mut f);send(&mut f,F::RecoveryOpen{workspace:Some(workspace.clone())});assert_eq!(page(&mut f,None).broker_nav_recovered.unwrap().rows.len(),100);
 send(&mut f,F::RecoveryOpen{workspace:None});assert!(snapshot(&mut f)==*baseline.as_ref().unwrap(),"formal finance preserved after restore");
 send(&mut f,F::Close);
 // Finance::Close leaves the identity cache alive. Release the entire Runtime
 // before another authenticated owner opens that same application root.
 let public_source_fixture::Opened{root,base,keys,runtime,service,access,source,account,reference}=f;drop(runtime);
 let mut other=Runtime::open(base.clone(),keys.clone()).unwrap();let mut other_service=OtherService;
 let r=other.dispatch(Request::Login{identifier:"other-isolated".into(),password:"test-only".into(),device_label:"other contract".into()},&mut other_service).unwrap();assert!(r.error.is_none());assert_eq!(r.profile.unwrap().user_id,"4".repeat(32));
 let other_access=r.access_id;let other_key=profile().authority+"-"+&"4".repeat(32);
 let allowed=other.dispatch(Request::Finance{key:other_key.clone(),access_id:other_access.clone(),operation:Box::new(F::Accounts)},&mut other_service).unwrap();assert!(allowed.error.is_none());assert!(allowed.finance.unwrap().accounts.is_empty());
 let denied=other.dispatch(Request::Finance{key:other_key,access_id:other_access,operation:Box::new(F::RecoveryPrepare{raw:backup_raw,recovery_code:code})},&mut other_service).unwrap();assert_eq!(denied.error.as_deref(),Some("备份身份与当前已认证身份不一致"));assert!(denied.finance.is_none());let other_owner_denied=denied.error;
 drop(other);let runtime=Runtime::open(base.clone(),keys.clone()).unwrap();
 f=public_source_fixture::Opened{root,base,keys,runtime,service,access,source,account,reference};authorize(&mut f);
 assert!(snapshot(&mut f)==*baseline.as_ref().unwrap(),"formal finance preserved after another owner");
 let dto=json!({"owner":profile().user_id,"candidate":std::path::Path::new(&location).file_name().unwrap().to_str().unwrap(),"finance":first,"pages":[first,second,third],"generated":generated,"persistedBefore":persisted_before,"persistedRecovered":persisted_recovered,"baseline":baseline,"ordinaryDenied":ordinary_denied,"invalidCursorDenied":invalid,"wrongAccessDenied":wrong_access,"otherAuthenticatedOwnerDenied":other_owner_denied,"coldRuntimeDropped":true,"sameMonthRevisions":101,"distinctMonths":1,"formalFinanceUnchanged":true});
 let path=std::env::var("NANFENG_M3_STANDARD_NATIVE_FIXTURE_OUT").expect("private Native DTO output required");std::fs::write(path,serde_json::to_vec(&dto).unwrap()).unwrap();
 println!("Public NAV recovery pages: 101 unique same-month revisions; cold authenticated 100+1+empty; exact receipt and unchanged finance passed.");
}
pub(super) fn run(){std::thread::Builder::new().name("native-nav-recovery-pages".into()).stack_size(8*1024*1024).spawn(run_inner).unwrap().join().unwrap();}
