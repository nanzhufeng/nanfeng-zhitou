//! Immutable local identity evidence and versioned listing publication.
use crate::{events::JournalError, vault::EncryptedDatabase};
use nanfeng_core::{market_sessions::iana_market_date_at, securities::*};
use rusqlite::{Connection, OptionalExtension, Row, params};
use serde::{Serialize, de::DeserializeOwned};
use sha2::{Digest, Sha256};
pub const SCHEMA: &str = include_str!("securities.sql");

fn token(value: &impl Serialize) -> Result<String, JournalError> {
    serde_json::to_value(value)?
        .as_str()
        .map(str::to_owned)
        .ok_or(JournalError::Corrupt)
}
fn enum_at<T: DeserializeOwned>(r: &Row<'_>, index: usize) -> rusqlite::Result<T> {
    serde_json::from_value(serde_json::Value::String(r.get(index)?))
        .map_err(|_| rusqlite::Error::InvalidQuery)
}
fn catalog(cn: &Connection, id: &str) -> Result<Option<LocalCatalog>, JournalError> {
    Ok(cn
        .query_row(
            "SELECT id,label,authority FROM security_catalogs WHERE id=?1",
            [id],
            |r| {
                if r.get::<_, String>(2)? != "local_evidence" {
                    return Err(rusqlite::Error::InvalidQuery);
                }
                Ok(LocalCatalog {
                    id: r.get(0)?,
                    label: r.get(1)?,
                })
            },
        )
        .optional()?)
}
pub fn create_catalog(
    db: &mut EncryptedDatabase,
    value: LocalCatalog,
) -> Result<bool, JournalError> {
    db.write_domain(|tx| create_catalog_tx(tx, value))
}
pub(crate) fn create_catalog_tx(
    tx: &Connection,
    value: LocalCatalog,
) -> Result<bool, JournalError> {
    IdentityBook::new(value.clone())?;
    if let Some(old) = catalog(tx, &value.id)? {
        return if old == value {
            Ok(false)
        } else {
            Err(IdentityError::Conflict.into())
        };
    }
    tx.execute(
        "INSERT INTO security_catalogs VALUES (?1,?2,'local_evidence')",
        params![value.id, value.label],
    )?;
    Ok(true)
}
pub fn save_evidence(
    db: &mut EncryptedDatabase,
    e: IdentityEvidence,
) -> Result<bool, JournalError> {
    db.write_domain(|tx| save_evidence_tx(tx, e))
}
pub(crate) fn save_evidence_tx(tx: &Connection, e: IdentityEvidence) -> Result<bool, JournalError> {
    if !load_book(tx, &e.catalog)?.add_evidence(e.clone())? {
        return Ok(false);
    }
    tx.execute(
        "INSERT INTO identity_evidence VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
        params![
            e.catalog,
            e.id,
            e.source,
            e.record_key,
            e.source_version,
            e.raw,
            Sha256::digest(&e.raw).as_slice(),
            e.recorded_ms
        ],
    )?;
    Ok(true)
}

pub fn save_instrument(db: &mut EncryptedDatabase, i: Instrument) -> Result<bool, JournalError> {
    db.write_domain(|tx| save_instrument_tx(tx, i))
}
pub(crate) fn save_instrument_tx(tx: &Connection, i: Instrument) -> Result<bool, JournalError> {
    if !load_book(tx, &i.catalog)?.add_instrument(i.clone())? {
        return Ok(false);
    }
    tx.execute(
        "INSERT INTO instruments VALUES (?1,?2,?3,?4,?5,?6)",
        params![
            i.catalog,
            i.id,
            token(&i.kind)?,
            i.name,
            i.evidence,
            i.recorded_ms
        ],
    )?;
    Ok(true)
}

