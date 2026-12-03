//! Immutable, source-backed PE observations in the existing ordinary security store.
use crate::ordinary_research::Store;
use nanfeng_core::{
    research::bytes_hash,
    valuation_attribution::{self, Snapshot},
};
use rusqlite::{OptionalExtension, TransactionBehavior};
pub const SCHEMA:&str="
CREATE TABLE ordinary_attribution_snapshots(id TEXT PRIMARY KEY NOT NULL,body BLOB NOT NULL,sha256 TEXT NOT NULL);
CREATE TRIGGER ordinary_attribution_no_update BEFORE UPDATE ON ordinary_attribution_snapshots BEGIN SELECT RAISE(ABORT,'immutable attribution snapshot'); END;
CREATE TRIGGER ordinary_attribution_no_delete BEFORE DELETE ON ordinary_attribution_snapshots BEGIN SELECT RAISE(ABORT,'immutable attribution snapshot'); END;
CREATE TRIGGER ordinary_attribution_no_replace BEFORE INSERT ON ordinary_attribution_snapshots WHEN EXISTS(SELECT 1 FROM ordinary_attribution_snapshots WHERE id=NEW.id) BEGIN SELECT RAISE(ABORT,'immutable attribution snapshot'); END;
";
impl Store {
    pub fn attribution_snapshots(&self) -> Result<Vec<Snapshot>, String> {
        let exists:bool=self.cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='ordinary_attribution_snapshots')",[],|r|r.get(0)).map_err(|e|e.to_string())?;
        if !exists {
            return Ok(vec![]);
        }
        let mut stmt = self
            .cn
            .prepare(
                "SELECT id,body,sha256 FROM ordinary_attribution_snapshots ORDER BY id LIMIT 4097",
            )
            .map_err(|e| e.to_string())?;
        let records = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, Vec<u8>>(1)?,
                    r.get::<_, String>(2)?,
                ))
            })
            .map_err(|e| e.to_string())?;
        let mut points = Vec::new();
        for row in records {
            let (id, raw, sha) = row.map_err(|e| e.to_string())?;
            if raw.len() > 16384 || bytes_hash(&raw) != sha {
                return Err("归因快照摘要不一致".into());
            }
            let point: Snapshot = serde_json::from_slice(&raw).map_err(|e| e.to_string())?;
            valuation_attribution::validate(&point)?;
            if point.id != id || point.currency != self.security.currency {
                return Err("归因快照证券口径不一致".into());
            }
            points.push(point);
        }
        if points.len() > 4096 {
            return Err("归因快照超过读取上限".into());
        }
        points.sort_by_key(|s| (s.observed_ms, s.recorded_ms, s.id.clone()));
        Ok(points)
    }
    pub fn attribution_save(
        &mut self,
        point: &Snapshot,
        confirmed: bool,
        now: i64,
    ) -> Result<(), String> {
        if self.readonly || !confirmed {
            return Err("请确认原始快照后保存".into());
        }
        valuation_attribution::validate(point)?;
        if self.security.kind != "stock"
            || point.basis == "index_implied"
            || point.currency != self.security.currency
            || point.recorded_ms != now
        {
            return Err("快照证券类型、币种或采集时间不一致".into());
        }
        let original = self.facts()?.into_iter().any(|fact| match fact {
            nanfeng_core::research::ResearchFact::Original(original) => {
                original.id == point.source && original.document_sha256 == point.source_hash
            }
            _ => false,
        });
        if !original {
            return Err("请绑定本证券已归档原件及其精确摘要".into());
        }
        let old = self.attribution_snapshots()?;
        if let Some(previous) = old.iter().find(|p| p.id == point.id) {
            let mut candidate = point.clone();
            candidate.recorded_ms = previous.recorded_ms;
            return if previous == &candidate {
                Ok(())
            } else {
                Err("快照编号冲突，已有版本保留".into())
            };
        }
        if old.len() >= 4096 {
            return Err("归因快照超过保存上限".into());
        }
        if let Some(id) = &point.correction_of {
            let parent = old.iter().find(|p| &p.id == id).ok_or("原修订快照不存在")?;
            if parent.observed_ms != point.observed_ms {
                return Err("修订须对应同一观察时点".into());
            }
        }
        let raw = serde_json::to_vec(point).map_err(|e| e.to_string())?;
        let tx = self
            .cn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| e.to_string())?;
        let exists:bool=tx.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='ordinary_attribution_snapshots')",[],|r|r.get(0)).map_err(|e|e.to_string())?;
        if !exists {
            tx.execute_batch(SCHEMA).map_err(|e| e.to_string())?;
        }
        let previous: Option<Vec<u8>> = tx
            .query_row(
                "SELECT body FROM ordinary_attribution_snapshots WHERE id=?1",
                [&point.id],
                |r| r.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?;
        if previous.is_some() {
            return Err("快照已由另一请求保存，请重新读取".into());
        }
        tx.execute(
            "INSERT INTO ordinary_attribution_snapshots VALUES(?1,?2,?3)",
            rusqlite::params![point.id, raw, bytes_hash(&raw)],
        )
        .map_err(|e| e.to_string())?;
        tx.commit().map_err(|e| e.to_string())
    }
}
