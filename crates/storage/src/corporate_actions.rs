use crate::vault::{EncryptedDatabase, VaultError};
use nanfeng_core::corporate_actions::{
    self, CorporateActionKind, CorporateActionObservation, CorporateActionResolution,
    CorporateActionState,
};
use rusqlite::{OptionalExtension, params};
use serde::{Serialize, de::DeserializeOwned};
use sha2::{Digest, Sha256};

pub const SCHEMA: &str = include_str!("corporate_actions.sql");

#[derive(Debug, thiserror::Error)]
pub enum CorporateActionStoreError {
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
    #[error(transparent)]
    Vault(#[from] VaultError),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error("invalid corporate action observation or listing identity")]
    Invalid,
    #[error(transparent)]
    Domain(#[from] corporate_actions::CorporateActionError),
}

fn enum_text<T: Serialize>(value: T) -> Result<String, CorporateActionStoreError> {
    serde_json::to_value(value)?
        .as_str()
        .map(str::to_owned)
        .ok_or(CorporateActionStoreError::Invalid)
}

fn parse_enum<T: DeserializeOwned>(value: String) -> Result<T, rusqlite::Error> {
    serde_json::from_value(serde_json::Value::String(value))
        .map_err(|_| rusqlite::Error::InvalidQuery)
}

fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

pub fn save(
    db: &mut EncryptedDatabase,
    value: &CorporateActionObservation,
) -> Result<bool, CorporateActionStoreError> {
    value.validate()?;
    db.write(|tx| save_connection(tx, value))
        .map_err(Into::into)
}
pub(crate) fn save_connection(
    tx: &rusqlite::Connection,
    value: &CorporateActionObservation,
) -> rusqlite::Result<bool> {
    value
        .validate()
        .map_err(|_| rusqlite::Error::InvalidQuery)?;
    let bytes = serde_json::to_vec(value).map_err(|_| rusqlite::Error::InvalidQuery)?;
    let observation_hash = hash(&bytes);
    let raw_hash = hash(&value.raw);
    let kind = enum_text(value.kind).map_err(|_| rusqlite::Error::InvalidQuery)?;
    let state = enum_text(value.state).map_err(|_| rusqlite::Error::InvalidQuery)?;
    let instrument: Option<String> = tx
            .query_row(
                "SELECT l.instrument FROM listings l JOIN listing_versions v ON v.catalog=l.catalog AND v.listing=l.id WHERE l.catalog=?1 AND l.id=?2 AND v.revision=?3",
                params![value.catalog, value.listing, value.listing_revision],
                |row| row.get(0),
            )
            .optional()?;
    if instrument.as_deref() != Some(value.instrument.as_str()) {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let old: Option<(Vec<u8>, String)> = tx
            .query_row(
                "SELECT observation_json,observation_sha256 FROM corporate_action_observations WHERE id=?1",
                [&value.id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
    if let Some((old_bytes, old_hash)) = old {
        return if old_bytes == bytes && old_hash == observation_hash {
            Ok(false)
        } else {
            Err(rusqlite::Error::InvalidQuery)
        };
    }
    tx.execute(
            "INSERT INTO corporate_action_observations VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15)",
            params![value.id,value.catalog,value.instrument,value.listing,value.listing_revision,kind,state,value.effective_ms,value.recorded_ms,value.source,value.semantic_version,value.raw,raw_hash,bytes,observation_hash],
        )?;
    Ok(true)
}

fn decode(row: &rusqlite::Row<'_>) -> Result<CorporateActionObservation, rusqlite::Error> {
    let id: String = row.get(0)?;
    let catalog: String = row.get(1)?;
    let instrument: String = row.get(2)?;
    let listing: String = row.get(3)?;
    let revision: u32 = row.get(4)?;
    let kind: String = row.get(5)?;
    let state: String = row.get(6)?;
    let effective: i64 = row.get(7)?;
    let recorded: i64 = row.get(8)?;
    let source: String = row.get(9)?;
    let semantic: String = row.get(10)?;
    let raw: Vec<u8> = row.get(11)?;
    let raw_hash: String = row.get(12)?;
    let bytes: Vec<u8> = row.get(13)?;
    let observation_hash: String = row.get(14)?;
    if hash(&raw) != raw_hash || hash(&bytes) != observation_hash {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let value: CorporateActionObservation =
        serde_json::from_slice(&bytes).map_err(|_| rusqlite::Error::InvalidQuery)?;
    if value.validate().is_err()
        || value.id != id
        || value.catalog != catalog
        || value.instrument != instrument
        || value.listing != listing
        || value.listing_revision != revision
        || enum_text(value.kind).map_err(|_| rusqlite::Error::InvalidQuery)? != kind
        || enum_text(value.state).map_err(|_| rusqlite::Error::InvalidQuery)? != state
        || value.effective_ms != effective
        || value.recorded_ms != recorded
        || value.source != source
        || value.semantic_version != semantic
        || value.raw != raw
        || parse_enum::<CorporateActionKind>(kind).is_err()
        || parse_enum::<CorporateActionState>(state).is_err()
    {
        return Err(rusqlite::Error::InvalidQuery);
    }
    Ok(value)
}

const SELECT: &str = "SELECT id,catalog,instrument,listing,listing_revision,kind,state,effective_ms,recorded_ms,source,semantic_version,raw,raw_sha256,observation_json,observation_sha256 FROM corporate_action_observations";

pub fn list(
    db: &EncryptedDatabase,
    catalog: &str,
    listing: &str,
    revision: u32,
) -> Result<Vec<CorporateActionObservation>, CorporateActionStoreError> {
    Ok(db.read(|connection| {
        connection
            .prepare(&format!("{SELECT} WHERE catalog=?1 AND listing=?2 AND listing_revision=?3 ORDER BY effective_ms,recorded_ms,id"))?
            .query_map(params![catalog, listing, revision], decode)?
            .collect::<Result<Vec<_>, _>>()
    })?)
}

pub(crate) fn validated_instrument(
    cn: &rusqlite::Connection,
    catalog: &str,
    instrument: &str,
) -> Result<Vec<CorporateActionObservation>, rusqlite::Error> {
    cn.prepare(&format!(
        "{SELECT} WHERE catalog=?1 AND instrument=?2 ORDER BY effective_ms,recorded_ms,id"
    ))?
    .query_map(params![catalog, instrument], decode)?
    .collect()
}

pub struct CorporateActionQuery<'a> {
    pub catalog: &'a str,
    pub instrument: &'a str,
    pub listing: &'a str,
    pub listing_revision: u32,
    pub kind: CorporateActionKind,
    pub effective_ms: i64,
    pub as_of_ms: i64,
}

pub fn resolve(
    db: &EncryptedDatabase,
    query: CorporateActionQuery<'_>,
) -> Result<CorporateActionResolution, CorporateActionStoreError> {
    let kind = enum_text(query.kind)?;
    let facts = db.read(|connection| {
        connection
            .prepare(&format!("{SELECT} WHERE catalog=?1 AND instrument=?2 AND listing=?3 AND listing_revision=?4 AND kind=?5 AND effective_ms=?6 AND recorded_ms<=?7 ORDER BY recorded_ms,id"))?
            .query_map(params![query.catalog,query.instrument,query.listing,query.listing_revision,kind,query.effective_ms,query.as_of_ms], decode)?
            .collect::<Result<Vec<_>, _>>()
    })?;
    Ok(corporate_actions::resolve(&facts)?)
}

pub(crate) fn audit_facts(
    connection: &rusqlite::Connection,
) -> Result<(u64, Vec<u8>), CorporateActionStoreError> {
    let facts = connection
        .prepare(&format!("{SELECT} ORDER BY catalog,instrument,listing,listing_revision,kind,effective_ms,recorded_ms,id"))?
        .query_map([], decode)?
        .collect::<Result<Vec<_>, _>>()?;
    let mut out = b"nanfeng/corporate-action-audit/v1".to_vec();
    out.extend(serde_json::to_vec(&facts)?);
    Ok((facts.len() as u64, out))
}

pub(crate) fn validated_each(
    cn: &rusqlite::Connection,
    mut visit: impl FnMut(CorporateActionObservation) -> rusqlite::Result<()>,
) -> rusqlite::Result<usize> {
    let mut statement = cn.prepare(&format!("{SELECT} ORDER BY id"))?;
    let mut rows = statement.query([])?;
    let mut count = 0;
    while let Some(row) = rows.next()? {
        visit(decode(row)?)?;
        count += 1;
    }
    Ok(count)
}
