//! Read-only public AI history. Uses canonical workflow facts and replay, never identity ledgers.
use crate::{ai_workflow, identity_ai::View, ordinary_research::Store};
use nanfeng_core::ai_workflow::{report, InputClass, WorkflowFact};

impl Store {
    pub fn ordinary_ai_view(&self) -> Result<View, String> {
        let tx = self.cn.unchecked_transaction().map_err(|e| e.to_string())?;
        let exists: bool = tx.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='ai_workflow_facts')", [], |r| r.get(0)).map_err(|e| e.to_string())?;
        if !exists { return Ok(View { tasks: vec![], facts: vec![] }); }
        let foreign: i64 = tx.query_row("SELECT count(*) FROM ai_workflow_facts WHERE owner!=?1 OR catalog!=?2 OR entity!=?3", rusqlite::params![self.scope.owner,self.scope.catalog,self.scope.entity], |r| r.get(0)).map_err(|e| e.to_string())?;
        if foreign != 0 { return Err("普通AI任务范围不一致，未读取私人资料".into()); }
        let ids = tx.prepare("SELECT DISTINCT task_id FROM ai_workflow_facts ORDER BY task_id").map_err(|e| e.to_string())?.query_map([], |r| r.get::<_,String>(0)).map_err(|e| e.to_string())?.collect::<Result<Vec<_>,_>>().map_err(|e| e.to_string())?;
        let mut view = View { tasks: vec![], facts: vec![] };
        for id in ids {
            let (facts, research, book) = ai_workflow::validated_snapshot_with_book(&tx, &id, &self.scope, &self.book).map_err(|e| e.to_string())?;
            for fact in &facts {
                if let WorkflowFact::Task(task) = fact {
                    if task.privacy.allow_private || task.bindings.iter().any(|b| b.credential.is_some()) || task.inputs.iter().any(|i| !matches!(i.class,InputClass::PublicEvidence)) {
                        return Err("普通AI任务包含非公开输入或凭据引用，原资料保留".into());
                    }
                }
            }
            view.tasks.push(report(&facts,&research,&book,&id).map_err(|e| e.to_string())?);
            view.facts.extend(facts);
        }
        view.tasks.sort_by(|a,b| b.task.created_ms.cmp(&a.task.created_ms).then(a.task.id.cmp(&b.task.id)));
        tx.commit().map_err(|e| e.to_string())?;
        Ok(view)
    }
}

#[cfg(test)]
#[path = "../../core/tests/support/ai_workflow_fixture.rs"]
mod fixture;
#[cfg(test)]
mod tests {
    use super::*;
    use nanfeng_core::{ai_workflow::*,research::*};
    fn security()->crate::ordinary_research::Security {
        crate::ordinary_research::Security{id:"US:PUBLIC:USD:stock".into(),symbol:"PUBLIC".into(),name:"公开研究测试".into(),venue:"US".into(),currency:"USD".into(),kind:"stock".into()}
    }
    fn seed(store:&mut Store)->FrozenTask {
        let mut original=fixture::research_fixture::original();original.scope=store.scope.clone();
        store.save(&ResearchFact::Original(original),true,100).unwrap();
        let mut evidence=fixture::research_fixture::evidence(20);evidence.scope=store.scope.clone();
        store.save(&ResearchFact::Evidence(evidence.clone()),true,100).unwrap();
        let mut task=fixture::task();task.scope=store.scope.clone();task.created_by=store.scope.owner.clone();
        task.inputs[0].anchor=fixture::research_fixture::anchor(&evidence);
        task.source_fingerprint=source_fingerprint(&task,&store.facts().unwrap(),&store.book).unwrap();
        validate_task(&task,&store.facts().unwrap(),&store.book).unwrap();
        store.cn.execute_batch(ai_workflow::FACT_SCHEMA).unwrap();
        let fact=WorkflowFact::Task(Box::new(task.clone()));let raw=serde_json::to_vec(&fact).unwrap();
        store.cn.execute("INSERT INTO ai_workflow_facts(id,task_id,owner,catalog,entity,kind,recorded_ms,dedup_key,fact_json,fact_sha256) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",rusqlite::params![fact.id(),fact.task_id(),store.scope.owner,store.scope.catalog,store.scope.entity,fact.kind(),fact.recorded_ms(),fact.dedup_key(),raw,bytes_hash(&raw)]).unwrap();
        task
    }
    #[test]
    fn ordinary_ai_history_replays_real_facts_without_changing_source() {
        let dir=tempfile::tempdir().unwrap();let mut store=Store::open(dir.path(),"guest",&security()).unwrap();let task=seed(&mut store);drop(store);
        let path=dir.path().join(Store::file_name("guest",&security()).unwrap());let before=std::fs::read(&path).unwrap();
        let store=Store::open_readonly(dir.path(),"guest",&security()).unwrap();let view=store.ordinary_ai_view().unwrap();
        assert_eq!(view.tasks.len(),1);assert_eq!(view.tasks[0].task,task);assert_eq!(view.tasks[0].state,TaskState::Queued);assert_eq!(view.facts.len(),1);
        if let Ok(output)=std::env::var("NANFENG_ORDINARY_AI_FIXTURE") {
            std::fs::write(output,serde_json::to_vec(&serde_json::json!({"ai_view":view,"ordinary_ai_namespace":"guest","ordinary_ai_scopes":[store.scope]})).unwrap()).unwrap();
        }
        assert_eq!(std::fs::read(&path).unwrap(),before);
        assert!(Store::open_readonly(dir.path(),"account:other",&security()).is_err());
    }
    #[test]
    fn ordinary_ai_history_missing_domain_is_empty_but_bad_scope_is_an_error() {
        let dir=tempfile::tempdir().unwrap();let mut store=Store::open(dir.path(),"guest",&security()).unwrap();
        assert!(store.ordinary_ai_view().unwrap().tasks.is_empty());
        let exists:bool=store.cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='ai_workflow_facts')",[],|r|r.get(0)).unwrap();assert!(!exists);
        seed(&mut store);
        store.cn.execute_batch("DROP TRIGGER ai_workflow_facts_no_update;UPDATE ai_workflow_facts SET owner='foreign';").unwrap();
        assert!(store.ordinary_ai_view().unwrap_err().contains("范围不一致"));
    }
    #[test]
    fn ordinary_ai_history_survives_public_backup_and_readonly_restore() {
        use crate::ordinary_backup as backup;
        let dir=tempfile::tempdir().unwrap();let root=dir.path().join("source");
        let mut store=Store::open(&root,"guest",&security()).unwrap();let task=seed(&mut store);drop(store);
        let source=root.join(Store::file_name("guest",&security()).unwrap());let before=std::fs::read(&source).unwrap();
        let watch=backup::Watchlist{version:1,revision:0,entries:vec![]};
        let export=backup::export(&root,"guest",&watch,&dir.path().join("exports"),&"a".repeat(32),1000).unwrap();
        let raw=std::fs::read(&export.package_path).unwrap();let recovered=dir.path().join("recoveries");
        let(pending,preview)=backup::prepare(&recovered,"guest",&raw,1001).unwrap();
        let workspace=pending.confirm(&preview.token,"guest").unwrap();let(_,restored)=backup::open(&recovered,"guest",&workspace.id,1002).unwrap();
        let view=Store::open_readonly(&restored,"guest",&security()).unwrap().ordinary_ai_view().unwrap();
        assert_eq!(view.tasks.len(),1);assert_eq!(view.tasks[0].task,task);
        assert_eq!(std::fs::read(&source).unwrap(),before);
    }
}
