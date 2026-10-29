//! The latest committed encrypted event is the active pointer. Financial vaults are never overwritten.
use crate::{
    credentials::{KeyId, KeyRepository},
    financial_recovery,
    identity_workspace::{LocalGrant, Profile},
    ledger_workflow::Ledger,
    managed::ManagedVault,
    vault::{Migration, VaultError},
};
use nanfeng_core::research::bytes_hash;
use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
const GENESIS: &str = "active-finance-v1-genesis";
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum MainRef {
    Legacy,
    Generation { id: String },
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AccountSummary {
    pub label: String,
    pub currency: String,
    pub cash: String,
    pub trades: usize,
    pub cash_events: usize,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Summary {
    pub fingerprint: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub facts_fingerprint: String,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub as_of_ms: i64,
    pub accounts: Vec<AccountSummary>,
    pub source_files: u64,
    pub cash_checks: u64,
    pub holding_checks: u64,
    #[serde(default, skip_serializing_if = "is_zero_u64")]
    pub liability_events: u64,
    #[serde(default, skip_serializing_if = "is_zero_u64")]
    pub liability_history_events: u64,
    #[serde(default, skip_serializing_if = "is_zero_u64")]
    pub liability_cash_binding_events: u64,
    #[serde(default, skip_serializing_if = "is_zero_u64")]
    pub trade_cash_binding_events: u64,
    #[serde(default, skip_serializing_if = "is_zero_u64")]
    pub fund_holding_disclosures: u64,
    #[serde(default, skip_serializing_if = "is_zero_u64")]
    pub direct_holding_snapshots: u64,
    #[serde(default, skip_serializing_if = "is_zero_u64")]
    pub fund_overlap_caches: u64,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Record {
    pub version: u32,
    pub id: String,
    pub sequence: i64,
    pub previous_hash: String,
    pub from: MainRef,
    pub to: MainRef,
    pub candidate: Option<String>,
    pub kind: String,
    pub before: Summary,
    pub after: Summary,
    pub audited_at: i64,
    pub confirmed_ms: i64,
    pub reason: String,
}
#[derive(Clone, Debug, Serialize)]
pub struct Preview {
    pub token: String,
    pub revision: i64,
    pub kind: String,
    pub before: Summary,
    pub after: Summary,
    pub target: String,
    pub warning: String,
    pub branch_changed: bool,
    pub branch_baseline: Option<Summary>,
}
#[derive(Clone, Debug, Serialize)]
pub struct Status {
    pub revision: i64,
    pub active: MainRef,
    pub location: String,
    pub records: Vec<Record>,
}
struct Pending {
    view: Preview,
    at: i64,
    target: MainRef,
    candidate: Option<String>,
    from: MainRef,
    previous_hash: String,
    reason: String,
}
pub struct ActiveControl<K: KeyRepository> {
    vault: ManagedVault<K>,
    parent: PathBuf,
    profile: Profile,
    keys: Arc<K>,
    events: Vec<Record>,
    pending: Option<Pending>,
}
fn valid(reference: &MainRef) -> bool {
    match reference {
        MainRef::Legacy => true,
        MainRef::Generation { id } => nanfeng_core::identity::valid_id(id),
    }
}
fn is_zero(value: &i64) -> bool {
    *value == 0
}
fn is_zero_u64(value: &u64) -> bool {
    *value == 0
}
fn summary<K: KeyRepository>(
    ledger: &mut Ledger<K>,
    p: &Profile,
    at: i64,
) -> Result<Summary, String> {
    let (
        snapshots,
        files,
        cash,
        holdings,
        liabilities,
        liability_histories,
        liability_cash_bindings,
        trade_cash_bindings,
        fund_holding_disclosures,
        direct_holding_snapshots,
        fund_overlap_caches,
    ) = financial_recovery::audit(ledger.vault.database(), p, at)?;
    let fingerprint = bytes_hash(&if fund_holding_disclosures > 0
        || direct_holding_snapshots > 0
        || fund_overlap_caches > 0
    {
        serde_json::to_vec(&(
            "active-finance-summary-v2-fund-overlap",
            &snapshots,
            files,
            cash,
            holdings,
            liabilities,
            liability_histories,
            liability_cash_bindings,
            trade_cash_bindings,
            fund_holding_disclosures,
            direct_holding_snapshots,
            fund_overlap_caches,
        ))
        .map_err(err)?
    } else if trade_cash_bindings > 0 {
        serde_json::to_vec(&(
            &snapshots,
            files,
            cash,
            holdings,
            liabilities,
            liability_histories,
            liability_cash_bindings,
            trade_cash_bindings,
        ))
        .map_err(err)?
    } else if liability_cash_bindings > 0 {
        serde_json::to_vec(&(
            &snapshots,
            files,
            cash,
            holdings,
            liabilities,
            liability_histories,
            liability_cash_bindings,
        ))
        .map_err(err)?
    } else if liability_histories > 0 {
        serde_json::to_vec(&(
            &snapshots,
            files,
            cash,
            holdings,
            liabilities,
            liability_histories,
        ))
        .map_err(err)?
    } else if liabilities == 0 {
        serde_json::to_vec(&(&snapshots, files, cash, holdings)).map_err(err)?
    } else {
        serde_json::to_vec(&(&snapshots, files, cash, holdings, liabilities)).map_err(err)?
    });
    let facts: Vec<_> = snapshots
        .iter()
        .map(|s| {
            (
                &s.account,
                &s.cash_events,
                &s.trades,
                &s.trade_sources,
                &s.securities,
            )
        })
        .collect();
    let market_evidence = financial_recovery::market_evidence(ledger.vault.database(), p)?;
    let fx_evidence = crate::financial_summary::audit(ledger.vault.database(), &p.user_id)?;
    let fund_evidence = crate::identity_funds::audit(ledger.vault.database(), &p.user_id)?;
    let fund_order_evidence =
        crate::identity_fund_orders::audit(ledger.vault.database(), &p.user_id)?;
    let research_evidence = crate::identity_research::audit(ledger.vault.database(), &p.user_id)?;
    let valuation_evidence = crate::identity_valuation::audit(ledger.vault.database(), &p.user_id)?;
    let ai_evidence = crate::identity_ai::audit(ledger.vault.database(), &p.user_id)?;
    let watch_evidence = crate::identity_watch::audit(ledger.vault.database(), &p.user_id)?;
    let sync_evidence = crate::sync_notes::audit(ledger.vault.database(), &p.user_id)?;
    let liability_evidence = if liabilities == 0 {
        vec![]
    } else {
        crate::liabilities::audit(ledger.vault.database())
            .map_err(err)?
            .1
    };
    let liability_history_evidence = if liability_histories == 0 {
        vec![]
    } else {
        crate::liabilities::audit_history(ledger.vault.database())
            .map_err(err)?
            .1
    };
    let liability_cash_binding_evidence = if liability_cash_bindings == 0 {
        vec![]
    } else {
        crate::liability_cash_bindings::audit(ledger.vault.database())
            .map_err(err)?
            .1
    };
    let trade_cash_binding_evidence = if trade_cash_bindings == 0 {
        vec![]
    } else {
        crate::trade_cash_bindings::audit(ledger.vault.database())
            .map_err(err)?
            .1
    };
    let (overlap_fact_evidence, overlap_cache_evidence) = if fund_holding_disclosures > 0
        || direct_holding_snapshots > 0
        || fund_overlap_caches > 0
    {
        let fact = ledger
            .vault
            .database()
            .read(|cn| {
                crate::fund_overlap::audit_facts(cn)
                    .map(|(_, _, evidence)| evidence)
                    .map_err(|_| rusqlite::Error::InvalidQuery)
            })
            .map_err(err)?;
        let cache = ledger
            .vault
            .database()
            .read(|cn| {
                crate::fund_overlap::audit_caches(cn)
                    .map(|(_, evidence)| evidence)
                    .map_err(|_| rusqlite::Error::InvalidQuery)
            })
            .map_err(err)?;
        (fact, cache)
    } else {
        (vec![], vec![])
    };
    let legacy_facts = if !trade_cash_binding_evidence.is_empty() {
        serde_json::to_vec(&(
            facts,
            files,
            cash,
            holdings,
            market_evidence,
            fx_evidence,
            fund_evidence,
            fund_order_evidence,
            research_evidence,
            valuation_evidence,
            ai_evidence,
            watch_evidence,
            sync_evidence,
            liability_evidence,
            liability_history_evidence,
            (liability_cash_binding_evidence, trade_cash_binding_evidence),
        ))
        .map_err(err)?
    } else if !liability_cash_binding_evidence.is_empty() {
        serde_json::to_vec(&(
            facts,
            files,
            cash,
            holdings,
            market_evidence,
            fx_evidence,
            fund_evidence,
            fund_order_evidence,
            research_evidence,
            valuation_evidence,
            ai_evidence,
            watch_evidence,
            sync_evidence,
            liability_evidence,
            liability_history_evidence,
            liability_cash_binding_evidence,
        ))
        .map_err(err)?
    } else if !liability_history_evidence.is_empty() {
        serde_json::to_vec(&(
            facts,
            files,
            cash,
            holdings,
            market_evidence,
            fx_evidence,
            fund_evidence,
            fund_order_evidence,
            research_evidence,
            valuation_evidence,
            ai_evidence,
            watch_evidence,
            sync_evidence,
            liability_evidence,
            liability_history_evidence,
        ))
        .map_err(err)?
    } else if !liability_evidence.is_empty() {
        serde_json::to_vec(&(
            facts,
            files,
            cash,
            holdings,
            market_evidence,
            fx_evidence,
            fund_evidence,
            fund_order_evidence,
            research_evidence,
            valuation_evidence,
            ai_evidence,
            watch_evidence,
            sync_evidence,
            liability_evidence,
        ))
        .map_err(err)?
    } else if !sync_evidence.is_empty() {
        serde_json::to_vec(&(
            facts,
            files,
            cash,
            holdings,
            market_evidence,
            fx_evidence,
            fund_evidence,
            fund_order_evidence,
            research_evidence,
            valuation_evidence,
            ai_evidence,
            watch_evidence,
            sync_evidence,
        ))
        .map_err(err)?
    } else if !watch_evidence.is_empty() {
        serde_json::to_vec(&(
            facts,
            files,
            cash,
            holdings,
            market_evidence,
            fx_evidence,
            fund_evidence,
            fund_order_evidence,
            research_evidence,
            valuation_evidence,
            ai_evidence,
            watch_evidence,
        ))
        .map_err(err)?
    } else if !ai_evidence.is_empty() {
        serde_json::to_vec(&(
            facts,
            files,
            cash,
            holdings,
            market_evidence,
            fx_evidence,
            fund_evidence,
            fund_order_evidence,
            research_evidence,
            valuation_evidence,
            ai_evidence,
        ))
        .map_err(err)?
    } else if !valuation_evidence.is_empty() {
        serde_json::to_vec(&(
            facts,
            files,
            cash,
            holdings,
            market_evidence,
            fx_evidence,
            fund_evidence,
            fund_order_evidence,
            research_evidence,
            valuation_evidence,
        ))
        .map_err(err)?
    } else if !research_evidence.is_empty() {
        serde_json::to_vec(&(
            facts,
            files,
            cash,
            holdings,
            market_evidence,
            fx_evidence,
            fund_evidence,
            fund_order_evidence,
            research_evidence,
        ))
        .map_err(err)?
    } else if !fund_order_evidence.is_empty() {
        serde_json::to_vec(&(
            facts,
            files,
            cash,
            holdings,
            market_evidence,
            fx_evidence,
            fund_evidence,
            fund_order_evidence,
        ))
        .map_err(err)?
    } else if !fund_evidence.is_empty() {
        serde_json::to_vec(&(
            facts,
            files,
            cash,
            holdings,
            market_evidence,
            fx_evidence,
            fund_evidence,
        ))
        .map_err(err)?
    } else if !fx_evidence.is_empty() {
        serde_json::to_vec(&(facts, files, cash, holdings, market_evidence, fx_evidence))
            .map_err(err)?
    } else if market_evidence.is_empty() {
        serde_json::to_vec(&(facts, files, cash, holdings)).map_err(err)?
    } else {
        serde_json::to_vec(&(facts, files, cash, holdings, market_evidence)).map_err(err)?
    };
    let facts_fingerprint = bytes_hash(&if overlap_fact_evidence.is_empty()
        && overlap_cache_evidence.is_empty()
    {
        legacy_facts
    } else {
        serde_json::to_vec(&(
            "active-finance-facts-v2-fund-overlap",
            legacy_facts,
            overlap_fact_evidence,
            overlap_cache_evidence,
        ))
        .map_err(err)?
    });
    let accounts = snapshots
        .into_iter()
        .map(|s| AccountSummary {
            label: s.account.label,
            currency: s.account.currency,
            cash: s.view.cash.to_string(),
            trades: s.trades.len(),
            cash_events: s.cash_events.len(),
        })
        .collect();
    Ok(Summary {
        fingerprint,
        facts_fingerprint,
        as_of_ms: at,
        accounts,
        source_files: files,
        cash_checks: cash,
        holding_checks: holdings,
        liability_events: liabilities,
        liability_history_events: liability_histories,
        liability_cash_binding_events: liability_cash_bindings,
        trade_cash_binding_events: trade_cash_bindings,
        fund_holding_disclosures,
        direct_holding_snapshots,
        fund_overlap_caches,
    })
}
impl<K: KeyRepository> ActiveControl<K> {
    pub fn open(parent: &Path, keys: Arc<K>, grant: &LocalGrant) -> Result<Self, String> {
        let profile = grant.profile().clone();
        let root = parent.join("active-control").join(profile.key());
        if !root.exists() {
            let generations = parent.join("main-generations").join(profile.key());
            if generations.exists()
                && std::fs::read_dir(&generations)
                    .map_err(err)?
                    .next()
                    .is_some()
            {
                return Err("主库控制记录缺失，保留所有代次；拒绝回落旧库或新建".into());
            }
            std::fs::create_dir_all(root.parent().ok_or("控制路径无效")?).map_err(err)?;
        }
        let mut vault = if root.exists() {
            ManagedVault::open(&root, keys.clone())
        } else {
            ManagedVault::create(&root, keys.clone())
        }
        .map_err(err)?;
        vault
            .database()
            .migrate(&[Migration {
                version: 1,
                name: "identity active control v1",
                sql: include_str!("active_finance.sql"),
            }])
            .map_err(err)?;
        vault
            .database()
            .write(|tx| {
                let binding: Option<(String, String)> = tx
                    .query_row(
                        "SELECT authority,principal FROM active_identity WHERE singleton=1",
                        [],
                        |r| Ok((r.get(0)?, r.get(1)?)),
                    )
                    .optional()?;
                match binding {
                    Some(v) if v != (profile.authority.clone(), profile.user_id.clone()) => {
                        return Err(rusqlite::Error::InvalidQuery);
                    }
                    Some(_) => (),
                    None => {
                        let n: i64 =
                            tx.query_row("SELECT count(*) FROM active_events", [], |r| r.get(0))?;
                        if n != 0 {
                            return Err(rusqlite::Error::InvalidQuery);
                        }
                        tx.execute(
                            "INSERT INTO active_identity VALUES(1,?1,?2)",
                            params![profile.authority, profile.user_id],
                        )?;
                    }
                }
                Ok(())
            })
            .map_err(err)?;
        let mut result = Self {
            vault,
            parent: parent.into(),
            profile,
            keys,
            events: vec![],
            pending: None,
        };
        result.refresh()?;
        Ok(result)
    }
    fn refresh(&mut self) -> Result<(), String> {
        let rows:Vec<(i64,String,String,Vec<u8>,String)>=self.vault.database().read(|c|c.prepare("SELECT seq,id,previous_hash,record,record_sha256 FROM active_events ORDER BY seq")?.query_map([],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?)))?.collect()).map_err(err)?;
        let mut events = vec![];
        let mut previous = GENESIS.to_string();
        let mut current = MainRef::Legacy;
        for (seq, id, prev, b, h) in rows {
            let r: Record = serde_json::from_slice(&b).map_err(err)?;
            if seq != events.len() as i64 + 1
                || bytes_hash(&b) != h
                || prev != previous
                || r.previous_hash != prev
                || r.sequence != seq
                || r.id != id
                || r.version != 1
                || !matches!(r.kind.as_str(), "activate" | "rollback")
                || r.candidate
                    .as_ref()
                    .is_some_and(|id| !nanfeng_core::identity::valid_id(id))
                || serde_json::to_vec(&r).map_err(err)? != b
                || r.from != current
                || !valid(&r.to)
                || !nanfeng_core::identity::valid_id(&id)
            {
                return Err("主库切换审计链损坏，拒绝回落或重建".into());
            }
            current = r.to.clone();
            previous = h;
            events.push(r);
        }
        self.events = events;
        Ok(())
    }
    pub fn active(&self) -> MainRef {
        self.events.last().map_or(MainRef::Legacy, |r| r.to.clone())
    }
    fn path(&self, r: &MainRef) -> PathBuf {
        match r {
            MainRef::Legacy => self.parent.join(self.profile.key()),
            MainRef::Generation { id } => self
                .parent
                .join("main-generations")
                .join(self.profile.key())
                .join(id),
        }
    }
    pub fn location(&self) -> String {
        self.path(&self.active()).display().to_string()
    }
    fn bound(&self, grant: &LocalGrant) -> Result<(), String> {
        if grant.profile().key() != self.profile.key() {
            Err("切换身份不匹配".into())
        } else {
            Ok(())
        }
    }
    fn open_ref(
        &self,
        r: &MainRef,
        grant: &LocalGrant,
        create: bool,
        now: i64,
    ) -> Result<Ledger<K>, String> {
        self.bound(grant)?;
        match r {
            MainRef::Legacy => {
                if !self.path(r).exists() && !create {
                    return Err("当前主库不存在；只能恢复审阅或明确首次创建".into());
                }
                Ledger::open_identity(&self.parent, self.keys.clone(), grant)
            }
            MainRef::Generation { id } => financial_recovery::open(
                &self
                    .parent
                    .join("main-generations")
                    .join(self.profile.key()),
                id,
                grant,
                self.keys.clone(),
                now,
            ),
        }
    }
    pub fn open_main(
        &mut self,
        grant: &LocalGrant,
        create: bool,
        now: i64,
    ) -> Result<Ledger<K>, String> {
        self.refresh()?;
        // Only the authenticated current-main controller grants a promoted copy writes.
        // Opening the same generation through recovery::open remains read-only.
        let mut ledger = self.open_ref(&self.active(), grant, create, now)?;
        ledger.recovery_readonly = false;
        Ok(ledger)
    }
    pub fn status(&mut self) -> Result<Status, String> {
        self.refresh()?;
        Ok(Status {
            revision: self.events.len() as i64,
            active: self.active(),
            location: self.location(),
            records: self.events.clone(),
        })
    }
    pub fn invalidate(&mut self) {
        self.pending = None;
    }
    pub fn preview(
        &mut self,
        grant: &LocalGrant,
        candidate: Option<String>,
        rollback: Option<String>,
        reason: String,
        now: i64,
    ) -> Result<Preview, String> {
        self.pending = None;
        self.bound(grant)?;
        self.refresh()?;
        if reason.trim().is_empty()
            || reason.len() > 1000
            || candidate.is_some() == rollback.is_some()
        {
            return Err("明确选择恢复候选或审计中的旧主，并说明影响".into());
        }
        let from = self.active();
        let mut current = self.open_ref(&from, grant, false, now)?;
        let before = summary(&mut current, &self.profile, now)?;
        let baseline = self.events.last();
        let branch_changed = if let Some(r) = baseline {
            before.facts_fingerprint != r.after.facts_fingerprint
        } else {
            false
        };
        let branch_baseline = baseline.map(|r| r.after.clone());
        drop(current);
        let (target, after, kind) = if let Some(id) = candidate.as_ref() {
            if !nanfeng_core::identity::valid_id(id) {
                return Err("候选标识无效".into());
            }
            let mut candidate = financial_recovery::open(
                &self.parent.join("recovered").join(self.profile.key()),
                id,
                grant,
                self.keys.clone(),
                now,
            )?;
            let after = summary(&mut candidate, &self.profile, now)?;
            drop(candidate);
            (
                MainRef::Generation {
                    id: KeyId::generate().map_err(err)?.to_string(),
                },
                after,
                "activate",
            )
        } else {
            let record = self
                .events
                .iter()
                .find(|r| Some(&r.id) == rollback.as_ref())
                .ok_or("旧主审计引用不存在")?;
            let target = record.from.clone();
            if target == from {
                return Err("该引用已经是当前主库".into());
            }
            let mut old = self.open_ref(&target, grant, false, now)?;
            let after = summary(&mut old, &self.profile, now)?;
            drop(old);
            (target, after, "rollback")
        };
        let previous_hash = self
            .events
            .last()
            .map(|r| serde_json::to_vec(r).map(|b| bytes_hash(&b)))
            .transpose()
            .map_err(err)?
            .unwrap_or_else(|| GENESIS.into());
        let view=Preview{token:KeyId::generate().map_err(err)?.to_string(),revision:self.events.len() as i64,kind:kind.into(),before,after,branch_changed,branch_baseline,target:self.path(&target).display().to_string(),warning:"切换/回退不删除旧主或候选。新写入只进入选中的主代次；回退不会自动合并另一代次的新增记录，请逐项核对摘要。".into()};
        self.pending = Some(Pending {
            view: view.clone(),
            at: now,
            target,
            candidate,
            from,
            previous_hash,
            reason,
        });
        Ok(view)
    }
    pub fn confirm(&mut self, grant: &LocalGrant, token: &str, now: i64) -> Result<Record, String> {
        self.confirm_at(grant, token, now, |_| Ok(()))
    }
    #[doc(hidden)]
    pub fn confirm_at(
        &mut self,
        grant: &LocalGrant,
        token: &str,
        now: i64,
        mut checkpoint: impl FnMut(&str) -> Result<(), String>,
    ) -> Result<Record, String> {
        self.bound(grant)?;
        self.refresh()?;
        if let Some(record) = self.events.iter().find(|r| r.id == token) {
            return Ok(record.clone());
        }
        let pending = self.pending.take().ok_or("切换预览已失效，请重新审阅")?;
        if pending.view.token != token
            || pending.view.revision != self.events.len() as i64
            || pending.from != self.active()
            || now < pending.at
            || now - pending.at > 300_000
        {
            return Err("切换预览过期或主引用变化".into());
        }
        let mut current = self.open_ref(&pending.from, grant, false, now)?;
        if summary(&mut current, &self.profile, now)?.facts_fingerprint
            != pending.view.before.facts_fingerprint
        {
            return Err("当前主库在预览后发生变化".into());
        }
        drop(current);
        checkpoint("validated-current")?;
        if let Some(id) = pending.candidate.as_ref() {
            let mut candidate = financial_recovery::open(
                &self.parent.join("recovered").join(self.profile.key()),
                id,
                grant,
                self.keys.clone(),
                now,
            )?;
            if summary(&mut candidate, &self.profile, now)?.facts_fingerprint
                != pending.view.after.facts_fingerprint
            {
                return Err("恢复候选在预览后发生变化".into());
            }
            let target = self.path(&pending.target);
            std::fs::create_dir_all(target.parent().ok_or("主代次路径无效")?).map_err(err)?;
            let copied = ManagedVault::restore_verified(
                &target,
                self.keys.clone(),
                candidate.vault.database(),
                |db| {
                    financial_recovery::audit(db, &self.profile, now)
                        .map(|_| ())
                        .map_err(|_| VaultError::InvalidVault)
                },
            )
            .map_err(err)?;
            drop(copied);
            drop(candidate);
            checkpoint("copied-candidate")?;
        }
        let mut target = self.open_ref(&pending.target, grant, false, now)?;
        if summary(&mut target, &self.profile, now)?.facts_fingerprint
            != pending.view.after.facts_fingerprint
        {
            return Err("目标摘要与预览不一致".into());
        }
        drop(target);
        checkpoint("validated-target")?;
        let record = Record {
            version: 1,
            id: token.into(),
            sequence: pending.view.revision + 1,
            previous_hash: pending.previous_hash.clone(),
            from: pending.from,
            to: pending.target,
            candidate: pending.candidate,
            kind: pending.view.kind,
            before: pending.view.before,
            after: pending.view.after,
            audited_at: pending.at,
            confirmed_ms: now,
            reason: pending.reason,
        };
        let bytes = serde_json::to_vec(&record).map_err(err)?;
        checkpoint("before-publish")?;
        self.vault
            .database()
            .write(|tx| {
                let (seq, hash): (i64, String) = tx
                    .query_row(
                        "SELECT seq,record_sha256 FROM active_events ORDER BY seq DESC LIMIT 1",
                        [],
                        |r| Ok((r.get(0)?, r.get(1)?)),
                    )
                    .optional()?
                    .unwrap_or((0, GENESIS.into()));
                if seq + 1 != record.sequence || hash != record.previous_hash {
                    return Err(rusqlite::Error::InvalidQuery);
                }
                tx.execute(
                    "INSERT INTO active_events VALUES(?1,?2,?3,?4,?5)",
                    params![
                        record.sequence,
                        record.id,
                        record.previous_hash,
                        bytes,
                        bytes_hash(&bytes)
                    ],
                )?;
                Ok(())
            })
            .map_err(err)?;
        self.refresh()?;
        checkpoint("after-publish")?;
        Ok(record)
    }
}
