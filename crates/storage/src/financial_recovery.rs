//! Recovery authentication uses only the signed-in grant and selected package, never the active ledger.
use crate::{
    credentials::{KeyId, KeyRepository},
    financial_files::FileReader,
    identity_workspace::{LocalGrant, Profile},
    ledger_workflow::{Ledger, Snapshot, financial_migrations, project_snapshot, read_accounts},
    managed::ManagedVault,
    recovery::{BackupManifest, BackupPolicy, BackupPreview, RecoveryCode, VerifiedBackup},
    vault::{EncryptedDatabase, VaultError},
};
use nanfeng_core::{events::AccountContext, research::bytes_hash};
use serde::Serialize;
use std::{
    io::Cursor,
    path::{Path, PathBuf},
    sync::Arc,
};
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
#[derive(Serialize)]
pub struct Preview {
    pub token: String,
    pub authority: String,
    pub principal: String,
    pub target: String,
    pub manifest: BackupManifest,
    pub accounts: Vec<Snapshot>,
    pub source_files: u64,
    pub cash_checks: u64,
    pub holding_checks: u64,
    pub liability_events: u64,
    pub liability_history_events: u64,
    pub liability_cash_binding_events: u64,
    pub trade_cash_binding_events: u64,
    pub fund_holding_disclosures: u64,
    pub direct_holding_snapshots: u64,
    pub fund_overlap_caches: u64,
    pub research: ResearchSummary,
}
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct ResearchSummary {
    pub research_originals: u64,
    pub research_evidence: u64,
    pub research_candidates: u64,
    pub research_publications: u64,
    pub research_decisions: u64,
    pub research_report_caches: u64,
}
fn research_summary(db: &EncryptedDatabase) -> Result<ResearchSummary, String> {
    // Use Research's validated facts and cache readers, also used by
    // CashStoreAudit. The identity-finance recovery already audits its own
    // financial domains; a research summary must not impose the separate
    // generic cash journal's cross-domain schema contract.
    db.read(|cn| {
        Ok((|| -> Result<ResearchSummary, String> {
            let mut summary = ResearchSummary {
                research_originals: 0, research_evidence: 0, research_candidates: 0,
                research_publications: 0, research_decisions: 0, research_report_caches: 0,
            };
            let facts: bool = cn.query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='research_facts')",
                [], |r| r.get(0),
            ).map_err(err)?;
            if facts {
                let audit = crate::research::audit_facts(cn).map_err(err)?;
                summary.research_originals = audit.originals;
                summary.research_evidence = audit.evidence;
                summary.research_candidates = audit.candidates;
                summary.research_publications = audit.publications;
                summary.research_decisions = audit.decisions;
            }
            let caches: bool = cn.query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='research_report_cache')",
                [], |r| r.get(0),
            ).map_err(err)?;
            if caches {
                summary.research_report_caches = crate::research::audit_caches(cn).map_err(err)?.0;
            }
            Ok(summary)
        })())
    }).map_err(err)?
}
impl<K: KeyRepository> Ledger<K> {
    pub fn recovery_research_summary(&mut self) -> Result<ResearchSummary, String> {
        if !self.recovery_readonly {
            return Err("研究恢复摘要仅从已打开的只读恢复库读取".into());
        }
        crate::identity_research::audit(self.vault.database(), &self.owner)?;
        research_summary(self.vault.database())
    }
}
#[derive(Clone, Serialize)]
pub struct Workspace {
    pub id: String,
    pub location: String,
}
pub struct Pending {
    verified: VerifiedBackup,
    token: String,
    target: PathBuf,
    profile: Profile,
}
fn bound(db: &EncryptedDatabase, p: &Profile) -> Result<(), String> {
    let actual: (String, String, String) = db
        .read(|c| {
            c.query_row(
                "SELECT authority,principal,owner FROM financial_identity WHERE singleton=1",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
        })
        .map_err(err)?;
    if actual != (p.authority.clone(), p.user_id.clone(), p.user_id.clone()) {
        return Err("备份身份与当前已认证身份不一致".into());
    }
    Ok(())
}
fn exists(db: &EncryptedDatabase, table: &str) -> Result<bool, String> {
    db.read(|c| {
        c.query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name=?1)",
            [table],
            |r| r.get(0),
        )
    })
    .map_err(err)
}
fn count(db: &EncryptedDatabase, table: &str) -> Result<u64, String> {
    db.read(|c| {
        c.query_row(&format!("SELECT count(*) FROM {table}"), [], |r| {
            r.get::<_, i64>(0)
        })
    })
    .map(|n| n as u64)
    .map_err(err)
}
pub(crate) fn market_evidence(db: &EncryptedDatabase, p: &Profile) -> Result<Vec<u8>, String> {
    let corporate = db
        .read(|cn| crate::corporate_return_sources::audit(cn, &p.user_id))
        .map_err(err)?;
    if !exists(db, "market_intake_facts")? {
        if !corporate.is_empty() {
            return Err("公司行动来源缺少身份行情基础结构".into());
        }
        return Ok(vec![]);
    }
    db.read(|cn| {
        let foreign: i64 = cn.query_row(
            "SELECT count(*) FROM market_intake_facts WHERE owner!=?1 OR kind NOT IN ('input','snapshot')",
            [&p.user_id],
            |r| r.get(0),
        )?;
        if foreign != 0 {
            return Err(rusqlite::Error::InvalidQuery);
        }
        let audit =
            crate::market_intake::audit_facts(cn).map_err(|_| rusqlite::Error::InvalidQuery)?;
        let decisions =
            crate::market_review::history(cn).map_err(|_| rusqlite::Error::InvalidQuery)?;
        if decisions.iter().any(|d| d.owner != p.user_id) {
            return Err(rusqlite::Error::InvalidQuery);
        }
        let has_prices:bool=cn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='market_price_observations')",[],|r|r.get(0))?;
        let prices=if has_prices{crate::market_prices::audit_facts(cn).map_err(|_|rusqlite::Error::InvalidQuery)?}else{(0,vec![])};
        if audit.inputs==0&&audit.snapshots==0&&decisions.is_empty()&&prices.0==0&&corporate.is_empty(){return Ok(vec![])}
        let mut canonical=audit.canonical;
        if !decisions.is_empty(){canonical.extend(serde_json::to_vec(&decisions).map_err(|_|rusqlite::Error::InvalidQuery)?)}
        if prices.0>0{canonical.extend(b"identity/canonical-quotes-v1");canonical.extend(prices.1)}
        if !corporate.is_empty(){canonical.extend(b"identity/corporate-return-sources-v1");canonical.extend(corporate)}
        Ok(canonical)
    })
    .map_err(err)
}
pub(crate) fn audit(
    db: &EncryptedDatabase,
    p: &Profile,
    now: i64,
) -> Result<
    (
        Vec<Snapshot>,
        u64,
        u64,
        u64,
        u64,
        u64,
        u64,
        u64,
        u64,
        u64,
        u64,
    ),
    String,
