use crate::vault::{EncryptedDatabase, VaultError};
use nanfeng_core::fund_nav::{FundNavObservation, FundNavResolution, resolve};
use rusqlite::{OptionalExtension, params};
use sha2::{Digest, Sha256};
pub const SCHEMA: &str = include_str!("fund_nav.sql");
pub const RESOLUTION_SCHEMA: &str = include_str!("fund_nav_resolution.sql");

impl<K: crate::credentials::KeyRepository> crate::ledger_workflow::Ledger<K> {
    /// Explicit source intake into this identity's encrypted database. This never
    /// changes shares, costs, cash, or frozen summary projections.
    pub fn record_fund_nav_observation(&mut self, account: &str, observation: &FundNavObservation) -> Result<(), String> {
        self.financial_writable()?;
        self.broker_month_read_identity()?;
        let inventory = self.fund_portfolio_inventory()?;
        if !inventory.groups.iter().any(|g| g.group.account == account && g.group.catalog == observation.catalog && g.group.fund == observation.fund) {
            return Err("官方净值与基金账户身份不一致".into());
        }
        save(self.vault.database(), observation).map_err(|_| "官方基金净值保存失败".into())
    }
}
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
    #[error(transparent)]
    Vault(#[from] VaultError),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error("基金净值观察无效或冲突")]
    Invalid,
}
fn h(v: &[u8]) -> String {
    format!("{:x}", Sha256::digest(v))
}
pub fn save(db: &mut EncryptedDatabase, v: &FundNavObservation) -> Result<(), StoreError> {
    db.write_domain(|tx| save_tx(tx, v))
}
pub(crate) fn save_tx(
    tx: &rusqlite::Transaction<'_>,
    v: &FundNavObservation,
) -> Result<(), StoreError> {
    if !v.validate() {
        return Err(StoreError::Invalid);
    }
    let b = serde_json::to_vec(v)?;
    let d = h(&b);
    (|| -> Result<(), rusqlite::Error> {
        let old: Option<(Vec<u8>, String)> = tx
            .query_row(
                "SELECT observation_json,observation_sha256 FROM fund_nav_observations WHERE id=?1",
                [&v.id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        if let Some((o, oh)) = old {
            return if o == b && oh == d {
                Ok(())
            } else {
                Err(rusqlite::Error::InvalidQuery)
            };
        }
        tx.execute(
            "INSERT INTO fund_nav_observations VALUES(?1,?2,?3,?4,?5,?6,?7)",
            params![v.id, v.catalog, v.fund, v.currency, v.collected_ms, b, d],
        )?;
        Ok(())
    })()?;
    Ok(())
}
pub fn list(
    db: &EncryptedDatabase,
    catalog: &str,
    fund: &str,
    currency: &str,
) -> Result<Vec<FundNavObservation>, StoreError> {
    Ok(db.read(|cn| {
        list_connection(cn, catalog, fund, currency).map_err(|_| rusqlite::Error::InvalidQuery)
    })?)
}

pub(crate) fn decode(r: &rusqlite::Row<'_>) -> Result<FundNavObservation, rusqlite::Error> {
    let bytes: Vec<u8> = r.get(5)?;
    let hash: String = r.get(6)?;
    let v: FundNavObservation =
        serde_json::from_slice(&bytes).map_err(|_| rusqlite::Error::InvalidQuery)?;
    if !v.validate()
        || h(&bytes) != hash
        || serde_json::to_vec(&v).map_err(|_| rusqlite::Error::InvalidQuery)? != bytes
        || v.id != r.get::<_, String>(0)?
        || v.catalog != r.get::<_, String>(1)?
        || v.fund != r.get::<_, String>(2)?
        || v.currency != r.get::<_, String>(3)?
        || v.collected_ms != r.get::<_, i64>(4)?
    {
        return Err(rusqlite::Error::InvalidQuery);
    }
    Ok(v)
}
pub(crate) fn list_connection(
    cn: &rusqlite::Connection,
    catalog: &str,
    fund: &str,
    currency: &str,
) -> Result<Vec<FundNavObservation>, StoreError> {
    Ok(cn.prepare("SELECT id,catalog,fund,currency,collected_ms,observation_json,observation_sha256 FROM fund_nav_observations WHERE catalog=?1 AND fund=?2 AND currency=?3 ORDER BY collected_ms,id")?.query_map(params![catalog,fund,currency],decode)?.collect::<Result<Vec<_>,_>>()?)
}

fn source(
    db: &EncryptedDatabase,
    catalog: &str,
    fund: &str,
    currency: &str,
    as_of_ms: i64,
) -> Result<FundNavResolution, StoreError> {
    Ok(resolve(
        &list(db, catalog, fund, currency)?,
        catalog,
        fund,
        currency,
        as_of_ms,
    ))
}

pub fn refresh_resolution(
    db: &mut EncryptedDatabase,
    catalog: &str,
    fund: &str,
    currency: &str,
    as_of_ms: i64,
) -> Result<FundNavResolution, StoreError> {
    let value = source(db, catalog, fund, currency, as_of_ms)?;
    let bytes = serde_json::to_vec(&value)?;
    let digest = h(&bytes);
    db.write(|tx| {
        tx.execute(
            "INSERT INTO fund_nav_resolution_cache(catalog,fund,currency,as_of_ms,resolution_json,resolution_sha256)
             VALUES(?1,?2,?3,?4,?5,?6)
             ON CONFLICT(catalog,fund,currency,as_of_ms) DO UPDATE
             SET resolution_json=excluded.resolution_json,resolution_sha256=excluded.resolution_sha256",
            params![catalog, fund, currency, as_of_ms, bytes, digest],
        )?;
        Ok(())
    })?;
    Ok(value)
}

pub fn load_resolution(
    db: &EncryptedDatabase,
    catalog: &str,
    fund: &str,
    currency: &str,
    as_of_ms: i64,
) -> Result<FundNavResolution, StoreError> {
    let row = db.read(|cn| {
        cn.query_row(
            "SELECT resolution_json,resolution_sha256 FROM fund_nav_resolution_cache
             WHERE catalog=?1 AND fund=?2 AND currency=?3 AND as_of_ms=?4",
            params![catalog, fund, currency, as_of_ms],
            |r| Ok((r.get::<_, Vec<u8>>(0)?, r.get::<_, String>(1)?)),
        )
        .optional()
    })?;
    let (bytes, digest) = row.ok_or(StoreError::Invalid)?;
    if h(&bytes) != digest {
        return Err(StoreError::Invalid);
    }
    let value: FundNavResolution = serde_json::from_slice(&bytes)?;
    if value != source(db, catalog, fund, currency, as_of_ms)?
        || serde_json::to_vec(&value)? != bytes
    {
        return Err(StoreError::Invalid);
    }
    Ok(value)
}

pub(crate) fn audit_facts(cn: &rusqlite::Connection) -> Result<(u64, Vec<u8>), StoreError> {
    let values=cn.prepare("SELECT id,catalog,fund,currency,collected_ms,observation_json,observation_sha256 FROM fund_nav_observations ORDER BY collected_ms,id")?.query_map([],decode)?.collect::<Result<Vec<_>,_>>()?;
    let rows = values
        .iter()
        .map(|v| {
            let b = serde_json::to_vec(v)?;
            let d = h(&b);
            Ok((v.id.clone(), b, d))
        })
        .collect::<Result<Vec<_>, serde_json::Error>>()?;
    let mut out = b"nanfeng/fund-nav-audit/v1".to_vec();
    out.extend(serde_json::to_vec(&rows)?);
    Ok((rows.len() as u64, out))
}

pub(crate) fn audit_resolution_caches(
    cn: &rusqlite::Connection,
) -> Result<(u64, Vec<u8>), StoreError> {
    let rows = cn
        .prepare("SELECT catalog,fund,currency,as_of_ms,resolution_json,resolution_sha256 FROM fund_nav_resolution_cache ORDER BY catalog,fund,currency,as_of_ms")?
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?,
                r.get::<_, i64>(3)?, r.get::<_, Vec<u8>>(4)?, r.get::<_, String>(5)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    for (catalog, fund, currency, as_of_ms, bytes, digest) in &rows {
        if h(bytes) != *digest {
            return Err(StoreError::Invalid);
        }
        let value: FundNavResolution = serde_json::from_slice(bytes)?;
        let actual = resolve(
            &list_connection(cn, catalog, fund, currency)?,
            catalog,
            fund,
            currency,
            *as_of_ms,
        );
        if value != actual || serde_json::to_vec(&value)? != *bytes {
            return Err(StoreError::Invalid);
        }
    }
    let mut out = b"nanfeng/fund-nav-resolution-cache-audit/v1".to_vec();
    out.extend(serde_json::to_vec(&rows)?);
    Ok((rows.len() as u64, out))
}
