//! System selection stages a bounded source in native memory; reauthentication precedes reading.
use serde::{Deserialize, Serialize};
use serde_json::{Value,json};
use tauri::{Manager,plugin::{PluginHandle,TauriPlugin}};
struct FileHandle(PluginHandle<tauri::Wry>);

#[tauri::command]
pub async fn share_account_analysis_image(app: tauri::AppHandle, png: String) -> Result<(), String> {
    if png.len() > 1_500_000 || !png.starts_with("iVBORw0KGgo") {
        return Err("图片格式不支持。".into());
    }
    let lease = crate::android_asset_access::Lease::acquire(&app)?;
    lease.verify()?;
    let _: Value = app
        .state::<FileHandle>()
        .0
        .run_mobile_plugin_async("shareAccountImage", json!({"png": png}))
        .await
        .map_err(|_| "无法打开系统分享面板。".to_owned())?;
    Ok(())
}
pub fn init()->TauriPlugin<tauri::Wry> {
    tauri::plugin::Builder::new("financial-file").setup(|app,api| {
        app.manage(FileHandle(api.register_android_plugin(
            "com.nanzhufeng.zhitou.poc","FinancialFilePlugin")?));Ok(())
    }).build()
}
#[derive(Deserialize)]
#[serde(rename_all="snake_case")]
pub enum Action {Choose,Read,Discard}
#[derive(Deserialize)]
#[serde(rename_all="snake_case")]
pub enum Kind {Trade,Activity,Holding,FundConfirmation,FundSettlement,Backup,BrokerPdf,BrokerDaily,BrokerFlexDaily}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {action:Action,kind:Kind,#[serde(default)] candidate_id:String}
#[derive(Serialize)]
#[serde(rename_all="camelCase")]
struct Args {owner:String,kind:&'static str,candidate_id:String}
#[tauri::command]
pub async fn financial_file_action(app:tauri::AppHandle,request:Request)->Result<Value,String> {
    use crate::identity_protocol::Request as Identity;
    let signed=crate::android_identity::identity_action(app.clone(),app.state(),Identity::Boot).await?;
    let owner=signed.profile.as_ref().ok_or("NOT_SIGNED_IN")?.key();
    let verified=crate::android_identity::identity_action(app.clone(),app.state(),Identity::Finance{
        key:owner.clone(),access_id:signed.access_id,
        operation:Box::new(crate::ledger::Request::Accounts),
    }).await?;
    if verified.error.is_some() || verified.profile.as_ref().map(|p|p.key()).as_deref()!=Some(&owner) {
        return Err("IDENTITY_MISMATCH".into());
    }
    let keys=crate::android_keys::AndroidKeyStore::new(&app).map_err(|_|"ASSET_ACCESS_LOCKED")?;
    let kind=match request.kind {Kind::Trade=>"trade",Kind::Activity=>"activity",Kind::Holding=>"holding",
        Kind::FundConfirmation=>"fund_confirmation",Kind::FundSettlement=>"fund_settlement",Kind::Backup=>"backup",Kind::BrokerDaily=>"broker_daily",Kind::BrokerFlexDaily=>"broker_flex_daily",Kind::BrokerPdf=>"broker_pdf"};
    let command=match request.action {Action::Choose=>"choose",Action::Read=>"read",Action::Discard=>"discard"};
    let args=Args{owner:owner.clone(),kind,candidate_id:request.candidate_id};
    let handle=app.state::<FileHandle>().0.clone();
    let value:Value=tauri::async_runtime::spawn_blocking(move||handle.run_mobile_plugin(command,args))
        .await.map_err(|_|"file_selection_interrupted")?.map_err(|_|"file_selection_failed")?;
    // Choosing necessarily invalidates the old lease. Its result contains only a fixed status.
    if command=="choose" {return Ok(json!({"status":value.get("status").and_then(Value::as_str).unwrap_or("failed")}));}
    keys.verify_asset_lease().map_err(|_|"ASSET_ACCESS_CHANGED")?;
    let current=crate::android_identity::identity_action(app.clone(),app.state(),Identity::Boot).await?;
    if current.profile.as_ref().map(|p|p.key()).as_deref()!=Some(owner.as_str())
        || current.access_id!=verified.access_id {return Err("IDENTITY_MISMATCH".into());}
    Ok(value)
}

#[derive(Deserialize)]
#[serde(tag="action",rename_all="snake_case",deny_unknown_fields)]
pub enum BackupRequest { Export {backup_id:String,materials_saved:bool},Status {#[serde(default)] backup_id:Option<String>} }
#[derive(Deserialize)]#[serde(deny_unknown_fields)]
pub struct PdfPageRequest{pub id:String,pub page:u32}
#[tauri::command]
pub async fn financial_pdf_page(app:tauri::AppHandle,request:PdfPageRequest)->Result<Value,String>{
 use crate::identity_protocol::Request as Identity;use base64::Engine;
 let lease=crate::android_asset_access::asset_access_action(app.clone(),crate::android_asset_access::Request::Status).await?;
 if !lease.authorized()||request.page>=64||request.id.len()!=64||!request.id.bytes().all(|b|b.is_ascii_hexdigit()){return Err("PDF_VIEW_UNAVAILABLE".into())}
 let signed=crate::android_identity::identity_action(app.clone(),app.state(),Identity::Boot).await?;let owner=signed.profile.as_ref().ok_or("NOT_SIGNED_IN")?.key();
 let response=crate::android_identity::identity_action(app.clone(),app.state(),Identity::Finance{key:owner.clone(),access_id:signed.access_id,operation:Box::new(crate::ledger::Request::BrokerPdfRead{id:request.id})}).await?;
 if response.error.is_some(){return Err("PDF_VIEW_SOURCE_UNAVAILABLE".into())}
 let record=response.finance.as_ref().and_then(|r|r.broker_pdf_archive.as_ref()).ok_or("PDF_VIEW_SOURCE_UNAVAILABLE")?;
 if record.inspection.page_count==0||request.page>=record.inspection.page_count{return Err("PDF_VIEW_UNSAFE_OR_UNSUPPORTED".into())}
 let raw=response.finance.as_ref().and_then(|r|r.broker_pdf_raw.as_ref()).ok_or("PDF_VIEW_SOURCE_UNAVAILABLE")?;
 let keys=crate::android_keys::AndroidKeyStore::new(&app).map_err(|_|"ASSET_ACCESS_LOCKED")?;keys.verify_asset_lease().map_err(|_|"ASSET_ACCESS_CHANGED")?;
 let args=json!({"owner":owner.clone(),"documentBase64":base64::engine::general_purpose::STANDARD.encode(raw),"page":request.page,"epoch":lease.generation()});let handle=app.state::<FileHandle>().0.clone();
 let result:Value=tauri::async_runtime::spawn_blocking(move||handle.run_mobile_plugin("pdfPage",args)).await.map_err(|_|"PDF_VIEW_INTERRUPTED")?.map_err(|_|"PDF_VIEW_FAILED")?;
 let after=crate::android_asset_access::asset_access_action(app.clone(),crate::android_asset_access::Request::Status).await?;
 if !after.same_authorized_scope(&lease)||after.generation()!=lease.generation(){return Err("ASSET_ACCESS_CHANGED".into())}
 let current=crate::android_identity::identity_action(app.clone(),app.state(),Identity::Boot).await?;
 if current.profile.as_ref().map(|p|p.key()).as_deref()!=Some(&owner)||current.access_id!=response.access_id{return Err("IDENTITY_MISMATCH".into())}Ok(result)
}
// Only the existing Ledger's in-memory, current-owner backup handle supplies a path.
// After the chooser pauses the app, Android holds only the explicitly selected
// encrypted package stream; no database key, identity grant or recovery code.
#[tauri::command]
pub async fn financial_backup_file(app:tauri::AppHandle,request:BackupRequest)->Result<Value,String> {
    use crate::identity_protocol::Request as Identity;
    let lease=crate::android_asset_access::asset_access_action(app.clone(),crate::android_asset_access::Request::Status).await?;
    if !lease.authorized(){return Err("ASSET_ACCESS_LOCKED".into())}
    let signed=crate::android_identity::identity_action(app.clone(),app.state(),Identity::Boot).await?;
    let owner=signed.profile.as_ref().ok_or("NOT_SIGNED_IN")?.key();
    let exporting=matches!(&request,BackupRequest::Export{..});
    let verified=crate::android_identity::identity_action(app.clone(),app.state(),Identity::Finance{
        key:owner.clone(),access_id:signed.access_id,
        operation:Box::new(if exporting{crate::ledger::Request::BackupPackages}else{crate::ledger::Request::Accounts}),
    }).await?;
    if verified.error.is_some()||verified.profile.as_ref().map(|p|p.key()).as_deref()!=Some(&owner){return Err("IDENTITY_MISMATCH".into())}
    let after=crate::android_asset_access::asset_access_action(app.clone(),crate::android_asset_access::Request::Status).await?;
    if !after.same_authorized_scope(&lease)||after.generation()!=lease.generation(){return Err("ASSET_ACCESS_CHANGED".into())}
    let (command,args)=match request {
        BackupRequest::Export{backup_id,materials_saved}=>{
            if !materials_saved||!nanfeng_core::identity::valid_id(&backup_id){return Err("BACKUP_MATERIAL_ACK_REQUIRED".into())}
            let materials=verified.finance.as_ref().and_then(|r|r.backup_packages.as_ref()).ok_or("BACKUP_HANDLE_UNAVAILABLE")?;
            let material=materials.iter().find(|r|r.id==backup_id).ok_or("BACKUP_HANDLE_UNAVAILABLE")?;
            ("exportBackup",json!({"owner":owner,"backupId":backup_id,"path":material.package_path,"bytes":material.bytes,"sha256":material.sha256,"epoch":lease.generation()}))
        }
        BackupRequest::Status{backup_id}=>{
            if backup_id.as_ref().is_some_and(|id|!nanfeng_core::identity::valid_id(id)){return Err("BACKUP_HANDLE_UNAVAILABLE".into())}
            ("backupExportStatus",json!({"owner":owner,"backupId":backup_id.unwrap_or_default(),"epoch":lease.generation()}))
        }
    };
    let handle=app.state::<FileHandle>().0.clone();
    tauri::async_runtime::spawn_blocking(move||handle.run_mobile_plugin(command,args))
        .await.map_err(|_|"BACKUP_EXPORT_RESULT_UNKNOWN")?.map_err(|_|"BACKUP_EXPORT_RESULT_UNKNOWN".into())
}
