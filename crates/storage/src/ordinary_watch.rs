//! Public local watch adapter. Core owns jobs/runs/inbox; no identity vault or transport.
use crate::{ordinary_research::Store, identity_watch::{Command,Preview,View}, watch_jobs as facts};
use nanfeng_core::{watch_jobs::*, research::{ResearchFact,fingerprint}, valuation::ValuationFact, ai_workflow::{CostRecord,CostStatus}};
use rusqlite::{params,TransactionBehavior};
fn err(e:impl std::fmt::Display)->String{e.to_string()}
fn id()->Result<String,String>{crate::credentials::KeyId::generate().map(|x|x.to_string()).map_err(err)}
impl Store {
    pub(crate) fn ordinary_watch_schema(&mut self)->Result<(),String>{
        self.valuation_schema()?;
        if self.readonly{
            let foreign:i64=self.cn.query_row("SELECT count(*) FROM watch_job_facts WHERE owner!=?1 OR catalog!=?2 OR entity!=?3",params![self.scope.owner,self.scope.catalog,self.scope.entity],|r|r.get(0)).map_err(err)?;
            return if foreign==0{Ok(())}else{Err("普通跟踪存在异范围事实，原资料保留".into())};
        }
        let tx=self.cn.transaction_with_behavior(TransactionBehavior::Immediate).map_err(err)?;
        let exists:bool=tx.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='watch_job_facts')",[],|r|r.get(0)).map_err(err)?;
        if !exists{tx.execute_batch(facts::FACT_SCHEMA).map_err(err)?;tx.execute_batch(facts::HANDLING_SCHEMA).map_err(err)?;}
        let foreign:i64=tx.query_row("SELECT count(*) FROM watch_job_facts WHERE owner!=?1 OR catalog!=?2 OR entity!=?3",params![self.scope.owner,self.scope.catalog,self.scope.entity],|r|r.get(0)).map_err(err)?;
        if foreign!=0{return Err("普通跟踪存在异范围事实，原资料保留".into())}
        tx.commit().map_err(err)
    }
    pub fn ordinary_watch_view(&mut self)->Result<View,String>{
        let tables:Vec<(String,String)>=self.cn.prepare("SELECT name,type FROM sqlite_schema WHERE name IN ('watch_job_facts','watch_notification_handling')").map_err(err)?.query_map([],|r|Ok((r.get(0)?,r.get(1)?))).map_err(err)?.collect::<Result<_,_>>().map_err(err)?;
        if tables.is_empty(){return Ok(View{reports:vec![],facts:vec![],handling:vec![]})}
        if tables.len()!=2||tables.iter().any(|(_,kind)|kind!="table"){return Err("普通跟踪结构不完整，原资料保留".into())}
        self.ordinary_watch_schema()?;
        let decisions=self.ordinary_decision_history()?;
        let ids=self.cn.prepare("SELECT job_id FROM watch_job_facts WHERE kind='job' ORDER BY seq DESC").map_err(err)?.query_map([],|r|r.get::<_,String>(0)).map_err(err)?.collect::<Result<Vec<_>,_>>().map_err(err)?;
        let mut reports=vec![];let mut all=vec![];
        for jid in ids{let h=facts::ordinary_snapshot(&self.cn,&jid,&self.book).map_err(err)?;let r=report(&h,&self.book,&jid).map_err(err)?;
            if let Some(did)=&r.job.source_decision{let d=decisions.iter().find(|d|d.id==*did).ok_or("普通跟踪本人决定缺失")?;if d.draft.instrument!=self.scope.entity||d.draft.opportunity_id!=r.job.opportunity_observation{return Err("普通跟踪本人决定来源范围变化".into())}}
            reports.push(r);all.extend(h);}
        Ok(View{reports,facts:all,handling:facts::notification_handling_with_book(&self.cn,&self.scope.owner,Some(&self.book)).map_err(err)?})
    }
    fn ordinary_watch_sources(&self)->Result<WatchSources,String>{
        Ok(WatchSources{research:crate::research::history_with_book(&self.cn,&self.scope,&self.book).map_err(err)?.into_iter().map(|(_,f)|f).collect(),valuations:crate::valuation::validated_facts_with_book(&self.cn,&self.scope,&self.book).map_err(err)?,calendar:vec![]})
    }
    fn ordinary_watch_fingerprint(&self,jid:&str)->Result<String,String>{
        let exists:bool=self.cn.query_row("SELECT EXISTS(SELECT 1 FROM watch_job_facts WHERE job_id=?1)",[jid],|r|r.get(0)).map_err(err)?;
        let h=if exists{facts::ordinary_snapshot(&self.cn,jid,&self.book).map_err(err)?}else{vec![]};
        Ok(fingerprint(&(WATCH_VERSION,"ordinary-review",&self.scope,jid,h,self.ordinary_watch_sources()?,&self.book,facts::notification_handling_with_book(&self.cn,&self.scope.owner,Some(&self.book)).map_err(err)?)))
    }
    pub fn ordinary_watch_prepare(&mut self,command:Command,now:i64)->Result<Box<Preview>,String>{
        self.ordinary_watch_schema()?;
        if let Command::CreateFromDecision{decision_id,task_key,interval_ms}=&command{
            let d=self.ordinary_decision_history()?.into_iter().find(|d|d.id==*decision_id).ok_or("普通跟踪本人决定不存在")?;
            if d.created_ms>now || d.draft.valuation_ids.len()!=1{return Err("本人决定需明确单一正式估值来源，不能猜测跟踪目标".into())}
            let mut preview=self.ordinary_watch_prepare(Command::Create{valuation_id:d.draft.valuation_ids[0].clone(),opportunity_observation:d.draft.opportunity_id.clone(),task_key:task_key.clone(),interval_ms:*interval_ms,utc_offset_minutes:0,budget:"0".parse().map_err(err)?,reservation:"0".parse().map_err(err)?,allow_evaluation:true},now)?;
            let Some(WatchFact::Job(job))=preview.additions.first_mut()else{return Err("普通跟踪任务预览缺失".into())};job.source_decision=Some(decision_id.clone());
            preview.report=Box::new(report(&preview.additions,&self.book,&preview.job_id).map_err(err)?);preview.command=command;return Ok(preview);
        }
        if let Command::HandleNotification{job_id,notification_id,handling_kind,snoozed_until_ms,reason}=&command{
            let h=facts::ordinary_snapshot(&self.cn,job_id,&self.book).map_err(err)?;
            let handling=NotificationHandling{id:id()?,job_id:job_id.clone(),notification_id:notification_id.clone(),handled_by:self.scope.owner.clone(),handled_ms:now,kind:*handling_kind,snoozed_until_ms:*snoozed_until_ms,reason:reason.clone()};
            let prior=facts::notification_handling_with_book(&self.cn,&self.scope.owner,Some(&self.book)).map_err(err)?.into_iter().filter(|a|a.job_id==*job_id).collect::<Vec<_>>();
            validate_notification_handling(&h,&prior,&handling).map_err(err)?;
            return Ok(Box::new(Preview{token:id()?,owner:self.scope.owner.clone(),prepared_ms:now,scope:self.scope.clone(),job_id:job_id.clone(),command:command.clone(),review_fingerprint:self.ordinary_watch_fingerprint(job_id)?,additions:vec![],calendar:None,handling:Some(handling),report:Box::new(report(&h,&self.book,job_id).map_err(err)?)}));
        }
        let (mut h,jid,additions)=match &command{
            Command::Create{valuation_id,opportunity_observation,task_key,interval_ms,utc_offset_minutes,budget,reservation,allow_evaluation}=>{
                if *utc_offset_minutes!=0 || budget.to_string()!="0" || reservation.to_string()!="0" || !allow_evaluation{return Err("普通跟踪仅允许已确认本地评估、UTC时点及零外部费用；不授Provider权限".into())}
                let sources=self.ordinary_watch_sources()?;
                let publication=sources.valuations.iter().find_map(|f|match f{ValuationFact::Publication(p) if p.id==*valuation_id=>Some(p),_=>None}).ok_or("普通跟踪正式估值不存在")?;
                if let Some(oid)=opportunity_observation{if !sources.valuations.iter().any(|f|matches!(f,ValuationFact::Observation(o) if o.id==*oid&&o.valuation.id==*valuation_id)){return Err("普通跟踪精确观察不属于所选估值".into())}}
                let roots=publication.frozen_candidate.financial_evidence.iter().map(|a|sources.research.iter().find_map(|f|match f{ResearchFact::Evidence(e) if e.id==a.evidence_id=>Some(e.original_report_id.clone()),_=>None}).ok_or("普通跟踪原证据缺失")).collect::<Result<std::collections::BTreeSet<_>,_>>()?.into_iter().collect();
                let job=WatchJob{local_schedule:true,source_decision:None,id:id()?,scope:self.scope.clone(),task_key:task_key.clone(),roots,opportunity_observation:opportunity_observation.clone(),calendar:CalendarBinding{listing:String::new(),revision:0,timezone:"Etc/UTC".into(),utc_offset_minutes:0},first_due_ms:now,interval_ms:*interval_ms,cutoff_lag_ms:0,backoff:Backoff{initial_ms:1,maximum_ms:60000,max_attempts:5},privacy:WatchPrivacy{local_only:true,allow_evaluation:true,version:"ordinary-local-watch-v1".into()},budget:WatchBudget{currency:self.security.currency.clone(),limit:*budget,reservation:*reservation,version:"local-no-external-budget-v1".into(),price_version:"local-no-external-cost-v1".into()},cancellable:true,created_ms:now,created_by:self.scope.owner.clone()};
                validate_job(&job,&self.book).map_err(err)?;
                let jid=job.id.clone();(vec![],jid,vec![WatchFact::Job(Box::new(job))])
            },
            Command::Open{job_id}=>{
                let h=facts::ordinary_snapshot(&self.cn,job_id,&self.book).map_err(err)?;
                let mut sources=self.ordinary_watch_sources()?;sources.research.retain(|f|f.recorded_ms()<=now);sources.valuations.retain(|f|f.recorded_ms()<=now);
                let run=open_due_run(&h,&sources,&self.book,id()?,now).map_err(err)?;
                let mut active=h.clone();active.push(WatchFact::Run(Box::new(run.clone())));
                let attempt=start_attempt(&active,&self.book,&StartWatchAttempt{id:id()?,run_id:run.id.clone(),request_id:id()?,started_ms:now}).map_err(err)?;
                let aid=attempt.id.clone();active.push(WatchFact::Attempt(attempt.clone()));
                let completion=finish_attempt(&active,&self.book,&FinishWatchAttempt{id:id()?,attempt_id:aid,runtime:RuntimeState::Ready,finished_ms:now,retry_after_ms:None,cost:CostRecord{status:CostStatus::Reported("0".parse().map_err(err)?),currency:self.security.currency.clone(),price_version:"local-no-external-cost-v1".into(),source:"local-only-deterministic-scheduler".into()},detail:"本人确认的公开资料本地确定性运行；未执行网络、模型、系统通知或金融写入".into()}).map_err(err)?;
                let mut additions=vec![WatchFact::Run(Box::new(run)),WatchFact::Attempt(attempt)];additions.extend(completion);(h,job_id.clone(),additions)
            },
            Command::Cancel{job_id,reason}=>{let h=facts::ordinary_snapshot(&self.cn,job_id,&self.book).map_err(err)?;(h,job_id.clone(),vec![WatchFact::Cancel(WatchCancellation{id:id()?,job_id:job_id.clone(),cancelled_by:self.scope.owner.clone(),cancelled_ms:now,reason:reason.clone()})])},
            _=>return Err("普通跟踪不接受私人日历、Provider、费用或人工伪造运行结果".into()),
        };
        let review_fingerprint=self.ordinary_watch_fingerprint(&jid)?;
        for f in &additions{validate_append(&h,f,&self.book).map_err(err)?;h.push(f.clone());}
        let report=Box::new(report(&h,&self.book,&jid).map_err(err)?);
        Ok(Box::new(Preview{token:id()?,owner:self.scope.owner.clone(),prepared_ms:now,scope:self.scope.clone(),job_id:jid,command,review_fingerprint,additions,calendar:None,handling:None,report}))
    }
    pub fn ordinary_watch_confirm(&mut self,p:&Preview,confirmed:bool,now:i64)->Result<(),String>{
        if !confirmed||p.scope!=self.scope||p.owner!=self.scope.owner||now<p.prepared_ms||now-p.prepared_ms>300000||p.calendar.is_some(){return Err("普通跟踪预览未确认、过期或范围变化".into())}
        self.ordinary_watch_schema()?;
        for fact in &p.additions {if let WatchFact::Job(job)=fact {if let Some(did)=&job.source_decision {let d=self.ordinary_decision_history()?.into_iter().find(|d|d.id==*did).ok_or("普通跟踪本人决定不存在")?;if d.created_ms>p.prepared_ms||d.draft.instrument!=self.scope.entity||d.draft.opportunity_id!=job.opportunity_observation{return Err("普通跟踪本人决定冻结范围变化".into())}}}}
        let tx=self.cn.transaction_with_behavior(TransactionBehavior::Immediate).map_err(err)?;
        let exists:bool=tx.query_row("SELECT EXISTS(SELECT 1 FROM watch_job_facts WHERE job_id=?1)",[&p.job_id],|r|r.get(0)).map_err(err)?;
        let mut history=if exists{facts::ordinary_snapshot(&tx,&p.job_id,&self.book).map_err(err)?}else{vec![]};
        let sources=WatchSources{research:crate::research::history_with_book(&tx,&self.scope,&self.book).map_err(err)?.into_iter().map(|(_,f)|f).collect(),valuations:crate::valuation::validated_facts_with_book(&tx,&self.scope,&self.book).map_err(err)?,calendar:vec![]};
        if fingerprint(&(WATCH_VERSION,"ordinary-review",&self.scope,&p.job_id,&history,sources,&self.book,facts::notification_handling_with_book(&tx,&self.scope.owner,Some(&self.book)).map_err(err)?))!=p.review_fingerprint{return Err("普通跟踪来源或记录已变化，请先精确重读".into())}
        if let Some(action)=&p.handling {
            if !p.additions.is_empty()||action.job_id!=p.job_id||action.handled_by!=self.scope.owner{return Err("普通提醒处理范围变化".into())}
            let prior=facts::notification_handling_with_book(&tx,&self.scope.owner,Some(&self.book)).map_err(err)?.into_iter().filter(|a|a.job_id==p.job_id).collect::<Vec<_>>();
            validate_notification_handling(&history,&prior,action).map_err(err)?;
            facts::insert_notification_handling(&tx,action).map_err(err)?;
        }
        for f in &p.additions{validate_append(&history,f,&self.book).map_err(err)?;history.push(f.clone());let Some(WatchFact::Job(job))=history.first()else{return Err("普通跟踪任务缺失".into())};if !job.local_schedule||job.scope!=self.scope||f.job_id()!=p.job_id{return Err("普通跟踪范围变化".into())}facts::insert(&tx,job,f).map_err(err)?;}
        if report(&history,&self.book,&p.job_id).map_err(err)?!=*p.report{return Err("普通跟踪预览回执变化".into())}
        tx.commit().map_err(err)
    }
}

