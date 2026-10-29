use crate::{
    fund_platform_profiles,
    vault::{EncryptedDatabase, VaultError},
};
use nanfeng_core::fund_orders::{FundOrder, FundOrderConfirmation, FundOrderError};
use rusqlite::{Connection, OptionalExtension, params};
use sha2::{Digest, Sha256};

pub const TERMINATION_SCHEMA: &str = include_str!("fund_order_terminations.sql");
pub const SCHEMA: &str = include_str!("fund_orders.sql");

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
    #[error(transparent)]
    Vault(#[from] VaultError),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Domain(#[from] FundOrderError),
    #[error("基金订单不存在、被篡改或与原始事实冲突")]
    Invalid,
}

fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

type StoredOrderRow = (
    String,
    String,
    String,
    String,
    String,
    Option<String>,
    Vec<u8>,
    String,
);

fn decode_order(row: StoredOrderRow) -> Result<FundOrder, StoreError> {
    let (id, owner, account, source, source_dedup, reverses, bytes, digest) = row;
    if hash(&bytes) != digest {
        return Err(StoreError::Invalid);
    }
    let order: FundOrder = serde_json::from_slice(&bytes)?;
    order.validate()?;
    if serde_json::to_vec(&order)? != bytes
        || (
            order.id.clone(),
            order.owner.clone(),
            order.account.clone(),
            order.source.clone(),
            order.source_dedup.clone(),
            order.reverses.clone(),
        ) != (id, owner, account, source, source_dedup, reverses)
    {
        return Err(StoreError::Invalid);
    }
    Ok(order)
}

pub(crate) fn load_order_connection(cn: &Connection, id: &str) -> Result<FundOrder, StoreError> {
    let row = cn
        .query_row(
            "SELECT id,owner,account,source,source_dedup,reverses,order_json,order_sha256
             FROM fund_orders WHERE id=?1",
            [id],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                    row.get(5)?,
                    row.get(6)?,
                    row.get(7)?,
                ))
            },
        )
        .optional()?
        .ok_or(StoreError::Invalid)?;
    decode_order(row)
}

pub fn load_order(db: &EncryptedDatabase, id: &str) -> Result<FundOrder, StoreError> {
    Ok(db.read(|cn| load_order_connection(cn, id).map_err(|_| rusqlite::Error::InvalidQuery))?)
}

pub fn save_order(db: &mut EncryptedDatabase, order: &FundOrder) -> Result<(), StoreError> {
    db.write_domain(|tx| save_order_tx(tx, order))
}
pub(crate) fn save_order_tx(
    tx: &rusqlite::Transaction<'_>,
    order: &FundOrder,
) -> Result<(), StoreError> {
    order.validate()?;
    let installed:bool=tx.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='fund_platform_profiles')",[],|r|r.get(0))?;
    if installed {
        let p = fund_platform_profiles::read_connection(
            tx,
            order.profile_id.as_deref().ok_or(StoreError::Invalid)?,
        )
        .map_err(|_| StoreError::Invalid)?;
        if !p.authorizes(order.profile_capability.ok_or(StoreError::Invalid)?) {
            return Err(StoreError::Invalid);
        }
    }
    if let Some(target) = &order.reverses {
        let original = load_order_connection(tx, target)?;
        if (
            &original.owner,
            &original.account,
            &original.catalog,
            &original.fund,
        ) != (&order.owner, &order.account, &order.catalog, &order.fund)
        {
            return Err(StoreError::Invalid);
        }
        if order.kind == nanfeng_core::fund_orders::FundOrderKind::OpeningPosition
            && (!nanfeng_core::fund_orders::same_opening_correction_target(order, &original)
                || !tx.query_row(
                    "SELECT EXISTS(SELECT 1 FROM fund_order_confirmations WHERE order_id=?1)",
                    [target],
                    |row| row.get::<_, bool>(0),
                )?)
        {
            return Err(StoreError::Invalid);
        }
    }
    let b = serde_json::to_vec(order)?;
    tx.execute("INSERT INTO fund_orders(id,owner,account,source,source_dedup,reverses,order_json,order_sha256) VALUES(?1,?2,?3,?4,?5,?6,?7,?8)",params![order.id,order.owner,order.account,order.source,order.source_dedup,order.reverses,b,hash(&b)])?;
    Ok(())
}
pub fn confirm(
    db: &mut EncryptedDatabase,
    confirmation: &FundOrderConfirmation,
) -> Result<(), StoreError> {
    db.write_domain(|tx| confirm_tx(tx, confirmation))
}
pub(crate) fn confirm_tx(
    tx: &rusqlite::Transaction<'_>,
    c: &FundOrderConfirmation,
) -> Result<(), StoreError> {
    let order = load_order_connection(tx, &c.order_id)?;
    c.validate_for(&order)?;
    if terminations_connection(tx, i64::MAX)?
        .iter()
        .any(|t| t.order_id == c.order_id)
    {
        return Err(StoreError::Invalid);
    }
    let b = serde_json::to_vec(c)?;
    let h = hash(&b);
    let previous:Option<(Vec<u8>,String)>=tx.query_row("SELECT confirmation_json,confirmation_sha256 FROM fund_order_confirmations WHERE id=?1",[&c.id],|r|Ok((r.get(0)?,r.get(1)?))).optional()?;
    if let Some((old, oh)) = previous {
        return if old == b && oh == h {
            Ok(())
        } else {
            Err(StoreError::Invalid)
        };
    }
    if order.kind == nanfeng_core::fund_orders::FundOrderKind::OpeningPosition {
        if let Some(target) = &order.reverses {
            let fork: bool = tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM fund_orders o JOIN fund_order_confirmations c ON c.order_id=o.id WHERE o.reverses=?1 AND o.id<>?2)",
                params![target, order.id],
                |row| row.get(0),
            )?;
            if fork { return Err(StoreError::Invalid); }
        }
    }
    tx.execute(
        "INSERT INTO fund_order_confirmations VALUES(?1,?2,?3,?4)",
        params![c.id, c.order_id, b, h],
    )?;
    Ok(())
}

