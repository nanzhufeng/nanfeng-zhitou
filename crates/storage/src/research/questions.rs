use crate::{research, vault::EncryptedDatabase};
use nanfeng_core::{
    identity::valid_id,
    research::{ResearchFact, ResearchScope, bytes_hash},
};
use rusqlite::{Connection, params};
use nanfeng_core::securities::IdentitySnapshot;
use serde::{Deserialize, Serialize};
pub(crate) const REVISION_SCHEMA: &str = include_str!("../research_question_revisions.sql");
pub(crate) const SCHEMA: &str = include_str!("../research_questions.sql");

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Draft {
    pub id: String,
    pub scope: ResearchScope,
    pub body: String,
    pub source_fact_id: Option<String>,
    pub created_ms: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Question {
    pub id: String,
    pub scope: ResearchScope,
    pub body: String,
    pub source_fact_id: Option<String>,
    pub created_ms: i64,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub revisions: Vec<Revision>,
}

fn valid(d: &Draft, now: i64) -> bool {
    valid_id(&d.id)
        && !d.body.trim().is_empty()
        && d.body.trim() == d.body
        && d.body.len() <= 4096
        && !d.body.contains('\0')
        && (0..=now.min(253_402_300_799_999)).contains(&d.created_ms)
        && d.source_fact_id.as_deref().is_none_or(valid_id)
}

fn question(d: &Draft) -> Question {
    Question {
        id: d.id.clone(),
        scope: d.scope.clone(),
        body: d.body.clone(),
        source_fact_id: d.source_fact_id.clone(),
        created_ms: d.created_ms,
        revisions: vec![],
    }
}

fn source_valid(cn: &Connection, d: &Draft, book: &IdentitySnapshot) -> Result<bool, research::StoreError> {
    let Some(id) = &d.source_fact_id else {
        return Ok(true);
    };
    let facts = research::history_with_book(cn, &d.scope, book)?;
    Ok(facts.iter().any(|(_, f)| {
        f.id() == id && matches!(f, ResearchFact::Original(_) | ResearchFact::Evidence(_))
    }))
}

pub(crate) fn list_with_book(cn: &Connection, scope: &ResearchScope, book: &IdentitySnapshot) -> Result<Vec<Question>, research::StoreError> {
    research::history_with_book(cn, scope, book)?;
    let mut stmt = cn.prepare("SELECT id,body,source_fact_id,created_ms,question_sha256 FROM research_questions WHERE owner=?1 AND catalog=?2 AND entity=?3 ORDER BY created_ms,id")?;
    let all = stmt
        .query_map(params![scope.owner, scope.catalog, scope.entity], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, Option<String>>(2)?,
                r.get::<_, i64>(3)?,
                r.get::<_, String>(4)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    all.into_iter()
        .map(|(id, body, source_fact_id, created_ms, digest)| {
            let draft = Draft {
                id,
                scope: scope.clone(),
                body,
                source_fact_id,
                created_ms,
            };
            let bytes = serde_json::to_vec(&question(&draft))?;
            if !valid(&draft, i64::MAX)
                || bytes_hash(&bytes) != digest
                || !source_valid(cn, &draft, book)?
            {
                return Err(research::StoreError::Invalid);
            }
            let mut value = question(&draft);
            value.revisions = revisions(cn, &value)?;
            Ok(value)
        })
        .collect()
}

pub fn list(
    db: &EncryptedDatabase,
    scope: &ResearchScope,
) -> Result<Vec<Question>, research::StoreError> {
    db.read_domain(|cn| {
        let (_, book) = research::validated_snapshot(cn, scope)?;
        scope.validate(&book)?;
        list_with_book(cn, scope, &book)
    })
}

pub fn save(
    db: &mut EncryptedDatabase,
    draft: &Draft,
    now: i64,
) -> Result<Question, research::StoreError> {
    db.write_domain(|tx| {
        let (_, book) = research::validated_snapshot(tx, &draft.scope)?;
        save_with_book(tx, draft, now, &book)
    })
}

// The caller owns the transaction and authorization; both stores share these rules.
pub(crate) fn save_with_book(tx: &Connection, draft: &Draft, now: i64, book: &IdentitySnapshot) -> Result<Question, research::StoreError> {
        if !valid(draft, now) { return Err(research::StoreError::Invalid) }
        research::history_with_book(tx, &draft.scope, book)?;
        if !source_valid(tx, draft, book)? { return Err(research::StoreError::Invalid) }
        let existing = list_with_book(tx, &draft.scope, book)?;
        let value = question(draft);
        if let Some(old) = existing.iter().find(|q| q.id == draft.id) {
            let mut base = old.clone(); base.revisions.clear();
            return if base == value { Ok(old.clone()) } else { Err(research::StoreError::Invalid) };
        }
        let bytes = serde_json::to_vec(&value)?;
        tx.execute("INSERT INTO research_questions(id,owner,catalog,entity,body,source_fact_id,created_ms,question_sha256) VALUES(?1,?2,?3,?4,?5,?6,?7,?8)",
            params![draft.id,draft.scope.owner,draft.scope.catalog,draft.scope.entity,draft.body,draft.source_fact_id,draft.created_ms,bytes_hash(&bytes)])?;
        Ok(value)
}

pub(crate) fn audit(db: &EncryptedDatabase, owner: &str) -> Result<Vec<u8>, research::StoreError> {
    db.read_domain(|cn| {
        let mut stmt=cn.prepare("SELECT DISTINCT owner,catalog,entity FROM research_questions ORDER BY owner,catalog,entity")?;
        let scopes=stmt.query_map([],|r| Ok(ResearchScope{owner:r.get(0)?,catalog:r.get(1)?,entity:r.get(2)?}))?
            .collect::<Result<Vec<_>,_>>()?;
        let mut all=Vec::new();
        for scope in scopes {
            if scope.owner != owner { return Err(research::StoreError::Invalid) }
            let (_,book)=research::validated_snapshot(cn,&scope)?;
            scope.validate(&book)?;
            all.extend(list_with_book(cn,&scope,&book)?);
        }
        let revision_table:bool=cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='research_question_revisions')",[],|r|r.get(0))?;
        if revision_table {
            let count:i64=cn.query_row("SELECT count(*) FROM research_question_revisions",[],|r|r.get(0))?;
            if usize::try_from(count).ok()!=Some(all.iter().map(|q|q.revisions.len()).sum()) {return Err(research::StoreError::Invalid)}
        }
        if all.is_empty() { return Ok(vec![]) }
        let mut canonical=b"nanfeng/research-questions-audit/v1".to_vec();
        canonical.extend(serde_json::to_vec(&all)?);
        Ok(canonical)
    })
}


/// A full append-only question/answer/action snapshot. The original source stays frozen.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Revision {
    pub id: String,
    pub scope: ResearchScope,
    pub question_id: String,
    pub previous_id: String,
    pub body: String,
    pub answer: String,
    pub action: String,
    pub action_status: ActionStatus,
    pub reason: String,
    pub created_ms: i64,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all="snake_case")]
