use super::*;
#[test]
#[ignore="requires the preserved original ordinary archive; never collects or seeds"]
fn original_archive_eps_history_native_readback(){
 let root=std::path::PathBuf::from(std::env::var("NANFENG_EPS_ARCHIVE").unwrap());
 let requests:Vec<Value>=serde_json::from_slice(&std::fs::read(std::env::var("NANFENG_EPS_REQUESTS").unwrap()).unwrap()).unwrap();
 let before:Vec<_>=std::fs::read_dir(&root).unwrap().map(|e|{let p=e.unwrap().path();let b=std::fs::read(&p).unwrap();(p,b)}).collect();
 let runtime=Runtime::default();let mut outputs=vec![];
 for request in requests{
  let r:OverviewRequest=serde_json::from_value(request.clone()).unwrap();
  let reply=runtime.overview(&root,r,1794010000000).unwrap();
  assert_eq!(reply["eps_history"]["history"]["algorithm"],"disclosed-eps-history-v1");
  let points=reply["eps_history"]["history"]["points"].as_array().unwrap();
  if request["cash_query"]["window"]=="annual"{assert_eq!(points.len(),5);assert_eq!(points.last().unwrap()["value"],"17.95")}else{assert_eq!(points.len(),14);assert_eq!(points.last().unwrap()["value"],"4.92")}
  outputs.push(json!({"request":request,"reply":reply}));
 }
 for(path,bytes)in before{assert_eq!(std::fs::read(path).unwrap(),bytes)}
 std::fs::write(std::env::var("NANFENG_EPS_OUTPUT").unwrap(),serde_json::to_vec(&outputs).unwrap()).unwrap();
}
