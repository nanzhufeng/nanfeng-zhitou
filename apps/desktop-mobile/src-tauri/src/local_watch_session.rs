//! Shared session authorization and fair dispatch. Ledger/Core own all persisted watch facts.
use nanfeng_core::watch_jobs::{JobState, WatchReport};
use nanfeng_storage::{credentials::KeyRepository, ledger_workflow::Ledger};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Serialize)]
pub(crate) struct Entry {
    pub(crate) enabled:bool, pub(crate) authorized_ms:i64, pub(crate) checked_ms:i64,
    pub(crate) last_run_ms:i64, pub(crate) error:Option<String>,
}
pub(crate) fn control(entries:&mut BTreeMap<String,Entry>,report:&WatchReport,enabled:bool,confirmed:bool,now:i64)->Result<(),String>{
    if enabled {
        if !confirmed{return Err("开启本地调度需要本人显式授权本次会话".into())}
        if matches!(report.state,JobState::Cancelled|JobState::ResultUnknown|JobState::Failed)
            || !report.job.privacy.local_only || !report.job.privacy.allow_evaluation {
            return Err("任务已取消、失败、结果未知或隐私未授权，须先审阅原事实".into())
        }
        if report.job.interval_ms<5000{return Err("本地自动跟踪间隔至少5秒".into())}
        let (_,offset)=nanfeng_core::market_sessions::iana_market_date_at(now,&report.job.calendar.timezone).map_err(|e|e.to_string())?;
        if offset!=report.job.calendar.utc_offset_minutes{return Err("冻结任务UTC偏移与当前交易时区规则不一致；请重新核对任务，不猜测日历".into())}
        if !entries.contains_key(&report.job.id)&&entries.len()>=32{return Err("本次会话最多授权32个本地任务".into())}
        entries.insert(report.job.id.clone(),Entry{enabled:true,authorized_ms:now,checked_ms:0,last_run_ms:0,error:None});
    }else if let Some(entry)=entries.get_mut(&report.job.id){entry.enabled=false;}
    Ok(())
}
pub(crate) fn poll_one<K:KeyRepository>(entries:&mut BTreeMap<String,Entry>,ledger:&mut Ledger<K>,now:i64)->Option<String>{
    let job_id=entries.iter().filter(|(_,e)|e.enabled).min_by_key(|(_,e)|e.checked_ms).map(|(id,_)|id.clone())?;
    let result=(||{
        let view=ledger.watch_view()?;
        let report=view.reports.iter().find(|r|r.job.id==job_id).ok_or("观察任务不存在")?;
        let last_run=entries[&job_id].last_run_ms;
        if last_run>0&&now.saturating_sub(last_run)<report.job.interval_ms{return Ok(false)}
        if report.next_due_ms.is_some_and(|due|due<=now){ledger.watch_local_tick(&job_id,now)?;return Ok(true)}
        if report.next_due_ms.is_none(){return Err("任务无可自动执行时点；请先审阅未知结果、预算、隐私或取消状态".into())}
        Ok::<_,String>(false)
    })();
    let entry=entries.get_mut(&job_id).unwrap();entry.checked_ms=now;
    match result{Ok(true)=>entry.last_run_ms=now,Ok(false)=>{},Err(error)=>{entry.enabled=false;entry.error=Some(error);}}
    entry.enabled.then_some(job_id)
}
