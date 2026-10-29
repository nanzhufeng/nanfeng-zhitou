//! Identity-session permission, generic OS cue only. Business reminders stay in the encrypted inbox.
use super::*;
use std::collections::BTreeMap;
use windows::{Data::Xml::Dom::XmlDocument, Foundation::TypedEventHandler, UI::Notifications::{NotificationSetting,ToastFailedEventArgs,ToastNotification,ToastNotificationManager},core::{HSTRING,Ref,Interface}};
const APP_ID: &str = if cfg!(debug_assertions) {"com.nanzhufeng.zhitou.local.debug"} else {"com.nanzhufeng.zhitou.local"};
#[derive(Default)]
pub(super) struct Session { owner:String, enabled:bool, meeting_due:bool, decision_due:bool, review_due:bool, sell_due:bool, authorized_ms:i64, epoch:u64, permission:String, error:Option<String>, deliveries:BTreeMap<String,Delivery>, registration_probe:Option<RegistrationProbe> }
struct RegistrationProbe { tag:String, group:String, status:String, epoch:u64, events:Arc<Mutex<Events>>, _toast:Option<ToastNotification> }
struct Delivery { tag:String, group:String, _toast:Option<ToastNotification>, epoch:u64, events:Arc<Mutex<Events>>, job_id:String, run_id:String, completion_id:String, meeting:Option<nanfeng_storage::business_alerts::MeetingDueCue>, decision:Option<nanfeng_storage::business_alerts::DecisionDueCue>, review:Option<nanfeng_storage::business_alerts::ReviewDueCue>, sell:Option<nanfeng_storage::business_alerts::SellDueCue>, withdrawn:bool }
#[derive(Default,Serialize)]
struct Events { failed:Option<String>, activated:bool, activation_forwarded:bool, activation_attempts:u8, activation_error:Option<String> }
impl Events {
 fn forward_with(&mut self,dispatch:impl FnOnce()->Result<(),String>)->bool {
  if !self.activated||self.activation_forwarded||self.activation_attempts>=3{return false}
  self.activation_attempts+=1;
  match dispatch(){
   Ok(())=>{self.activation_forwarded=true;self.activation_error=None;true},
   Err(_)=>{self.activation_error=Some("本机点击导航派发失败；至多尝试3次，不重发系统通知。".into());false}
  }
 }
}
fn failure(stage:&str,e:windows::core::Error)->String {format!("{stage}失败（Windows {:08X}）；不会自动重发。",e.code().0 as u32)}
fn permission()->Result<(),String>{
 let notifier=ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(APP_ID)).map_err(|e|failure("创建本机通知入口",e))?;
 match notifier.Setting().map_err(|e|failure("读取Windows通知权限",e))? {NotificationSetting::Enabled=>Ok(()),_=>Err("Windows通知未允许；请在系统设置核对后本人重新开启。".into())}
}
impl Session {
 pub(super) fn set_sell_due(&mut self, enabled:bool)->Result<(),String>{
  self.sell_due=enabled;
  if !enabled {for d in self.deliveries.values_mut().filter(|d|d.sell.is_some()){withdraw(d)?;}}
  Ok(())
 }
 pub(super) fn sell_due_enabled(&self)->bool{self.enabled && self.sell_due && !self.current_failure()}
 pub(super) fn poll_sells(&mut self,owner:&str,cues:&[nanfeng_storage::business_alerts::SellDueCue],allow_submit:bool)->Result<bool,String>{
  self.refresh_failure();if !self.sell_due_enabled()||self.owner!=owner{return Ok(false)}
  for d in self.deliveries.values_mut(){if let Some(c)=&d.sell {if !cues.contains(c){withdraw(d)?;}}}
  if allow_submit {for c in cues {
   let id=format!("sell:{}:{}:{}",c.plan_id,c.candidate_id,c.cycle_id);
   if !self.deliveries.contains_key(&id){self.submit_delivery(owner,&id,"","","",None,None,None,Some(c.clone()))?;return Ok(true)}
  }}
  Ok(false)
 }
 pub(super) fn set_review_due(&mut self, enabled:bool)->Result<(),String>{
  self.review_due=enabled;
  if !enabled {for d in self.deliveries.values_mut().filter(|d|d.review.is_some()){withdraw(d)?;}}
  Ok(())
 }
 pub(super) fn review_due_enabled(&self)->bool{self.enabled && self.review_due && !self.current_failure()}
 pub(super) fn poll_reviews(&mut self,owner:&str,cues:&[nanfeng_storage::business_alerts::ReviewDueCue],allow_submit:bool)->Result<bool,String>{
  self.refresh_failure();if !self.review_due_enabled()||self.owner!=owner{return Ok(false)}
  for d in self.deliveries.values_mut(){if let Some(c)=&d.review {if !cues.contains(c){withdraw(d)?;}}}
  if allow_submit {for c in cues {
   let id=format!("review:{}:{}:{}",c.review_id,c.action_id,c.cycle_id);
   if !self.deliveries.contains_key(&id){self.submit_delivery(owner,&id,"","","",None,None,Some(c.clone()),None)?;return Ok(true)}
  }}
  Ok(false)
 }
 pub(super) fn set_decision_due(&mut self, enabled:bool)->Result<(),String>{
  self.decision_due=enabled;
  if !enabled {for d in self.deliveries.values_mut().filter(|d|d.decision.is_some()){withdraw(d)?;}}
  Ok(())
 }
 pub(super) fn decision_due_enabled(&self)->bool{self.enabled && self.decision_due && !self.current_failure()}
 pub(super) fn poll_decisions(&mut self,owner:&str,cues:&[nanfeng_storage::business_alerts::DecisionDueCue],allow_submit:bool)->Result<bool,String>{
  self.refresh_failure();if !self.decision_due_enabled()||self.owner!=owner{return Ok(false)}
  for d in self.deliveries.values_mut(){if let Some(c)=&d.decision {if !cues.contains(c){withdraw(d)?;}}}
  if allow_submit {for c in cues {
   let id=format!("decision:{}:{}",c.decision_id,c.cycle_id);
   if !self.deliveries.contains_key(&id){self.submit_delivery(owner,&id,"","","",None,Some(c.clone()),None,None)?;return Ok(true)}
  }}
  Ok(false)
 }
 pub(super) fn set_meeting_due(&mut self, enabled:bool)->Result<(),String>{
  self.meeting_due=enabled;
  if !enabled {for d in self.deliveries.values_mut().filter(|d|d.meeting.is_some()){withdraw(d)?;}}
  Ok(())
 }
 pub(super) fn meeting_due_enabled(&self)->bool{self.enabled && self.meeting_due && !self.current_failure()}
 pub(super) fn fail(&mut self,error:String){self.enabled=false;self.error=Some(error);}
 pub(super) fn poll_meetings(&mut self,owner:&str,cues:&[nanfeng_storage::business_alerts::MeetingDueCue])->Result<bool,String>{
  self.refresh_failure();if !self.meeting_due_enabled()||self.owner!=owner{return Ok(false)}
  // Withdraw only our precise receipts when the calendar/handling truth stops being actionable.
  for d in self.deliveries.values_mut(){if let Some(c)=&d.meeting {if !cues.contains(c){
   withdraw(d)?;
  }}}
  for c in cues {
   let id=format!("meeting:{}:{}:{}",c.plan_id,c.candidate_id,c.cycle_id);
   if !self.deliveries.contains_key(&id){self.submit_delivery(owner,&id,"","","",Some(c.clone()),None,None,None)?;return Ok(true)}
  }
  Ok(false)
 }
 fn current_failure(&self)->bool{self.registration_probe.as_ref().is_some_and(|p|p.epoch==self.epoch&&p.events.lock().is_ok_and(|e|e.failed.is_some()))||self.deliveries.values().any(|d|d.epoch==self.epoch&&!d.withdrawn&&d.events.lock().is_ok_and(|e|e.failed.is_some()))}
 // The Windows Toolkit primes identity-less apps before reading Setting. This is
 // only attempted after explicit consent, never during a read or automatic tick.
 fn permission_after_consent(&mut self,owner:&str)->Result<(),String>{
  let notifier=ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(APP_ID)).map_err(|e|failure("创建本机通知入口",e))?;
  match notifier.Setting(){
   Ok(NotificationSetting::Enabled)=>return Ok(()),
   Ok(_)=>return Err("Windows通知未允许；请在系统设置核对后本人重新开启。".into()),
   Err(e) if e.code().0!=0x80070490_u32 as i32=>return Err(failure("读取Windows通知权限",e)),
   Err(_)=>{}
  }
  if self.registration_probe.is_some(){return Err("本次会话已尝试通知身份注册；权限仍无法核实，不会自动重发注册探针。".into())}
  let tag=uuid::Uuid::new_v4().simple().to_string()[..16].to_string();
  let group=nanfeng_core::research::fingerprint(&owner)[..16].to_string();
  let events=Arc::new(Mutex::new(Events::default()));
  self.registration_probe=Some(RegistrationProbe{tag:tag.clone(),group:group.clone(),status:"attempted".into(),epoch:self.epoch,events:events.clone(),_toast:None});
  let result=(||{
   let xml=XmlDocument::new().map_err(|e|failure("创建通知注册探针",e))?;
   xml.LoadXml(&HSTRING::from("<toast><visual><binding template=\"ToastGeneric\"><text>南枫智投本机通知身份核对</text></binding></visual><audio silent=\"true\"/></toast>")).map_err(|e|failure("填入通知注册探针",e))?;
   let toast=ToastNotification::CreateToastNotification(&xml).map_err(|e|failure("创建注册提醒",e))?;
   toast.SetTag(&HSTRING::from(&tag)).and_then(|_|toast.SetGroup(&HSTRING::from(&group))).and_then(|_|toast.SetSuppressPopup(true)).map_err(|e|failure("限制注册探针呈现",e))?;
   let expires=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|_|"系统时间不可用")?.as_nanos()/100+116444736000000000+150000000;
   let expiry=windows::Foundation::PropertyValue::CreateDateTime(windows::Foundation::DateTime{UniversalTime:expires.try_into().map_err(|_|"系统时间超限")?}).and_then(|v|v.cast::<windows::Foundation::IReference<windows::Foundation::DateTime>>()).map_err(|e|failure("设置注册探针期限",e))?;
   toast.SetExpirationTime(&expiry).map_err(|e|failure("设置注册探针期限",e))?;
   toast.Failed(&TypedEventHandler::new(move|_,args:Ref<ToastFailedEventArgs>|{if let Some(args)=args.as_ref(){if let Ok(mut state)=events.lock(){state.failed=Some(format!("Windows {:08X}",args.ErrorCode()?.0 as u32));}}Ok(())})).map_err(|e|failure("监听注册探针失败",e))?;
   notifier.Show(&toast).map_err(|e|failure("提交本人通知注册探针",e))?;
   let probe=self.registration_probe.as_mut().unwrap();probe._toast=Some(toast);probe.status="submitted".into();
   ToastNotificationManager::History().and_then(|h|h.RemoveGroupedTagWithId(&HSTRING::from(&tag),&HSTRING::from(&group),&HSTRING::from(APP_ID))).map_err(|e|failure("撤回注册探针",e))?;
   self.registration_probe.as_mut().unwrap().status="removed".into();
   permission()
  })();
  if let Err(error)=&result{self.registration_probe.as_mut().unwrap().events.lock().map_err(|_|"通知注册状态不可用")?.failed=Some(error.clone());}
  result
 }
 fn refresh_failure(&mut self){if self.current_failure(){self.enabled=false;self.error=Some("Windows通知已报告失败；已停止本次会话通知，须本人核对后重新授权。".into());}}
 pub(super) fn control(&mut self,owner:&str,enabled:bool,confirmed:bool,now:i64)->Result<(),String>{
  self.refresh_failure();
  if !enabled {return self.stop()}
  if !confirmed {return Err("本机通知需要本人明确授权本次会话；默认内容不含账户、金额、证券或原文。".into())}
  if !self.owner.is_empty()&&self.owner!=owner {return Err("本机通知身份不匹配".into())}
  if self.enabled {return Ok(())}
  self.enabled=false;self.permission="unknown".into();self.error=None;
  self.epoch=self.epoch.checked_add(1).ok_or("通知授权次数超过容量限制")?;
  self.owner=owner.into();
  let result=crate::notification_identity::prepare_local_notifications(APP_ID).and_then(|_|self.permission_after_consent(owner));
  if let Err(error)=result {self.error=Some(error.clone());return Err(error)}
  self.owner=owner.into();self.permission="allowed".into();self.authorized_ms=now;self.enabled=true;Ok(())
 }
 pub(super) fn stop(&mut self)->Result<(),String>{
  self.enabled=false;self.meeting_due=false;self.decision_due=false;self.review_due=false;self.sell_due=false;
  let result=(||{if self.deliveries.is_empty()&&self.registration_probe.is_none(){return Ok(())}let history=ToastNotificationManager::History().map_err(|e|failure("读取本人通知清理入口",e))?;
   if let Some(p)=&self.registration_probe{history.RemoveGroupedTagWithId(&HSTRING::from(&p.tag),&HSTRING::from(&p.group),&HSTRING::from(APP_ID)).map_err(|e|failure("撤回注册探针",e))?;}
   for d in self.deliveries.values(){history.RemoveGroupedTagWithId(&HSTRING::from(&d.tag),&HSTRING::from(&d.group),&HSTRING::from(APP_ID)).map_err(|e|failure("撤回本人通知",e))?;}Ok::<_,String>(())})();
  if let Err(error)=&result {self.error=Some(error.clone())}result
 }
 pub(super) fn view(&self)->Value{
  let history=own_history();
  let deliveries=self.deliveries.iter().map(|(id,d)|{let events=d.events.lock().ok();json!({"notification_id":id,"job_id":d.job_id,"run_id":d.run_id,"completion_id":d.completion_id,"meeting":d.meeting,"decision":d.decision,"review":d.review,"sell":d.sell,"status":if events.as_ref().is_some_and(|v|v.failed.is_some()){"failed"}else if d._toast.is_some(){"submitted"}else{"unknown"},"failed":events.as_ref().and_then(|v|v.failed.clone()),"activated":events.as_ref().is_some_and(|v|v.activated),"activation_forwarded":events.as_ref().is_some_and(|v|v.activation_forwarded),"activation_error":events.as_ref().and_then(|v|v.activation_error.clone()),"history":match &history {Ok(items) if items.contains(&(d.tag.clone(),d.group.clone()))=>"present",Ok(_)=>"absent",Err(_)=>"unavailable"},"history_error":history.as_ref().err()})}).collect::<Vec<_>>();
  json!({"enabled":self.enabled&&!self.current_failure(),"meeting_due":self.meeting_due,"decision_due":self.decision_due,"review_due":self.review_due,"sell_due":self.sell_due,"session_only":true,"authorized_ms":self.authorized_ms,"permission":self.permission,"error":if self.current_failure(){Some("Windows通知已报告失败；已停止，须本人核对后重新授权。".to_string())}else{self.error.clone()},"registration_probe":self.registration_probe.as_ref().map(|p|json!({"status":p.status,"failed":p.events.lock().ok().and_then(|e|e.failed.clone())})),"deliveries":deliveries,"maximum_deliveries":32,"content":"generic_only"})
 }
 pub(super) fn eligible(&self,owner:&str,n:&nanfeng_core::watch_jobs::WatchNotification)->bool{self.enabled&&self.owner==owner&&n.created_ms>=self.authorized_ms&&!self.deliveries.contains_key(&n.id)}
 pub(super) fn submit(&mut self,owner:&str,n:&nanfeng_core::watch_jobs::WatchNotification)->Result<(),String>{
  self.refresh_failure();
  if !self.eligible(owner,n){return Ok(())}
  self.submit_delivery(owner,&n.id,&n.job_id,&n.run_id,&n.completion_id,None,None,None,None)
 }
 fn submit_delivery(&mut self,owner:&str,id:&str,job_id:&str,run_id:&str,completion_id:&str,meeting:Option<nanfeng_storage::business_alerts::MeetingDueCue>,decision:Option<nanfeng_storage::business_alerts::DecisionDueCue>,review:Option<nanfeng_storage::business_alerts::ReviewDueCue>,sell:Option<nanfeng_storage::business_alerts::SellDueCue>)->Result<(),String>{
  if self.deliveries.len()>=32 {self.enabled=false;self.error=Some("本次会话通知达到32条上限；请审阅本地收件箱。".into());return Ok(())}
  let group=nanfeng_core::research::fingerprint(&owner)[..16].to_string();
  let tag=nanfeng_core::research::fingerprint(&id)[..16].to_string();
  let events=Arc::new(Mutex::new(Events::default()));
  // Record before OS submission: a failed or unknown result is never automatically retried.
  self.deliveries.insert(id.into(),Delivery{tag:tag.clone(),group:group.clone(),epoch:self.epoch,_toast:None,events:events.clone(),job_id:job_id.into(),run_id:run_id.into(),completion_id:completion_id.into(),meeting,decision,review,sell,withdrawn:false});
  let result=(||{
   permission()?;
   let xml=XmlDocument::new().map_err(|e|failure("创建通用提醒",e))?;
   xml.LoadXml(&HSTRING::from("<toast><visual><binding template=\"ToastGeneric\"><text>南枫智投</text><text>有本地待办提醒，请打开应用并核对当前身份收件箱。</text></binding></visual><audio silent=\"true\"/></toast>")).map_err(|e|failure("填入通用提醒",e))?;
   let toast=ToastNotification::CreateToastNotification(&xml).map_err(|e|failure("创建Windows提醒",e))?;
   toast.SetTag(&HSTRING::from(&tag)).map_err(|e|failure("设置提醒标识",e))?;toast.SetGroup(&HSTRING::from(&group)).map_err(|e|failure("设置身份分组",e))?;
   let failed=events.clone();toast.Failed(&TypedEventHandler::new(move|_,args:Ref<ToastFailedEventArgs>|{if let Some(args)=args.as_ref(){if let Ok(mut state)=failed.lock(){state.failed=Some(format!("Windows {:08X}",args.ErrorCode()?.0 as u32));}}Ok(())})).map_err(|e|failure("监听提醒失败",e))?;
   toast.Activated(&TypedEventHandler::new(move|_,_|{if let Ok(mut state)=events.lock(){state.activated=true;}Ok(())})).map_err(|e|failure("监听提醒点击",e))?;
   ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(APP_ID)).and_then(|notifier|notifier.Show(&toast)).map_err(|e|failure("提交Windows提醒",e))?;
   self.deliveries.get_mut(id).unwrap()._toast=Some(toast);Ok::<_,String>(())
  })();
  if let Err(error)=&result{self.enabled=false;self.error=Some(error.clone());if let Ok(mut state)=self.deliveries[id].events.lock(){state.failed=Some(error.clone());}}
  result
 }
 pub(super) fn forward_activations(&mut self,owner:&str,app:&tauri::AppHandle){
  self.refresh_failure();if !self.enabled||self.owner!=owner{return}
  use tauri::{Emitter,Manager};
  for (id,d) in &self.deliveries {if d.epoch!=self.epoch||d.withdrawn||d.meeting.is_some()&&!self.meeting_due||d.decision.is_some()&&!self.decision_due||d.review.is_some()&&!self.review_due||d.sell.is_some()&&!self.sell_due{continue}if let Ok(mut events)=d.events.lock(){if events.forward_with(||app.emit("local-watch-notification-activated",json!({"owner":owner,"job_id":d.job_id,"notification_id":id,"meeting":d.meeting,"decision":d.decision,"review":d.review,"sell":d.sell})).map_err(|e|e.to_string())) {
   if let Some(window)=app.get_webview_window("main"){let _=window.show();let _=window.set_focus();}
  }}}
 }
}
fn withdraw(d:&mut Delivery)->Result<(),String>{
 if d.withdrawn{return Ok(())}
 // Block late callbacks before cleanup, including when Windows cleanup itself fails.
 d.withdrawn=true;
 ToastNotificationManager::History().and_then(|h|h.RemoveGroupedTagWithId(&HSTRING::from(&d.tag),&HSTRING::from(&d.group),&HSTRING::from(APP_ID))).map_err(|e|failure("撤回已处理会议提醒",e))
}
fn own_history()->Result<Vec<(String,String)>,String>{
 let items=ToastNotificationManager::History().and_then(|h|h.GetHistoryWithId(&HSTRING::from(APP_ID))).map_err(|e|failure("读取本应用通知历史",e))?;
 let count=items.Size().map_err(|e|failure("读取本应用通知数量",e))?;if count>128{return Err("本应用系统通知历史超过128条核对上限。".into())}
 let mut keys=Vec::new();for i in 0..count {let item=items.GetAt(i).map_err(|e|failure("读取本应用通知项",e))?;keys.push((item.Tag().map_err(|e|failure("核对通知标识",e))?.to_string(),item.Group().map_err(|e|failure("核对身份分组",e))?.to_string()));}Ok(keys)
}
impl Drop for Session {fn drop(&mut self){let _=self.stop();}}
#[cfg(test)]
mod tests {
 use super::*;
 #[test]
 fn activation_dispatch_failure_is_visible_and_bounded_without_os_resubmission(){
  let mut events=Events::default();let mut calls=0;
  assert!(!events.forward_with(||{calls+=1;Ok(())}));assert_eq!(calls,0,"no real activation means no dispatch");
  events.activated=true;
  assert!(!events.forward_with(||Err("emit failed".into())));assert!(!events.activation_forwarded);assert!(events.activation_error.is_some());
  assert!(events.forward_with(||Ok(())));assert!(events.activation_forwarded);assert!(events.activation_error.is_none());
  assert!(!events.forward_with(||{calls+=1;Ok(())}));assert_eq!(calls,0,"successful dispatch is not repeated");
  let mut exhausted=Events{activated:true,..Events::default()};
  for _ in 0..3 {assert!(!exhausted.forward_with(||{calls+=1;Err("emit failed".into())}));}
  assert!(!exhausted.forward_with(||{calls+=1;Ok(())}));assert_eq!(calls,3);assert!(!exhausted.activation_forwarded);assert!(exhausted.activation_error.is_some());
 }
 fn notice(id:&str,created:i64)->nanfeng_core::watch_jobs::WatchNotification{serde_json::from_value(json!({"id":id,"job_id":"job","run_id":"run","completion_id":"completion","dedup_key":"dedup","kind":"task_failure","created_ms":created,"data_cutoff_ms":created,"source_fingerprint":"source","title":"private content must not leave inbox","action":{"kind":"inspect_job","id":"job"},"local_inbox_only":true})).unwrap()}
 fn delivery(epoch:u64)->Delivery{Delivery{tag:"tag".into(),group:"group".into(),_toast:None,epoch,events:Arc::new(Mutex::new(Events::default())),job_id:"job".into(),run_id:"run".into(),completion_id:"completion".into(),meeting:None,decision:None,review:None,sell:None,withdrawn:false}}
 #[test]
 fn sell_scope_dedup_and_withdrawn_late_failure_keep_other_scopes_alive(){
  let cue=nanfeng_storage::business_alerts::SellDueCue{plan_id:"1".repeat(32),candidate_id:"2".repeat(32),months:1,due_ms:0,cycle_id:"2".repeat(32)};
  let id=format!("sell:{}:{}:{}",cue.plan_id,cue.candidate_id,cue.cycle_id);
  let mut s=Session::default();s.owner="owner".into();s.enabled=true;s.sell_due=true;s.review_due=true;s.epoch=1;
  let mut d=delivery(1);d.sell=Some(cue.clone());d.job_id.clear();d.run_id.clear();d.completion_id.clear();d.withdrawn=true;
  d.events.lock().unwrap().failed=Some("late failure after precise sell withdrawal".into());
  s.deliveries.insert(id,d);
  assert!(!s.poll_sells("foreign",&[cue.clone()],true).unwrap());
  assert!(!s.poll_sells("owner",&[cue.clone()],true).unwrap(),"same original cycle never resubmits");
  let mut next=cue.clone();next.cycle_id="3".repeat(32);
  assert!(!s.poll_sells("owner",&[next],false).unwrap(),"tick allowance already consumed");
  assert!(s.enabled&&s.review_due_enabled());
  s.set_sell_due(false).unwrap();assert!(!s.sell_due_enabled());assert!(s.review_due_enabled());assert_eq!(s.deliveries.len(),1);
  s.deliveries.clear();s.stop().unwrap();
 }
 #[test]
 fn review_scope_dedup_and_withdrawn_late_failure_keep_other_scopes_alive(){
  let cue=nanfeng_storage::business_alerts::ReviewDueCue{review_id:"1".repeat(32),action_id:"2".repeat(32),due_ms:0,cycle_id:"2".repeat(32)};
  let id=format!("review:{}:{}:{}",cue.review_id,cue.action_id,cue.cycle_id);
  let mut s=Session::default();s.owner="owner".into();s.enabled=true;s.review_due=true;s.decision_due=true;s.epoch=1;
  let mut d=delivery(1);d.review=Some(cue.clone());d.job_id.clear();d.run_id.clear();d.completion_id.clear();d.withdrawn=true;
  d.events.lock().unwrap().failed=Some("late failure after precise review withdrawal".into());
  s.deliveries.insert(id,d);
  assert!(!s.poll_reviews("foreign",&[cue.clone()],true).unwrap());
  assert!(!s.poll_reviews("owner",&[cue.clone()],true).unwrap(),"same original cycle never attempts OS resubmission");
  let mut next=cue.clone();next.cycle_id="3".repeat(32);
  assert!(!s.poll_reviews("owner",&[next],false).unwrap(),"another scope has consumed this tick's submission allowance");
  assert!(s.enabled&&s.decision_due_enabled());
  s.set_review_due(false).unwrap();assert!(!s.review_due_enabled());assert!(s.decision_due_enabled());assert_eq!(s.deliveries.len(),1,"old receipt retained");
  s.deliveries.clear();s.registration_probe=None;s.stop().unwrap();
 }
 #[test]
 fn local_notification_session_identity_epoch_and_dedup(){
  let mut s=Session::default();assert!(!s.eligible("owner",&notice("new",100)));
  assert!(s.control("owner",true,false,90).is_err());assert!(!s.enabled);
  assert!(s.registration_probe.is_none(),"unconfirmed opt-in cannot submit a registration probe");
  s.owner="owner".into();s.enabled=true;s.authorized_ms=90;s.epoch=1;
  assert!(!s.eligible("foreign",&notice("new",100)));assert!(!s.eligible("owner",&notice("old",89)));assert!(s.eligible("owner",&notice("new",100)));
  s.deliveries.insert("failed".into(),delivery(1));s.deliveries["failed"].events.lock().unwrap().failed=Some("late Windows failure".into());
  s.refresh_failure();assert!(!s.enabled);assert!(s.error.is_some());
  // A later explicit authorization retains old IDs, but only its own epoch can revoke it.
  s.epoch=2;s.enabled=true;s.authorized_ms=110;s.error=None;s.refresh_failure();assert!(s.enabled);
  let mut withdrawn=delivery(2);withdrawn.withdrawn=true;
  withdrawn.events.lock().unwrap().failed=Some("late callback after exact child-scope withdrawal".into());
  s.deliveries.insert("withdrawn-child".into(),withdrawn);
  s.refresh_failure();assert!(s.enabled,"a withdrawn child notification cannot revoke other scopes");
  assert!(!s.eligible("owner",&notice("failed",120)));assert!(s.eligible("owner",&notice("new",120)));
  s.deliveries.insert("current".into(),delivery(2));s.deliveries["current"].events.lock().unwrap().failed=Some("current failure".into());s.refresh_failure();assert!(!s.enabled);
  s.deliveries.clear();
  let events=Arc::new(Mutex::new(Events{failed:Some("old registration failure".into()),..Events::default()}));
  s.registration_probe=Some(RegistrationProbe{tag:"probe".into(),group:"owner".into(),status:"submitted".into(),epoch:2,events:events.clone(),_toast:None});
  s.epoch=3;s.enabled=true;s.refresh_failure();assert!(s.enabled,"historical or late probe failure cannot revoke a later verified authorization");
  s.registration_probe.as_mut().unwrap().epoch=3;s.refresh_failure();assert!(!s.enabled,"current probe failure still revokes authorization");
  s.registration_probe=None;
  // Test intentionally holds no real Windows toast; avoid OS history cleanup.
  s.deliveries.clear();s.stop().unwrap();assert!(!s.enabled);
 }
}