pub fn save_listing(db: &mut EncryptedDatabase, l: ListingVersion) -> Result<bool, JournalError> {
    db.write_domain(|tx| save_listing_tx(tx, l))
}
pub(crate) fn save_listing_tx(tx: &Connection, l: ListingVersion) -> Result<bool, JournalError> {
    // New publications must name a zone the bundled IANA database can resolve.
    // load_book intentionally retains its historical replay semantics instead
    // of retroactively declaring an already archived listing corrupt.
    if iana_market_date_at(l.recorded_ms, &l.timezone).is_err() {
        return Err(IdentityError::Invalid.into());
    }
    if !load_book(tx, &l.catalog)?.put_listing(l.clone())? {
        return Ok(false);
    }
    if l.revision == 1 {
        tx.execute(
            "INSERT INTO listings VALUES (?1,?2,?3,?4,?5,?6)",
            params![
                l.catalog,
                l.id,
                l.instrument,
                l.venue,
                l.currency,
                l.timezone
            ],
        )?;
    }
    tx.execute(
        "INSERT INTO listing_versions VALUES (?1,?2,?3,?4,?5,?6)",
        params![
            l.catalog,
            l.id,
            l.revision,
            l.evidence,
            l.reason,
            l.recorded_ms
        ],
    )?;
    for (index, p) in l.periods.iter().enumerate() {
        tx.execute(
            "INSERT INTO listing_periods VALUES (?1,?2,?3,?4,?5,?6,?7)",
            params![
                l.catalog,
                l.id,
                l.revision,
                index as u32,
                p.symbol,
                p.from_ms,
                p.to_ms
            ],
        )?;
    }
    let digest = Sha256::digest(serde_json::to_vec(&l.periods)?);
    tx.execute("INSERT INTO listing_commits SELECT COALESCE(MAX(seq),0)+1,?1,?2,?3,?4,?5 FROM listing_commits",params![l.catalog,l.id,l.revision,l.periods.len() as u32,digest.as_slice()])?;
    Ok(true)
}