pub enum ActionStatus { None, Planned, Completed }
fn valid_revision(d: &Revision, q: &Question, previous: Option<&Revision>, now: i64) -> bool {
    let text = |v: &str, required: bool| (!required || !v.is_empty()) && v.trim() == v && v.len() <= 4096 && !v.contains('\0');
    valid_id(&d.id) && d.id != q.id && d.scope == q.scope && d.question_id == q.id
        && d.previous_id == previous.map_or(q.id.as_str(), |v| v.id.as_str())
        && text(&d.body,true) && text(&d.answer,false) && text(&d.action,false) && text(&d.reason,true)
        && (d.action.is_empty() == matches!(d.action_status, ActionStatus::None))
        && d.created_ms >= previous.map_or(q.created_ms, |v| v.created_ms)
        && d.created_ms <= now.min(253_402_300_799_999)
}
fn revisions(cn: &Connection, q: &Question) -> Result<Vec<Revision>, research::StoreError> {
    let exists: bool = cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='research_question_revisions')", [], |r|r.get(0))?;
    if !exists { return Ok(vec![]) }
    let mut stmt=cn.prepare("SELECT id,previous_id,revision_json,revision_sha256 FROM research_question_revisions WHERE question_id=?1 ORDER BY rowid")?;
    let rows=stmt.query_map([&q.id], |r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,Vec<u8>>(2)?,r.get::<_,String>(3)?)))?.collect::<Result<Vec<_>,_>>()?;
    let mut result=Vec::new();
    for (id,previous,bytes,digest) in rows {
        let value:Revision=serde_json::from_slice(&bytes)?;
        if value.id!=id || value.previous_id!=previous || bytes_hash(&bytes)!=digest || !valid_revision(&value,q,result.last(),i64::MAX) { return Err(research::StoreError::Invalid) }
        result.push(value);
    }
    Ok(result)
}
pub(crate) fn save_revision_with_book(tx: &Connection, draft: &Revision, now: i64, book: &IdentitySnapshot) -> Result<Revision,research::StoreError> {
    let questions=list_with_book(tx,&draft.scope,book)?;
    let q=questions.iter().find(|q|q.id==draft.question_id).ok_or(research::StoreError::Invalid)?;
    if let Some(old)=q.revisions.iter().find(|v|v.id==draft.id) { return if old==draft { Ok(old.clone()) } else { Err(research::StoreError::Invalid) } }
    if !valid_revision(draft,q,q.revisions.last(),now) { return Err(research::StoreError::Invalid) }
    let exists:bool=tx.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='research_question_revisions')",[],|r|r.get(0))?;
    if !exists { tx.execute_batch(REVISION_SCHEMA)?; }
    let bytes=serde_json::to_vec(draft)?;
    tx.execute("INSERT INTO research_question_revisions(id,question_id,previous_id,revision_json,revision_sha256) VALUES(?1,?2,?3,?4,?5)",params![draft.id,draft.question_id,draft.previous_id,bytes,bytes_hash(&bytes)])?;
    Ok(draft.clone())
}
pub fn save_revision(db:&mut EncryptedDatabase,draft:&Revision,now:i64)->Result<Revision,research::StoreError>{
    db.write_domain(|tx|{let (_,book)=research::validated_snapshot(tx,&draft.scope)?;save_revision_with_book(tx,draft,now,&book)})
}