> {
    bound(db, p)?;
    market_evidence(db, p)?;
    crate::broker_position_comparison::audit_facts(db, &p.user_id)?;
    crate::broker_nav_comparison::audit_facts(db, &p.user_id)?;
    crate::financial_summary::audit(db, &p.user_id)?;
    crate::identity_funds::audit(db, &p.user_id)?;
    crate::identity_fund_orders::audit(db, &p.user_id)?;
    crate::identity_research::audit(db, &p.user_id)?;
    crate::identity_valuation::audit(db, &p.user_id)?;
    crate::identity_ai::audit(db, &p.user_id)?;
    crate::identity_watch::audit(db, &p.user_id)?;
    crate::sync_notes::audit(db, &p.user_id)?;
    let accounts = read_accounts(db)?;
    let account_ids = accounts
        .iter()
        .map(|account| account.id.as_str())
        .collect::<std::collections::BTreeSet<_>>();
    let overlap_facts_installed = exists(db, "fund_overlap_facts")?;
    let overlap_cache_installed = exists(db, "fund_overlap_cache")?;
    if overlap_cache_installed && !overlap_facts_installed {
        return Err("基金重叠缓存缺少来源事实表".into());
    }
    let (fund_holding_disclosures, direct_holding_snapshots) = if overlap_facts_installed {
        let (disclosures, directs, _) = db
            .read(|cn| {
                crate::fund_overlap::audit_facts(cn).map_err(|_| rusqlite::Error::InvalidQuery)
            })
            .map_err(err)?;
        let owned = crate::fund_overlap::list_directs(db, &p.user_id).map_err(err)?;
        if owned.len() as u64 != directs
            || owned
                .iter()
                .any(|fact| fact.owner != p.user_id || !account_ids.contains(fact.account.as_str()))
        {
            return Err("备份含不属于当前身份账户的直接持仓快照".into());
        }
        (disclosures, directs)
    } else {
        (0, 0)
    };
    let fund_overlap_caches = if overlap_cache_installed {
        let (cache_count, _) = db
            .read(|cn| {
                crate::fund_overlap::audit_caches(cn).map_err(|_| rusqlite::Error::InvalidQuery)
            })
            .map_err(err)?;
        let reports = crate::fund_overlap::list_reports(db).map_err(err)?;
        if reports.len() as u64 != cache_count
            || reports.iter().any(|report| {
                report.owner != p.user_id || !account_ids.contains(report.account.as_str())
            })
        {
            return Err("备份含不属于当前身份账户的基金重叠报告".into());
        }
        cache_count
    } else {
        0
    };
    let mut out = vec![];
    let files = FileReader {
        db,
        owner: &p.user_id,
    };
    let mut trade_count = 0u64;
    let mut cash_count = 0u64;
    let liabilities_installed = exists(db, "liability_events")?;
    let liability_history_installed = exists(db, "liability_history_events")?;
    let liability_cash_bindings_installed = exists(db, "liability_cash_binding_events")?;
    let trade_cash_bindings_installed = exists(db, "trade_cash_binding_events")?;
    let mut liability_count = 0u64;
    let mut liability_history_count = 0u64;
    let mut liability_cash_binding_count = 0u64;
    let mut trade_cash_binding_count = 0u64;
    for a in accounts {
        let ctx = AccountContext {
            owner: p.user_id.clone(),
            account: a.id.clone(),
            currency: a.currency.clone(),
        };
        let journal = crate::events::read_journal(db, &ctx).map_err(err)?;
        let trades = crate::trade_executions::list(db, &p.user_id, &a.id).map_err(err)?;
        trade_count += trades.len() as u64;
        let mut snapshot = project_snapshot(
            &p.user_id,
            "human-identity-finance-v1",
            a,
            journal,
            trades,
            now,
            now,
        )?;
        for t in &snapshot.trades {
            let proof = if crate::financial_files::is_file_trade_source(&t.source) {
                files.import_source(t)?
            } else {
                db.read(|c| {
                    c.query_row(
                        "SELECT evidence FROM engineering_trade_sources WHERE token=?1",
                        [&t.id],
                        |r| r.get::<_, String>(0),
                    )
                })
                .map_err(err)?
            };
            snapshot.trade_sources.insert(t.id.clone(), proof);
        }
        cash_count += snapshot.cash_events.len() as u64;
        if liabilities_installed {
            liability_count += crate::liabilities::list(db, &ctx).map_err(err)?.len() as u64;
        }
        if liability_history_installed {
            liability_history_count += crate::liabilities::list_history(db, &ctx)
                .map_err(err)?
                .len() as u64;
        }
        if liability_cash_bindings_installed {
            liability_cash_binding_count += crate::liability_cash_bindings::list(db, &ctx)
                .map_err(err)?
                .len() as u64;
        }
        if trade_cash_bindings_installed {
            trade_cash_binding_count += crate::trade_cash_bindings::list(db, &ctx)
                .map_err(err)?
                .len() as u64;
        }
        out.push(snapshot);
    }
    if trade_count != count(db, "trade_executions")? || cash_count != count(db, "cash_events")? {
        return Err("备份含不属于当前身份账户的交易".into());
    }
    if liabilities_installed {
        let (audited_count, _) = crate::liabilities::audit(db).map_err(err)?;
        if liability_count != audited_count {
            return Err("备份含不属于当前身份账户的负债事实".into());
        }
    }
    if liability_history_installed {
        let (audited_count, _) = crate::liabilities::audit_history(db).map_err(err)?;
        if liability_history_count != audited_count {
            return Err("备份含不属于当前身份账户的零负债历史事实".into());
        }
    }
    if liability_cash_bindings_installed {
        let (audited_count, _) = crate::liability_cash_bindings::audit(db).map_err(err)?;
        if liability_cash_binding_count != audited_count {
            return Err("备份含不属于当前身份账户的负债现金配对事实".into());
        }
    }
    if trade_cash_bindings_installed {
        let (audited_count, _) = crate::trade_cash_bindings::audit(db).map_err(err)?;
        if trade_cash_binding_count != audited_count {
            return Err("备份含不属于当前身份账户的成交现金配对事实".into());
        }
    }
    let ids: Vec<String> = db
        .read(|c| {
            c.prepare("SELECT id FROM financial_source_files")?
                .query_map([], |r| r.get(0))?
                .collect()
        })
        .map_err(err)?;
    for id in &ids {
        files.file_summary(id)?;
        files.file_receipt(id)?;
    }
    db.read(|cn| {
        crate::import_batches::audit_facts(cn)
            .map(|_| ())
            .map_err(|_| rusqlite::Error::InvalidQuery)
    })
    .map_err(err)?;
    let checks = files.cash_reports()?;
    let mut holding_count = 0;
    if exists(db, "holding_source_files")? {
        let raw: Vec<(Vec<u8>, String, Vec<u8>, String)> = db
            .read(|c| {
                c.prepare(
                    "SELECT raw,raw_sha256,document,document_sha256 FROM holding_source_files",
                )?
                .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?
                .collect()
            })
            .map_err(err)?;
        for (raw, h, doc, dh) in raw {
            if bytes_hash(&raw) != h
                || bytes_hash(&doc) != dh
                || serde_json::to_vec(&nanfeng_core::holding_source::parse(&raw)?).map_err(err)?
                    != doc
            {
                return Err("持仓来源校验失败".into());
            }
        }
        holding_count = crate::holding_checks::HoldingReader { db }
            .holding_reports(-1)?
            .len() as u64;
    }
    Ok((
        out,
        ids.len() as u64,
        checks.len() as u64,
        holding_count,
        liability_count,
        liability_history_count,
        liability_cash_binding_count,
        trade_cash_binding_count,
        fund_holding_disclosures,
        direct_holding_snapshots,
        fund_overlap_caches,
    ))
}
pub fn prepare(
    parent: &Path,
    grant: &LocalGrant,
    raw: &[u8],
    material: &str,
    now: i64,
) -> Result<(Pending, Preview), String> {
    // Keep the interactive recovery hand-off bounded, while allowing a valid
    // encrypted SQLite history past the old arbitrary 64 MiB threshold.
    if raw.len() > 192 * 1024 * 1024 {
        return Err("当前备份选择上限192MiB".into());
    }
    std::fs::create_dir_all(parent).map_err(err)?;
    let schema = financial_migrations();
    let policy = BackupPolicy {
        data_version: 1,
        algorithm_version: 1,
        catalog: &schema,
    };
    let code = RecoveryCode::parse(material).map_err(err)?;
    let frozen = BackupPreview::read_from(&mut Cursor::new(raw), &policy, parent).map_err(err)?;
    let verified = frozen.verify(&code, &policy, parent)
        .map_err(|e| format!("备份解密和结构核对失败：{e}"))?;
    let p = grant.profile().clone();
    let (
        accounts,
        source_files,
        cash_checks,
        holding_checks,
        liability_events,
        liability_history_events,
        liability_cash_binding_events,
        trade_cash_binding_events,
        fund_holding_disclosures,
        direct_holding_snapshots,
        fund_overlap_caches,
    ) = verified
        .validate_domain(|db| Ok(audit(db, &p, now)))
        .map_err(err)??;
    let token = KeyId::generate().map_err(err)?.to_string();
    let research = verified
        .validate_domain(|db| Ok(research_summary(db)))
        .map_err(err)??;
    let target = parent.join(&token);
    let preview = Preview {
        token: token.clone(),
        authority: p.authority.clone(),
        principal: p.user_id.clone(),
        target: target.display().to_string(),
        manifest: verified.manifest().clone(),
        accounts,
        source_files,
        cash_checks,
        holding_checks,
        liability_events,
        liability_history_events,
        liability_cash_binding_events,
        trade_cash_binding_events,
        fund_holding_disclosures,
        direct_holding_snapshots,
        fund_overlap_caches,
        research,
    };
    Ok((
        Pending {
            verified,
            token,
            target,
            profile: p,
        },
        preview,
    ))
}
impl Pending {
    pub fn confirm<K: KeyRepository>(
        self,
        token: &str,
        grant: &LocalGrant,
        keys: Arc<K>,
        now: i64,
    ) -> Result<(Ledger<K>, Workspace), String> {
        if self.token != token || self.profile.key() != grant.profile().key() {
            return Err("恢复预览已失效或身份不同".into());
        }
        let vault = self
            .verified
            .restore_to_new(&self.target, keys, |db| {
                audit(db, &self.profile, now)
                    .map(|_| ())
                    .map_err(|_| VaultError::InvalidVault)
            })
            .map_err(err)?;
        let workspace = Workspace {
            id: self.token,
            location: self.target.display().to_string(),
        };
        let mut ledger = finish_open(vault, grant)?;
        ledger.recovery_readonly = true;
        for a in ledger.accounts()? {
            ledger.read(&a.id, now)?;
        }
        Ok((ledger, workspace))
    }
}
pub(crate) fn finish_open<K: KeyRepository>(
    mut vault: ManagedVault<K>,
    grant: &LocalGrant,
) -> Result<Ledger<K>, String> {
    bound(vault.database(), grant.profile())?;
    vault
        .database()
        .migrate(&financial_migrations())
        .map_err(err)?;
    Ledger::initialize(
        vault,
        grant.profile().user_id.clone(),
        "human-identity-finance-v1",
    )
}
pub fn list(parent: &Path) -> Result<Vec<Workspace>, String> {
    if !parent.exists() {
        return Ok(vec![]);
    }
    let mut out = vec![];
    for entry in std::fs::read_dir(parent).map_err(err)? {
        let e = entry.map_err(err)?;
        let id = e.file_name().to_string_lossy().to_string();
        if nanfeng_core::identity::valid_id(&id)
            && e.file_type().map_err(err)?.is_dir()
            && e.path().join("initialized.json").is_file()
            && e.path().join("heads/00000000000000000001.json").is_file()
        {
            out.push(Workspace {
                id,
                location: e.path().display().to_string(),
            });
        }
    }
    out.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(out)
}
pub fn open<K: KeyRepository>(
    parent: &Path,
    id: &str,
    grant: &LocalGrant,
    keys: Arc<K>,
    now: i64,
) -> Result<Ledger<K>, String> {
    if !nanfeng_core::identity::valid_id(id) {
        return Err("恢复工作区标识无效".into());
    }
    let target = parent.join(id);
    if !std::fs::symlink_metadata(&target)
        .map_err(err)?
        .file_type()
        .is_dir()
    {
        return Err("恢复工作区目录无效".into());
    }
    let mut vault = ManagedVault::open(&target, keys).map_err(err)?;
    audit(vault.database(), grant.profile(), now)?;
    let mut ledger = finish_open(vault, grant)?;
    ledger.recovery_readonly = true;
    Ok(ledger)
}
