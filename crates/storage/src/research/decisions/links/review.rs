//! Period review snapshots reuse the execution-link projection and canonical trade owner.
use super::*;
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Prefix {
    pub decisions: usize,
    pub links: usize,
    pub trades: i64,
    pub known_ms: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fund: Option<FundPrefix>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FundPrefix {
    pub links: usize,
    pub cursor: fund_links::Cursor,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Snapshot {
    pub algorithm: String,
    pub prefix: Prefix,
    pub decision: Box<super::super::Frozen>,
    pub links: Vec<LinkView>,
    pub execution: ExecutionSummary,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coverage: Option<ExecutionCoverage>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub staged_purchase: Option<StagedPurchaseBudget>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fund_links: Vec<fund_links::LinkView>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fund_execution: Option<FundExecutionSummary>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fund_coverage: Option<FundExecutionCoverage>,
    pub from_ms: i64,
    pub to_ms: i64,
    pub account_in_scope: bool,
    pub decision_recorded_after_period: bool,
    pub period_execution: Option<core::Actual>,
    pub period_trade_ids: Vec<String>,
    pub outside_period_trade_ids: Vec<String>,
    pub issues: Vec<String>,
}
pub(crate) fn capture(
    db: &EncryptedDatabase,
    owner: &str,
    id: &str,
    now: i64,
    frozen: Option<&Prefix>,
    from: i64,
    to: i64,
    accounts: &[String],
) -> Result<Snapshot, String> {
    capture_inner(db, owner, id, now, frozen, None, from, to, accounts)
}
pub(crate) fn capture_snapshot(
    db: &EncryptedDatabase,
    owner: &str,
    id: &str,
    now: i64,
    frozen: Option<&Snapshot>,
    from: i64,
    to: i64,
    accounts: &[String],
) -> Result<Snapshot, String> {
    capture_inner(
        db,
        owner,
        id,
        now,
        frozen.map(|snapshot| &snapshot.prefix),
        frozen,
        from,
        to,
        accounts,
    )
}
fn capture_inner(
    db: &EncryptedDatabase,
    owner: &str,
    id: &str,
    now: i64,
    frozen: Option<&Prefix>,
    frozen_snapshot: Option<&Snapshot>,
    from: i64,
    to: i64,
    accounts: &[String],
) -> Result<Snapshot, String> {
    let all = super::super::history(db, owner)?;
    let links = history(db, owner, &all)?;
    let mut p = frozen.cloned().unwrap_or(Prefix {
        decisions: all.len(),
        links: links.len(),
        trades: cursor(db)?,
        known_ms: now,
        fund: None,
    });
    if p.decisions > all.len()
        || p.links > links.len()
        || p.trades < 0
        || p.trades > cursor(db)?
        || p.known_ms < 0
        || p.known_ms > now
    {
        return Err("复盘执行前缀或知识时点无效".into());
    }
    let decisions = all[..p.decisions].to_vec();
    let links = links[..p.links].to_vec();
    if decisions.iter().any(|d| d.created_ms > p.known_ms)
        || links.iter().any(|l| l.created_ms > p.known_ms)
    {
        return Err("执行前缀包含知识截止之后的记录".into());
    }
    let fund_history = fund_links::history(db, owner, &all)?;
    let fund = frozen_snapshot
        .and_then(|snapshot| snapshot.prefix.fund.clone())
        .unwrap_or(FundPrefix {
            links: fund_history.len(),
            cursor: fund_links::cursor(db)?,
        });
    if fund.links > fund_history.len()
        || fund_history[..fund.links]
            .iter()
            .any(|link| link.created_ms > p.known_ms)
    {
        return Err("基金执行前缀包含知识截止之后的记录".into());
    }
    let fund_view = fund_links::project(
        db,
        owner,
        p.known_ms,
        &decisions,
        &fund_history[..fund.links],
        &fund.cursor,
    )?;
    let v = super::project_with_fund_view(
        db,
        owner,
        p.known_ms,
        decisions,
        links,
        Some(p.trades),
        fund_view,
    )?;
    let computed_staged_purchase = v
        .staged_purchases
        .iter()
        .find(|staged| staged.decision_id == id)
        .cloned();
    let computed_coverage = v
        .coverage
        .iter()
        .find(|coverage| coverage.decision_id == id)
        .cloned()
        .ok_or("决定执行覆盖投影缺失")?;
    let decision = v
        .decisions
        .into_iter()
        .find(|d| d.id == id)
        .ok_or("所引精确决定不存在于本身份执行前缀")?;
    let execution = v
        .summaries
        .into_iter()
        .find(|s| s.decision_id == id)
        .ok_or("决定执行投影缺失")?;
    let computed_fund_links: Vec<_> = v
        .fund_links
        .iter()
        .filter(|link| link.saved.preview.draft.decision_id == id)
        .cloned()
        .collect();
    let computed_fund_execution = v
        .fund_summaries
        .iter()
        .find(|summary| summary.decision_id == id)
        .cloned();
    let computed_fund_coverage = v
        .fund_coverage
        .iter()
        .find(|coverage| coverage.decision_id == id)
        .cloned();
    let (
        algorithm,
        coverage,
        staged_purchase,
        frozen_fund,
        fund_links,
        fund_execution,
        fund_coverage,
    ) = match frozen_snapshot {
        Some(snapshot) => {
            if snapshot.algorithm != "decision-execution-review-v1"
                && snapshot.algorithm != "decision-execution-review-v2"
                && snapshot.algorithm != "decision-execution-review-v3"
                && snapshot.algorithm != "decision-execution-review-v4-fund-execution"
                && snapshot.algorithm != "decision-execution-review-v5-fund-coverage"
            {
                return Err("复盘执行算法版本未知".into());
            }
            if let Some(coverage) = &snapshot.coverage {
                if coverage != &computed_coverage {
                    return Err("复盘执行覆盖重放不一致".into());
                }
            }
            if snapshot.algorithm == "decision-execution-review-v3"
                || snapshot.algorithm == "decision-execution-review-v4-fund-execution"
                || snapshot.algorithm == "decision-execution-review-v5-fund-coverage"
            {
                if snapshot.staged_purchase != computed_staged_purchase
                    || snapshot.coverage.is_none()
                    || (snapshot.algorithm == "decision-execution-review-v3"
                        && snapshot.staged_purchase.is_none())
                {
                    return Err("复盘分批执行重放不一致".into());
                }
            } else if snapshot.staged_purchase.is_some() {
                return Err("旧版复盘不支持分批执行快照".into());
            }
            if snapshot.algorithm == "decision-execution-review-v4-fund-execution"
                || snapshot.algorithm == "decision-execution-review-v5-fund-coverage"
            {
                if snapshot.prefix.fund.is_none()
                    || bytes(&snapshot.fund_links)? != bytes(&computed_fund_links)?
                    || snapshot.fund_execution != computed_fund_execution
                    || snapshot.fund_coverage != computed_fund_coverage
                {
                    return Err("复盘基金执行重放不一致".into());
                }
            } else if snapshot.prefix.fund.is_some()
                || !snapshot.fund_links.is_empty()
                || snapshot.fund_execution.is_some()
                || snapshot.fund_coverage.is_some()
            {
                return Err("旧版复盘不支持基金执行快照".into());
            }
            (
                snapshot.algorithm.clone(),
                snapshot.coverage.clone(),
                snapshot.staged_purchase.clone(),
                snapshot.prefix.fund.clone(),
                snapshot.fund_links.clone(),
                snapshot.fund_execution.clone(),
                snapshot.fund_coverage.clone(),
            )
        }
        None => {
            let has_fund_execution = computed_fund_execution.is_some();
            (
                if has_fund_execution {
                    "decision-execution-review-v5-fund-coverage"
                } else if computed_staged_purchase.is_some() {
                    "decision-execution-review-v3"
                } else {
                    "decision-execution-review-v2"
                }
                .into(),
                Some(computed_coverage),
                computed_staged_purchase,
                has_fund_execution.then_some(fund),
                has_fund_execution
                    .then_some(computed_fund_links)
                    .unwrap_or_default(),
                has_fund_execution
                    .then_some(computed_fund_execution)
                    .flatten(),
                has_fund_execution
                    .then_some(computed_fund_coverage)
                    .flatten(),
            )
        }
    };
    p.fund = frozen_fund;
    let links: Vec<_> = v
        .links
        .into_iter()
        .filter(|l| l.saved.preview.draft.decision_id == id)
        .collect();
    let mut period = vec![];
    let mut outside = vec![];
    for l in &links {
        for t in &l.trades {
            if !l.withdrawn && t.financially_active {
                if t.source.trade.trade_ms > from && t.source.trade.trade_ms <= to {
                    period.push(t.source.trade.clone());
                } else {
                    outside.push(t.source.trade.id.clone());
                }
            }
        }
    }
    let mut issues = vec![];
    let period_execution = core::summarize(&period, &decision.draft.body.currency)
        .map_err(|e| issues.push(e))
        .ok();
    Ok(Snapshot {
        algorithm,
        prefix: p,
        account_in_scope: accounts.contains(&decision.draft.account),
        decision_recorded_after_period: decision.created_ms > to,
        decision: Box::new(decision),
        links,
        execution,
        coverage,
        staged_purchase,
        fund_links,
        fund_execution,
        fund_coverage,
        from_ms: from,
        to_ms: to,
        period_execution,
        period_trade_ids: period.into_iter().map(|t| t.id).collect(),
        outside_period_trade_ids: outside,
        issues,
    })
}
pub(crate) fn matches(cn: &rusqlite::Connection, p: &Prefix) -> rusqlite::Result<bool> {
    let actual:(i64,i64,i64) = cn.query_row("SELECT (SELECT count(*) FROM investment_decisions),(SELECT count(*) FROM investment_execution_links),(SELECT COALESCE(max(rowid),0) FROM trade_executions)", [], |r|Ok((r.get(0)?,r.get(1)?,r.get(2)?)))?;
    if actual != (p.decisions as i64, p.links as i64, p.trades) {
        return Ok(false);
    }
    let Some(fund) = &p.fund else {
        return Ok(true);
    };
    let links: i64 = cn.query_row(
        "SELECT count(*) FROM investment_fund_execution_links",
        [],
        |r| r.get(0),
    )?;
    Ok(links == fund.links as i64 && fund_links::matches(cn, &fund.cursor)?)
}
