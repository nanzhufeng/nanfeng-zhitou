use crate::{MAX_XML_BYTES, ReferenceObservation, parse_ecb};
use chrono::{DateTime, NaiveDate};
use nanfeng_storage::vault::EncryptedDatabase;
use rusqlite::OptionalExtension;
use serde::Serialize;

pub const SCHEMA_SQL: &str = "CREATE TABLE reference_probe_observations(seq INTEGER PRIMARY KEY AUTOINCREMENT, payload_sha256 TEXT NOT NULL, fetched_at TEXT NOT NULL, provider_date TEXT NOT NULL, metadata_json TEXT NOT NULL, raw_xml BLOB NOT NULL, UNIQUE(payload_sha256,fetched_at)); CREATE INDEX reference_probe_date ON reference_probe_observations(provider_date,seq)";
/// Installed as a later migration so the original Schema 4 SQL stays byte-for-byte
/// compatible with existing engineering samples.
pub const IMMUTABLE_GUARDS_SQL: &str = "CREATE TRIGGER reference_probe_no_update BEFORE UPDATE ON reference_probe_observations BEGIN SELECT RAISE(ABORT,'immutable reference observation'); END; CREATE TRIGGER reference_probe_no_delete BEFORE DELETE ON reference_probe_observations BEGIN SELECT RAISE(ABORT,'immutable reference observation'); END; CREATE TRIGGER reference_probe_no_replace BEFORE INSERT ON reference_probe_observations WHEN EXISTS(SELECT 1 FROM reference_probe_observations WHERE payload_sha256=NEW.payload_sha256 AND fetched_at=NEW.fetched_at) BEGIN SELECT RAISE(ABORT,'immutable reference key'); END;";

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReferenceView {
    pub observation: ReferenceObservation,
    pub state: &'static str,
    pub age_days: i64,
    pub record_count: i64,
}
pub fn append(db: &mut EncryptedDatabase, raw: &[u8], fetched_at: &str) -> Result<(), String> {
    let observation = parse_ecb(raw, fetched_at)?;
    let metadata = serde_json::to_string(&observation).map_err(|_| "来源记录编码失败。")?;
    let stored: String = db
        .write(|tx| {
            let existing: Option<String> = tx
                .query_row(
                    "SELECT metadata_json FROM reference_probe_observations WHERE payload_sha256=?1 AND fetched_at=?2",
                    (&observation.raw_sha256, fetched_at),
                    |r| r.get(0),
                )
                .optional()?;
            if let Some(existing) = existing {
                return Ok(existing);
            }
            tx.execute(
                "INSERT INTO reference_probe_observations(payload_sha256,fetched_at,provider_date,metadata_json,raw_xml) VALUES (?1,?2,?3,?4,?5)",
                (&observation.raw_sha256, fetched_at, &observation.provider_date, &metadata, raw),
            )?;
            Ok(metadata.clone())
        })
        .map_err(|e| e.to_string())?;
    if stored != metadata {
        return Err("已有来源记录不同，未覆盖。".into());
    }
    Ok(())
}
pub fn latest(db: &EncryptedDatabase, now: &str) -> Result<Option<ReferenceView>, String> {
    let now = DateTime::parse_from_rfc3339(now).map_err(|_| "当前时间无效。")?;
    let row: Option<(String, String, String, String, Vec<u8>)> = db.read(|conn| {
        let mut query = conn.prepare("SELECT payload_sha256,fetched_at,provider_date,substr(metadata_json,1,65537),substr(raw_xml,1,65537) FROM reference_probe_observations ORDER BY provider_date DESC,seq DESC LIMIT 1")?;
        let mut rows = query.query([])?;
        rows.next()?.map(|r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?))).transpose()
    }).map_err(|e| e.to_string())?;
    let Some((hash, fetched_at, provider_date, metadata, raw)) = row else {
        return Ok(None);
    };
    if raw.len() > MAX_XML_BYTES || metadata.len() > MAX_XML_BYTES {
        return Err("来源记录超限。".into());
    }
    let observation = parse_ecb(&raw, &fetched_at)?;
    let saved: ReferenceObservation =
        serde_json::from_str(&metadata).map_err(|_| "来源记录格式无效。")?;
    if observation != saved
        || hash != observation.raw_sha256
        || provider_date != observation.provider_date
    {
        return Err("原始响应与来源记录不一致。".into());
    }
    let (record_count, variants): (i64, i64) = db.read(|conn| {
        let count = conn.query_row("SELECT COUNT(*) FROM reference_probe_observations", [], |r| r.get(0))?;
        let variants = conn.query_row("SELECT COUNT(DISTINCT payload_sha256) FROM reference_probe_observations WHERE provider_date=?1", [&provider_date], |r| r.get(0))?;
        Ok((count,variants))
    }).map_err(|e| e.to_string())?;
    let fetched = DateTime::parse_from_rfc3339(&fetched_at).map_err(|_| "保存的抓取时间无效。")?;
    let date = NaiveDate::parse_from_str(&provider_date, "%Y-%m-%d")
        .map_err(|_| "保存的来源日期无效。")?;
    let age_days = (now.date_naive() - date).num_days();
    let state = if now < fetched || age_days < 0 {
        "clockInvalid"
    } else if variants > 1 {
        "sourceRevisionPending"
    } else if (now - fetched).num_seconds() >= 172_800 || age_days > 4 {
        "staleReference"
    } else {
        "lastKnownReference"
    };
    Ok(Some(ReferenceView {
        observation,
        state,
        age_days,
        record_count,
    }))
}
