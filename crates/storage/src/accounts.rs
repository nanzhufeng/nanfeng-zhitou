//! Lifecycle owner for account/currency records and their immutable history.
use crate::{events::JournalError, vault::EncryptedDatabase};
use nanfeng_core::{
    accounts::{Account, AccountError, AccountState, Currency},
    events::AccountContext,
};
use rusqlite::{Connection, OptionalExtension, Row, params};
use std::collections::BTreeMap;
pub const SCHEMA: &str = include_str!("accounts.sql");
fn currency_row(r: &Row<'_>) -> rusqlite::Result<Currency> {
    Ok(Currency {
        owner: r.get(0)?,
        code: r.get(1)?,
        minor_unit: r.get(2)?,
        enabled: r.get(3)?,
        revision: r.get(4)?,
        changed_ms: r.get(5)?,
    })
}
fn account_row(r: &Row<'_>) -> rusqlite::Result<Account> {
    let state: String = r.get(3)?;
    Ok(Account {
        owner: r.get(0)?,
        id: r.get(1)?,
        currency: r.get(2)?,
        state: match state.as_str() {
            "draft" => AccountState::Draft,
            "active" => AccountState::Active,
            "closed" => AccountState::Closed,
            _ => return Err(rusqlite::Error::InvalidQuery),
        },
        revision: r.get(4)?,
        currency_revision: r.get(5)?,
        changed_ms: r.get(6)?,
    })
}
pub(crate) fn currency(cn: &Connection, owner: &str, code: &str) -> Result<Currency, JournalError> {
    let c=cn.query_row("SELECT owner,code,minor_unit,enabled,revision,changed_ms FROM currency_registry WHERE owner=?1 AND code=?2",params![owner,code],currency_row).optional()?.ok_or(JournalError::AccountMismatch)?;
    c.validate()?;
    Ok(c)
}
pub(crate) fn account(cn: &Connection, owner: &str, id: &str) -> Result<Account, JournalError> {
    let a=cn.query_row("SELECT owner,account,currency,state,revision,currency_revision,changed_ms FROM cash_accounts WHERE owner=?1 AND account=?2",params![owner,id],account_row).optional()?.ok_or(JournalError::AccountMismatch)?;
    a.validate()?;
    Ok(a)
}
pub fn read_currency(
    db: &EncryptedDatabase,
    owner: &str,
    code: &str,
) -> Result<Currency, JournalError> {
    db.read(|cn| Ok(currency(cn, owner, code)))?
}
pub fn read_account(
    db: &EncryptedDatabase,
    owner: &str,
    id: &str,
) -> Result<Account, JournalError> {
    db.read(|cn| Ok(account(cn, owner, id)))?
}
pub fn register_currency(
    db: &mut EncryptedDatabase,
    owner: &str,
    code: &str,
    minor: u8,
    time: i64,
) -> Result<Currency, JournalError> {
    let value = Currency::register(owner.into(), code.into(), minor, time)?;
    db.write_domain(|tx| {
        let existing=tx.query_row("SELECT owner,code,minor_unit,enabled,revision,changed_ms FROM currency_registry WHERE owner=?1 AND code=?2",params![owner,code],currency_row).optional()?;
        if let Some(existing)=existing {existing.validate()?;if existing.minor_unit!=minor{return Err(AccountError::Invalid.into())}return Ok(existing)}
        tx.execute("INSERT INTO currency_registry(owner,code,minor_unit,enabled,revision,changed_ms) VALUES (?1,?2,?3,0,1,?4)",params![owner,code,minor,time])?;Ok(value)
    })
}
pub fn set_currency_enabled(
    db: &mut EncryptedDatabase,
    owner: &str,
    code: &str,
    expected: u32,
    enabled: bool,
    time: i64,
) -> Result<Currency, JournalError> {
    db.write_domain(|tx| {let old=currency(tx,owner,code)?;let new=old.change_enabled(expected,enabled,time)?;
        if old!=new {tx.execute("UPDATE currency_registry SET enabled=?1,revision=?2,changed_ms=?3 WHERE owner=?4 AND code=?5 AND revision=?6",params![new.enabled,new.revision,new.changed_ms,owner,code,old.revision])?;}Ok(new)
    })
}
pub fn open_account(
    db: &mut EncryptedDatabase,
    owner: &str,
    id: &str,
    code: &str,
    time: i64,
) -> Result<Account, JournalError> {
    db.write_domain(|tx| {
        let existing=tx.query_row("SELECT owner,account,currency,state,revision,currency_revision,changed_ms FROM cash_accounts WHERE owner=?1 AND account=?2",params![owner,id],account_row).optional()?;
        if let Some(existing)=existing {existing.validate()?;if existing.currency!=code{return Err(AccountError::ContextMismatch.into())}return Ok(existing)}
        let c=currency(tx,owner,code)?;let a=Account::open(owner.into(),id.into(),&c,time)?;
        tx.execute("INSERT INTO cash_accounts(owner,account,currency,state,revision,currency_revision,changed_ms) VALUES (?1,?2,?3,'draft',1,?4,?5)",params![owner,id,code,c.revision,time])?;Ok(a)
    })
}
pub fn set_account_state(
    db: &mut EncryptedDatabase,
    owner: &str,
    id: &str,
    expected: u32,
    state: AccountState,
    time: i64,
) -> Result<Account, JournalError> {
    db.write_domain(|tx| {let old=account(tx,owner,id)?;let c=currency(tx,owner,&old.currency)?;let new=old.transition(expected,state,&c,time)?;
        if new!=old {tx.execute("UPDATE cash_accounts SET state=?1,revision=?2,currency_revision=?3,changed_ms=?4 WHERE owner=?5 AND account=?6 AND revision=?7",params![new.state.as_str(),new.revision,new.currency_revision,new.changed_ms,owner,id,old.revision])?;}Ok(new)
    })
}
pub(crate) fn context(
    cn: &Connection,
    ctx: &AccountContext,
    write: bool,
) -> Result<(Account, Currency), JournalError> {
    ctx.validate()?;
    let a = account(cn, &ctx.owner, &ctx.account)?;
    let c = currency(cn, &ctx.owner, &ctx.currency)?;
    if a.currency != ctx.currency {
        return Err(JournalError::AccountMismatch);
    }
    if write {
        a.validate_write(&c)?;
    }
    Ok((a, c))
}
pub(crate) fn event_context(
    cn: &Connection,
    ctx: &AccountContext,
    ar: u32,
    cr: u32,
) -> Result<(), JournalError> {
    let a=cn.query_row("SELECT owner,account,currency,state,revision,currency_revision,changed_ms FROM account_history WHERE owner=?1 AND account=?2 AND revision=?3",params![ctx.owner,ctx.account,ar],account_row)?;
    let c=cn.query_row("SELECT owner,code,minor_unit,enabled,revision,changed_ms FROM currency_history WHERE owner=?1 AND code=?2 AND revision=?3",params![ctx.owner,ctx.currency,cr],currency_row)?;
    a.validate_write(&c)?;
    Ok(())
}
#[derive(serde::Serialize)]
pub(crate) struct RegistrySnapshot {
    pub currencies: Vec<Currency>,
    pub currency_history: Vec<Currency>,
    pub accounts: Vec<Account>,
    pub account_history: Vec<Account>,
}
pub(crate) fn audit_registry(cn: &Connection) -> Result<RegistrySnapshot, JournalError> {
    let currencies=cn.prepare("SELECT owner,code,minor_unit,enabled,revision,changed_ms FROM currency_registry ORDER BY owner,code")?.query_map([],currency_row)?.collect::<Result<Vec<_>,_>>()?;
    let currency_history=cn.prepare("SELECT owner,code,minor_unit,enabled,revision,changed_ms FROM currency_history ORDER BY owner,code,revision")?.query_map([],currency_row)?.collect::<Result<Vec<_>,_>>()?;
    let accounts=cn.prepare("SELECT owner,account,currency,state,revision,currency_revision,changed_ms FROM cash_accounts ORDER BY owner,account")?.query_map([],account_row)?.collect::<Result<Vec<_>,_>>()?;
    let account_history=cn.prepare("SELECT owner,account,currency,state,revision,currency_revision,changed_ms FROM account_history ORDER BY owner,account,revision")?.query_map([],account_row)?.collect::<Result<Vec<_>,_>>()?;
    let mut current_c: BTreeMap<(String, String), Currency> = BTreeMap::new();
    let mut versions = BTreeMap::new();
    for c in &currency_history {
        c.validate()?;
        let key = (c.owner.clone(), c.code.clone());
        let expected = if let Some(previous) = current_c.get(&key) {
            previous.change_enabled(previous.revision, c.enabled, c.changed_ms)?
        } else {
            Currency::register(c.owner.clone(), c.code.clone(), c.minor_unit, c.changed_ms)?
        };
        if expected != *c {
            return Err(JournalError::Corrupt);
        }
        versions.insert((c.owner.clone(), c.code.clone(), c.revision), c);
        current_c.insert(key, c.clone());
    }
    if current_c.into_values().collect::<Vec<_>>() != currencies {
        return Err(JournalError::Corrupt);
    }
    let mut current_a: BTreeMap<(String, String), Account> = BTreeMap::new();
    for a in &account_history {
        a.validate()?;
        let c = versions
            .get(&(a.owner.clone(), a.currency.clone(), a.currency_revision))
            .ok_or(JournalError::Corrupt)?;
        let key = (a.owner.clone(), a.id.clone());
        let expected = if let Some(previous) = current_a.get(&key) {
            previous.transition(previous.revision, a.state, c, a.changed_ms)?
        } else {
            Account::open(a.owner.clone(), a.id.clone(), c, a.changed_ms)?
        };
        if expected != *a {
            return Err(JournalError::Corrupt);
        }
        current_a.insert(key, a.clone());
    }
    if current_a.into_values().collect::<Vec<_>>() != accounts {
        return Err(JournalError::Corrupt);
    }
    Ok(RegistrySnapshot {
        currencies,
        currency_history,
        accounts,
        account_history,
    })
}
