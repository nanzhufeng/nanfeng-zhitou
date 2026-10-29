//! Exact-input, append-only human review. Raw evidence remains immutable.
use crate::{market_intake, vault::EncryptedDatabase};
use nanfeng_core::{
    identity::valid_id,
    market_intake::{MarketActor, MarketRecord, require_human},
    research::bytes_hash,
};
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
#[derive(Debug, thiserror::Error)]
enum ReviewError {
    #[error(transparent)]
    Vault(#[from] crate::vault::VaultError),
    #[error("{0}")]
    Invalid(String),
}
pub const SCHEMA: &str = include_str!("market_review.sql");
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Choice {
    Exclude,
    Keep,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Decision {
    pub version: u32,
    pub id: String,
    pub owner: String,
    pub input_id: String,
    pub raw_sha256: String,
    pub previous: Option<String>,
    pub choice: Choice,
    pub reason: String,
    pub recorded_ms: i64,
    pub confirmed_by: String,
}
#[derive(Clone, Debug, Serialize)]
pub struct ReviewedInput {
    pub input: MarketRecord,
    pub decisions: Vec<Decision>,
    pub excluded: bool,
}
#[derive(Clone, Debug, Serialize)]
pub struct Preview {
    pub decision: Decision,
    pub input: MarketRecord,
}
fn validate(d: &Decision, input: &MarketRecord) -> Result<(), String> {
    if d.version != 1
        || !valid_id(&d.id)
        || d.owner != input.request.owner
        || d.confirmed_by != d.owner
        || d.input_id != input.request.id
        || d.raw_sha256 != input.raw_sha256
        || d.recorded_ms < input.request.received_ms
        || d.reason.trim().is_empty()
        || d.reason.len() > 1000
        || d.previous.as_ref().is_some_and(|id| !valid_id(id))
    {
        Err("审阅身份、精确原始证据、时点或原因无效".into())
    } else {
        Ok(())
    }
}
pub(crate) fn history(cn: &Connection) -> Result<Vec<Decision>, String> {
    let exists:bool=cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='market_input_decisions')",[],|r|r.get(0)).map_err(err)?;
    if !exists {
        return Ok(vec![]);
    }
    let rows=cn.prepare("SELECT id,input_id,decision_json,decision_sha256 FROM market_input_decisions ORDER BY seq").map_err(err)?.query_map([],|r|Ok((r.get::<_,String>(0)?,r.get::<_,String>(1)?,r.get::<_,Vec<u8>>(2)?,r.get::<_,String>(3)?))).map_err(err)?.collect::<Result<Vec<_>,_>>().map_err(err)?;
    let mut out: Vec<Decision> = vec![];
    for (id, input_id, b, h) in rows {
        let d: Decision = serde_json::from_slice(&b).map_err(err)?;
        let input = market_intake::input_connection(cn, &input_id).map_err(err)?;
        validate(&d, &input)?;
        let previous = out.iter().rev().find(|v| v.input_id == input_id);
        if d.id != id
            || d.input_id != input_id
            || bytes_hash(&b) != h
            || serde_json::to_vec(&d).map_err(err)? != b
            || d.previous != previous.map(|v| v.id.clone())
            || previous.is_some_and(|v| v.recorded_ms > d.recorded_ms)
        {
            return Err("行情审阅链损坏".into());
        }
        out.push(d);
    }
    Ok(out)
}
pub(crate) fn reviewed(
    cn: &Connection,
    inputs: &[MarketRecord],
    known: i64,
) -> Result<Vec<ReviewedInput>, String> {
    let history = history(cn)?;
    Ok(inputs
        .iter()
        .filter(|v| v.request.received_ms <= known)
        .map(|input| {
            let decisions: Vec<_> = history
                .iter()
                .filter(|d| d.input_id == input.request.id && d.recorded_ms <= known)
                .cloned()
                .collect();
            let excluded = decisions
                .last()
                .is_some_and(|d| d.choice == Choice::Exclude);
            ReviewedInput {
                input: input.clone(),
                decisions,
                excluded,
            }
        })
        .collect())
}
// Reads one immutable review chain without materialising every review in the
// workspace.  Candidate directories use this after their input prefix has
// been audited; the returned exclusion state intentionally remains identical
// to `reviewed` at the supplied knowledge cutoff.
pub(crate) fn reviewed_for_input(
    cn: &Connection,
    input: &MarketRecord,
    known: i64,
) -> Result<ReviewedInput, String> {
    let rows = cn
        .prepare("SELECT id,input_id,decision_json,decision_sha256 FROM market_input_decisions WHERE input_id=?1 ORDER BY seq")
        .map_err(err)?
        .query_map([&input.request.id], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, Vec<u8>>(2)?,
                r.get::<_, String>(3)?,
            ))
        })
        .map_err(err)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(err)?;
    let mut decisions = Vec::with_capacity(rows.len());
    for (id, input_id, bytes, hash) in rows {
        let decision: Decision = serde_json::from_slice(&bytes).map_err(err)?;
        validate(&decision, input)?;
        let previous = decisions.last();
        if decision.id != id
            || decision.input_id != input_id
            || bytes_hash(&bytes) != hash
            || serde_json::to_vec(&decision).map_err(err)? != bytes
            || decision.previous != previous.map(|v: &Decision| v.id.clone())
            || previous.is_some_and(|v| v.recorded_ms > decision.recorded_ms)
        {
            return Err("行情审阅链损坏".into());
        }
        decisions.push(decision);
    }
    let excluded = decisions
        .iter()
        .filter(|d| d.recorded_ms <= known)
        .last()
        .is_some_and(|d| d.choice == Choice::Exclude);
    Ok(ReviewedInput {
        input: input.clone(),
        decisions,
        excluded,
    })
}
pub fn append(
    db: &mut EncryptedDatabase,
    decision: &Decision,
    actor: &MarketActor,
) -> Result<Decision, String> {
    require_human(actor, &decision.owner).map_err(err)?;
    db.write_domain(|tx| { (||->Result<Decision,String>{let history=history(tx)?;if let Some(old)=history.iter().find(|d|d.id==decision.id){return if old==decision{Ok(old.clone())}else{Err("确认标识已用于不同决定".into())}}let last_input:i64=tx.query_row("SELECT COALESCE(max(recorded_ms),0) FROM market_intake_facts",[],|r|r.get(0)).map_err(err)?;if decision.recorded_ms<=last_input{return Err("决定必须晚于已知输入和快照，不能回填历史".into())}
let input=market_intake::input_connection(tx,&decision.input_id).map_err(err)?;validate(decision,&input)?;let old=history.iter().rev().find(|d|d.input_id==decision.input_id);if decision.previous!=old.map(|d|d.id.clone())||old.is_some_and(|d|d.recorded_ms>decision.recorded_ms){return Err("审阅预览已过期，前一决定已变化".into())}let b=serde_json::to_vec(decision).map_err(err)?;tx.execute("INSERT INTO market_input_decisions(id,input_id,decision_json,decision_sha256) VALUES(?1,?2,?3,?4)",params![decision.id,decision.input_id,b,bytes_hash(&b)]).map_err(err)?;Ok(decision.clone())})().map_err(ReviewError::Invalid)}).map_err(err)
}
