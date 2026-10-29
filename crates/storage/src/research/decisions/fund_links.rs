//! Fund confirmations are linked as their own reversible source, never as trades.
use super::*;
use nanfeng_core::{
    fund_orders::{FundOrder, FundOrderConfirmation, OrderLifecycle},
    securities::InstrumentKind,
};
use rusqlite::params;
use std::collections::{BTreeMap, BTreeSet};

pub const SCHEMA: &str = include_str!("fund_links.sql");

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Kind {
    Attach { confirmation_ids: Vec<String> },
    Withdraw { target: String },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Draft {
    pub decision_id: String,
    pub kind: Kind,
    pub retrospective: bool,
    pub reason: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub purchase_tranche: Option<u8>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Cursor {
    pub orders: i64,
    pub confirmations: i64,
    pub terminations: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct FundSource {
    pub order: FundOrder,
    pub confirmation: FundOrderConfirmation,
    pub proof: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Preview {
    pub token: String,
    pub owner: String,
    pub prepared_ms: i64,
    pub draft: Draft,
    pub decision_count: usize,
    pub link_count: usize,
    pub metadata_fingerprint: String,
    pub cursor: Cursor,
    pub sources: Vec<FundSource>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Saved {
    pub id: String,
    pub owner: String,
    pub created_ms: i64,
    pub preview: Preview,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FundState {
    pub source: FundSource,
    pub financially_active: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LinkView {
    pub saved: Saved,
    pub withdrawn: bool,
    pub confirmations: Vec<FundState>,
    pub original: Option<core::FundActual>,
    pub current: Option<core::FundActual>,
    pub issues: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct View {
    pub cursor: Cursor,
    pub links: Vec<LinkView>,
}

pub(super) fn cursor(db: &EncryptedDatabase) -> Result<Cursor, String> {
    db.read(|cn| {
        let count = |table: &str| -> rusqlite::Result<i64> {
            cn.query_row(
                &format!("SELECT COALESCE(max(rowid),0) FROM {table}"),
                [],
                |r| r.get(0),
            )
        };
        Ok(Cursor {
            orders: count("fund_orders")?,
            confirmations: count("fund_order_confirmations")?,
            terminations: crate::fund_orders::termination_end(cn)
                .map_err(|_| rusqlite::Error::InvalidQuery)?,
        })
    })
    .map_err(err)
}

fn ids(cn: &rusqlite::Connection, table: &str, end: i64) -> Result<BTreeSet<String>, String> {
    cn.prepare(&format!("SELECT id FROM {table} WHERE rowid<=?1"))
        .map_err(err)?
        .query_map([end], |r| r.get(0))
        .map_err(err)?
        .collect::<Result<_, _>>()
        .map_err(err)
}

pub(super) fn is_fund_unit(
    db: &EncryptedDatabase,
    catalog: &str,
    fund: &str,
) -> Result<bool, String> {
    let is_unit = db
        .read(|cn| {
            Ok((|| -> Result<_, String> {
                let book = crate::securities::load_book(cn, catalog).map_err(err)?;
                Ok(book.snapshot().instruments.iter().any(|instrument| {
                    instrument.id == fund && instrument.kind == InstrumentKind::FundUnit
                }))
            })())
        })
        .map_err(err)??;
    Ok(is_unit)
}

fn fund_is_unit(db: &EncryptedDatabase, catalog: &str, fund: &str) -> Result<(), String> {
    is_fund_unit(db, catalog, fund)?
        .then_some(())
        .ok_or_else(|| "基金执行关联只接受精确 FundUnit 身份".into())
}

fn occupancy(history: &[Saved]) -> Result<BTreeMap<String, String>, String> {
    let mut occupied = BTreeMap::new();
    let mut live = BTreeSet::new();
    for saved in history {
        match &saved.preview.draft.kind {
            Kind::Attach { confirmation_ids } => {
                if !live.insert(saved.id.clone()) {
                    return Err("重复基金执行关联".into());
                }
                for id in confirmation_ids {
                    if occupied.insert(id.clone(), saved.id.clone()).is_some() {
                        return Err("同一基金确认已有有效关联".into());
                    }
                }
            }
            Kind::Withdraw { target } => {
                if !live.remove(target) {
                    return Err("基金关联不存在、已撤回或不是关联记录".into());
                }
                let original = history
                    .iter()
                    .find(|saved| &saved.id == target)
                    .ok_or("撤回目标不存在")?;
                if original.preview.draft.decision_id != saved.preview.draft.decision_id {
                    return Err("撤回目标不属于此决定版本".into());
                }
                occupied.retain(|_, link| link != target);
            }
        }
    }
    Ok(occupied)
}

fn validate_purchase_tranche(
    draft: &Draft,
    staged_purchase: Option<&core::staged_purchase::Rule>,
) -> Result<(), String> {
    let Some(tranche) = draft.purchase_tranche else {
        return Ok(());
    };
    let count = staged_purchase.map_or(0, |rule| rule.tranches.len());
    if !matches!(draft.kind, Kind::Attach { .. }) || tranche == 0 || usize::from(tranche) > count {
        return Err("基金批次仅可用于关联，且必须属于该精确决定版本的分批规则".into());
    }
    Ok(())
}

fn sources(
    db: &EncryptedDatabase,
    owner: &str,
    draft: &Draft,
    decision: &super::Frozen,
    history: &[Saved],
    prefix: &Cursor,
    now: i64,
) -> Result<Vec<FundSource>, String> {
    if decision.owner != owner
        || decision.created_ms > now
        || now > MAX_TIME_MS
        || draft.reason.trim().is_empty()
        || draft.reason.len() > 8192
    {
        return Err("基金关联身份、时点或理由无效".into());
    }
    fund_is_unit(db, &decision.draft.catalog, &decision.draft.instrument)?;
    let occupied = occupancy(history)?;
    validate_purchase_tranche(draft, decision.draft.body.staged_purchase.as_ref())?;
    match &draft.kind {
        Kind::Withdraw { target } => {
            let original = history
                .iter()
                .find(|saved| &saved.id == target)
                .ok_or("撤回目标不存在")?;
            if original.preview.draft.decision_id != draft.decision_id
                || !matches!(original.preview.draft.kind, Kind::Attach { .. })
                || history.iter().any(|saved| matches!(&saved.preview.draft.kind, Kind::Withdraw { target: t } if t == target))
            {
                return Err("撤回目标不属于此版本或已经撤回".into());
            }
            Ok(vec![])
        }
        Kind::Attach { confirmation_ids } => {
            if confirmation_ids.is_empty() || confirmation_ids.len() > 100 {
                return Err("基金关联须选择1至100笔确认".into());
            }
            let current = cursor(db)?;
            if prefix.orders < 0
                || prefix.confirmations < 0
                || prefix.terminations < 0
                || prefix.orders > current.orders
                || prefix.confirmations > current.confirmations
                || prefix.terminations > current.terminations
            {
                return Err("基金确认来源前缀无效".into());
            }
            let selected: Vec<FundSource> = db
                .read(|cn| {
                    Ok((|| -> Result<_, String> {
                        let (mut orders, mut confirmations) =
                            crate::fund_orders::list_connection(cn).map_err(err)?;
                        let order_ids = ids(cn, "fund_orders", prefix.orders)?;
                        let confirmation_rows =
                            ids(cn, "fund_order_confirmations", prefix.confirmations)?;
                        orders.retain(|order| order_ids.contains(&order.id));
                        confirmations
                            .retain(|confirmation| confirmation_rows.contains(&confirmation.id));
                        let terminations =
                            crate::fund_orders::terminations_connection(cn, prefix.terminations)
                                .map_err(err)?;
                        let lifecycle = nanfeng_core::fund_orders::lifecycle_at_known(
                            &orders,
                            &confirmations,
                            &terminations,
                            now,
                            now,
                        )
                        .map_err(err)?;
                        let mut rows = Vec::new();
                        for id in confirmation_ids {
                            if occupied.contains_key(id) {
                                return Err("同一基金确认已有有效关联，请先撤回错误关联".into());
                            }
                            let confirmation = confirmations
                                .iter()
                                .find(|confirmation| &confirmation.id == id)
                                .ok_or("基金确认不存在或不在冻结前缀")?
                                .clone();
                            let order = orders
                                .iter()
                                .find(|order| order.id == confirmation.order_id)
                                .ok_or("基金确认缺订单")?
                                .clone();
                            if !matches!(lifecycle.get(&order.id), Some(OrderLifecycle::Confirmed))
                            {
                                return Err("基金订单未确认或已终止".into());
                            }
                            rows.push((order, confirmation));
                        }
                        core::validate_fund_execution(
                            &decision.draft.body,
                            owner,
                            &decision.draft.account,
                            &decision.draft.catalog,
                            &decision.draft.instrument,
                            decision.created_ms,
                            &rows,
                            draft.retrospective,
                        )?;
                        rows.into_iter()
                            .map(|(order, confirmation)| {
                                Ok(FundSource {
                                    proof: bytes_hash(&bytes(&(
                                        &order.source_fingerprint,
                                        &confirmation.evidence_fingerprint,
                                    ))?),
                                    order,
                                    confirmation,
                                })
                            })
                            .collect()
                    })())
                })
                .map_err(err)??;
            let mut unique = BTreeSet::new();
            if selected
                .iter()
                .any(|source: &FundSource| !unique.insert(source.confirmation.id.clone()))
            {
                return Err("基金确认重复".into());
            }
            Ok(selected)
        }
    }
}

pub(super) fn history(
    db: &EncryptedDatabase,
    owner: &str,
    decisions: &[super::Frozen],
) -> Result<Vec<Saved>, String> {
    if !super::exists(db, "investment_fund_execution_links")? {
        return Ok(vec![]);
    }
    let rows: Vec<(String, String, String, Vec<u8>, String)> = db.read(|cn| {
        cn.prepare("SELECT id,owner,decision_id,body,sha256 FROM investment_fund_execution_links ORDER BY rowid")?
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)))?
            .collect()
    }).map_err(err)?;
    let mut result = Vec::new();
    for (id, binding, decision_id, body, sha) in rows {
        let saved: Saved = serde_json::from_slice(&body).map_err(crate::parser_feedback::readback)?;
        let preview = &saved.preview;
        if saved.id != id
            || saved.owner != owner
            || binding != owner
            || preview.owner != owner
            || preview.draft.decision_id != decision_id
            || bytes(&saved)? != body
            || bytes_hash(&body) != sha
            || preview.prepared_ms < 1
            || saved.created_ms < preview.prepared_ms
            || saved.created_ms > MAX_TIME_MS
            || saved.created_ms - preview.prepared_ms > 300000
            || preview.decision_count > decisions.len()
            || preview.link_count != result.len()
        {
            return Err("基金执行关联绑定、版本或时点损坏".into());
        }
        let decision = decisions[..preview.decision_count]
            .iter()
            .find(|decision| decision.id == decision_id)
            .ok_or("基金执行关联原决定不存在")?;
        if hash(&(&decisions[..preview.decision_count], &result))? != preview.metadata_fingerprint
            || bytes(&sources(
                db,
                owner,
                &preview.draft,
                decision,
                &result,
                &preview.cursor,
                preview.prepared_ms,
            )?)? != bytes(&preview.sources)?
        {
            return Err("基金执行关联原来源重放不一致".into());
        }
        result.push(saved);
    }
    occupancy(&result)?;
    Ok(result)
}

pub(super) fn project(
    db: &EncryptedDatabase,
    owner: &str,
    now: i64,
    decisions: &[super::Frozen],
    history: &[Saved],
    prefix: &Cursor,
) -> Result<View, String> {
    let latest = cursor(db)?;
    if prefix.orders < 0
        || prefix.confirmations < 0
        || prefix.terminations < 0
        || prefix.orders > latest.orders
        || prefix.confirmations > latest.confirmations
        || prefix.terminations > latest.terminations
    {
        return Err("基金确认来源前缀无效".into());
    }
    let occupied = occupancy(history)?;
    let mut links = Vec::new();
    for saved in history.iter().cloned() {
        let decision = decisions
            .iter()
            .find(|decision| decision.id == saved.preview.draft.decision_id)
            .ok_or("基金关联决定不存在")?;
        let withdrawn = matches!(&saved.preview.draft.kind, Kind::Attach { confirmation_ids } if confirmation_ids.iter().all(|id| occupied.get(id) != Some(&saved.id)));
        let active = sources(db, owner, &saved.preview.draft, decision, &[], prefix, now).ok();
        let active_ids: BTreeSet<String> = active
            .unwrap_or_default()
            .into_iter()
            .map(|source| source.confirmation.id)
            .collect();
        let mut original = Vec::new();
        let mut current_sources = Vec::new();
        let mut states = Vec::new();
        for source in &saved.preview.sources {
            let financially_active = active_ids.contains(&source.confirmation.id);
            original.push((source.order.clone(), source.confirmation.clone()));
            if !withdrawn && financially_active {
                current_sources.push((source.order.clone(), source.confirmation.clone()));
            }
            states.push(FundState {
                source: source.clone(),
                financially_active,
            });
        }
        let mut issues = Vec::new();
        let original = core::summarize_fund_execution(&original)
            .map_err(|e| issues.push(e))
            .ok();
        let current = core::summarize_fund_execution(&current_sources)
            .map_err(|e| issues.push(e))
            .ok();
        links.push(LinkView {
            saved,
            withdrawn,
            confirmations: states,
            original,
            current,
            issues,
        });
    }
    Ok(View {
        cursor: prefix.clone(),
        links,
    })
}

pub(super) fn view(db: &EncryptedDatabase, owner: &str, now: i64) -> Result<View, String> {
    let decisions = super::history(db, owner)?;
    let history = history(db, owner, &decisions)?;
    let current = cursor(db)?;
    project(db, owner, now, &decisions, &history, &current)
}

pub(super) fn matches(cn: &rusqlite::Connection, prefix: &Cursor) -> rusqlite::Result<bool> {
    let count = |table: &str| {
        cn.query_row(
            &format!("SELECT COALESCE(max(rowid),0) FROM {table}"),
            [],
            |r| r.get::<_, i64>(0),
        )
    };
    let current = Cursor {
        orders: count("fund_orders")?,
        confirmations: count("fund_order_confirmations")?,
        terminations: crate::fund_orders::termination_end(cn)
            .map_err(|_| rusqlite::Error::InvalidQuery)?,
    };
    Ok(&current == prefix)
}

impl<K: KeyRepository> Ledger<K> {
    pub fn typed_decision_fund_execution_choices(
        &mut self,
        decision_id: &str,
        now: i64,
    ) -> Result<Vec<FundSource>, String> {
        let decisions = super::history(self.vault.database(), &self.owner)?;
        let decision = decisions
            .iter()
            .find(|decision| decision.id == decision_id)
            .ok_or("决定不存在")?;
        let history = history(self.vault.database(), &self.owner, &decisions)?;
        let prefix = cursor(self.vault.database())?;
        let confirmation_ids = db_confirmation_ids(self.vault.database(), &prefix)?;
        let occupied = occupancy(&history)?;
        let mut choices = Vec::new();
        for confirmation_id in confirmation_ids {
            if occupied.contains_key(&confirmation_id) {
                continue;
            }
            let draft = Draft {
                decision_id: decision_id.into(),
                kind: Kind::Attach {
                    confirmation_ids: vec![confirmation_id],
                },
                retrospective: true,
                reason: "只读列出已确认基金执行来源".into(),
                purchase_tranche: None,
            };
            if let Ok(mut matching) = sources(
                self.vault.database(),
                &self.owner,
                &draft,
                decision,
                &history,
                &prefix,
                now,
            ) {
                choices.append(&mut matching);
            }
        }
        Ok(choices)
    }

    pub fn typed_decision_fund_execution_view(&mut self, now: i64) -> Result<View, String> {
        view(self.vault.database(), &self.owner, now)
    }

    pub fn prepare_fund_execution_link(
        &mut self,
        draft: Draft,
        now: i64,
    ) -> Result<Preview, String> {
        self.financial_writable()?;
        let decisions = super::history(self.vault.database(), &self.owner)?;
        let history = history(self.vault.database(), &self.owner, &decisions)?;
        let decision = decisions
            .iter()
            .find(|decision| decision.id == draft.decision_id)
            .ok_or("决定不存在")?;
        let prefix = cursor(self.vault.database())?;
        let sources = sources(
            self.vault.database(),
            &self.owner,
            &draft,
            decision,
            &history,
            &prefix,
            now,
        )?;
        Ok(Preview {
            token: id()?,
            owner: self.owner.clone(),
            prepared_ms: now,
            draft,
            decision_count: decisions.len(),
            link_count: history.len(),
            metadata_fingerprint: hash(&(&decisions, &history))?,
            cursor: prefix,
            sources,
        })
    }

    pub fn finish_fund_execution_link(
        &mut self,
        preview: &Preview,
        publish: bool,
        now: i64,
    ) -> Result<Option<Saved>, String> {
        self.financial_writable()?;
        if preview.owner != self.owner
            || preview.prepared_ms < 1
            || now < preview.prepared_ms
            || now > MAX_TIME_MS
            || now - preview.prepared_ms > 300000
        {
            return Err("基金执行关联预览身份、时点或有效期无效".into());
        }
        if !publish {
            return Ok(None);
        }
        let decisions = super::history(self.vault.database(), &self.owner)?;
        let history = history(self.vault.database(), &self.owner, &decisions)?;
        if preview.decision_count != decisions.len()
            || preview.link_count != history.len()
            || preview.metadata_fingerprint != hash(&(&decisions, &history))?
        {
            return Err("决定或基金执行关联已有变化，请重新预览".into());
        }
        let decision = decisions
            .iter()
            .find(|decision| decision.id == preview.draft.decision_id)
            .ok_or("决定不存在")?;
        let current = cursor(self.vault.database())?;
        if bytes(&sources(
            self.vault.database(),
            &self.owner,
            &preview.draft,
            decision,
            &history,
            &current,
            now,
        )?)? != bytes(&preview.sources)?
            || bytes(&sources(
                self.vault.database(),
                &self.owner,
                &preview.draft,
                decision,
                &history,
                &preview.cursor,
                preview.prepared_ms,
            )?)? != bytes(&preview.sources)?
        {
            return Err("基金确认来源或当前终止状态已变化".into());
        }
        let saved = Saved {
            id: id()?,
            owner: self.owner.clone(),
            created_ms: now,
            preview: preview.clone(),
        };
        let body = bytes(&saved)?;
        self.vault
            .database()
            .write(|tx| {
                let decisions_count: i64 =
                    tx.query_row("SELECT count(*) FROM investment_decisions", [], |r| {
                        r.get(0)
                    })?;
                let links_count: i64 = tx.query_row(
                    "SELECT count(*) FROM investment_fund_execution_links",
                    [],
                    |r| r.get(0),
                )?;
                if decisions_count != preview.decision_count as i64
                    || links_count != preview.link_count as i64
                {
                    return Err(rusqlite::Error::InvalidQuery.into());
                }
                tx.execute(
                    "INSERT INTO investment_fund_execution_links VALUES(?1,?2,?3,?4,?5)",
                    params![
                        saved.id,
                        saved.owner,
                        preview.draft.decision_id,
                        body,
                        bytes_hash(&body)
                    ],
                )?;
                Ok(())
            })
            .map_err(err)?;
        Ok(Some(saved))
    }
}

fn db_confirmation_ids(db: &EncryptedDatabase, prefix: &Cursor) -> Result<Vec<String>, String> {
    db.read(|cn| {
        cn.prepare("SELECT id FROM fund_order_confirmations WHERE rowid<=?1 ORDER BY rowid")?
            .query_map([prefix.confirmations], |r| r.get(0))?
            .collect()
    })
    .map_err(err)
}

/// Lists only the currently eligible, unoccupied confirmations for a FundUnit
/// decision.  This is the same validator used by the human link preview; the
/// caller may surface IDs for review but must never infer an association.
pub(super) fn unallocated_active_confirmation_ids(
    db: &EncryptedDatabase,
    owner: &str,
    decision: &super::Frozen,
    view: &View,
    now: i64,
) -> Result<Option<Vec<String>>, String> {
    if !is_fund_unit(db, &decision.draft.catalog, &decision.draft.instrument)? {
        return Ok(None);
    }
    if decision.draft.body.stage != nanfeng_core::research::DecisionStage::Decision
        || core::direction(&decision.draft.body.action).is_none()
    {
        return Ok(Some(vec![]));
    }
    let occupied: BTreeSet<_> = view
        .links
        .iter()
        .filter(|link| !link.withdrawn)
        .flat_map(|link| link.confirmations.iter())
        .filter(|state| state.financially_active)
        .map(|state| state.source.confirmation.id.clone())
        .collect();
    let mut result = Vec::new();
    for confirmation_id in db_confirmation_ids(db, &view.cursor)? {
        if occupied.contains(&confirmation_id) {
            continue;
        }
        let draft = Draft {
            decision_id: decision.id.clone(),
            kind: Kind::Attach {
                confirmation_ids: vec![confirmation_id.clone()],
            },
            retrospective: true,
            reason: "只读列出已确认基金执行来源".into(),
            purchase_tranche: None,
        };
        if sources(db, owner, &draft, decision, &[], &view.cursor, now).is_ok() {
            result.push(confirmation_id);
        }
    }
    Ok(Some(result))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vault::{DatabaseKey, Migration};
    use nanfeng_core::securities::{IdentityEvidence, Instrument, LocalCatalog};

    fn id(n: u32) -> String {
        format!("{n:032x}")
    }

    fn saved(id_value: &str, kind: Kind) -> Saved {
        Saved {
            id: id_value.into(),
            owner: id(1),
            created_ms: 20,
            preview: Preview {
                token: id(9),
                owner: id(1),
                prepared_ms: 10,
                draft: Draft {
                    decision_id: id(2),
                    kind,
                    retrospective: false,
                    reason: "synthetic reversible fund attribution".into(),
                    purchase_tranche: None,
                },
                decision_count: 1,
                link_count: 0,
                metadata_fingerprint: "a".repeat(64),
                cursor: Cursor {
                    orders: 0,
                    confirmations: 0,
                    terminations: 0,
                },
                sources: vec![],
            },
        }
    }

    #[test]
    fn fund_links_require_exact_fund_unit_identity_and_keep_confirmations_reversible() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("fund-links.db");
        let mut db =
            EncryptedDatabase::create(&path, Some(&DatabaseKey::from_bytes([7; 32]))).unwrap();
        db.migrate(&[Migration {
            version: 1,
            name: "securities",
            sql: crate::securities::SCHEMA,
        }])
        .unwrap();
        crate::securities::create_catalog(
            &mut db,
            LocalCatalog {
                id: id(3),
                label: "synthetic fund catalog".into(),
            },
        )
        .unwrap();
        crate::securities::save_evidence(
            &mut db,
            IdentityEvidence {
                catalog: id(3),
                id: id(4),
                source: "fixture".into(),
                record_key: "fund-unit".into(),
                source_version: "v1".into(),
                raw: vec![1],
                recorded_ms: 1,
            },
        )
        .unwrap();
        crate::securities::save_instrument(
            &mut db,
            Instrument {
                catalog: id(3),
                id: id(5),
                kind: InstrumentKind::FundUnit,
                name: "synthetic fund unit".into(),
                evidence: id(4),
                recorded_ms: 1,
            },
        )
        .unwrap();
        crate::securities::save_instrument(
            &mut db,
            Instrument {
                catalog: id(3),
                id: id(6),
                kind: InstrumentKind::Stock,
                name: "synthetic stock".into(),
                evidence: id(4),
                recorded_ms: 1,
            },
        )
        .unwrap();
        assert!(fund_is_unit(&db, &id(3), &id(5)).is_ok());
        assert!(fund_is_unit(&db, &id(3), &id(6)).is_err());

        let attach = saved(
            &id(10),
            Kind::Attach {
                confirmation_ids: vec![id(11)],
            },
        );
        let withdraw = saved(
            &id(12),
            Kind::Withdraw {
                target: attach.id.clone(),
            },
        );
        assert!(occupancy(&[attach.clone()]).unwrap().contains_key(&id(11)));
        assert!(occupancy(&[attach.clone(), withdraw]).unwrap().is_empty());
        assert!(
            occupancy(&[
                attach.clone(),
                saved(
                    &id(13),
                    Kind::Attach {
                        confirmation_ids: vec![id(11)]
                    }
                )
            ])
            .is_err()
        );
    }

    #[test]
    fn fund_link_tranche_is_explicit_attach_only_and_bounded_by_this_decision() {
        let decimal = |value: &str| value.parse().unwrap();
        let rule = core::staged_purchase::Rule {
            version: core::staged_purchase::VERSION.into(),
            tranches: vec![
                core::staged_purchase::Tranche {
                    allocation: decimal("0.5"),
                    max_price: decimal("1"),
                    condition: "first".into(),
                },
                core::staged_purchase::Tranche {
                    allocation: decimal("0.5"),
                    max_price: decimal("2"),
                    condition: "second".into(),
                },
            ],
        };
        let mut draft = Draft {
            decision_id: id(2),
            kind: Kind::Attach {
                confirmation_ids: vec![id(11)],
            },
            retrospective: false,
            reason: "synthetic explicit tranche".into(),
            purchase_tranche: Some(1),
        };
        assert!(validate_purchase_tranche(&draft, Some(&rule)).is_ok());
        draft.purchase_tranche = Some(3);
        assert!(validate_purchase_tranche(&draft, Some(&rule)).is_err());
        draft.purchase_tranche = Some(1);
        draft.kind = Kind::Withdraw { target: id(10) };
        assert!(validate_purchase_tranche(&draft, Some(&rule)).is_err());
        draft.purchase_tranche = None;
        assert!(validate_purchase_tranche(&draft, None).is_ok());
    }

    #[test]
    fn legacy_review_prefix_stays_byte_stable_without_a_fund_cursor() {
        let legacy = serde_json::json!({
            "decisions": 1,
            "links": 2,
            "trades": 3,
            "known_ms": 4,
        });
        let prefix: super::super::links::review::Prefix =
            serde_json::from_value(legacy.clone()).unwrap();
        assert!(prefix.fund.is_none());
        assert_eq!(serde_json::to_value(prefix).unwrap(), legacy);
    }

    #[test]
    fn fund_review_prefix_freezes_its_own_link_and_source_cursors() {
        let wire = serde_json::json!({
            "decisions": 1,
            "links": 2,
            "trades": 3,
            "known_ms": 4,
            "fund": {
                "links": 5,
                "cursor": {"orders": 6, "confirmations": 7, "terminations": 8},
            },
        });
        let prefix: super::super::links::review::Prefix =
            serde_json::from_value(wire.clone()).unwrap();
        let fund = prefix.fund.as_ref().unwrap();
        assert_eq!(fund.links, 5);
        assert_eq!(
            fund.cursor,
            Cursor {
                orders: 6,
                confirmations: 7,
                terminations: 8
            }
        );
        assert_eq!(serde_json::to_value(prefix).unwrap(), wire);
    }
}
