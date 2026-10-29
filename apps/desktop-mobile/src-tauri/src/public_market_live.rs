//! Explicit opt-in public-source smoke test. No private store, credentials or device access.
use super::*;
#[test]
#[ignore = "contacts public market providers; run explicitly"]
fn public_market_live_catalog() {
 let root=std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../.runtime/public-market-live");
 std::fs::create_dir_all(&root).unwrap();
 let mut cases:Vec<(String,Request)>=vec![];
 let mut add=|name:&str,action:&str,query:&str,symbol:&str,range:&str,symbols:Vec<String>|cases.push((name.into(),Request{action:action.into(),query:query.into(),symbol:symbol.into(),range:range.into(),symbols}));
 for (name,query) in [("search-us","微软"),("search-hk","腾讯"),("search-cn","茅台"),("search-etf","标普500")]{add(name,"search",query,"","",vec![])}
 add("quotes","quotes","","","",["usMSFT","usNVDA","usVOO","hk00700","sz300750","sh600519","usINX","usIXIC","usDJI","hkHSI","hkHSCEI","hkHSTECH","sh000300","sh000001","sz399001"].map(String::from).to_vec());
 for (name,symbol) in [("msft","usMSFT.OQ"),("tencent","hk00700"),("moutai","sh600519"),("sp500","usINX"),("hsi","hkHSI"),("csi300","sh000300")]{for range in ["1d","1mo"]{add(&format!("{name}-{range}"),"tencentChart","",if name=="msft"&&range=="1d"{"usMSFT"}else{symbol},range,vec![])}}
 for symbol in ["^VIX","^VXN"]{add(&symbol[1..],"chart","",symbol,"1mo",vec![])}
 for scope in ["CN","HK","US","SECTORS_CN"]{add(&format!("ranking-{scope}"),"rankings","",scope,"",vec![])}
 add("treasury","treasury","","","2026",vec![]);add("treasury-fed","treasuryFed","","","",vec![]);
 add("credit","creditSpread","","","",vec![]);add("put-call","putCall","","","",vec![]);
 let selected=std::env::var("NANFENG_MARKET_LIVE_CASE").ok();
 if let Some(name)=&selected{cases.retain(|(case,_)|case==name);assert!(!cases.is_empty(),"unknown smoke-test case")}
 let mut receipts=vec![];
 for batch in cases.chunks(3){std::thread::scope(|scope|{
  let output=&root;
  let jobs:Vec<_>=batch.iter().map(|(name,r)|scope.spawn(move||{
   let url=endpoint(r).unwrap();let result=fetch(&url);
   let fetched_ms=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64;
   match result{Ok(body)=>{let file=format!("{name}.txt");std::fs::write(output.join(&file),body.as_bytes()).unwrap();json!({"case":name,"ok":true,"file":file,"fetchedMs":fetched_ms,"url":url,"bytes":body.len()})},Err(error)=>json!({"case":name,"ok":false,"error":error,"url":url,"fetchedMs":fetched_ms})}
  })).collect();for job in jobs{receipts.push(job.join().unwrap())}
 });}
 std::fs::write(root.join(if selected.is_some(){"transport-retry.json"}else{"transport.json"}),serde_json::to_vec_pretty(&receipts).unwrap()).unwrap();
 let failed:Vec<_>=receipts.iter().filter(|r|r["ok"]!=true).map(|r|r["case"].as_str().unwrap()).collect();
 println!("Public GET transport: {} passed / {} total; failures: {:?}",receipts.len()-failed.len(),receipts.len(),failed);
 assert!(failed.is_empty(),"Some providers are unavailable; inspect transport.json, do not claim full connectivity");
}
