//! Reversible associations never write or replace a financial execution.
use super::*;
use nanfeng_core::decimal::DecimalValue as D;
use nanfeng_core::trade_executions::active_at;
use std::collections::{BTreeMap, BTreeSet};
pub mod review;
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Kind {
    Attach { trade_ids: Vec<String> },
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
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TradeSource {
    pub trade: TradeExecution,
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
    pub trade_cursor: i64,
    pub sources: Vec<TradeSource>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Saved {
    pub id: String,
    pub owner: String,
    pub created_ms: i64,
    pub preview: Preview,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TradeState {
    pub source: TradeSource,
    pub financially_active: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LinkView {
    pub saved: Saved,
    pub withdrawn: bool,
    pub trades: Vec<TradeState>,
    pub original: Option<core::Actual>,
    pub current: Option<core::Actual>,
    pub issues: Vec<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ExecutionSummary {
    pub decision_id: String,
    pub current: Option<core::Actual>,
    pub current_trade_ids: Vec<String>,
    pub issues: Vec<String>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CoverageStatus {
    NotApplicable,
    Unplanned,
    Underfilled,
    Exact,
    Overfilled,
    Unavailable,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MetricCoverage {
    pub planned: Option<D>,
    pub actual: Option<D>,
    pub status: CoverageStatus,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExecutionCoverage {
    pub decision_id: String,
    pub quantity: MetricCoverage,
    pub amount: MetricCoverage,
    pub unallocated_active_trade_ids: Vec<String>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FundExecutionSummary {
    pub decision_id: String,
    pub current: Option<core::FundActual>,
    pub current_confirmation_ids: Vec<String>,
    pub issues: Vec<String>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FundExecutionCoverage {
    pub decision_id: String,
    pub shares: MetricCoverage,
    pub value: MetricCoverage,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unallocated_active_confirmation_ids: Vec<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct View {
    pub decisions: Vec<super::Frozen>,
    pub links: Vec<LinkView>,
    pub summaries: Vec<ExecutionSummary>,
    pub coverage: Vec<ExecutionCoverage>,
    pub fund_links: Vec<fund_links::LinkView>,
    pub fund_summaries: Vec<FundExecutionSummary>,
    pub fund_coverage: Vec<FundExecutionCoverage>,
    pub staged_purchases: Vec<StagedPurchaseBudget>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StagedPurchaseBudget {
    pub decision_id: String,
    pub rows: Vec<core::staged_purchase::Budget>,
    pub execution: Vec<TrancheExecution>,
    pub unassigned_trade_ids: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fund_execution: Vec<FundTrancheExecution>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unassigned_fund_execution: Option<UnassignedFundExecution>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnassignedFundExecution {
    pub current: Option<core::FundActual>,
    pub coverage: FundExecutionCoverage,
    pub current_confirmation_ids: Vec<String>,
}

#[cfg(test)]
fn unassigned_fund_execution(
    summary: &FundExecutionSummary,
    coverage: &FundExecutionCoverage,
) -> UnassignedFundExecution {
    UnassignedFundExecution {
        current: summary.current.clone(),
        coverage: coverage.clone(),
        current_confirmation_ids: summary.current_confirmation_ids.clone(),
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrancheExecution {
    pub tranche: u8,
    pub amount: MetricCoverage,
    pub current: Option<core::Actual>,
    pub current_trade_ids: Vec<String>,
    pub above_price_cap_trade_ids: Vec<String>,
    pub issues: Vec<String>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FundTrancheExecution {
    pub tranche: u8,
    pub value: MetricCoverage,
    pub current: Option<core::FundActual>,
    pub current_confirmation_ids: Vec<String>,
    pub above_nav_cap_confirmation_ids: Vec<String>,
    pub issues: Vec<String>,
}

fn staged_execution(
    decision: &super::Frozen,
    rows: &[core::staged_purchase::Budget],
    links: &[LinkView],
) -> (Vec<TrancheExecution>, Vec<String>) {
    let mut assigned = vec![Vec::new(); rows.len()];
    let mut unassigned = Vec::new();
    for link in links
        .iter()
        .filter(|link| link.saved.preview.draft.decision_id == decision.id && !link.withdrawn)
    {
        for state in link.trades.iter().filter(|state| state.financially_active) {
            if let Some(tranche) = link.saved.preview.draft.purchase_tranche {
                // The immutable link audit validated this one-based index against this version.
                assigned[usize::from(tranche) - 1].push(state.source.trade.clone());
            } else {
                unassigned.push(state.source.trade.id.clone());
            }
        }
    }
    let execution = rows
        .iter()
        .zip(assigned)
        .enumerate()
        .map(|(index, (row, trades))| {
            let mut issues = vec![];
            let current = core::summarize(&trades, &decision.draft.body.currency)
                .map_err(|reason| issues.push(reason))
                .ok();
            TrancheExecution {
                tranche: (index + 1) as u8,
                amount: metric_coverage(
                    Some(row.amount),
                    current.as_ref().map(|value| value.gross),
                    decision.draft.body.stage == nanfeng_core::research::DecisionStage::Decision,
                ),
                current,
                current_trade_ids: trades.iter().map(|trade| trade.id.clone()).collect(),
                above_price_cap_trade_ids: trades
                    .iter()
                    .filter(|trade| {
                        core::staged_purchase::exceeds_price_cap(
                            trade.execution_price,
                            row.max_price,
                        )
                    })
                    .map(|trade| trade.id.clone())
                    .collect(),
                issues,
            }
        })
        .collect();
    (execution, unassigned)
}
fn staged_fund_execution(
    decision: &super::Frozen,
    rows: &[core::staged_purchase::Budget],
    links: &[fund_links::LinkView],
) -> (Vec<FundTrancheExecution>, Option<UnassignedFundExecution>) {
    let mut assigned = vec![Vec::new(); rows.len()];
    let mut unassigned = Vec::new();
    for link in links
        .iter()
        .filter(|link| link.saved.preview.draft.decision_id == decision.id && !link.withdrawn)
    {
        for state in link
            .confirmations
            .iter()
            .filter(|state| state.financially_active)
        {
            if let Some(tranche) = link.saved.preview.draft.purchase_tranche {
                assigned[usize::from(tranche) - 1].push((
                    state.source.order.clone(),
                    state.source.confirmation.clone(),
                ));
            } else {
                unassigned.push((
                    state.source.order.clone(),
                    state.source.confirmation.clone(),
                ));
            }
        }
    }
    let applicable = decision.draft.body.stage == nanfeng_core::research::DecisionStage::Decision;
    let execution = rows
        .iter()
        .zip(assigned)
        .enumerate()
        .map(|(index, (row, sources))| {
            let mut issues = vec![];
            let current = if sources.is_empty() {
                None
            } else {
                core::summarize_fund_execution(&sources)
                    .map_err(|reason| issues.push(reason))
                    .ok()
            };
            FundTrancheExecution {
                tranche: (index + 1) as u8,
                value: metric_coverage(
                    Some(row.amount),
                    current.as_ref().map(|value| value.value),
                    applicable,
                ),
                current: current.clone(),
                current_confirmation_ids: sources
                    .iter()
                    .map(|(_, confirmation)| confirmation.id.clone())
                    .collect(),
                above_nav_cap_confirmation_ids: sources
                    .iter()
                    .filter(|(_, confirmation)| {
                        confirmation.confirmed_nav.is_some_and(|nav| {
                            core::staged_purchase::exceeds_price_cap(nav, row.max_price)
                        })
                    })
                    .map(|(_, confirmation)| confirmation.id.clone())
                    .collect(),
                issues,
            }
        })
        .collect();
    let unassigned = if unassigned.is_empty() {
        None
    } else {
        let mut issues = vec![];
        let current = core::summarize_fund_execution(&unassigned)
            .map_err(|reason| issues.push(reason))
            .ok();
        let coverage = fund_execution_coverage(
            &decision.id,
            applicable,
            decision.draft.body.planned_quantity,
            decision.draft.body.planned_amount,
            current.as_ref(),
            vec![],
        );
        Some(UnassignedFundExecution {
            current,
            coverage,
            current_confirmation_ids: unassigned
                .iter()
                .map(|(_, confirmation)| confirmation.id.clone())
                .collect(),
        })
    };
    (execution, unassigned)
}
fn metric_coverage(planned: Option<D>, actual: Option<D>, applicable: bool) -> MetricCoverage {
    let status = if !applicable {
        CoverageStatus::NotApplicable
    } else if planned.is_none() {
        CoverageStatus::Unplanned
    } else if let (Some(planned), Some(actual)) = (planned, actual) {
        match actual.checked_sub_exact(planned) {
            Ok(difference) if difference.to_string() == "0" => CoverageStatus::Exact,
            Ok(difference) if difference.to_string().starts_with('-') => {
                CoverageStatus::Underfilled
            }
            Ok(_) => CoverageStatus::Overfilled,
            Err(_) => CoverageStatus::Unavailable,
        }
    } else {
        CoverageStatus::Unavailable
    };
    MetricCoverage {
        planned,
        actual,
        status,
    }
}
fn fund_execution_coverage(
    decision_id: &str,
    applicable: bool,
    planned_shares: Option<D>,
    planned_value: Option<D>,
    current: Option<&core::FundActual>,
    unallocated_active_confirmation_ids: Vec<String>,
) -> FundExecutionCoverage {
    FundExecutionCoverage {
        decision_id: decision_id.into(),
        shares: metric_coverage(
            planned_shares,
            current.map(|value| value.shares),
            applicable,
        ),
        value: metric_coverage(planned_value, current.map(|value| value.value), applicable),
        unallocated_active_confirmation_ids,
    }
}
fn execution_coverage(
    decision: &super::Frozen,
    current: Option<&core::Actual>,
    active: &[TradeExecution],
    occupied: &BTreeMap<String, String>,
) -> ExecutionCoverage {
    let applicable = decision.draft.body.stage == nanfeng_core::research::DecisionStage::Decision
        && core::direction(&decision.draft.body.action).is_some();
    let unallocated_active_trade_ids = if applicable {
        active
            .iter()
            .filter(|trade| {
                !occupied.contains_key(&trade.id)
                    && core::validate_execution(
                        &decision.draft.body,
                        &decision.owner,
                        &decision.draft.account,
                        &decision.draft.catalog,
                        &decision.draft.instrument,
                        decision.created_ms,
                        &[(*trade).clone()],
                        true,
                    )
                    .is_ok()
            })
            .map(|trade| trade.id.clone())
            .collect()
    } else {
        vec![]
    };
    ExecutionCoverage {
        decision_id: decision.id.clone(),
        quantity: metric_coverage(
            decision.draft.body.planned_quantity,
            current.map(|actual| actual.quantity),
            applicable,
        ),
        amount: metric_coverage(
            decision.draft.body.planned_amount,
            current.map(|actual| actual.gross),
            applicable,
        ),
        unallocated_active_trade_ids,
    }
}
fn cursor(db: &EncryptedDatabase) -> Result<i64, String> {
    db.read(|cn| {
        cn.query_row(
            "SELECT COALESCE(max(rowid),0) FROM trade_executions",
            [],
            |r| r.get(0),
        )
    })
    .map_err(err)
}
fn occupancy(h: &[Saved]) -> Result<BTreeMap<String, String>, String> {
    let mut occupied = BTreeMap::new();
    let mut live = BTreeSet::new();
    for s in h {
        match &s.preview.draft.kind {
            Kind::Attach { trade_ids } => {
                if !live.insert(s.id.clone()) {
                    return Err("重复执行关联".into());
                }
                for id in trade_ids {
                    if occupied.insert(id.clone(), s.id.clone()).is_some() {
                        return Err("同一整笔成交已有有效关联".into());
                    }
                }
            }
            Kind::Withdraw { target } => {
                if !live.remove(target) {
                    return Err("关联不存在、已撤回或不是关联记录".into());
                }
                let original = h.iter().find(|s| &s.id == target).ok_or("撤回目标不存在")?;
                if original.preview.draft.decision_id != s.preview.draft.decision_id {
                    return Err("撤回目标不属于此决定版本".into());
                }
                occupied.retain(|_, v| v != target);
            }
        }
    }
    Ok(occupied)
}
fn sources(
    db: &EncryptedDatabase,
    owner: &str,
    d: &Draft,
    decision: &super::Frozen,
    h: &[Saved],
    cutoff: i64,
    now: i64,
) -> Result<Vec<TradeSource>, String> {
    if decision.owner != owner
        || decision.created_ms > now
        || now > MAX_TIME_MS
        || d.reason.trim().is_empty()
        || d.reason.len() > 8192
    {
        return Err("关联身份、时点或理由无效".into());
    }
    let occupied = occupancy(h)?;
    if let Some(tranche) = d.purchase_tranche {
        let count = decision
            .draft
            .body
            .staged_purchase
            .as_ref()
            .map_or(0, |rule| rule.tranches.len());
        if !matches!(d.kind, Kind::Attach { .. }) || tranche == 0 || usize::from(tranche) > count {
            return Err("批次仅可用于关联，且必须属于该精确决定版本的分批规则".into());
        }
    }
    match &d.kind {
        Kind::Withdraw { target } => {
            let original = h.iter().find(|s| &s.id == target).ok_or("撤回目标不存在")?;
            if original.preview.draft.decision_id != d.decision_id
                || !matches!(original.preview.draft.kind, Kind::Attach { .. })
                || h.iter()
                    .any(|s| matches!(&s.preview.draft.kind,Kind::Withdraw{target:t} if t==target))
            {
                return Err("撤回目标不属于此版本或已经撤回".into());
            }
            Ok(vec![])
        }
        Kind::Attach { trade_ids } => {
            if cutoff < 0 || cutoff > cursor(db)? {
                return Err("成交来源前缀无效".into());
            }
            let all = super::trades(db, owner, &decision.draft.account, Some(cutoff))?;
            let active = active_at(&all, now, now).map_err(err)?;
            let mut selected = vec![];
            for id in trade_ids {
                if occupied.contains_key(id) {
                    return Err("同一整笔成交已有有效关联，请先撤回错误关联".into());
                }
                let t = active
                    .iter()
                    .find(|t| &t.id == id)
                    .ok_or("成交不存在、尚未发生或已经冲正")?;
                selected.push((*t).clone());
            }
            core::validate_execution(
                &decision.draft.body,
                owner,
                &decision.draft.account,
                &decision.draft.catalog,
                &decision.draft.instrument,
                decision.created_ms,
                &selected,
                d.retrospective,
            )?;
            selected
                .into_iter()
                .map(|trade| {
                    let proof = super::proof(db, owner, &trade)?;
                    Ok(TradeSource { trade, proof })
                })
                .collect()
        }
    }
}
pub(super) fn history(
    db: &EncryptedDatabase,
    owner: &str,
    decisions: &[super::Frozen],
) -> Result<Vec<Saved>, String> {
    if !exists(db, "investment_execution_links")? {
        return Ok(vec![]);
    }
    let rows:Vec<(String,String,String,Vec<u8>,String)>=db.read(|cn|cn.prepare("SELECT id,owner,decision_id,body,sha256 FROM investment_execution_links ORDER BY rowid")?.query_map([],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?)))?.collect()).map_err(err)?;
    let mut h: Vec<Saved> = vec![];
    for (id, binding, decision_id, b, sha) in rows {
        let s: Saved = serde_json::from_slice(&b).map_err(crate::parser_feedback::readback)?;
        let p = &s.preview;
        if s.id != id
            || s.owner != owner
            || binding != owner
            || p.owner != owner
            || p.draft.decision_id != decision_id
            || bytes(&s)? != b
            || bytes_hash(&b) != sha
            || p.prepared_ms < 1
            || s.created_ms < p.prepared_ms
            || s.created_ms > MAX_TIME_MS
            || s.created_ms - p.prepared_ms > 300000
            || p.decision_count > decisions.len()
            || p.link_count != h.len()
        {
            return Err("执行关联绑定、版本或时点损坏".into());
        }
        let prefix = &decisions[..p.decision_count];
        let decision = prefix
            .iter()
            .find(|d| d.id == decision_id)
            .ok_or("执行关联原决定不存在")?;
        if hash(&(prefix, &h))? != p.metadata_fingerprint
            || bytes(&sources(
                db,
                owner,
                &p.draft,
                decision,
                &h,
                p.trade_cursor,
                p.prepared_ms,
            )?)? != bytes(&p.sources)?
        {
            return Err("执行关联原来源重放不一致".into());
        }
        h.push(s);
    }
    occupancy(&h)?;
    Ok(h)
}
fn view(db: &EncryptedDatabase, owner: &str, now: i64) -> Result<View, String> {
    let decisions = super::history(db, owner)?;
    let h = history(db, owner, &decisions)?;
    project(db, owner, now, decisions, h, None)
}
fn project(
    db: &EncryptedDatabase,
    owner: &str,
    now: i64,
    decisions: Vec<super::Frozen>,
    h: Vec<Saved>,
    cutoff: Option<i64>,
) -> Result<View, String> {
    let fund_view = fund_links::view(db, owner, now)?;
    project_with_fund_view(db, owner, now, decisions, h, cutoff, fund_view)
}

fn project_with_fund_view(
    db: &EncryptedDatabase,
    owner: &str,
    now: i64,
    decisions: Vec<super::Frozen>,
    h: Vec<Saved>,
    cutoff: Option<i64>,
    fund_view: fund_links::View,
) -> Result<View, String> {
    let occupied = occupancy(&h)?;
    let mut accounts = BTreeMap::new();
    for d in &decisions {
        if !accounts.contains_key(&d.draft.account) {
            let all = super::trades(db, owner, &d.draft.account, cutoff)?;
            let active = active_at(&all, now, now)
                .map_err(err)?
                .into_iter()
                .cloned()
                .collect::<Vec<_>>();
            accounts.insert(d.draft.account.clone(), active);
        }
    }
    let mut links = vec![];
    let mut by_decision: BTreeMap<String, Vec<TradeExecution>> = BTreeMap::new();
    let mut funds_by_decision = BTreeMap::new();
    let mut fund_confirmation_ids = BTreeMap::new();
    for link in &fund_view.links {
        let decision_id = &link.saved.preview.draft.decision_id;
        if !link.withdrawn {
            for state in link
                .confirmations
                .iter()
                .filter(|state| state.financially_active)
            {
                funds_by_decision
                    .entry(decision_id.clone())
                    .or_insert_with(Vec::new)
                    .push((
                        state.source.order.clone(),
                        state.source.confirmation.clone(),
                    ));
                fund_confirmation_ids
                    .entry(decision_id.clone())
                    .or_insert_with(Vec::new)
                    .push(state.source.confirmation.id.clone());
            }
        }
    }
    for s in h {
        let decision = decisions
            .iter()
            .find(|d| d.id == s.preview.draft.decision_id)
            .ok_or("关联决定不存在")?;
        let active = &accounts[&decision.draft.account];
        let withdrawn = matches!(&s.preview.draft.kind,Kind::Attach{trade_ids} if trade_ids.iter().all(|id|occupied.get(id)!=Some(&s.id)));
        let mut current = vec![];
        let mut original = vec![];
        let mut states = vec![];
        for source in &s.preview.sources {
            let financially_active = active.iter().any(|trade| trade.id == source.trade.id);
            original.push(source.trade.clone());
            if !withdrawn && financially_active {
                current.push(source.trade.clone());
                by_decision
                    .entry(decision.id.clone())
                    .or_default()
                    .push(source.trade.clone())
            }
            states.push(TradeState {
                source: source.clone(),
                financially_active,
            });
        }
        let mut issues = vec![];
        let currency = &decision.draft.body.currency;
        let original = core::summarize(&original, currency)
            .map_err(|e| issues.push(e))
            .ok();
        let current = core::summarize(&current, currency)
            .map_err(|e| issues.push(e))
            .ok();
        links.push(LinkView {
            saved: s,
            withdrawn,
            trades: states,
            original,
            current,
            issues,
        });
    }
    let mut summaries = vec![];
    let mut coverage = vec![];
    let mut fund_summaries = vec![];
    let mut fund_coverage = vec![];
    let mut staged_purchases = vec![];
    for decision in &decisions {
        if let Some(rows) = core::staged_purchase::budgets(&decision.draft.body)? {
            let (execution, unassigned_trade_ids) = staged_execution(decision, &rows, &links);
            staged_purchases.push(StagedPurchaseBudget {
                decision_id: decision.id.clone(),
                rows,
                execution,
                unassigned_trade_ids,
                fund_execution: vec![],
                unassigned_fund_execution: None,
            });
        }
        let trades = by_decision.remove(&decision.id).unwrap_or_default();
        let mut issues = vec![];
        let current = core::summarize(&trades, &decision.draft.body.currency)
            .map_err(|e| issues.push(e))
            .ok();
        coverage.push(execution_coverage(
            decision,
            current.as_ref(),
            &accounts[&decision.draft.account],
            &occupied,
        ));
        summaries.push(ExecutionSummary {
            decision_id: decision.id.clone(),
            current,
            current_trade_ids: trades.into_iter().map(|trade| trade.id).collect(),
            issues,
        });
        if let Some(unallocated_active_confirmation_ids) =
            fund_links::unallocated_active_confirmation_ids(db, owner, decision, &fund_view, now)?
        {
            let sources = funds_by_decision.remove(&decision.id).unwrap_or_default();
            let confirmation_ids = fund_confirmation_ids
                .remove(&decision.id)
                .unwrap_or_default();
            let mut issues = vec![];
            let current = if sources.is_empty() {
                None
            } else {
                core::summarize_fund_execution(&sources)
                    .map_err(|error| issues.push(error))
                    .ok()
            };
            let coverage = fund_execution_coverage(
                &decision.id,
                decision.draft.body.stage == nanfeng_core::research::DecisionStage::Decision
                    && core::direction(&decision.draft.body.action).is_some(),
                decision.draft.body.planned_quantity,
                decision.draft.body.planned_amount,
                current.as_ref(),
                unallocated_active_confirmation_ids,
            );
            let summary = FundExecutionSummary {
                decision_id: decision.id.clone(),
                current,
                current_confirmation_ids: confirmation_ids,
                issues,
            };
            if let Some(staged) = staged_purchases
                .iter_mut()
                .rev()
                .find(|staged| staged.decision_id == decision.id)
            {
                let (fund_execution, unassigned_fund_execution) =
                    staged_fund_execution(decision, &staged.rows, &fund_view.links);
                staged.fund_execution = fund_execution;
                staged.unassigned_fund_execution = unassigned_fund_execution;
            }
            fund_coverage.push(coverage);
            fund_summaries.push(summary);
        }
    }
    Ok(View {
        decisions,
        links,
        summaries,
        coverage,
        fund_links: fund_view.links,
        fund_summaries,
        fund_coverage,
        staged_purchases,
    })
}
impl<K: KeyRepository> Ledger<K> {
    pub fn typed_decision_view(&mut self, now: i64) -> Result<View, String> {
        view(self.vault.database(), &self.owner, now)
    }
    pub fn typed_decision_execution_choices(
        &mut self,
        decision_id: &str,
        now: i64,
    ) -> Result<Vec<TradeSource>, String> {
        let decisions = super::history(self.vault.database(), &self.owner)?;
        let d = decisions
            .iter()
            .find(|d| d.id == decision_id)
            .ok_or("决定不存在")?;
        let h = history(self.vault.database(), &self.owner, &decisions)?;
        let occupied = occupancy(&h)?;
        let all = super::trades(self.vault.database(), &self.owner, &d.draft.account, None)?;
        let active = active_at(&all, now, now).map_err(err)?;
        active
            .into_iter()
            .filter(|t| {
                !occupied.contains_key(&t.id)
                    && core::validate_execution(
                        &d.draft.body,
                        &self.owner,
                        &d.draft.account,
                        &d.draft.catalog,
                        &d.draft.instrument,
                        d.created_ms,
                        &[(*t).clone()],
                        true,
                    )
                    .is_ok()
            })
            .map(|t| {
                Ok(TradeSource {
                    trade: t.clone(),
                    proof: super::proof(self.vault.database(), &self.owner, t)?,
                })
            })
            .collect()
    }
    pub fn prepare_execution_link(&mut self, draft: Draft, now: i64) -> Result<Preview, String> {
        self.financial_writable()?;
        let ds = super::history(self.vault.database(), &self.owner)?;
        let h = history(self.vault.database(), &self.owner, &ds)?;
        let d = ds
            .iter()
            .find(|d| d.id == draft.decision_id)
            .ok_or("决定不存在")?;
        let trade_cursor = cursor(self.vault.database())?;
        let sources = sources(
            self.vault.database(),
            &self.owner,
            &draft,
            d,
            &h,
            trade_cursor,
            now,
        )?;
        Ok(Preview {
            token: id()?,
            owner: self.owner.clone(),
            prepared_ms: now,
            draft,
            decision_count: ds.len(),
            link_count: h.len(),
            metadata_fingerprint: hash(&(&ds, &h))?,
            trade_cursor,
            sources,
        })
    }
    pub fn finish_execution_link(
        &mut self,
        p: &Preview,
        publish: bool,
        now: i64,
    ) -> Result<Option<Saved>, String> {
        self.financial_writable()?;
        if p.owner != self.owner
            || p.prepared_ms < 1
            || now < p.prepared_ms
            || now > MAX_TIME_MS
            || now - p.prepared_ms > 300000
        {
            return Err("执行关联预览身份、时点或有效期无效".into());
        }
        if !publish {
            return Ok(None);
        }
        let ds = super::history(self.vault.database(), &self.owner)?;
        let h = history(self.vault.database(), &self.owner, &ds)?;
        if p.decision_count != ds.len()
            || p.link_count != h.len()
            || p.metadata_fingerprint != hash(&(&ds, &h))?
        {
            return Err("决定或执行关联已有变化，请重新预览".into());
        }
        let d = ds
            .iter()
            .find(|d| d.id == p.draft.decision_id)
            .ok_or("决定不存在")?;
        let current_cursor = cursor(self.vault.database())?;
        if bytes(&sources(
            self.vault.database(),
            &self.owner,
            &p.draft,
            d,
            &h,
            current_cursor,
            now,
        )?)? != bytes(&p.sources)?
        {
            return Err("成交来源或当前冲正状态已变化".into());
        }
        if bytes(&sources(
            self.vault.database(),
            &self.owner,
            &p.draft,
            d,
            &h,
            p.trade_cursor,
            p.prepared_ms,
        )?)? != bytes(&p.sources)?
        {
            return Err("执行关联原预览来源不一致".into());
        }
        let s = Saved {
            id: id()?,
            owner: self.owner.clone(),
            created_ms: now,
            preview: p.clone(),
        };
        let b = bytes(&s)?;
        self.vault
            .database()
            .write(|tx| {
                let dc: i64 =
                    tx.query_row("SELECT count(*) FROM investment_decisions", [], |r| {
                        r.get(0)
                    })?;
                let lc: i64 =
                    tx.query_row("SELECT count(*) FROM investment_execution_links", [], |r| {
                        r.get(0)
                    })?;
                let tc: i64 = tx.query_row(
                    "SELECT COALESCE(max(rowid),0) FROM trade_executions",
                    [],
                    |r| r.get(0),
                )?;
                if dc != p.decision_count as i64
                    || lc != p.link_count as i64
                    || tc != current_cursor
                {
                    return Err(rusqlite::Error::InvalidQuery.into());
                }
                tx.execute(
                    "INSERT INTO investment_execution_links VALUES(?1,?2,?3,?4,?5)",
                    params![s.id, s.owner, p.draft.decision_id, b, bytes_hash(&b)],
                )?;
                Ok(())
            })
            .map_err(err)?;
        Ok(Some(s))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explicit_plan_coverage_never_infers_completion() {
        let decimal = |value: &str| value.parse::<D>().unwrap();
        assert_eq!(
            metric_coverage(Some(decimal("10")), Some(decimal("2")), true).status,
            CoverageStatus::Underfilled
        );
        assert_eq!(
            metric_coverage(Some(decimal("10")), Some(decimal("10")), true).status,
            CoverageStatus::Exact
        );
        assert_eq!(
            metric_coverage(Some(decimal("10")), Some(decimal("12")), true).status,
            CoverageStatus::Overfilled
        );
        assert_eq!(
            metric_coverage(None, Some(decimal("2")), true).status,
            CoverageStatus::Unplanned
        );
        assert_eq!(
            metric_coverage(Some(decimal("10")), Some(decimal("2")), false).status,
            CoverageStatus::NotApplicable
        );
    }

    #[test]
    fn fund_execution_coverage_keeps_shares_and_value_separate_from_trade_metrics() {
        let decimal = |value: &str| value.parse::<D>().unwrap();
        let actual = core::FundActual {
            currency: "USD".into(),
            shares: decimal("2"),
            value: decimal("30"),
        };
        let coverage = fund_execution_coverage(
            "fund-decision",
            true,
            Some(decimal("10")),
            Some(decimal("100")),
            Some(&actual),
            vec!["available-confirmation".into()],
        );
        assert_eq!(coverage.shares.actual, Some(decimal("2")));
        assert_eq!(coverage.shares.status, CoverageStatus::Underfilled);
        assert_eq!(coverage.value.actual, Some(decimal("30")));
        assert_eq!(coverage.value.status, CoverageStatus::Underfilled);
        assert_eq!(
            coverage.unallocated_active_confirmation_ids,
            ["available-confirmation"]
        );
        let view = View {
            decisions: vec![],
            links: vec![],
            summaries: vec![],
            coverage: vec![],
            fund_links: vec![],
            fund_summaries: vec![FundExecutionSummary {
                decision_id: "fund-decision".into(),
                current: Some(actual),
                current_confirmation_ids: vec!["confirmed-fund-order".into()],
                issues: vec![],
            }],
            fund_coverage: vec![coverage],
            staged_purchases: vec![],
        };
        let wire = serde_json::to_value(view).unwrap();
        assert_eq!(wire["fund_summaries"][0]["current"]["shares"], "2");
        assert_eq!(wire["fund_summaries"][0]["current"]["value"], "30");
        assert!(wire["summaries"].as_array().unwrap().is_empty());
    }

    #[test]
    fn staged_budget_keeps_fund_execution_total_honestly_unassigned() {
        let decimal = |value: &str| value.parse::<D>().unwrap();
        let fund = UnassignedFundExecution {
            current: Some(core::FundActual {
                currency: "CNY".into(),
                shares: decimal("10"),
                value: decimal("20"),
            }),
            coverage: FundExecutionCoverage {
                decision_id: "fund-decision".into(),
                shares: MetricCoverage {
                    planned: Some(decimal("10")),
                    actual: Some(decimal("10")),
                    status: CoverageStatus::Exact,
                },
                value: MetricCoverage {
                    planned: Some(decimal("20")),
                    actual: Some(decimal("20")),
                    status: CoverageStatus::Exact,
                },
                unallocated_active_confirmation_ids: vec![],
            },
            current_confirmation_ids: vec!["fund-confirmation".into()],
        };
        assert_eq!(
            unassigned_fund_execution(
                &FundExecutionSummary {
                    decision_id: "fund-decision".into(),
                    current: fund.current.clone(),
                    current_confirmation_ids: fund.current_confirmation_ids.clone(),
                    issues: vec![],
                },
                &fund.coverage,
            ),
            fund,
        );
        let staged = StagedPurchaseBudget {
            decision_id: "fund-decision".into(),
            rows: vec![],
            execution: vec![],
            unassigned_trade_ids: vec![],
            fund_execution: vec![],
            unassigned_fund_execution: Some(fund),
        };
        let wire = serde_json::to_value(staged).unwrap();
        assert_eq!(wire["unassigned_fund_execution"]["current"]["shares"], "10");
        assert_eq!(wire["unassigned_fund_execution"]["current"]["value"], "20");
        assert_eq!(
            wire["unassigned_fund_execution"]["coverage"]["shares"]["status"],
            "exact"
        );
        assert!(wire["unassigned_fund_execution"].get("tranche").is_none());
    }

    #[test]
    fn staged_budget_assigns_fund_confirmation_to_explicit_tranche_only() {
        let decimal = |value: &str| value.parse::<D>().unwrap();
        let identity = |value| format!("{value:032x}");
        let owner = identity(1);
        let account = identity(2);
        let catalog = identity(3);
        let fund = identity(4);
        let order_id = identity(5);
        let confirmation_id = identity(6);
        let decision: super::super::Frozen = serde_json::from_str(r#"{
            "id":"fund-decision","owner":"owner","root":"root","version":1,"created_ms":1,"author":"author",
            "draft":{"snapshot_policy":{"market_offset":0,"market_max_age":1,"fx_max_age":1},"parent":null,"account":"account","catalog":"catalog","instrument":"fund","decision_ms":null,"research_ids":[],"valuation_ids":[],"body":{"currency":"CNY","listing":"listing","listing_revision":1,"title":"fund staged decision","stage":"decision","action":"buy","planned_price":"2","planned_quantity":"10","planned_amount":"20","target_weight":"0.1","missing_values":"","reason":"reason","assumptions":"assumptions","risks":"risks","invalidation":"invalidation","alternatives":"alternatives","opportunity_cost":"opportunity cost","validation_ms":2,"validation_metric":"metric","confidence":50,"revision_reason":"initial","staged_purchase":{"version":"price-budget-tranches-v1","tranches":[{"allocation":"0.5","max_price":"1","condition":"first condition"},{"allocation":"0.5","max_price":"3","condition":"second condition"}]}}},
            "sources":{"financial":{"query":{"currency":"CNY","at_ms":1,"known_ms":1,"market_offset":0,"market_max_age":1,"fx_max_age":1},"cursor":{"accounts":0,"trades":0,"listings":0,"market":0,"decisions":0,"fx":0,"contexts":0,"cash":{}},"rows":[],"total":null,"status":"complete","official_value":null,"external_verified":false,"fingerprint":"fingerprint"},"listing":{"catalog":"catalog","id":"listing","instrument":"fund","venue":"local","currency":"CNY","timezone":"UTC","revision":1,"periods":[],"evidence":"evidence","reason":"reason","recorded_ms":"1"},"position":null,"trades":[],"research":[],"valuations":[],"fingerprint":"fingerprint"}
        }"#).unwrap();
        let saved = fund_links::Saved {
            id: "assigned-link".into(),
            owner: "owner".into(),
            created_ms: 2,
            preview: fund_links::Preview {
                token: "token".into(),
                owner: "owner".into(),
                prepared_ms: 2,
                draft: fund_links::Draft {
                    decision_id: decision.id.clone(),
                    kind: fund_links::Kind::Attach {
                        confirmation_ids: vec![confirmation_id.clone()],
                    },
                    retrospective: false,
                    reason: "explicit first tranche".into(),
                    purchase_tranche: Some(1),
                },
                decision_count: 1,
                link_count: 0,
                metadata_fingerprint: "c".repeat(64),
                cursor: fund_links::Cursor {
                    orders: 0,
                    confirmations: 0,
                    terminations: 0,
                },
                sources: vec![],
            },
        };
        let source = fund_links::FundSource {
            order: nanfeng_core::fund_orders::FundOrder {
                id: order_id.clone(),
                owner,
                account,
                catalog,
                fund,
                currency: "CNY".into(),
                profile_id: None,
                profile_capability: None,
                kind: nanfeng_core::fund_orders::FundOrderKind::Subscribe,
                requested_amount: Some(decimal("10")),
                requested_shares: None,
                estimated_value: None,
                estimate_as_of_ms: None,
                order_date_ms: 1,
                disclosure_date_ms: None,
                source: "synthetic".into(),
                source_dedup: "dedup".into(),
                source_fingerprint: "a".repeat(64),
                reverses: None,
            },
            confirmation: nanfeng_core::fund_orders::FundOrderConfirmation {
                id: confirmation_id.clone(),
                order_id,
                confirmed_shares: Some(decimal("5")),
                confirmed_value: Some(decimal("10")),
                confirmed_nav: Some(decimal("2")),
                confirmation_date_ms: 2,
                nav_date_ms: Some(2),
                disclosure_date_ms: 2,
                evidence_fingerprint: "b".repeat(64),
                official: true,
                reviewer: None,
            },
            proof: "synthetic evidence".into(),
        };
        let links = vec![fund_links::LinkView {
            saved,
            withdrawn: false,
            confirmations: vec![fund_links::FundState {
                source,
                financially_active: true,
            }],
            original: None,
            current: None,
            issues: vec![],
        }];
        let rows = vec![
            core::staged_purchase::Budget {
                allocation: decimal("0.5"),
                amount: decimal("10"),
                max_price: decimal("1"),
                condition: "first condition".into(),
            },
            core::staged_purchase::Budget {
                allocation: decimal("0.5"),
                amount: decimal("10"),
                max_price: decimal("3"),
                condition: "second condition".into(),
            },
        ];
        let (execution, unassigned) = staged_fund_execution(&decision, &rows, &links);
        assert!(unassigned.is_none());
        assert_eq!(execution[0].value.status, CoverageStatus::Exact);
        assert_eq!(execution[0].current.as_ref().unwrap().shares, decimal("5"));
        assert_eq!(
            execution[0].current_confirmation_ids,
            [confirmation_id.clone()]
        );
        assert_eq!(
            execution[0].above_nav_cap_confirmation_ids,
            [confirmation_id]
        );
        assert_eq!(execution[1].value.status, CoverageStatus::Unavailable);
        assert!(execution[1].current.is_none());
    }

    #[test]
    fn legacy_staged_budget_bytes_omit_the_new_fund_field() {
        let legacy = serde_json::json!({
            "decision_id": "stock-decision",
            "rows": [],
            "execution": [],
            "unassigned_trade_ids": [],
        });
        let staged: StagedPurchaseBudget = serde_json::from_value(legacy.clone()).unwrap();
        assert!(staged.unassigned_fund_execution.is_none());
        assert_eq!(serde_json::to_value(staged).unwrap(), legacy);
    }
}