#[cfg(test)]
mod read_purity_tests {
 use super::*;
 use nanfeng_core::research::bytes_hash;
 #[test]
 fn watch_reads_leave_legacy_and_initialized_database_bytes_unchanged(){
  for initialized in [false,true]{
   let tmp=tempfile::tempdir().unwrap();let root=tmp.path().join("ordinary");
   let security=crate::ordinary_research::Security{id:"US:READPURE:USD:stock".into(),symbol:"READPURE".into(),name:"Read purity fixture".into(),venue:"US".into(),currency:"USD".into(),kind:"stock".into()};
   let mut store=Store::open(&root,"guest",&security).unwrap();
   if initialized{store.ordinary_watch_schema().unwrap();store.ordinary_decision_history().unwrap();}
   drop(store);
   let path=std::fs::read_dir(&root).unwrap().next().unwrap().unwrap().path();
   let before=bytes_hash(&std::fs::read(&path).unwrap());
   for readonly in [false,true]{for _ in 0..3{let mut store=if readonly{Store::open_readonly(&root,"guest",&security)}else{Store::open(&root,"guest",&security)}.unwrap();let view=store.ordinary_watch_view().unwrap();assert!(view.reports.is_empty()&&view.facts.is_empty()&&view.handling.is_empty());drop(store);assert_eq!(bytes_hash(&std::fs::read(&path).unwrap()),before,"read mutated initialized={initialized} readonly={readonly}");}}
  }
 }
}
