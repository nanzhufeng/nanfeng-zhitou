use crate::{research, vault::EncryptedDatabase};
use nanfeng_core::{
    identity::valid_id,
    research::{ResearchFact, ResearchScope, bytes_hash},
};
use rusqlite::{Connection, params};
use nanfeng_core::securities::IdentitySnapshot;
use serde::{Deserialize, Serialize};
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
            Ok(question(&draft))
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
            return if *old == value { Ok(old.clone()) } else { Err(research::StoreError::Invalid) };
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
        if all.is_empty() { return Ok(vec![]) }
        let mut canonical=b"nanfeng/research-questions-audit/v1".to_vec();
        canonical.extend(serde_json::to_vec(&all)?);
        Ok(canonical)
    })
}