#[cfg(test)]
mod revision_tests {
    use super::*;
    use crate::ordinary_research::{Store,Security};
    #[test]
    fn research_question_revision_chain_rejects_conflict_stale_scope_and_preserves_original() {
        let root=tempfile::tempdir().unwrap();
        let security=Security{id:"US:QUESTION:USD:stock".into(),symbol:"QUESTION".into(),name:"Synthetic question".into(),venue:"US".into(),currency:"USD".into(),kind:"stock".into()};
        let mut store=Store::open(root.path(),"guest",&security).unwrap();
        let q=Draft{id:"a".repeat(32),scope:store.scope.clone(),body:"Original question".into(),source_fact_id:None,created_ms:1};
        store.research_question_save(&q,true,1).unwrap();
        assert_eq!(store.cn.query_row("SELECT count(*) FROM sqlite_schema WHERE name='research_question_revisions'",[],|r|r.get::<_,i64>(0)).unwrap(),0,"ordinary reads must not create revision table");
        let first=Revision{id:"b".repeat(32),scope:store.scope.clone(),question_id:q.id.clone(),previous_id:q.id.clone(),body:"Revised question".into(),answer:"Source not sufficient".into(),action:"Read next filing".into(),action_status:ActionStatus::Planned,reason:"Clarify scope".into(),created_ms:2};
        assert!(store.research_question_revision_save(&first,false,2).is_err());
        assert_eq!(store.research_question_revision_save(&first,true,2).unwrap(),first);
        assert_eq!(store.research_question_revision_save(&first,true,3).unwrap(),first);
        let mut next=first.clone();next.id="c".repeat(32);next.created_ms=3;
        assert!(store.research_question_revision_save(&next,true,3).is_err());
        next.previous_id=first.id.clone();next.action_status=ActionStatus::Completed;next.answer="Read next filing; uncertainty persists".into();
        let mut foreign=next.clone();foreign.scope.owner="f".repeat(32);assert!(store.research_question_revision_save(&foreign,true,3).is_err());
        let mut wrong=next.clone();wrong.action.clear();assert!(store.research_question_revision_save(&wrong,true,3).is_err());
        store.research_question_revision_save(&next,true,3).unwrap();
        let mut conflict=first.clone();conflict.answer="different same id".into();assert!(store.research_question_revision_save(&conflict,true,3).is_err());
        assert!(store.cn.execute("DELETE FROM research_question_revisions",[]).is_err());
        assert!(store.cn.execute("UPDATE research_question_revisions SET previous_id='changed'",[]).is_err());
        drop(store);
        let mut reopened=Store::open_readonly(root.path(),"guest",&security).unwrap();
        let values=list_with_book(&reopened.cn,&reopened.scope,&reopened.book).unwrap();
        assert_eq!(values.len(),1);assert_eq!(values[0].body,q.body);assert_eq!(values[0].revisions,vec![first,next.clone()]);
        assert!(reopened.research_question_revision_save(&next,true,4).is_err());
    }
}
