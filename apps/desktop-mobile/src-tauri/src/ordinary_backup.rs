//! Application adapter for the original ordinary-data owner; no identity or asset authorization.
use nanfeng_storage::ordinary_backup as storage;
use serde::Deserialize;
use serde_json::{Value,json};
use std::path::{Path,PathBuf};
use tauri::Manager;

#[derive(Deserialize)]
#[serde(tag="action",rename_all="snake_case",deny_unknown_fields)]
pub(crate) enum Request{
 Export{namespace:String,id:String,watchlist:storage::Watchlist},
 ExportStatus{namespace:String,id:String},
 Packages{namespace:String},
 Prepare{namespace:String,raw:Vec<u8>},
 Cancel{namespace:String},
 Confirm{namespace:String,token:String,confirmed:bool},
 List{namespace:String},
 Open{namespace:String,workspace:Option<String>},
 Status{namespace:String},
}
impl Request{fn namespace(&self)->&str{match self{Self::Export{namespace,..}|Self::ExportStatus{namespace,..}|Self::Packages{namespace}|Self::Prepare{namespace,..}|Self::Cancel{namespace}|Self::Confirm{namespace,..}|Self::List{namespace}|Self::Open{namespace,..}|Self::Status{namespace}=>namespace}}}
#[derive(Default)]
pub(crate) struct Controller{
 pending:Option<(String,storage::Pending)>,
 active:Option<(storage::Workspace,PathBuf)>,
}
impl Controller{
 pub(crate) fn monitoring_source(&self,parent:&Path,namespace:&str)->Result<(PathBuf,bool,bool),String>{
  let(path,readonly)=self.source(&parent.join("ordinary-monitoring"),namespace,true)?;
  let included=!readonly||self.active.as_ref().is_some_and(|(workspace,_)|workspace.summary.monitoring_included);
  Ok((path,readonly,included))
 }
 pub(crate) fn market_source(&self,parent:&Path,namespace:&str,read:bool)->Result<(PathBuf,PathBuf),String>{
  let(research,readonly)=self.source(&parent.join("ordinary-research"),namespace,read)?;
  if readonly{
   if self.active.as_ref().is_none_or(|(workspace,_)|!workspace.summary.market_included){return Err("此旧备份未包含产业观察，未读取当前观察库".into())}
   Ok((research.clone(),research))
  }else{Ok((parent.join("ordinary-market"),research))}
 }
 pub(crate) fn source(&self,root:&Path,namespace:&str,read:bool)->Result<(PathBuf,bool),String>{
  match &self.active{
   Some((w,path))=>{if w.namespace!=namespace{return Err("普通恢复范围已变化，请返回当前资料后读取其他范围".into())}if !read{return Err("普通恢复资料只读，禁止保存与预览创建；当前源保留".into())}Ok((path.clone(),true))},
   None=>Ok((root.to_owned(),false)),
  }
 }
 fn response(&self,parent:&Path,namespace:&str,now:i64)->Result<Value,String>{
  let active=self.active.as_ref().filter(|(w,_)|w.namespace==namespace).map(|(w,_)|w);
  let(workspaces,workspaces_error)=match storage::list(&parent.join("ordinary-recoveries"),namespace,now){Ok(rows)=>(Some(rows),None),Err(e)=>(None,Some(e))};
  Ok(json!({"namespace":namespace,"readonly":active.is_some(),"active":active,"source_blocked":self.active.as_ref().is_some_and(|(w,_)|w.namespace!=namespace)||self.pending.as_ref().is_some_and(|(scope,_)|scope!=namespace),"pending":self.pending.as_ref().is_some_and(|(scope,_)|scope==namespace),"workspaces":workspaces,"workspaces_error":workspaces_error}))
 }
 pub(crate) fn dispatch(&mut self,parent:&Path,request:Request,now:i64)->Result<Value,String>{
  let namespace=request.namespace().to_owned();let recoveries=parent.join("ordinary-recoveries");let packages=parent.join("ordinary-backups");
  match request{
   Request::Export{namespace,id,watchlist}=>{
    if self.active.is_some(){return Err("普通恢复资料只读，请先返回当前资料再备份".into())}
    let exported=storage::export_with_monitoring(&parent.join("ordinary-research"),&parent.join("ordinary-market"),&parent.join("ordinary-monitoring"),&namespace,&watchlist,&packages,&id,now)?;
    Ok(json!({"namespace":namespace,"export":exported,"readonly":false}))
   },
   Request::ExportStatus{namespace,id}=>Ok(json!({"namespace":namespace,"export":storage::exported(&packages,&namespace,&id,now)?})),
   Request::Packages{namespace}=>Ok(json!({"namespace":namespace,"packages":storage::packages(&packages,&namespace,now)?})),
   Request::Prepare{namespace,raw}=>{
    if self.pending.is_some(){return Err("已有普通恢复预览，请先核对或正常取消".into())}
    let(p,v)=storage::prepare(&recoveries,&namespace,&raw,now)?;self.pending=Some((namespace.clone(),p));Ok(json!({"namespace":namespace,"preview":v}))
   },
   Request::Cancel{namespace}=>{
    if self.pending.as_ref().is_some_and(|(scope,_)|scope!=&namespace){return Err("不能取消另一个普通范围的恢复预览".into())}
    self.pending=None;let mut r=self.response(parent,&namespace,now)?;r["cancelled"]=json!(true);Ok(r)
   },
   Request::Confirm{namespace,token,confirmed}=>{
    if !confirmed{return Err("需明确核对普通范围、完整摘要及新只读目录".into())}
    if self.pending.as_ref().is_none_or(|(scope,p)|scope!=&namespace||!p.matches(&token,&namespace)){return Err("普通恢复预览缺失或范围变化，请查原回执，勿盲重发".into())}
    let(_,p)=self.pending.take().unwrap();let workspace=p.confirm(&token,&namespace)?;
    let (verified,path)=storage::open(&recoveries,&namespace,&workspace.id,now)?;self.active=Some((verified,path));self.response(parent,&namespace,now)
   },
   Request::Open{namespace,workspace}=>{
    if workspace.is_none()&&self.pending.as_ref().is_some_and(|(scope,_)|scope!=&namespace){self.pending=None;}
    if self.pending.is_some(){return Err("普通恢复预览尚未处理，不能切换来源".into())}
    self.active=match workspace{Some(id)=>Some(storage::open(&recoveries,&namespace,&id,now)?),None=>None};self.response(parent,&namespace,now)
   },
   Request::List{..}|Request::Status{..}=>self.response(parent,&namespace,now),
  }
 }
}
#[tauri::command]
pub(crate) async fn ordinary_backup_action(app:tauri::AppHandle,request:Request)->Result<Value,String>{
 tauri::async_runtime::spawn_blocking(move || {
 let state=app.state::<crate::ordinary_research::State>();
 let parent=app.path().app_data_dir().map_err(|_|"普通资料目录不可用")?;
 let mut runtime=state.0.lock().map_err(|_|"普通资料会话不可用")?;
    let now=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|_|"系统时间无效")?.as_millis().try_into().map_err(|_|"系统时间超限")?;
 let result=runtime.backup(&parent,request,now);
 result
 }).await.map_err(|_|"普通资料任务中断，请重新读取状态")?
}