pub fn list(
    db: &EncryptedDatabase,
) -> Result<(Vec<FundOrder>, Vec<FundOrderConfirmation>), StoreError> {
    Ok(db.read(|cn| list_connection(cn).map_err(|_| rusqlite::Error::InvalidQuery))?)
}
pub(crate) fn load_confirmation_connection(
    cn: &Connection,
    id: &str,
) -> Result<FundOrderConfirmation, StoreError> {
    let row = cn
        .query_row(
            "SELECT confirmation_json,confirmation_sha256 FROM fund_order_confirmations WHERE id=?1",
            [id],
            |row| Ok((row.get::<_, Vec<u8>>(0)?, row.get::<_, String>(1)?)),
        )
        .optional()?
        .ok_or(StoreError::Invalid)?;
    let (bytes, digest) = row;
    if hash(&bytes) != digest {
        return Err(StoreError::Invalid);
    }
    let confirmation: FundOrderConfirmation = serde_json::from_slice(&bytes)?;
    let order = load_order_connection(cn, &confirmation.order_id)?;
    confirmation.validate_for(&order)?;
    if serde_json::to_vec(&confirmation)? != bytes || confirmation.id != id {
        return Err(StoreError::Invalid);
    }
    Ok(confirmation)
}

pub(crate) fn list_connection(
    cn: &Connection,
) -> Result<(Vec<FundOrder>, Vec<FundOrderConfirmation>), StoreError> {
    let ids = cn
        .prepare("SELECT id FROM fund_orders ORDER BY id")?
        .query_map([], |row| row.get::<_, String>(0))?
        .collect::<Result<Vec<_>, _>>()?;
    let orders = ids
        .iter()
        .map(|id| load_order_connection(cn, id))
        .collect::<Result<Vec<_>, _>>()?;
    let confirmation_ids = cn
        .prepare("SELECT id FROM fund_order_confirmations ORDER BY id")?
        .query_map([], |row| row.get::<_, String>(0))?
        .collect::<Result<Vec<_>, _>>()?;
    let confirmations = confirmation_ids
        .iter()
        .map(|id| load_confirmation_connection(cn, id))
        .collect::<Result<Vec<_>, _>>()?;
    nanfeng_core::fund_orders::lifecycle(
        &orders,
        &confirmations,
        &terminations_connection(cn, i64::MAX)?,
        nanfeng_core::fund_orders::MAX_TIME_MS,
        nanfeng_core::fund_orders::MAX_TIME_MS,
    )?;
    Ok((orders, confirmations))
}
pub fn load_confirmation(
    db: &EncryptedDatabase,
    id: &str,
) -> Result<FundOrderConfirmation, StoreError> {
    let row = db.read(|cn| {
        cn.query_row(
            "SELECT confirmation_json,confirmation_sha256 FROM fund_order_confirmations WHERE id=?1",
            [id],
            |row| Ok((row.get::<_, Vec<u8>>(0)?, row.get::<_, String>(1)?)),
        )
        .optional()
    })?;
    let (bytes, digest) = row.ok_or(StoreError::Invalid)?;
    if hash(&bytes) != digest {
        return Err(StoreError::Invalid);
    }
    let confirmation: FundOrderConfirmation = serde_json::from_slice(&bytes)?;
    let order = load_order(db, &confirmation.order_id)?;
    confirmation.validate_for(&order)?;
    if serde_json::to_vec(&confirmation)? != bytes || confirmation.id != id {
        return Err(StoreError::Invalid);
    }
    Ok(confirmation)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct AuditFacts {
    pub orders: u64,
    pub confirmations: u64,
    pub canonical: Vec<u8>,
}

pub(crate) fn audit_facts(cn: &Connection) -> Result<AuditFacts, StoreError> {
    let mut order_query = cn.prepare(
        "SELECT id,owner,account,source,source_dedup,reverses,order_json,order_sha256
         FROM fund_orders ORDER BY id",
    )?;
    let orders = order_query
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, Option<String>>(5)?,
                row.get::<_, Vec<u8>>(6)?,
                row.get::<_, String>(7)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    for row in &orders {
        decode_order(row.clone())?;
    }
    let confirmations = cn
        .prepare(
            "SELECT id,order_id,confirmation_json,confirmation_sha256
             FROM fund_order_confirmations ORDER BY id",
        )?
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, Vec<u8>>(2)?,
                row.get::<_, String>(3)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    for (id, order_id, bytes, digest) in &confirmations {
        if hash(bytes) != *digest {
            return Err(StoreError::Invalid);
        }
        let confirmation: FundOrderConfirmation = serde_json::from_slice(bytes)?;
        let order = load_order_connection(cn, order_id)?;
        confirmation.validate_for(&order)?;
        if confirmation.id != *id
            || confirmation.order_id != *order_id
            || serde_json::to_vec(&confirmation)? != *bytes
        {
            return Err(StoreError::Invalid);
        }
    }
    let order_count = orders.len() as u64;
    let confirmation_count = confirmations.len() as u64;
    let mut output = b"nanfeng/fund-order-audit/v1".to_vec();
    output.extend(serde_json::to_vec(&(orders, confirmations))?);
    let _ = list_connection(cn)?;
    let terminations = terminations_connection(cn, i64::MAX)?;
    if !terminations.is_empty() {
        output.extend(b"nanfeng/fund-termination-audit/v1");
        output.extend(serde_json::to_vec(&terminations)?);
    }
    Ok(AuditFacts {
        orders: order_count,
        confirmations: confirmation_count,
        canonical: output,
    })
}

pub(crate) fn termination_end(cn: &Connection) -> Result<i64, StoreError> {
    let exists: bool = cn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='fund_order_terminations')",
        [],
        |r| r.get(0),
    )?;
    if !exists {
        return Ok(0);
    }
    Ok(cn.query_row(
        "SELECT coalesce(max(rowid),0) FROM fund_order_terminations",
        [],
        |r| r.get(0),
    )?)
}
pub(crate) fn terminations_connection(
    cn: &Connection,
    end: i64,
) -> Result<Vec<nanfeng_core::fund_orders::FundOrderTermination>, StoreError> {
    if termination_end(cn)? == 0 {
        return Ok(vec![]);
    }
    let rows:Vec<(String,String,String,String,String,Vec<u8>,String)>=cn.prepare("SELECT id,order_id,owner,source,source_ref,body,sha256 FROM fund_order_terminations WHERE rowid<=?1 ORDER BY rowid")?.query_map([end],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?,r.get(6)?)))?.collect::<Result<_,_>>()?;
    rows.into_iter()
        .map(|(id, order, owner, source, reference, b, h)| {
            let t: nanfeng_core::fund_orders::FundOrderTermination = serde_json::from_slice(&b)?;
            if (
                t.id.clone(),
                t.order_id.clone(),
                t.owner.clone(),
                t.source.clone(),
                t.source_ref.clone(),
            ) != (id, order, owner, source, reference)
                || hash(&b) != h
                || serde_json::to_vec(&t)? != b
            {
                return Err(StoreError::Invalid);
            };
            t.validate_for(&load_order_connection(cn, &t.order_id)?)?;
            Ok(t)
        })
        .collect()
}
pub fn terminations(
    db: &EncryptedDatabase,
) -> Result<Vec<nanfeng_core::fund_orders::FundOrderTermination>, StoreError> {
    db.read(|cn| Ok(terminations_connection(cn, i64::MAX)))?
}
pub fn terminate(
    db: &mut EncryptedDatabase,
    t: &nanfeng_core::fund_orders::FundOrderTermination,
) -> Result<(), StoreError> {
    db.write_domain(|tx| terminate_tx(tx, t))
}
pub(crate) fn terminate_tx(
    tx: &rusqlite::Transaction<'_>,
    t: &nanfeng_core::fund_orders::FundOrderTermination,
) -> Result<(), StoreError> {
    let o = load_order_connection(tx, &t.order_id)?;
    t.validate_for(&o)?;
    let mut terms = terminations_connection(tx, i64::MAX)?;
    if let Some(old) = terms.iter().find(|old| old.id == t.id) {
        return if old == t {
            Ok(())
        } else {
            Err(StoreError::Invalid)
        };
    }
    let (orders, confirmations) = list_connection(tx)?;
    terms.push(t.clone());
    nanfeng_core::fund_orders::lifecycle(
        &orders,
        &confirmations,
        &terms,
        nanfeng_core::fund_orders::MAX_TIME_MS,
        nanfeng_core::fund_orders::MAX_TIME_MS,
    )?;
    let bytes = serde_json::to_vec(t)?;
    tx.execute(
        "INSERT INTO fund_order_terminations VALUES(?1,?2,?3,?4,?5,?6,?7)",
        params![
            t.id,
            t.order_id,
            t.owner,
            t.source,
            t.source_ref,
            bytes,
            hash(&bytes)
        ],
    )?;
    Ok(())
}
