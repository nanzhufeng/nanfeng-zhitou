//! Securities followed by one encrypted ledger owner. No quotes, orders or jobs.
use crate::{credentials::KeyRepository, ledger_workflow::{Ledger, SecurityInfo}, vault::EncryptedDatabase};
use rusqlite::params;
use serde::Serialize;

pub(crate) const SCHEMA: &str = "CREATE TABLE identity_watchlist_changes(
 seq INTEGER PRIMARY KEY AUTOINCREMENT, owner TEXT NOT NULL,
 catalog TEXT NOT NULL, instrument TEXT NOT NULL, listing TEXT NOT NULL,
 followed INTEGER NOT NULL CHECK(followed IN (0,1)), changed_ms INTEGER NOT NULL);
 CREATE INDEX identity_watchlist_lookup ON identity_watchlist_changes(owner,catalog,listing,seq);";

#[derive(Clone, Debug, Serialize)]
pub struct Entry {
    pub catalog: String,
    pub instrument: String,
    pub listing: String,
    pub changed_ms: i64,
    pub security: Option<SecurityInfo>,
}
#[derive(Clone, Debug, Serialize)]
pub struct View { pub revision: u64, pub entries: Vec<Entry> }

pub(crate) fn audit(db: &EncryptedDatabase, owner: &str) -> Result<Vec<u8>, String> {
    db.read(|cn| {
        let exists: bool = cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='identity_watchlist_changes')", [], |r| r.get(0))?;
        if !exists { return Ok(Vec::new()); }
        let foreign: i64 = cn.query_row("SELECT count(*) FROM identity_watchlist_changes WHERE owner<>?1", [owner], |r| r.get(0))?;
        if foreign != 0 { return Err(rusqlite::Error::InvalidQuery); }
        let mut stmt = cn.prepare("SELECT seq,owner,catalog,instrument,listing,followed,changed_ms FROM identity_watchlist_changes ORDER BY seq")?;
        let rows = stmt.query_map([], |r| Ok((r.get::<_,i64>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?,r.get::<_,String>(3)?,r.get::<_,String>(4)?,r.get::<_,bool>(5)?,r.get::<_,i64>(6)?)))?.collect::<Result<Vec<_>,_>>()?;
        if rows.is_empty() { return Ok(Vec::new()); }
        serde_json::to_vec(&rows).map_err(|_| rusqlite::Error::InvalidQuery)
    }).map_err(|_| "自选审计失败或身份不一致。".into())
}

impl<K: KeyRepository> Ledger<K> {
    pub fn watchlist_view(&mut self) -> Result<View, String> {
        let securities = self.securities()?;
        self.vault.database().read(|cn| {
            let foreign: i64 = cn.query_row("SELECT count(*) FROM identity_watchlist_changes WHERE owner<>?1", [&self.owner], |r| r.get(0))?;
            if foreign != 0 { return Err(rusqlite::Error::InvalidQuery); }
            let revision = cn.query_row("SELECT COALESCE(MAX(seq),0) FROM identity_watchlist_changes", [], |r| r.get::<_,i64>(0))? as u64;
            if revision > 9_007_199_254_740_991 { return Err(rusqlite::Error::InvalidQuery); }
            let mut statement = cn.prepare("SELECT catalog,instrument,listing,changed_ms FROM identity_watchlist_changes c WHERE owner=?1 AND followed=1 AND seq=(SELECT MAX(seq) FROM identity_watchlist_changes WHERE owner=c.owner AND catalog=c.catalog AND listing=c.listing) ORDER BY seq DESC")?;
            let entries = statement.query_map([&self.owner], |r| {
                let catalog: String = r.get(0)?;
                let instrument: String = r.get(1)?;
                let listing: String = r.get(2)?;
                let security = securities.iter().find(|s| s.catalog==catalog && s.instrument==instrument && s.listing==listing).cloned();
                Ok(Entry { catalog, instrument, listing, changed_ms: r.get(3)?, security })
            })?.collect::<Result<Vec<_>,_>>()?;
            Ok(View { revision, entries })
        }).map_err(|_| "自选读取失败或身份不一致，未返回其他身份资料。".into())
    }

    pub fn watchlist_set(&mut self, expected_revision: u64, catalog: &str, listing: &str, followed: bool, now: i64) -> Result<View, String> {
        self.financial_writable()?;
        if expected_revision >= 9_007_199_254_740_991 { return Err("自选版本超出支持范围。".into()); }
        let view = self.watchlist_view()?;
        if view.revision != expected_revision { return Err("自选已变化，请刷新后再操作。".into()); }
        let current = view.entries.iter().find(|e| e.catalog==catalog && e.listing==listing);
        if current.is_some() == followed { return Ok(view); }
        let instrument = if followed {
            self.securities()?.into_iter().find(|s| s.catalog==catalog && s.listing==listing)
                .ok_or("证券不在当前身份目录，未加入自选。")?.instrument
        } else { current.ok_or("自选记录不存在。")?.instrument.clone() };
        if now < 0 { return Err("自选时间无效。".into()); }
        let owner = self.owner.clone();
        let saved = self.vault.database().write(|tx| {
            let revision = tx.query_row("SELECT COALESCE(MAX(seq),0) FROM identity_watchlist_changes", [], |r| r.get::<_,i64>(0))? as u64;
            if revision != expected_revision { return Ok(false); }
            tx.execute("INSERT INTO identity_watchlist_changes(owner,catalog,instrument,listing,followed,changed_ms) VALUES(?1,?2,?3,?4,?5,?6)", params![owner,catalog,instrument,listing,followed,now])?;
            Ok(true)
        }).map_err(|_| "自选保存失败，请刷新核对，未确认成功。")?;
        if !saved { return Err("自选已变化，请刷新后再操作。".into()); }
        self.watchlist_view()
    }
}