pub fn save_mapping(db: &mut EncryptedDatabase, m: MappingVersion) -> Result<bool, JournalError> {
    db.write_domain(|tx| {
        if !load_book(tx, &m.proposal.catalog)?.put_mapping(m.clone())? {
            return Ok(false);
        }
        let p = &m.proposal;
        tx.execute(
            "INSERT INTO identity_mappings VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13)",
            params![
                p.catalog,
                p.id,
                m.revision,
                p.left,
                p.right,
                token(&p.relation)?,
                p.evidence,
                token(&p.confidence)?,
                token(&m.state)?,
                m.decision.as_ref().map(|d| &d.reviewer),
                m.decision.as_ref().map(|d| &d.reason),
                m.decision.as_ref().map(|d| d.recorded_ms),
                p.recorded_ms
            ],
        )?;
        Ok(true)
    })
}
pub fn read_book(db: &EncryptedDatabase, id: &str) -> Result<IdentityBook, JournalError> {
    db.read(|cn| {
        // A caller-owned summary/recovery snapshot must remain caller-owned.
        let tx = if cn.is_autocommit() { Some(cn.unchecked_transaction()?) } else { None };
        let result = load_book(cn, id);
        if let Some(tx) = tx { tx.commit()?; }
        Ok(result)
    })?
}
pub(crate) fn load_book(cn: &Connection, id: &str) -> Result<IdentityBook, JournalError> {
    if cn.query_row(
        "SELECT EXISTS(SELECT 1 FROM pragma_foreign_key_check)",
        [],
        |r| r.get::<_, bool>(0),
    )? {
        return Err(JournalError::Corrupt);
    }
    let mut book = IdentityBook::new(catalog(cn, id)?.ok_or(IdentityError::Reference)?)?;
    let mut statement=cn.prepare("SELECT id,source,record_key,source_version,raw,raw_sha,recorded_ms FROM identity_evidence WHERE catalog=?1 ORDER BY id")?;
    let mut rows = statement.query([id])?;
    while let Some(r) = rows.next()? {
        let raw: Vec<u8> = r.get(4)?;
        let digest: Vec<u8> = r.get(5)?;
        if digest != Sha256::digest(&raw).as_slice() {
            return Err(JournalError::Corrupt);
        }
        book.add_evidence(IdentityEvidence {
            catalog: id.into(),
            id: r.get(0)?,
            source: r.get(1)?,
            record_key: r.get(2)?,
            source_version: r.get(3)?,
            raw,
            recorded_ms: r.get(6)?,
        })?;
    }
    let mut statement = cn.prepare(
        "SELECT id,kind,name,evidence,recorded_ms FROM instruments WHERE catalog=?1 ORDER BY id",
    )?;
    let mut rows = statement.query([id])?;
    while let Some(r) = rows.next()? {
        book.add_instrument(Instrument {
            catalog: id.into(),
            id: r.get(0)?,
            kind: enum_at(r, 1)?,
            name: r.get(2)?,
            evidence: r.get(3)?,
            recorded_ms: r.get(4)?,
        })?;
    }
    // A header/version without its final seal is never a usable identity.
    let incomplete:bool=cn.query_row("SELECT EXISTS(SELECT 1 FROM listings l WHERE l.catalog=?1 AND NOT EXISTS(SELECT 1 FROM listing_commits c WHERE c.catalog=l.catalog AND c.listing=l.id)) OR EXISTS(SELECT 1 FROM listing_versions v WHERE v.catalog=?1 AND NOT EXISTS(SELECT 1 FROM listing_commits c WHERE c.catalog=v.catalog AND c.listing=v.listing AND c.revision=v.revision))",[id],|r|r.get(0))?;
    if incomplete {
        return Err(JournalError::Corrupt);
    }
    let mut statement=cn.prepare("SELECT l.id,l.instrument,l.venue,l.currency,l.timezone,v.revision,v.evidence,v.reason,v.recorded_ms,c.period_count,c.periods_sha FROM listing_commits c JOIN listings l ON l.catalog=c.catalog AND l.id=c.listing JOIN listing_versions v ON v.catalog=c.catalog AND v.listing=c.listing AND v.revision=c.revision WHERE c.catalog=?1 ORDER BY c.seq")?;
    let mut rows = statement.query([id])?;
    while let Some(r) = rows.next()? {
        let listing: String = r.get(0)?;
        let revision: u32 = r.get(5)?;
        let periods=cn.prepare("SELECT ordinal,symbol,from_ms,to_ms FROM listing_periods WHERE catalog=?1 AND listing=?2 AND revision=?3 ORDER BY ordinal")?.query_map(params![id,listing,revision],|p|Ok((p.get::<_,u32>(0)?,SymbolPeriod{symbol:p.get(1)?,from_ms:p.get(2)?,to_ms:p.get(3)?})))?.collect::<Result<Vec<_>,_>>()?;
        if periods.len() != r.get::<_, u32>(9)? as usize
            || periods
                .iter()
                .enumerate()
                .any(|(i, (n, _))| i != *n as usize)
        {
            return Err(JournalError::Corrupt);
        }
        let periods: Vec<_> = periods.into_iter().map(|(_, p)| p).collect();
        if r.get::<_, Vec<u8>>(10)? != Sha256::digest(serde_json::to_vec(&periods)?).as_slice() {
            return Err(JournalError::Corrupt);
        }
        book.put_listing(ListingVersion {
            catalog: id.into(),
            id: listing,
            instrument: r.get(1)?,
            venue: r.get(2)?,
            currency: r.get(3)?,
            timezone: r.get(4)?,
            revision,
            periods,
            evidence: r.get(6)?,
            reason: r.get(7)?,
            recorded_ms: r.get(8)?,
        })?;
    }
    let mut statement=cn.prepare("SELECT id,revision,left_id,right_id,relation,evidence,confidence,state,reviewer,reason,reviewed_ms,created_ms FROM identity_mappings WHERE catalog=?1 ORDER BY id,revision")?;
    let mut rows = statement.query([id])?;
    while let Some(r) = rows.next()? {
        let reviewer: Option<String> = r.get(8)?;
        let reason: Option<String> = r.get(9)?;
        let recorded_ms: Option<i64> = r.get(10)?;
        let decision = match (reviewer, reason, recorded_ms) {
            (None, None, None) => None,
            (Some(reviewer), Some(reason), Some(recorded_ms)) => Some(ManualDecision {
                reviewer,
                reason,
                recorded_ms,
            }),
            _ => return Err(JournalError::Corrupt),
        };
        book.put_mapping(MappingVersion {
            proposal: MappingProposal {
                catalog: id.into(),
                id: r.get(0)?,
                left: r.get(2)?,
                right: r.get(3)?,
                relation: enum_at(r, 4)?,
                evidence: r.get(5)?,
                confidence: enum_at(r, 6)?,
                recorded_ms: r.get(11)?,
            },
            revision: r.get(1)?,
            state: enum_at(r, 7)?,
            decision,
        })?;
    }
    Ok(book)
}
pub(crate) fn audit_identities(cn: &Connection) -> Result<Vec<IdentitySnapshot>, JournalError> {
    let ids = cn
        .prepare("SELECT id FROM security_catalogs ORDER BY id")?
        .query_map([], |r| r.get::<_, String>(0))?
        .collect::<Result<Vec<_>, _>>()?;
    ids.iter()
        .map(|id| load_book(cn, id).map(|b| b.snapshot()))
        .collect()
}
