//! Public system file adapter; no identity, asset lease, credential or UI-supplied path.
use serde::Deserialize;
use serde_json::{Value,json};
use tauri::{Manager,plugin::{PluginHandle,TauriPlugin,mobile::PluginInvokeError}};
struct Handle(PluginHandle<tauri::Wry>);
pub fn init()->TauriPlugin<tauri::Wry>{
 tauri::plugin::Builder::new("ordinary-file").setup(|app,api|{
  app.manage(Handle(api.register_android_plugin("com.nanzhufeng.zhitou.poc","OrdinaryFilePlugin")?));Ok(())
 }).build()
}
#[derive(Deserialize)]
#[serde(tag="action",rename_all="snake_case",deny_unknown_fields)]
pub enum Request{Choose{namespace:String},Save{namespace:String,id:String},Status{namespace:String,#[serde(default)]id:Option<String>}}
fn rejected_code(message:Option<&str>)->&'static str{
 match message{
  Some("ordinary_file_request_parse_failed")=>"ORDINARY_REQUEST_PARSE_FAILED",
  Some("ordinary_scope_invalid")=>"ORDINARY_SCOPE_INVALID",
  Some("ordinary_save_fd_capture_failed")=>"ORDINARY_FD_CAPTURE_FAILED",
  Some("ordinary_fd_id_invalid")=>"ORDINARY_FD_ID_INVALID",
  Some("ordinary_fd_parent_missing")=>"ORDINARY_FD_PARENT_MISSING",
  Some("ordinary_fd_owner_invalid")=>"ORDINARY_FD_OWNER_INVALID",
  Some("ordinary_fd_absolute_path_mismatch")=>"ORDINARY_FD_ABSOLUTE_PATH_MISMATCH",
  Some("ordinary_fd_canonical_path_mismatch")=>"ORDINARY_FD_CANONICAL_PATH_MISMATCH",
  Some("ordinary_fd_not_regular")=>"ORDINARY_FD_NOT_REGULAR",
  Some("ordinary_fd_length_mismatch")=>"ORDINARY_FD_LENGTH_MISMATCH",
  Some("ordinary_fd_hash_invalid")=>"ORDINARY_FD_HASH_INVALID",
  Some("ordinary_fd_handle_size_changed")=>"ORDINARY_FD_HANDLE_SIZE_CHANGED",
  Some("ordinary_save_journal_begin_failed")=>"ORDINARY_RECEIPT_BEGIN_FAILED",
  Some("ordinary_save_chooser_start_failed")=>"ORDINARY_CHOOSER_START_FAILED",
  Some("ordinary_file_busy")=>"ORDINARY_FILE_BUSY",
  Some("ordinary_export_receipt_unreadable")=>"ORDINARY_RECEIPT_UNREADABLE",
  Some("ordinary_file_invalid_or_unreadable")=>"ORDINARY_SELECTED_FILE_UNREADABLE",
  _=>"ORDINARY_PLUGIN_REJECTED",
 }
}
fn bridge_error(e:PluginInvokeError)->String{
 let code=match e{
  PluginInvokeError::InvokeRejected(r)=>rejected_code(r.message.as_deref()),
  PluginInvokeError::Jni(_)=>"ORDINARY_BRIDGE_JNI_FAILED",
  PluginInvokeError::CannotDeserializeResponse(_)=>"ORDINARY_RESPONSE_DECODE_FAILED",
  PluginInvokeError::CannotSerializePayload(_)=>"ORDINARY_REQUEST_ENCODE_FAILED",
  PluginInvokeError::UnreachableWebview=>"ORDINARY_WEBVIEW_UNREACHABLE",
 };
 format!("普通系统文件结果未核实：{code}；先核对原回执，勿盲重发。")
}
#[tauri::command]
pub async fn ordinary_backup_file(app:tauri::AppHandle,request:Request)->Result<Value,String>{
 let (command,args)=match request{
  Request::Choose{namespace}=>("choose",json!({"namespace":namespace})),
  Request::Status{namespace,id}=>{
   if id.as_ref().is_some_and(|id|!nanfeng_core::identity::valid_id(id)){return Err("普通备份标识无效".into())}
   ("status",json!({"namespace":namespace,"id":id.unwrap_or_default()}))
  },
  Request::Save{namespace,id}=>{
   let result=crate::ordinary_backup::ordinary_backup_action(app.clone(),app.state(),crate::ordinary_backup::Request::ExportStatus{namespace:namespace.clone(),id:id.clone()})?;
   let export=result.get("export").ok_or("普通备份原回执缺失")?;
   if export.get("namespace").and_then(Value::as_str)!=Some(namespace.as_str())||export.get("id").and_then(Value::as_str)!=Some(id.as_str()){return Err("普通备份范围不一致".into())}
   ("save",json!({"namespace":namespace,"id":id,"path":export["package_path"],"bytes":export["bytes"],"sha256":export["sha256"]}))
  }
 };
 let namespace=args.get("namespace").and_then(Value::as_str).ok_or("普通范围缺失")?;
 if namespace.is_empty()||namespace.len()>256||namespace.chars().any(char::is_control){return Err("普通范围无效".into())}
 let handle=app.state::<Handle>().0.clone();
 tauri::async_runtime::spawn_blocking(move||handle.run_mobile_plugin::<Value>(command,args)).await.map_err(|_|"普通系统文件结果未核实：ORDINARY_BRIDGE_INTERRUPTED")?.map_err(bridge_error)
}
