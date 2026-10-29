//! Independent configuration scope. Native authorization precedes every lease-bound request.
use serde::Deserialize;
use serde_json::{Value,json};
use tauri::{Manager,plugin::{PluginHandle,TauriPlugin}};
struct Handle(PluginHandle<tauri::Wry>);
pub fn init()->TauriPlugin<tauri::Wry>{tauri::plugin::Builder::new("configuration-file").setup(|app,api|{app.manage(Handle(api.register_android_plugin("com.nanzhufeng.zhitou.poc","ConfigurationFilePlugin")?));Ok(())}).build()}
#[derive(Deserialize)]
#[serde(tag="action",rename_all="snake_case",deny_unknown_fields)]
pub enum Request{Status{#[serde(default)]id:Option<String>},Save{id:String,materials_saved:bool},Choose,Read{candidate_id:String},Discard{candidate_id:String}}
#[tauri::command]
pub async fn configuration_backup_file(app:tauri::AppHandle,request:Request)->Result<Value,String>{
 use crate::identity_protocol::Request as Identity;
 let lease=crate::android_asset_access::Lease::acquire(&app)?;lease.verify()?;
 let boot=crate::android_identity::identity_action(app.clone(),app.state(),Identity::Boot).await?;
 let owner=boot.profile.as_ref().ok_or("NOT_SIGNED_IN")?.key();let access=boot.access_id;
 let operation=match &request{Request::Save{id,..}=>crate::configuration_backup::Request::ExportStatus{id:id.clone()},_=>crate::configuration_backup::Request::Status};
 let result=crate::android_identity::identity_action(app.clone(),app.state(),Identity::ConfigurationBackup{key:owner.clone(),access_id:access.clone(),operation:Box::new(operation)}).await?;
 if result.error.is_some()||result.profile.as_ref().map(|p|p.key()).as_deref()!=Some(owner.as_str())||result.access_id!=access{return Err("CONFIGURATION_IDENTITY_CHANGED".into())}
 lease.verify()?;let epoch=lease.generation().parse::<u64>().map_err(|_|"CONFIGURATION_ACCESS_CHANGED")?;
 let (command,mut args)=match request{
  Request::Save{id,materials_saved}=>{if !materials_saved||!nanfeng_core::identity::valid_id(&id){return Err("CONFIGURATION_MATERIAL_ACK_REQUIRED".into())}let value=result.configuration.as_ref().ok_or("CONFIGURATION_EXPORT_UNAVAILABLE")?;let export=&value["export"];if value["status"]!="completed"||export["id"]!=id||export["owner"]!=owner{return Err("CONFIGURATION_EXPORT_UNAVAILABLE".into())}
   let parent=app.path().app_local_data_dir().map_err(|_|"CONFIGURATION_LOCAL_FILE_UNAVAILABLE")?.join("identity-mobile-v1/private");let path=crate::configuration_backup::export_path(&parent,&owner,&id)?;
   ("save",json!({"id":id,"path":path,"bytes":export["bytes"],"sha256":export["sha256"]}))},
  Request::Status{id}=>{if id.as_ref().is_some_and(|v|!nanfeng_core::identity::valid_id(v)){return Err("CONFIGURATION_ID_INVALID".into())}("status",json!({"id":id.unwrap_or_default()}))},
  Request::Choose=>("choose",json!({})),
  Request::Read{candidate_id}=>{if !nanfeng_core::identity::valid_id(&candidate_id){return Err("CONFIGURATION_ID_INVALID".into())}("read",json!({"candidateId":candidate_id}))},
  Request::Discard{candidate_id}=>{if !nanfeng_core::identity::valid_id(&candidate_id){return Err("CONFIGURATION_ID_INVALID".into())}("discard",json!({"candidateId":candidate_id}))},
 };
 args["owner"]=json!(owner);args["epoch"]=json!(epoch);let handle=app.state::<Handle>().0.clone();
 let value=tauri::async_runtime::spawn_blocking(move||handle.run_mobile_plugin::<Value>(command,args)).await.map_err(|_|"CONFIGURATION_FILE_RESULT_UNKNOWN")?.map_err(|_|"CONFIGURATION_FILE_RESULT_UNKNOWN")?;
 // Captured encrypted SAVE and fixed chooser outcomes survive pause; raw/read/status never do.
 if command!="save"&&command!="choose"{lease.verify()?;let current=crate::android_identity::identity_action(app.clone(),app.state(),Identity::Boot).await?;if current.profile.as_ref().map(|p|p.key()).as_deref()!=Some(owner.as_str())||current.access_id!=access{return Err("CONFIGURATION_IDENTITY_CHANGED".into())}}
 Ok(value)
}
