//! Public consensus observations live with their original ordinary research owner.
use crate::ordinary_research::Store;
use nanfeng_core::{
    decimal::DecimalValue,
    earnings_revisions::{
        self, EstimateSnapshot, Quality, RevisionOutcome, RevisionQuery, SeriesKey,
    },
    research::{bytes_hash, ResearchFact},
};
use rusqlite::{params, Connection, TransactionBehavior};
use serde::{Deserialize, Serialize};
pub const SCHEMA: &str = include_str!("ordinary_estimates.sql");
const TABLE: &str = "ordinary_estimate_snapshots";
const MAX_ROWS: usize = 10000;
const MAX_BYTES: usize = 16384;
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CaptureDraft {
    pub id: String,
    pub series: SeriesKey,
    pub observed_ms: i64,
    pub published_ms: Option<i64>,
    pub source_record: String,
    pub document_sha256: String,
    pub value: Option<DecimalValue>,
    pub analyst_count: Option<u32>,
    pub quality: Quality,
}
impl CaptureDraft {
    fn at(&self, recorded_ms: i64) -> EstimateSnapshot {
        EstimateSnapshot {
            id: self.id.clone(),
            series: self.series.clone(),
            observed_ms: self.observed_ms,
            recorded_ms,
            published_ms: self.published_ms,
            source_record: self.source_record.clone(),
            document_sha256: self.document_sha256.clone(),
            value: self.value,
            analyst_count: self.analyst_count,
            quality: self.quality,
        }
    }
}
#[derive(Clone, Debug, Serialize)]
pub struct CaptureReceipt {
    pub snapshot: EstimateSnapshot,
    pub inserted: bool,
}
/// Cross-platform identity for a confirmed manual observation; fetched time is deliberately absent.
pub fn capture_draft_id(draft:&CaptureDraft)->Result<String,String>{
    let mut body=serde_json::to_value(draft).map_err(err)?;
    body.as_object_mut().ok_or("预期快照格式无效")?.remove("id");
    let raw=serde_json::to_vec(&serde_json::json!(["ordinary-estimate-capture-v1",body])).map_err(err)?;
    Ok(bytes_hash(&raw)[..32].to_owned())
}
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn table_exists(cn: &Connection) -> Result<bool, String> {
    cn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name=?1)",
        [TABLE],
        |r| r.get(0),
    )
    .map_err(err)
}
fn objects(cn: &Connection) -> Result<Vec<(String, String, Option<String>)>, String> {
    cn.prepare("SELECT type,name,sql FROM sqlite_schema WHERE tbl_name=?1 ORDER BY type,name")
        .map_err(err)?
        .query_map([TABLE], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .map_err(err)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(err)
}
fn table_state(cn: &Connection) -> Result<bool, String> {
    let version: i64 = cn
        .pragma_query_value(None, "user_version", |r| r.get(0))
        .map_err(err)?;
    let exists = table_exists(cn)?;
    if !exists {
        return if matches!(version, 1 | 2 | 3 | 5 | 6) {
            Ok(false)
        } else {
            Err("预期快照存储版本与表不一致".into())
        };
    }
    let reference = Connection::open_in_memory().map_err(err)?;
    reference.execute_batch(SCHEMA).map_err(err)?;
    if !matches!(version,4|5|6) || objects(cn)? != objects(&reference)? {
        return Err("预期快照结构或不可变保护不一致".into());
    }
    Ok(true)
}
fn decode(cn: &Connection, id: Option<&str>) -> Result<Vec<EstimateSnapshot>, String> {
    let sql = if id.is_some() {
        "SELECT id,owner,catalog,entity,source_record,observed_ms,recorded_ms,snapshot_json,snapshot_sha256 FROM ordinary_estimate_snapshots WHERE id=?1"
    } else {
        "SELECT id,owner,catalog,entity,source_record,observed_ms,recorded_ms,snapshot_json,snapshot_sha256 FROM ordinary_estimate_snapshots ORDER BY observed_ms,recorded_ms,id LIMIT 10001"
    };
    let mut statement = cn.prepare(sql).map_err(err)?;
    let mut rows = if let Some(id) = id {
        statement.query([id])
    } else {
        statement.query([])
    }
    .map_err(err)?;
    let mut result = Vec::new();
    while let Some(row) = rows.next().map_err(err)? {
        if result.len() >= MAX_ROWS {
            return Err("预期快照超过当前读取上限".into());
        }
        let raw: Vec<u8> = row.get(7).map_err(err)?;
        let sha: String = row.get(8).map_err(err)?;
        if raw.len() > MAX_BYTES || bytes_hash(&raw) != sha {
            return Err("预期快照摘要不一致或超限".into());
        }
        let p: EstimateSnapshot = serde_json::from_slice(&raw).map_err(err)?;
        earnings_revisions::validate_estimate_snapshot(&p).map_err(err)?;
        let columns: (String, String, String, String, String, i64, i64) = (
            row.get(0).map_err(err)?,
            row.get(1).map_err(err)?,
            row.get(2).map_err(err)?,
            row.get(3).map_err(err)?,
            row.get(4).map_err(err)?,
            row.get(5).map_err(err)?,
            row.get(6).map_err(err)?,
        );
        if columns
            != (
                p.id.clone(),
                p.series.scope.owner.clone(),
                p.series.scope.catalog.clone(),
                p.series.scope.entity.clone(),
                p.source_record.clone(),
                p.observed_ms,
                p.recorded_ms,
            )
        {
            return Err("预期快照索引与原记录不一致".into());
        }
        result.push(p);
    }
    Ok(result)
}
fn source(
    facts: &[ResearchFact],
    point: &EstimateSnapshot,
    scope: &nanfeng_core::research::ResearchScope,
) -> Result<(), String> {
    if &point.series.scope != scope {
        return Err("预期快照证券范围不一致".into());
    }
    if !facts.iter().any(|fact|matches!(fact,ResearchFact::Original(original) if original.id==point.source_record&&original.scope==*scope&&original.document_sha256==point.document_sha256&&original.collected_ms<=point.recorded_ms)){return Err("预期快照未绑定同范围已归档原件或摘要不一致".into())}
    Ok(())
}
impl Store {
    pub fn check_estimate_capture(&self,draft:&CaptureDraft,now:i64)->Result<(),String>{
        if self.security.kind!="stock" {return Err("基金不适用公司预期指标".into())}
        let point=draft.at(now);
        earnings_revisions::validate_estimate_snapshot(&point).map_err(err)?;
        source(&self.facts()?,&point,&self.scope)
    }
    pub fn estimate_snapshots(&self) -> Result<Vec<EstimateSnapshot>, String> {
        self.estimate_snapshots_with_facts(None)
    }
    pub(crate) fn estimate_snapshots_with_facts(&self,snapshot:Option<&Result<Vec<nanfeng_core::research::ResearchFact>,String>>) -> Result<Vec<EstimateSnapshot>, String> {
        Self::check_schema(&self.cn, false)?;
        if !table_state(&self.cn)? {
            return Ok(vec![]);
        }
        let result = decode(&self.cn, None)?;
        let facts = self.read_facts(snapshot)?;
        for point in &result {
            if self.security.kind != "stock" {
                return Err("基金不适用公司预期指标".into());
            }
            source(&facts, point, &self.scope)?;
        }
        Ok(result)
    }
    /// Capture time is authoritative here; the draft has no backdatable fetched-time field.
    pub fn capture_estimate(
        &mut self,
        draft: &CaptureDraft,
        authorized: bool,
        now: i64,
    ) -> Result<CaptureReceipt, String> {
        if self.readonly || !authorized || self.security.kind != "stock" {
            return Err("需要明确确认普通公司预期快照，来源只读时不能保存".into());
        }
        let point = draft.at(now);
        self.check_estimate_capture(draft,now)?;
        Self::check_schema(&self.cn, false)?;
        let tx = self
            .cn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(err)?;
        if !table_state(&tx)? {
            tx.execute_batch(SCHEMA).map_err(err)?;
            let version:i64=tx.pragma_query_value(None,"user_version",|r|r.get(0)).map_err(err)?;
            if version<4{tx.pragma_update(None, "user_version", 4).map_err(err)?;}
        }
        if let Some(existing) = decode(&tx, Some(&point.id))?.into_iter().next() {
            if existing.recorded_ms > now {
                return Err("系统时间早于已有预期快照".into());
            }
            let compare = draft.at(existing.recorded_ms);
            if existing != compare {
                return Err("预期快照标识冲突，原内容保留".into());
            }
            return Ok(CaptureReceipt {
                snapshot: existing,
                inserted: false,
            });
        }
        let count: i64 = tx
            .query_row(
                "SELECT count(*) FROM ordinary_estimate_snapshots",
                [],
                |r| r.get(0),
            )
            .map_err(err)?;
        if count >= MAX_ROWS as i64 {
            return Err("预期快照已达当前存储上限".into());
        }
        let raw = serde_json::to_vec(&point).map_err(err)?;
        if raw.len() > MAX_BYTES {
            return Err("预期快照字段超限".into());
        }
        tx.execute(
            "INSERT INTO ordinary_estimate_snapshots VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9)",
            params![
                point.id,
                point.series.scope.owner,
                point.series.scope.catalog,
                point.series.scope.entity,
                point.source_record,
                point.observed_ms,
                point.recorded_ms,
                raw,
                bytes_hash(&raw)
            ],
        )
        .map_err(err)?;
        let pages: i64 = tx
            .pragma_query_value(None, "page_count", |r| r.get(0))
            .map_err(err)?;
        let size: i64 = tx
            .pragma_query_value(None, "page_size", |r| r.get(0))
            .map_err(err)?;
        if pages.checked_mul(size).is_none_or(|v| v > 16 * 1024 * 1024) {
            return Err("普通资料已达16MiB快照上限".into());
        }
        tx.commit().map_err(err)?;
        Ok(CaptureReceipt {
            snapshot: point,
            inserted: true,
        })
    }
    pub fn estimate_revision(&self, query: &RevisionQuery) -> Result<RevisionOutcome, String> {
        if query.series.scope != self.scope || self.security.kind != "stock" {
            return Err("预期查询范围或公司类型不一致".into());
        }
        earnings_revisions::read_revision(query, &self.estimate_snapshots()?).map_err(err)
    }
}
