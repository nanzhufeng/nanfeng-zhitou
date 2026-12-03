//! Development-only shared ordinary recovery contracts; never opens a user workspace.
#![allow(dead_code)]
#[path="../ledger.rs"]mod ledger;
#[path="../broker_adapter.rs"]mod broker_adapter;
#[cfg(target_os="windows")]
#[path="../candidate_runtime.rs"]mod candidate_runtime;
#[path="../ordinary_backup.rs"]mod ordinary_backup;
#[path="../ordinary_research.rs"]mod ordinary_research;
#[path="../ordinary_market.rs"]mod ordinary_market;
#[path="../ordinary_overview_transport.rs"]mod ordinary_overview_transport;
#[path="../monitoring_rules.rs"]mod monitoring_rules;
fn main(){
    if !std::env::args().any(|arg|arg=="--rpc") {
        panic!("development contract: run cargo test with ordinary_backup::tests filter, or --rpc for isolated ordinary Runtime requests")
    }
    use std::io::{BufRead,Write};
    use serde_json::json;
    let temporary=tempfile::tempdir().expect("isolated ordinary workspace");
    let args:Vec<String>=std::env::args().collect();
    let root=if let Some(index)=args.iter().position(|s|s=="--recovery-root"){
        let path=std::path::PathBuf::from(args.get(index+1).expect("synthetic recovery root"));
        let path=path.canonicalize().expect("existing synthetic recovery directory");
        let temporary_parent=std::env::temp_dir().canonicalize().unwrap();
        assert!(path.parent()==Some(temporary_parent.as_path())&&path.file_name().unwrap().to_string_lossy().starts_with("nanfeng-question-contract-"),"only isolated synthetic temp roots allowed");path
    }else{temporary.path().to_path_buf()};
    let mut runtime=ordinary_research::Runtime::default();
    println!("{}",json!({"ready":true,"synthetic_only":true}));
    std::io::stdout().flush().unwrap();
    for line in std::io::stdin().lock().lines() {
        let reply=(|| -> Result<serde_json::Value,String> {
            let value:serde_json::Value=serde_json::from_str(&line.map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
            if value.get("control").and_then(|v|v.as_str())==Some("reopen") {
                drop(std::mem::take(&mut runtime));
                return Ok(json!({"reopened":true}));
            }
            let now=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64;
            if value.get("control").and_then(|v|v.as_str())==Some("overview") {
                let request=serde_json::from_value(value["request"].clone()).map_err(|e|e.to_string())?;
                return runtime.overview(&root,request,now);
            }
            let request=serde_json::from_value(value).map_err(|e|e.to_string())?;
            runtime.dispatch(&root,request,now)
        })();
        println!("{}",match reply {Ok(value)=>json!({"result":value}),Err(error)=>json!({"error":error})});
        std::io::stdout().flush().unwrap();
    }
}
