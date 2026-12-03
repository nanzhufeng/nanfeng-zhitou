//! Identity authority adapter. Research owns all canonical facts and projections.
use crate::{
    credentials::{KeyId, KeyRepository},
    ledger_workflow::Ledger,
    research as store,
    vault::EncryptedDatabase,
};
use nanfeng_core::research::*;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn id() -> Result<String, String> {
    KeyId::generate().map(|v| v.to_string()).map_err(err)
}
fn bound(cn: &Connection, owner: &str) -> Result<(), String> {
    let actual: String = cn
        .query_row(
            "SELECT owner FROM financial_identity WHERE singleton=1",
            [],
            |r| r.get(0),
        )
        .map_err(err)?;
    if actual != owner {
        return Err("研究身份不一致".into());
    }
    Ok(())
}
pub(crate) fn audit(db: &EncryptedDatabase, owner: &str) -> Result<Vec<u8>, String> {
    let mut canonical = db.read(|cn|Ok((|| -> Result<Vec<u8>,String>{
        bound(cn,owner)?;
        let exists:bool=cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='research_facts')",[],|r|r.get(0)).map_err(err)?;
        if !exists{return Ok(vec![])}
        let foreign:i64=cn.query_row("SELECT count(*) FROM research_facts WHERE owner!=?1",[owner],|r|r.get(0)).map_err(err)?;
        if foreign!=0{return Err("研究包含异身份事实".into())}
        let a=store::audit_facts(cn).map_err(err)?;
        Ok(if a.originals+a.evidence+a.candidates+a.publications+a.decisions==0{vec![]}else{a.canonical})
    })())).map_err(err)??;
    canonical.extend(store::reviews::audit(db, owner)?);
    canonical.extend(store::decisions::audit(db, owner)?);
    canonical.extend(store::sell_followup::audit(db, owner)?);
    canonical.extend(store::meeting_calendar::audit(db, owner)?);
    canonical.extend(store::questions::audit(db, owner).map_err(err)?);
    canonical.extend(crate::archive_mapping_templates::audit(db, owner)?);
    Ok(canonical)
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Selection {
    pub catalog: String,
    pub entity: String,
    pub thesis_id: String,
    pub branch: String,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ComparisonSelection {
    pub left: Selection,
    pub right: Selection,
}
#[derive(Clone, Debug, Serialize)]
pub struct View {
    pub scope: ResearchScope,
    pub evidence_fingerprints: std::collections::BTreeMap<String, String>,
    pub publication_fingerprints: std::collections::BTreeMap<String, String>,
    pub facts: Vec<ResearchFact>,
    pub questions: Vec<store::questions::Question>,
    pub report: ResearchReport,
}
#[derive(Clone, Debug, Serialize)]
pub struct Preview {
    pub token: String,
    pub owner: String,
    pub prepared_ms: i64,
    pub command: PublishThesis,
    pub publication: ThesisPublication,
}
impl<K: KeyRepository> Ledger<K> {
    fn research_writable(&self) -> Result<(), String> {
        if self.recovery_readonly {
            Err("恢复工作区只读，禁止研究写入与发布预览".into())
        } else {
            Ok(())
        }
    }
    pub fn research_view(&mut self, s: &Selection, now: i64) -> Result<View, String> {
        audit(self.vault.database(), &self.owner)?;
        let scope = ResearchScope {
            owner: self.owner.clone(),
            catalog: s.catalog.clone(),
            entity: s.entity.clone(),
        };
        let questions = store::questions::list(self.vault.database(), &scope).map_err(err)?;
        self.vault
            .database()
            .read(|cn| {
                Ok((|| {
                    let (facts, book) = store::validated_snapshot(cn, &scope).map_err(err)?;
                    let report = report(
                        &facts,
                        &book,
                        &ResearchRequest {
                            scope: scope.clone(),
                            thesis_id: s.thesis_id.clone(),
                            branch: s.branch.clone(),
                            as_of_ms: now,
                        },
                    )
                    .map_err(err)?;
                    Ok(View {
                        scope,
                        evidence_fingerprints: facts.iter().filter_map(|fact| match fact {
                            ResearchFact::Evidence(value) => Some((value.id.clone(), fingerprint(value))),
                            _ => None,
                        }).collect(),
                        publication_fingerprints: facts.iter().filter_map(|fact| match fact {
                            ResearchFact::Publication(value) => Some((value.id.clone(), fingerprint(value))),
                            _ => None,
                        }).collect(),
                        facts,
                        questions,
                        report,
                    })
                })())
            })
            .map_err(err)?
    }
    pub fn research_compare(
        &mut self,
        selection: &ComparisonSelection,
        now: i64,
    ) -> Result<BranchComparison, String> {
        let left = self.research_view(&selection.left, now)?;
        let right = self.research_view(&selection.right, now)?;
        compare_branches(&left.report, &right.report).map_err(err)
    }
    pub fn research_question_revision_save(&mut self,draft:&store::questions::Revision,authorized:bool,now:i64)->Result<store::questions::Revision,String> {
        self.research_writable()?;
        if !authorized || draft.scope.owner!=self.owner {return Err("需要当前身份明确授权保存研究问题修订".into())}
        audit(self.vault.database(), &self.owner)?;
        store::questions::save_revision(self.vault.database(),draft,now).map_err(err)
    }
    pub fn research_question_save(
        &mut self,
        draft: &store::questions::Draft,
        authorized: bool,
        now: i64,
    ) -> Result<store::questions::Question, String> {
        self.research_writable()?;
        if !authorized || draft.scope.owner != self.owner {
            return Err("需要当前身份明确授权保存研究问题".into());
        }
        audit(self.vault.database(), &self.owner)?;
        store::questions::save(self.vault.database(), draft, now).map_err(err)
    }
    pub fn research_save(
        &mut self,
        fact: &ResearchFact,
        authorized: bool,
        now: i64,
    ) -> Result<(), String> {
        self.research_writable()?;
        if !authorized || fact.scope().owner != self.owner || fact.recorded_ms() > now {
            return Err("需要当前身份明确授权本地研究资料".into());
        }
        audit(self.vault.database(), &self.owner)?;
        match fact {
            ResearchFact::Original(v) => {
                let collision=self.vault.database().read(|cn|Ok((||{
                    if !crate::fund_account_originals::installed(cn)?{return Ok(false)}
                    cn.query_row("SELECT EXISTS(SELECT 1 FROM identity_fund_originals WHERE id=?1)",[&v.id],|r|r.get::<_,bool>(0)).map_err(err)
                })())).map_err(err)??;
                if collision {return Err("原件ID已被账户原件占用".into())}
                if v.document.len() > 1_048_576 {
                    return Err("本人提供的原文不得超过1MiB".into());
                }
                store::save_original(self.vault.database(), v).map_err(err)
            }
            ResearchFact::Evidence(v) => {
                if v.extraction != ExtractionMethod::Manual
                    || v.kind == EvidenceKind::ModelInference
                    || v.model.is_some()
                    || v.document.len() > 1_048_576
                {
                    return Err("仅支持本人手工核对的至多1MiB原文证据".into());
                }
                store::save_evidence(self.vault.database(), v).map_err(err)
            }
            ResearchFact::Candidate(v) => {
                require_human(&v.author, &v.scope).map_err(err)?;
                let mut v = v.clone();
                v.author = ResearchActor::Human {
                    user_id: self.owner.clone(),
                };
                store::save_candidate(self.vault.database(), &v).map_err(err)
            }
            _ => Err("正式发布与决策必须经过专用人工入口".into()),
        }
    }
    pub fn research_prepare(
        &mut self,
        candidate_id: &str,
        reason: &str,
        now: i64,
    ) -> Result<Preview, String> {
        audit(self.vault.database(), &self.owner)?;
        self.research_writable()?;
        let ResearchFact::Candidate(c) =
            store::load_fact(self.vault.database(), candidate_id).map_err(err)?
        else {
            return Err("候选不存在".into());
        };
        if c.scope.owner != self.owner {
            return Err("候选身份不一致".into());
        }
        let command = PublishThesis {
            id: id()?,
            candidate_id: c.id.clone(),
            expected_candidate_fingerprint: fingerprint(&c),
            expected_review_fingerprint: store::current_review_fingerprint(
                self.vault.database(),
                &c.id,
            )
            .map_err(err)?,
            confirmed_ms: now,
            reason: reason.into(),
        };
        let publication = self
            .vault
            .database()
            .read(|cn| {
                Ok((|| {
                    let (facts, book) = store::validated_snapshot(cn, &c.scope).map_err(err)?;
                    prepare_publication(
                        &facts,
                        &command,
                        &ResearchActor::Human {
                            user_id: self.owner.clone(),
                        },
                        &book,
                    )
                    .map_err(err)
                })())
            })
            .map_err(err)??;
        Ok(Preview {
            token: id()?,
            owner: self.owner.clone(),
            prepared_ms: now,
            command,
            publication,
        })
    }
    pub fn research_publish(
        &mut self,
        p: &Preview,
        confirmed: bool,
        now: i64,
    ) -> Result<ThesisPublication, String> {
        self.research_writable()?;
        if !confirmed
            || p.owner != self.owner
            || now < p.prepared_ms
            || now - p.prepared_ms > 300000
        {
            return Err("研究预览未勾选、已过期或身份不一致".into());
        }
        audit(self.vault.database(), &self.owner)?;
        store::publish(
            self.vault.database(),
            &p.command,
            &ResearchActor::Human {
                user_id: self.owner.clone(),
            },
        )
        .map_err(err)
    }
    pub fn research_decision(
        &mut self,
        publication_id: &str,
        stage: DecisionStage,
        rationale: &str,
        context: &str,
        confirmed: bool,
        now: i64,
    ) -> Result<DecisionSnapshot, String> {
        self.research_writable()?;
        if !confirmed || stage == DecisionStage::ExecutionFact {
            return Err("需明确确认计划或决策；本入口不生成执行事实".into());
        }
        audit(self.vault.database(), &self.owner)?;
        let ResearchFact::Publication(p) =
            store::load_fact(self.vault.database(), publication_id).map_err(err)?
        else {
            return Err("必须引用正式发布版本".into());
        };
        if p.frozen_candidate.scope.owner != self.owner {
            return Err("发布版本身份不一致".into());
        }
        let d = DecisionSnapshot {
            id: id()?,
            scope: p.frozen_candidate.scope.clone(),
            stage,
            publication_id: p.id.clone(),
            publication_fingerprint: fingerprint(&p),
            recorded_by: self.owner.clone(),
            recorded_ms: now,
            rationale: rationale.into(),
            declared_context: context.into(),
            execution_evidence: None,
        };
        store::save_decision(
            self.vault.database(),
            &d,
            &ResearchActor::Human {
                user_id: self.owner.clone(),
            },
        )
        .map_err(err)?;
        Ok(d)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        credentials::{CredentialError, KeyId},
        identity_workspace::{ADAPTER, IdentityCache, Profile},
        vault::DatabaseKey,
    };
    use std::{
        collections::HashMap,
        sync::{Arc, Mutex},
    };
    #[derive(Default)]
    struct Keys(Mutex<HashMap<String, [u8; 32]>>);
    impl KeyRepository for Keys {
        fn create_random(&self, id: &KeyId) -> Result<DatabaseKey, CredentialError> {
            let mut b = [0; 32];
            getrandom::fill(&mut b).unwrap();
            self.0.lock().unwrap().insert(id.to_string(), b);
            Ok(DatabaseKey::from_bytes(b))
        }
        fn load(&self, id: &KeyId) -> Result<DatabaseKey, CredentialError> {
            self.0
                .lock()
                .unwrap()
                .get(&id.to_string())
                .copied()
                .map(DatabaseKey::from_bytes)
                .ok_or(CredentialError::Missing)
        }
    }
    #[test]
    fn new_identity_research_view_has_zero_sql_changes_and_no_cache() {
        let dir = tempfile::tempdir().unwrap();
        let keys = Arc::new(Keys::default());
        let p = Profile {
            authority: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into(),
            user_id: "11111111111111111111111111111111".into(),
            username: "synthetic".into(),
            email: "synthetic@example.test".into(),
            device_id: "dddddddddddddddddddddddddddddddd".into(),
            device_label: "synthetic".into(),
            verified_ms: 100,
            expires_ms: 200,
        };
        let session = nanfeng_core::auth::AuthenticatedSession::new(
            p.user_id.clone(),
            ADAPTER.into(),
            p.device_id.clone(),
            100,
        )
        .unwrap();
        let mut cache = IdentityCache::open(&dir.path().join("cache"), keys.clone()).unwrap();
        let grant = cache.save_verified(&p, "synthetic", &session).unwrap();
        let root = dir.path().join("finance");
        std::fs::create_dir(&root).unwrap();
        let mut l = Ledger::open_identity(&root, keys, &grant).unwrap();
        let security = l.securities().unwrap().remove(0);
        let selection = Selection {
            catalog: security.catalog,
            entity: security.instrument,
            thesis_id: "66666666666666666666666666666666".into(),
            branch: "main".into(),
        };
        let before: i64 = l
            .vault
            .database()
            .read(|c| c.query_row("SELECT total_changes()", [], |r| r.get(0)))
            .unwrap();
        assert!(l.research_view(&selection, 100).unwrap().facts.is_empty());
        let after: i64 = l
            .vault
            .database()
            .read(|c| c.query_row("SELECT total_changes()", [], |r| r.get(0)))
            .unwrap();
        assert_eq!(before, after);
        let v = l
            .valuation_view(
                &crate::identity_valuation::Selection {
                    catalog: selection.catalog.clone(),
                    entity: selection.entity.clone(),
                },
                100,
            )
            .unwrap();
        assert!(v.facts.is_empty() && v.reports.is_empty());
        let after_valuation: i64 = l
            .vault
            .database()
            .read(|c| c.query_row("SELECT total_changes()", [], |r| r.get(0)))
            .unwrap();
        assert_eq!(before, after_valuation);
        let valuation_cache: i64 = l
            .vault
            .database()
            .read(|c| {
                c.query_row(
                    "SELECT count(*) FROM sqlite_schema WHERE name='valuation_report_cache'",
                    [],
                    |r| r.get(0),
                )
            })
            .unwrap();
        assert_eq!(valuation_cache, 0);
        assert!(l.sync_view().unwrap().operations.is_empty());
        let sync_changes: i64 = l
            .vault
            .database()
            .read(|c| c.query_row("SELECT total_changes()", [], |r| r.get(0)))
            .unwrap();
        assert_eq!(before, sync_changes);
        assert!(l.watch_view().unwrap().facts.is_empty());
        let watch_changes: i64 = l
            .vault
            .database()
            .read(|c| c.query_row("SELECT total_changes()", [], |r| r.get(0)))
            .unwrap();
        assert_eq!(before, watch_changes);
        let watch_cache: i64 = l
            .vault
            .database()
            .read(|c| {
                c.query_row(
                    "SELECT count(*) FROM sqlite_schema WHERE name='watch_job_report_cache'",
                    [],
                    |r| r.get(0),
                )
            })
            .unwrap();
        assert_eq!(watch_cache, 0);
        assert!(l.ai_view().unwrap().facts.is_empty());
        let after_ai: i64 = l
            .vault
            .database()
            .read(|c| c.query_row("SELECT total_changes()", [], |r| r.get(0)))
            .unwrap();
        assert_eq!(before, after_ai);
        let ai_cache: i64 = l
            .vault
            .database()
            .read(|c| {
                c.query_row(
                    "SELECT count(*) FROM sqlite_schema WHERE name='ai_workflow_report_cache'",
                    [],
                    |r| r.get(0),
                )
            })
            .unwrap();
        assert_eq!(ai_cache, 0);

        let caches: i64 = l
            .vault
            .database()
            .read(|c| {
                c.query_row(
                    "SELECT count(*) FROM sqlite_schema WHERE name='research_report_cache'",
                    [],
                    |r| r.get(0),
                )
            })
            .unwrap();
        assert_eq!(caches, 0);
    }
}
