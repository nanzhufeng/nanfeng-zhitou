use nanfeng_core::monitoring_rules::{self,Draft};
use nanfeng_storage::monitoring_rules::Store;
use serde::Deserialize;
use serde_json::{Value,json};
use tauri::Manager;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Request{pub(crate) namespace:String,operation:Operation}
#[derive(Deserialize)]
#[serde(tag="action",rename_all="snake_case",deny_unknown_fields)]
enum Operation{Read,Lookup{id:String},Save{draft:Draft,confirmed:bool}}
pub(crate) fn dispatch(root:&std::path::Path,request:Request,readonly:bool,included:bool,now:i64)->Result<Value,String>{
 let namespace=request.namespace;
 if readonly{return match request.operation{Operation::Read=>Ok(json!({"namespace":namespace,"catalog_version":monitoring_rules::CATALOG_VERSION,"catalog":monitoring_rules::catalog(),"defaults":monitoring_rules::defaults(),"history":if included{Store::history(root,&namespace)?}else{vec![]},"readonly":true,"included":included})),_=>Err("恢复指标规则只读，请返回当前普通资料后修改".into())}}
 match request.operation{
  Operation::Read=>Ok(json!({"namespace":namespace,"catalog_version":monitoring_rules::CATALOG_VERSION,"catalog":monitoring_rules::catalog(),"defaults":monitoring_rules::defaults(),"history":Store::history(root,&namespace)?,"readonly":false,"included":true})),
  Operation::Lookup{id}=>Ok(json!({"namespace":namespace,"id":id,"version":Store::lookup(root,&namespace,&id)?})),
  Operation::Save{draft,confirmed}=>Ok(json!({"namespace":namespace,"version":Store::save(root,&namespace,draft,confirmed,now)?})),
 }
}
#[tauri::command]
pub(crate) async fn monitoring_rules_action(app:tauri::AppHandle,request:Request)->Result<Value,String>{
 tauri::async_runtime::spawn_blocking(move || {
 let state=app.state::<crate::ordinary_research::State>();
 let root=app.path().app_data_dir().map_err(|_|"指标规则目录不可用")?;
 let runtime=state.0.lock().map_err(|_|"普通资料会话不可用")?;
    let now=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|_|"系统时间无效")?.as_millis().try_into().map_err(|_|"系统时间超限")?;
 let result=runtime.monitoring(&root,request,now);
 result
 }).await.map_err(|_|"指标规则任务中断，请重新读取状态")?
}
