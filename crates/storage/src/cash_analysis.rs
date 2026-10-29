//! Immutable calculation inputs and exact event references, atomically sealed.
use crate::{
    events::{self, JournalError},
    vault::EncryptedDatabase,
};
use nanfeng_core::{
    cash_analysis::{CASH_ANALYSIS_VERSION, CashAnalysis, CashAnalysisSpec, analyze_cash},
    events::AccountContext,
};
use rusqlite::{Connection, OptionalExtension, params};
use serde::Serialize;
use sha2::{Digest, Sha256};
pub const SCHEMA: &str = include_str!("cash_analysis.sql");
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AnalysisReport {
    pub spec: CashAnalysisSpec,
    pub result: CashAnalysis,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct EventReference {
    event_id: String,
    event_seq: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub(crate) struct AnalysisInput {
    spec: CashAnalysisSpec,
    references: Vec<EventReference>,
}
fn references(result: &CashAnalysis) -> Vec<EventReference> {
    let mut rows: Vec<_> = result.cash.steps.iter().collect();
    rows.sort_by_key(|s| s.event_seq);
    rows.into_iter()
        .map(|s| EventReference {
            event_id: s.event_id.clone(),
            event_seq: s.event_seq.to_string(),
        })
        .collect()
}
pub fn save_analysis(
    db: &mut EncryptedDatabase,
    spec: CashAnalysisSpec,
) -> Result<bool, JournalError> {
    db.write_domain(|tx| {
        let c=&spec.balance.context;
        let exists:bool=tx.query_row("SELECT EXISTS(SELECT 1 FROM cash_analysis_requests WHERE owner=?1 AND account=?2 AND id=?3)",params![c.owner,c.account,spec.id],|r|r.get(0))?;
        if exists {let old=load_analysis(tx,c,&spec.id)?;return if old.spec==spec{Ok(false)}else{Err(JournalError::CommandConflict)}}
        let journal=events::load(tx,c)?;let result=analyze_cash(&journal,&spec)?;let refs=references(&result);
        let payload=serde_json::to_vec(&spec)?;
        tx.execute("INSERT INTO cash_analysis_requests VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",params![c.owner,c.account,spec.id,spec.balance.known_seq,CASH_ANALYSIS_VERSION,spec.recorded_ms,payload,Sha256::digest(&payload).as_slice()])?;
        for reference in &refs {let seq=reference.event_seq.parse::<i64>().map_err(|_|JournalError::Corrupt)?;tx.execute("INSERT INTO cash_analysis_refs VALUES (?1,?2,?3,?4,?5)",params![c.owner,c.account,spec.id,reference.event_id,seq])?;}
        let digest=Sha256::digest(serde_json::to_vec(&refs)?);
        tx.execute("INSERT INTO cash_analysis_commits VALUES (?1,?2,?3,?4,?5)",params![c.owner,c.account,spec.id,refs.len() as u32,digest.as_slice()])?;Ok(true)
    })
}
pub fn read_analysis(
    db: &EncryptedDatabase,
    context: &AccountContext,
    id: &str,
) -> Result<AnalysisReport, JournalError> {
    db.read(|cn| {
        let tx = cn.unchecked_transaction()?;
        let report = load_analysis(&tx, context, id);
        tx.commit()?;
        Ok(report)
    })?
}
fn load_analysis(
    cn: &Connection,
    context: &AccountContext,
    id: &str,
) -> Result<AnalysisReport, JournalError> {
    context.validate()?;
    if cn.query_row(
        "SELECT EXISTS(SELECT 1 FROM pragma_foreign_key_check)",
        [],
        |r| r.get::<_, bool>(0),
    )? {
        return Err(JournalError::Corrupt);
    }
    let (known_seq,algorithm,recorded_ms,payload,digest):(i64,String,i64,Vec<u8>,Vec<u8>)=cn.query_row("SELECT known_seq,algorithm,recorded_ms,payload,payload_sha FROM cash_analysis_requests WHERE owner=?1 AND account=?2 AND id=?3",params![context.owner,context.account,id],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?)))?;
    if digest != Sha256::digest(&payload).as_slice() {
        return Err(JournalError::Corrupt);
    }
    let spec: CashAnalysisSpec = serde_json::from_slice(&payload)?;
    if spec.id != id
        || &spec.balance.context != context
        || spec.balance.known_seq != known_seq
        || spec.recorded_ms != recorded_ms
        || algorithm != CASH_ANALYSIS_VERSION
        || serde_json::to_vec(&spec)? != payload
    {
        return Err(JournalError::Corrupt);
    }
    let journal = events::load(cn, context)?;
    let result = analyze_cash(&journal, &spec)?;
    let actual=cn.prepare("SELECT event_id,event_seq FROM cash_analysis_refs WHERE owner=?1 AND account=?2 AND analysis=?3 ORDER BY event_seq")?.query_map(params![context.owner,context.account,id],|r|Ok(EventReference{event_id:r.get(0)?,event_seq:r.get::<_,i64>(1)?.to_string()}))?.collect::<Result<Vec<_>,_>>()?;
    let seal:Option<(u32,Vec<u8>)>=cn.query_row("SELECT event_count,refs_sha FROM cash_analysis_commits WHERE owner=?1 AND account=?2 AND analysis=?3",params![context.owner,context.account,id],|r|Ok((r.get(0)?,r.get(1)?))).optional()?;
    let (count, hash) = seal.ok_or(JournalError::Corrupt)?;
    if actual != references(&result)
        || count as usize != actual.len()
        || hash != Sha256::digest(serde_json::to_vec(&actual)?).as_slice()
    {
        return Err(JournalError::Corrupt);
    }
    Ok(AnalysisReport { spec, result })
}
pub(crate) fn audit_inputs(cn: &Connection) -> Result<Vec<AnalysisInput>, JournalError> {
    let rows=cn.prepare("SELECT r.owner,r.account,a.currency,r.id FROM cash_analysis_requests r JOIN cash_accounts a ON a.owner=r.owner AND a.account=r.account ORDER BY r.owner,r.account,r.id")?.query_map([],|r|Ok((AccountContext{owner:r.get(0)?,account:r.get(1)?,currency:r.get(2)?},r.get::<_,String>(3)?)))?.collect::<Result<Vec<_>,_>>()?;
    let mut snapshots = vec![];
    for (context, id) in rows {
        let report = load_analysis(cn, &context, &id)?;
        let refs = references(&report.result);
        snapshots.push(AnalysisInput {
            spec: report.spec,
            references: refs,
        });
    }
    Ok(snapshots)
}