#[cfg(test)]mod tests{
 #[test]fn restored_market_uses_its_own_snapshot_blocks_writes_and_never_falls_back_for_legacy_packages(){
  let temp=tempfile::tempdir().unwrap();let parent=temp.path();let(watch,_)=populate(parent);let mut runtime=crate::ordinary_research::Runtime::default();
  let observation=|id:&str,title:&str|json!({"id":id.repeat(32),"title":title,"source_url":"https://example.com/backup-observation","published_ms":1,"observed_ms":3,"viewpoint":"Synthetic hypothesis","confidence_pct":0,"catalog":null,"instrument":null,"theme":null,"supporting":"","opposing":"","potential_impact":""});
  let invoke=|runtime:&crate::ordinary_research::Runtime,operation:Value,now|runtime.market(parent,serde_json::from_value(json!({"namespace":"guest","operation":operation})).unwrap(),now);
  invoke(&runtime,json!({"action":"market_insight_create","draft":observation("a","Snapshot observation"),"confirmed":true}),12).unwrap();
  let exported=runtime.backup(parent,Request::Export{namespace:"guest".into(),id:"c".repeat(32),watchlist:watch.clone()},13).unwrap();
  assert_eq!(exported["export"]["summary"]["market_included"],true);assert_eq!(exported["export"]["summary"]["market_insights"],1);
  let raw=std::fs::read(exported["export"]["package_path"].as_str().unwrap()).unwrap();
  invoke(&runtime,json!({"action":"market_insight_create","draft":observation("b","Current only observation"),"confirmed":true}),14).unwrap();
  let current=invoke(&runtime,json!({"action":"market_insight_list"}),14).unwrap();assert_eq!(current["market_insights"].as_array().unwrap().len(),2);
  let preview=runtime.backup(parent,Request::Prepare{namespace:"guest".into(),raw},15).unwrap();
  let token=preview["preview"]["token"].as_str().unwrap().to_owned();runtime.backup(parent,Request::Confirm{namespace:"guest".into(),token,confirmed:true},16).unwrap();
  let restored=invoke(&runtime,json!({"action":"market_insight_list"}),17).unwrap();assert_eq!(restored["market_insights"].as_array().unwrap().len(),1);assert_eq!(restored["market_insights"][0]["draft"]["title"],"Snapshot observation");
  assert!(invoke(&runtime,json!({"action":"market_insight_create","draft":observation("d","Forbidden restore write"),"confirmed":true}),18).unwrap_err().contains("只读"));
  assert!(runtime.market(parent,serde_json::from_value(json!({"namespace":"another","operation":{"action":"market_insight_list"}})).unwrap(),18).is_err());
  runtime.backup(parent,Request::Open{namespace:"guest".into(),workspace:None},19).unwrap();assert_eq!(invoke(&runtime,json!({"action":"market_insight_list"}),19).unwrap(),current);
  let legacy=storage::export(&parent.join("ordinary-research"),"guest",&watch,&parent.join("legacy-packages"),&"e".repeat(32),20).unwrap();let raw=std::fs::read(legacy.package_path).unwrap();
  let preview=runtime.backup(parent,Request::Prepare{namespace:"guest".into(),raw},21).unwrap();runtime.backup(parent,Request::Confirm{namespace:"guest".into(),token:preview["preview"]["token"].as_str().unwrap().into(),confirmed:true},22).unwrap();
  assert!(invoke(&runtime,json!({"action":"market_insight_list"}),23).unwrap_err().contains("未包含产业观察"));
  runtime.backup(parent,Request::Open{namespace:"guest".into(),workspace:None},24).unwrap();assert_eq!(invoke(&runtime,json!({"action":"market_insight_list"}),24).unwrap(),current);
 }
 use super::*;
 use nanfeng_storage::ordinary_research::{Store,Security};
 use nanfeng_core::research::{ResearchFact,OriginalReport,SourceReference,bytes_hash};
 fn security()->Security{Security{id:"US:BACKUP:USD:stock".into(),symbol:"BACKUP".into(),name:"Isolated ordinary backup".into(),venue:"US".into(),currency:"USD".into(),kind:"stock".into()}}
 fn populate(parent:&Path)->(storage::Watchlist,nanfeng_storage::identity_research::Selection){
  let mut store=Store::open(&parent.join("ordinary-research"),"guest",&security()).unwrap();let scope=store.scope.clone();let selection=nanfeng_storage::identity_research::Selection{catalog:scope.catalog.clone(),entity:scope.entity.clone(),thesis_id:"0".repeat(32),branch:"main".into()};
  store.save(&ResearchFact::Original(OriginalReport{id:"9".repeat(32),scope,canonical_source:SourceReference::Archive("native-original.txt".into()),published_ms:1,collected_ms:2,document:b"native ordinary content".to_vec(),document_sha256:bytes_hash(b"native ordinary content"),archive_extraction:None}),true,10).unwrap();
  (storage::Watchlist{version:1,revision:1,entries:vec![storage::WatchEntry{id:security().id,symbol:security().symbol,name:security().name,venue:"US".into(),currency:"USD".into(),kind:"stock".into(),changed_ms:3}]},selection)
 }
 fn read(runtime:&mut crate::ordinary_research::Runtime,parent:&Path,selection:&nanfeng_storage::identity_research::Selection,now:i64)->Value{
  runtime.dispatch(&parent.join("ordinary-research"),serde_json::from_value(json!({"namespace":"guest","security":security(),"operation":{"action":"research_view","selection":selection}})).unwrap(),now).unwrap()
 }
 #[test]fn ordinary_backup_native_nonempty_cancel_confirm_readonly_return_and_cold_reopen(){
  let temp=tempfile::tempdir().unwrap();let parent=temp.path();let(watch,selection)=populate(parent);let mut runtime=crate::ordinary_research::Runtime::default();let before=read(&mut runtime,parent,&selection,12);
  let e=runtime.backup(parent,Request::Export{namespace:"guest".into(),id:"a".repeat(32),watchlist:watch.clone()},12).unwrap();let path=e["export"]["package_path"].as_str().unwrap();let raw=std::fs::read(path).unwrap();
  let p=runtime.backup(parent,Request::Prepare{namespace:"guest".into(),raw:raw.clone()},13).unwrap();assert_eq!(p["preview"]["summary"]["research_facts"],1);assert_eq!(runtime.backup(parent,Request::Cancel{namespace:"guest".into()},14).unwrap()["workspaces"].as_array().unwrap().len(),0);
  let p=runtime.backup(parent,Request::Prepare{namespace:"guest".into(),raw:raw.clone()},15).unwrap();let token=p["preview"]["token"].as_str().unwrap().to_owned();assert!(runtime.backup(parent,Request::Confirm{namespace:"guest".into(),token:"b".repeat(32),confirmed:true},16).is_err());assert_eq!(runtime.backup(parent,Request::Status{namespace:"guest".into()},16).unwrap()["pending"],true);
  let opened=runtime.backup(parent,Request::Confirm{namespace:"guest".into(),token:token.clone(),confirmed:true},16).unwrap();assert_eq!(opened["readonly"],true);assert_eq!(opened["active"]["watchlist"],serde_json::to_value(&watch).unwrap());
  let after=read(&mut runtime,parent,&selection,12);assert_eq!(before,after);
  let denial=runtime.dispatch(&parent.join("ordinary-research"),serde_json::from_value(json!({"namespace":"guest","security":security(),"operation":{"action":"research_save","fact":{},"authorized":true}})).unwrap_or_else(|_|serde_json::from_value(json!({"namespace":"guest","security":null,"operation":{"action":"backup"}})).unwrap()),17).unwrap_err();assert!(denial.contains("只读"));
  assert!(runtime.backup(parent,Request::Confirm{namespace:"guest".into(),token:token.clone(),confirmed:true},17).is_err());let returned=runtime.backup(parent,Request::Open{namespace:"guest".into(),workspace:None},18).unwrap();assert_eq!(returned["readonly"],false);assert_eq!(read(&mut runtime,parent,&selection,12),before);
  drop(runtime);let mut cold=crate::ordinary_research::Runtime::default();let current=cold.backup(parent,Request::Status{namespace:"guest".into()},19).unwrap();assert_eq!(current["readonly"],false);assert_eq!(current["workspaces"].as_array().unwrap().len(),1);let reopened=cold.backup(parent,Request::Open{namespace:"guest".into(),workspace:Some(token)},19).unwrap();assert_eq!(reopened["readonly"],true);assert_eq!(read(&mut cold,parent,&selection,12),before);assert_eq!(std::fs::read(path).unwrap(),raw);
 }
 #[test]fn ordinary_backup_native_cross_scope_never_reuses_active_source_or_preview(){
  let temp=tempfile::tempdir().unwrap();let parent=temp.path();let(watch,_)=populate(parent);let mut runtime=crate::ordinary_research::Runtime::default();let e=runtime.backup(parent,Request::Export{namespace:"guest".into(),id:"c".repeat(32),watchlist:watch},12).unwrap();let raw=std::fs::read(e["export"]["package_path"].as_str().unwrap()).unwrap();let p=runtime.backup(parent,Request::Prepare{namespace:"guest".into(),raw:raw.clone()},13).unwrap();assert!(runtime.backup(parent,Request::Cancel{namespace:"account:else".into()},14).is_err());assert!(runtime.backup(parent,Request::Prepare{namespace:"account:else".into(),raw},14).is_err());let token=p["preview"]["token"].as_str().unwrap().to_owned();runtime.backup(parent,Request::Confirm{namespace:"guest".into(),token,confirmed:true},15).unwrap();assert!(runtime.dispatch(&parent.join("ordinary-research"),serde_json::from_value(json!({"namespace":"account:else","security":null,"operation":{"action":"accounts"}})).unwrap(),16).unwrap_err().contains("范围"));assert_eq!(runtime.backup(parent,Request::Status{namespace:"guest".into()},16).unwrap()["readonly"],true);
 }
 #[test]fn ordinary_backup_native_existing_package_catalog_preserves_source_and_rejects_corrupt_entries(){
  let temp=tempfile::tempdir().unwrap();let parent=temp.path();let(watch,selection)=populate(parent);let mut runtime=crate::ordinary_research::Runtime::default();let before=read(&mut runtime,parent,&selection,12);
  let e=runtime.backup(parent,Request::Export{namespace:"guest".into(),id:"e".repeat(32),watchlist:watch},12).unwrap();
  let catalog=runtime.backup(parent,Request::Packages{namespace:"guest".into()},12).unwrap();assert_eq!(catalog["packages"].as_array().unwrap().len(),1);assert_eq!(catalog["packages"][0],e["export"]);
  assert_eq!(runtime.backup(parent,Request::Packages{namespace:"account:else".into()},12).unwrap()["packages"].as_array().unwrap().len(),0);assert_eq!(read(&mut runtime,parent,&selection,12),before);
  std::fs::write(std::path::Path::new(e["export"]["package_path"].as_str().unwrap()).parent().unwrap().join(format!("{}.nfzpublic","f".repeat(32))),b"damaged").unwrap();assert!(runtime.backup(parent,Request::Packages{namespace:"guest".into()},12).is_err());assert_eq!(read(&mut runtime,parent,&selection,12),before);
 }
 #[test]fn ordinary_backup_native_explicit_return_after_scope_change_discards_old_preview_without_source_writes(){
  let temp=tempfile::tempdir().unwrap();let parent=temp.path();let(watch,selection)=populate(parent);let mut runtime=crate::ordinary_research::Runtime::default();let before=read(&mut runtime,parent,&selection,12);
  let e=runtime.backup(parent,Request::Export{namespace:"guest".into(),id:"d".repeat(32),watchlist:watch},12).unwrap();let raw=std::fs::read(e["export"]["package_path"].as_str().unwrap()).unwrap();
  let p=runtime.backup(parent,Request::Prepare{namespace:"guest".into(),raw},13).unwrap();let token=p["preview"]["token"].as_str().unwrap().to_owned();
  let blocked=runtime.backup(parent,Request::Status{namespace:"account:else".into()},14).unwrap();assert_eq!(blocked["source_blocked"],true);assert!(blocked["active"].is_null());assert_eq!(blocked["pending"],false);
  let returned=runtime.backup(parent,Request::Open{namespace:"account:else".into(),workspace:None},15).unwrap();assert_eq!(returned["source_blocked"],false);
  assert!(runtime.backup(parent,Request::Confirm{namespace:"guest".into(),token,confirmed:true},16).is_err());assert_eq!(read(&mut runtime,parent,&selection,12),before);
 }
 #[test]fn ordinary_backup_native_failed_switch_invalidates_original_preview_and_bad_catalog_is_unknown(){
  std::thread::Builder::new().stack_size(8*1024*1024).spawn(||{
   use nanfeng_core::research::*;
   let temp=tempfile::tempdir().unwrap();let parent=temp.path();let(watch,mut selection)=populate(parent);selection.thesis_id="4".repeat(32);let mut store=Store::open(&parent.join("ordinary-research"),"guest",&security()).unwrap();let scope=store.scope.clone();
   let evidence=ResearchEvidence{id:"7".repeat(32),scope:scope.clone(),original_report_id:"9".repeat(32),source:SourceReference::Archive("native-original.txt".into()),title:"Support".into(),author:"Fixture".into(),published_ms:1,collected_ms:3,applicable_from_ms:1,applicable_to_ms:None,locator:EvidenceLocator{label:"support".into(),byte_start:0,byte_end:6},archive_text_reference:None,document:b"native ordinary content".to_vec(),document_sha256:bytes_hash(b"native ordinary content"),kind:EvidenceKind::PublicFact,extraction:ExtractionMethod::Manual,model:None,supersedes:None};let mut counter=evidence.clone();counter.id="a".repeat(32);counter.title="Counter".into();counter.collected_ms=4;counter.locator=EvidenceLocator{label:"counter".into(),byte_start:7,byte_end:15};
   let candidate:ThesisCandidate=serde_json::from_value(json!({"id":"5".repeat(32),"scope":scope,"thesis_id":selection.thesis_id,"branch":"main","base_publication":null,"title":"Public scope backup test","body":"Only isolated public sources","time_horizon":"year","value_drivers":["growth"],"assumptions":["same scope"],"risks":["cost"],"invalidation_conditions":["loss"],"catalysts":["report"],"monitoring_metrics":["income"],"evidence":[{"anchor":{"evidence_id":evidence.id,"fingerprint":fingerprint(&evidence)},"stance":"support"},{"anchor":{"evidence_id":counter.id,"fingerprint":fingerprint(&counter)},"stance":"counter"}],"author":{"kind":"human","user_id":scope.owner},"created_ms":5})).unwrap();
   for fact in [ResearchFact::Evidence(evidence),ResearchFact::Evidence(counter),ResearchFact::Candidate(candidate)]{store.save(&fact,true,10).unwrap();}drop(store);let mut runtime=crate::ordinary_research::Runtime::default();let before=read(&mut runtime,parent,&selection,12);
   let prepare=serde_json::from_value(json!({"namespace":"guest","security":security(),"operation":{"action":"research_prepare","candidate_id":"5".repeat(32),"reason":"Explicit fixture review"}})).unwrap();let p=runtime.dispatch(&parent.join("ordinary-research"),prepare,13).unwrap();let token=p["research_preview"]["token"].as_str().unwrap().to_owned();
   // A bad target is retained. Failed source switching must not leave an old publication token live.
   let e=runtime.backup(parent,Request::Export{namespace:"guest".into(),id:"d".repeat(32),watchlist:watch},14).unwrap();let r=parent.join("ordinary-recoveries");
   // No published owner directory yet: use an empty complete restore to derive the real owner folder through the public API.
   let current=runtime.backup(parent,Request::Prepare{namespace:"guest".into(),raw:std::fs::read(e["export"]["package_path"].as_str().unwrap()).unwrap()},16).unwrap();let restore_token=current["preview"]["token"].as_str().unwrap().to_owned();runtime.backup(parent,Request::Confirm{namespace:"guest".into(),token:restore_token.clone(),confirmed:true},17).unwrap();let owner=std::fs::read_dir(&r).unwrap().map(|x|x.unwrap().path()).find(|p|p.join(&restore_token).exists()).unwrap();std::fs::create_dir(owner.join("e".repeat(32))).unwrap();
   let returned=runtime.backup(parent,Request::Open{namespace:"guest".into(),workspace:None},18).unwrap();assert_eq!(returned["readonly"],false);assert!(returned["workspaces"].is_null());assert!(returned["workspaces_error"].is_string());
   let fresh=runtime.dispatch(&parent.join("ordinary-research"),serde_json::from_value(json!({"namespace":"guest","security":security(),"operation":{"action":"research_prepare","candidate_id":"5".repeat(32),"reason":"Fresh source preview before failed switch"}})).unwrap(),19).unwrap();let fresh_token=fresh["research_preview"]["token"].as_str().unwrap().to_owned();
   assert!(runtime.backup(parent,Request::Open{namespace:"guest".into(),workspace:Some("f".repeat(32))},20).is_err());let stale=runtime.dispatch(&parent.join("ordinary-research"),serde_json::from_value(json!({"namespace":"guest","security":security(),"operation":{"action":"research_finish","token":fresh_token,"publish":true,"confirmed":true}})).unwrap(),21).unwrap_err();assert!(stale.contains("重新预览"));assert_eq!(read(&mut runtime,parent,&selection,12),before);
  }).unwrap().join().unwrap();
 }
}
