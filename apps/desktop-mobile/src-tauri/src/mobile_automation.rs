//! Android host for the shared local watch owner; no provider/network or new business writer.
use crate::{ledger::Request,local_watch_session::{self,Entry}};
use nanfeng_storage::{credentials::{KeyRepository,KeyId},ledger_workflow::Ledger};
use serde_json::{Value,json};
use std::{collections::BTreeMap,sync::Arc};

pub(crate) trait NotificationPlatform:Send+Sync {
    fn command(&self,request:Value)->Result<Value,String>;
}
#[derive(Default)]
pub(crate) struct Session {
    entries:BTreeMap<String,Entry>,last_poll_ms:i64,platform:Option<Arc<dyn NotificationPlatform>>,
    enabled:bool,authorized_ms:i64,flags:[bool;4],permission:String,error:Option<String>,
    deliveries:BTreeMap<String,Value>,probe:Option<Value>,
    system_ids:BTreeMap<String,String>,
}
impl Session {
    pub(crate) fn attach(&mut self,platform:Arc<dyn NotificationPlatform>){self.platform=Some(platform);}
    fn bridge(&self,request:Value)->Result<Value,String>{self.platform.as_ref().ok_or("ANDROID_NOTIFICATION_UNAVAILABLE")?.command(request)}
    fn status(&self)->Result<Value,String>{
        let ids=self.system_ids.values().cloned().chain(self.probe.as_ref().and_then(|p|p["id"].as_str()).map(str::to_owned)).collect::<Vec<_>>();
        let status=self.bridge(json!({"action":"status","ids":ids}))?;
        if !matches!(status["permission"].as_str(),Some("allowed"|"denied"|"unknown"))
            || ["active","activated"].iter().any(|name|status[*name].as_array().is_none_or(|items|
                items.len()>33||items.iter().enumerate().any(|(index,item)|items[..index].contains(item)||item.as_str().is_none_or(|id|id.len()!=32||!id.bytes().all(|b|b.is_ascii_hexdigit())||!ids.iter().any(|expected|expected==id))))) {
            return Err("ANDROID_NOTIFICATION_PROTOCOL：系统历史无法核对。".into());
        }Ok(status)
    }
    fn stop_notifications(&mut self)->Result<(),String>{
        self.enabled=false;self.flags=[false;4];
        for d in self.deliveries.values_mut(){d["activation_eligible"]=json!(false);}
        if self.deliveries.is_empty()&&self.probe.is_none(){return Ok(())}
        let result=self.bridge(json!({"action":"stop"})).and_then(|reply|if reply["stopped"]==true{Ok(())}else{Err("ANDROID_NOTIFICATION_STOP_UNKNOWN".into())});
        if result.is_ok(){if let Some(probe)=&mut self.probe{probe["status"]=json!("removed");}}
        if let Err(error)=&result{self.error=Some(error.clone());}result
    }
    pub(crate) fn stop(&mut self)->Result<(),String>{
        for entry in self.entries.values_mut(){entry.enabled=false;}self.stop_notifications()
    }
    pub(crate) fn suspend(&mut self){
        self.enabled=false;self.flags=[false;4];self.platform=None;
        for entry in self.entries.values_mut(){entry.enabled=false;}
        for d in self.deliveries.values_mut(){d["activation_eligible"]=json!(false);}
    }
    pub(crate) fn view(&mut self,owner:&str)->Value{
        if self.platform.is_some(){
            match self.status(){
                Ok(status)=>{
                    self.permission=status["permission"].as_str().unwrap_or("unknown").into();
                    if self.enabled&&self.permission!="allowed"{self.enabled=false;self.error=Some("Android通知权限已失效；核对后须本人再次授权。".into());}
                    for (id,d) in &mut self.deliveries {
                        let system=self.system_ids.get(id);
                        d["history"]=json!(if status["active"].as_array().is_some_and(|a|a.iter().any(|v|v.as_str()==system.map(String::as_str))){"present"}else{"absent"});
                        d["activated"]=json!(status["activated"].as_array().is_some_and(|a|a.iter().any(|v|v.as_str()==system.map(String::as_str))));
                    }
                    if let Some(probe)=&mut self.probe{probe["activated"]=json!(status["activated"].as_array().is_some_and(|a|a.contains(&probe["id"])));}
                },
                Err(error)=>{self.enabled=false;self.permission="unknown".into();self.error=Some(error);for d in self.deliveries.values_mut(){d["history"]=json!("unavailable");}}
            }
        }
        json!({"owner":owner,"platform":"android","jobs":self.entries,"poll_ms":5000,"maximum_jobs":32,
            "session_only":true,"background_supported":false,"last_poll_ms":self.last_poll_ms,
            "notifications":{"platform":"android","enabled":self.enabled,"meeting_due":self.flags[0],
                "decision_due":self.flags[1],"review_due":self.flags[2],"sell_due":self.flags[3],"session_only":true,
                "authorized_ms":self.authorized_ms,"permission":if self.permission.is_empty(){"unknown"}else{&self.permission},
                "error":self.error,"registration_probe":self.probe,"deliveries":self.deliveries.values().collect::<Vec<_>>(),
                "maximum_deliveries":32,"content":"generic_only"}})
    }
    pub(crate) fn handle<K:KeyRepository>(&mut self,operation:&Request,ledger:&mut Ledger<K>,now:i64)->Result<bool,String>{
        match operation{
            Request::WatchSchedulerState=>{},
            Request::WatchSchedulerStopAll=>self.stop()?,
            Request::WatchScheduler{job_id,enabled,confirmed}=>{
                let view=ledger.watch_view()?;let report=view.reports.iter().find(|r|r.job.id==*job_id).ok_or("观察任务不存在")?;
                local_watch_session::control(&mut self.entries,report,*enabled,*confirmed,now)?;
            },
            Request::WatchNotificationControl{enabled,confirmed,meeting_due,decision_due,review_due,sell_due}=>{
                if !enabled{self.stop_notifications()?;return Ok(true)}
                if !confirmed{return Err("开启Android通知需要本人显式授权本次会话".into())}
                if self.enabled{return Err("通知已授权；修改范围须先停止，再本人重新授权。".into())}
                if self.probe.as_ref().is_some_and(|p|p["status"]!="removed"){
                    return Err("原通用提示已有尝试；先读取回执并明确停止、核实撤回，再重新授权，不重发未知结果。".into());
                }
                let status=self.status()?;
                if status["permission"]!="allowed"{
                    self.permission=status["permission"].as_str().unwrap_or("unknown").into();
                    self.bridge(json!({"action":"request_permission"}))?;
                    return Err("ANDROID_NOTIFICATION_PERMISSION_REQUIRED：请完成系统授权并重新验证身份与资产，再本人开启。".into());
                }
                // A generic OS entry probe is an explicit part of consent. It creates no business fact.
                let id=KeyId::generate().map_err(|_|"ANDROID_NOTIFICATION_UNAVAILABLE")?.to_string();
                self.probe=Some(json!({"id":id,"status":"attempted","failed":null,"activated":false}));
                match self.bridge(json!({"action":"submit","id":id,"probe":true})){
                    Ok(reply) if reply["submitted"]==true=>self.probe.as_mut().unwrap()["status"]=json!("submitted"),
                    _=>{self.error=Some("Android通用入口提示结果未知；不自动重发，请先读取状态。".into());return Err(self.error.clone().unwrap())}
                }
                self.permission="allowed".into();self.authorized_ms=now;self.flags=[*meeting_due,*decision_due,*review_due,*sell_due];self.enabled=true;self.error=None;
            },
            _=>return Ok(false),
        }Ok(true)
    }
    fn submit(&mut self,id:String,mut receipt:Value)->Result<bool,String>{
        if self.deliveries.contains_key(&id){return Ok(false)}
        if self.deliveries.len()>=32{self.enabled=false;return Err("本次会话通知达到32条上限；请审阅原收件箱。".into())}
        receipt["notification_id"]=json!(id);receipt["status"]=json!("unknown");receipt["failed"]=Value::Null;
        receipt["activated"]=json!(false);receipt["history"]=json!("unavailable");
        receipt["activation_eligible"]=json!(true);
        self.deliveries.insert(id.clone(),receipt);
        let system=KeyId::generate().map_err(|_|"ANDROID_NOTIFICATION_UNAVAILABLE")?.to_string();self.system_ids.insert(id.clone(),system.clone());
        match self.bridge(json!({"action":"submit","id":system,"probe":false})){
            Ok(reply) if reply["submitted"]==true=>{self.deliveries.get_mut(&id).unwrap()["status"]=json!("submitted");Ok(true)},
            _=>Err("Android通知提交结果未知；已登记尝试，不自动重发。".into()),
        }
    }
    pub(crate) fn tick<K:KeyRepository>(&mut self,ledger:&mut Ledger<K>,now:i64)->Result<(),String>{
        let prior=self.last_poll_ms;self.last_poll_ms=now;
        if now<prior{self.stop()?;return Err("系统时钟回拨；本次调度已停止，须本人重新授权。".into())}
        let job=local_watch_session::poll_one(&mut self.entries,ledger,now);
        if !self.enabled{return Ok(())}
        if self.status()?["permission"]!="allowed"{self.stop()?;return Err("Android通知权限已失效。".into())}
        let mut cues=Vec::new();
        if self.flags[0]{for c in ledger.meeting_due_cues(now)?{cues.push((format!("meeting:{}:{}:{}",c.plan_id,c.candidate_id,c.cycle_id),"meeting",serde_json::to_value(c).map_err(|_|"通知回执无法编码")?));}}
        if self.flags[1]{for c in ledger.decision_due_cues(now)?{cues.push((format!("decision:{}:{}",c.decision_id,c.cycle_id),"decision",serde_json::to_value(c).map_err(|_|"通知回执无法编码")?));}}
        if self.flags[2]{for c in ledger.review_due_cues(now)?{cues.push((format!("review:{}:{}:{}",c.review_id,c.action_id,c.cycle_id),"review",serde_json::to_value(c).map_err(|_|"通知回执无法编码")?));}}
        if self.flags[3]{for c in ledger.sell_due_cues(now)?{cues.push((format!("sell:{}:{}:{}",c.plan_id,c.candidate_id,c.cycle_id),"sell",serde_json::to_value(c).map_err(|_|"通知回执无法编码")?));}}
        let withdraw=self.deliveries.iter().filter(|(id,d)|d["job_id"]==""&&!cues.iter().any(|(key,_,_)|key==*id)).map(|(id,_)|id.clone()).collect::<Vec<_>>();
        for id in withdraw{
            let reply=self.bridge(json!({"action":"cancel","id":self.system_ids.get(&id)}))?;
            if reply["cancelled"]!=true{return Err("ANDROID_NOTIFICATION_CANCEL_UNKNOWN".into())}
            self.deliveries.get_mut(&id).unwrap()["withdrawn"]=json!(true);
        }
        for (id,kind,cue) in cues{
            let mut receipt=json!({"job_id":"","run_id":"","completion_id":"","meeting":null,"decision":null,"review":null,"sell":null});receipt[kind]=cue;
            if self.submit(id,receipt)?{return Ok(())}
        }
        if let Some(job)=job{let view=ledger.watch_view()?;if let Some(report)=view.reports.iter().find(|r|r.job.id==job){
            for n in &report.notifications{if n.created_ms>=self.authorized_ms&&self.submit(n.id.clone(),json!({"job_id":n.job_id,"run_id":n.run_id,"completion_id":n.completion_id,"meeting":null,"decision":null,"review":null,"sell":null}))?{break}}
        }}Ok(())
    }
    pub(crate) fn fail(&mut self,error:String){let _=self.stop();self.error=Some(error);}
    pub(crate) fn forward(&mut self,owner:&str,mut dispatch:impl FnMut(Value)->Result<(),String>){
        self.view(owner);if !self.enabled{return}
        for (id,d) in &mut self.deliveries{
            if d["activated"]!=true||d["withdrawn"]==true||d["activation_eligible"]!=true||d["activation_forwarded"]==true{continue}
            let attempts=d["activation_attempts"].as_u64().unwrap_or(0);if attempts>=3{continue}
            d["activation_attempts"]=json!(attempts+1);
            let payload=json!({"owner":owner,"job_id":d["job_id"],"notification_id":id,
                "meeting":d["meeting"],"decision":d["decision"],"review":d["review"],"sell":d["sell"]});
            match dispatch(payload){Ok(())=>{d["activation_forwarded"]=json!(true);d["activation_error"]=Value::Null;},
                Err(_)=>d["activation_error"]=json!("点击导航派发失败，至多尝试3次；不重发系统通知。")}
        }
    }
}
