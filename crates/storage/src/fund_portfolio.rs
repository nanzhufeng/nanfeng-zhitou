//! Explicit reporting scope and fund rows. financial_summary alone owns the portfolio total.
use crate::{
    credentials::{KeyId, KeyRepository},
    ledger_workflow::Ledger,
    vault::EncryptedDatabase,
};
use nanfeng_core::{
    decimal::DecimalValue as D,
    fund_orders::{FundOrder, FundOrderConfirmation},
    fund_reconciliation::FundStatementSnapshot as Statement,
    research::bytes_hash,
};
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
pub const SCHEMA: &str = include_str!("fund_portfolio.sql");
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn hash<T: Serialize>(v: &T) -> Result<String, String> {
    Ok(bytes_hash(&serde_json::to_vec(v).map_err(err)?))
}
fn ids(cn: &Connection, table: &str, end: i64) -> Result<Vec<String>, String> {
    cn.prepare(&format!(
        "SELECT id FROM {table} WHERE rowid<=?1 ORDER BY rowid"
    ))
    .map_err(err)?
    .query_map([end], |r| r.get(0))
    .map_err(err)?
    .collect::<Result<_, _>>()
    .map_err(err)
}
fn max(cn: &Connection, t: &str) -> Result<i64, String> {
    cn.query_row(
        &format!("SELECT COALESCE(max(rowid),0) FROM {t}"),
        [],
        |r| r.get(0),
    )
    .map_err(err)
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Prefix {
    #[serde(default,skip_serializing_if="Option::is_none")]
    pub distribution_entitlements:Option<i64>,
    pub orders: i64,
    pub confirmations: i64,
    pub terminations: i64,
    pub statements: i64,
    pub publications: i64,
    pub settlements: i64,
}
impl Prefix {
    pub(crate) fn capture(cn: &Connection) -> Result<Self, String> {
        Ok(Self {
            distribution_entitlements:None,
            orders: max(cn, "fund_orders")?,
            confirmations: max(cn, "fund_order_confirmations")?,
            terminations: max(cn, "fund_order_terminations")?,
            statements: max(cn, "fund_statement_snapshots")?,
            publications: max(cn, "identity_fund_order_facts")?,
            settlements: max(cn, "fund_settlement_receipts")?,
        })
    }
    fn valid(&self, end: &Self) -> bool {
        [
            (self.orders, end.orders),
            (self.confirmations, end.confirmations),
            (self.terminations, end.terminations),
            (self.statements, end.statements),
            (self.publications, end.publications),
            (self.settlements, end.settlements),
        ]
        .into_iter()
        .all(|(a, b)| a >= 0 && a <= b)
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Group {
    pub id: String,
    pub account: String,
    pub catalog: String,
    pub fund: String,
    pub label: String,
    pub fund_code: String,
    pub anchor: String,
    pub explicit_account: bool,
}
#[derive(Clone, Debug, Serialize)]
pub struct AvailableGroup {
    pub group: Group,
    pub sources: Vec<String>,
}
#[derive(Clone, Debug, Serialize)]
pub struct CashAccount {
    pub id: String,
    pub label: String,
    pub currency: String,
}
#[derive(Clone, Debug, Serialize)]
pub struct Inventory {
    pub cash: Vec<CashAccount>,
    pub groups: Vec<AvailableGroup>,
    pub scopes: Vec<Scope>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Draft {
    pub label: String,
    pub cash_accounts: Vec<String>,
    pub groups: Vec<String>,
    pub reason: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scope {
    pub id: String,
    pub owner: String,
    pub label: String,
    pub cash_accounts: Vec<String>,
    pub groups: Vec<Group>,
    pub reason: String,
    pub confirmed_ms: i64,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Preview {
    pub id: String,
    pub owner: String,
    pub draft: Draft,
    pub groups: Vec<Group>,
    pub input_fingerprint: String,
    pub prepared_ms: i64,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Issue {
    pub code: String,
    pub order: Option<String>,
    pub known_amount: Option<D>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Row {
    #[serde(default,skip_serializing_if="Option::is_none")]
    pub pending_distribution:Option<nanfeng_core::fund_distribution_entitlements::Evaluation>,
    pub group: Group,
    pub sources: Vec<String>,
    pub currency: Option<String>,
    pub confirmed_shares: Option<D>,
    pub value: Option<D>,
    pub nav: nanfeng_core::fund_nav::FundNavResolution,
    pub converted: Option<nanfeng_core::fx_reporting::Conversion>,
    pub issues: Vec<Issue>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Evaluation {
    pub scope: Scope,
    pub rows: Vec<Row>,
    pub excluded_cash: Vec<String>,
    pub excluded_groups: Vec<String>,
    pub nav_max_age_ms: i64,
}
fn statements(
    cn: &Connection,
    owner: &str,
    end: i64,
    known: i64,
) -> Result<Vec<Statement>, String> {
    let mut out = vec![];
    for id in ids(cn, "fund_statement_snapshots", end)? {
        let s = crate::fund_statement_snapshots::load_connection(cn, &id).map_err(err)?;
        if s.owner != owner {
            return Err("基金组合来源身份不同".into());
        }
        if s.recorded_ms <= known && s.disclosure_date_ms <= known {
            out.push(s)
        }
    }
    Ok(out)
}
fn group(cn: &Connection, owner: &str, s: &Statement) -> Result<Group, String> {
    let file = crate::identity_funds::file(cn, owner, &s.id)?;
    let p = crate::identity_funds::profile(cn, owner, &s.profile_id)?;
    let explicit = matches!(p.consent_version.as_str(), "identity-local-fund-account-v2" | "identity-local-fund-account-v3");
    let label = if explicit {
        crate::fund_accounts::read(cn, owner, &s.account)?.label
    } else {
        "历史逻辑槽：归属待核实".into()
    };
    Ok(Group {
        id: hash(&(owner, &s.account, &s.catalog, &s.fund))?[..32].into(),
        account: s.account.clone(),
        catalog: s.catalog.clone(),
        fund: s.fund.clone(),
        label,
        fund_code: file.parsed.ok_or("基金声明缺原文")?.fund_code,
        anchor: s.id.clone(),
        explicit_account: explicit,
    })
}
fn available(
    cn: &Connection,
    owner: &str,
    end: i64,
    known: i64,
) -> Result<Vec<AvailableGroup>, String> {
    let mut groups: BTreeMap<String, AvailableGroup> = BTreeMap::new();
    for s in statements(cn, owner, end, known)? {
        let g = group(cn, owner, &s)?;
        groups
            .entry(g.id.clone())
            .or_insert_with(|| AvailableGroup {
                group: g,
                sources: vec![],
            })
            .sources
            .push(s.id)
    }
    Ok(groups.into_values().collect())
}
pub(crate) fn read_scope(cn: &Connection, owner: &str, id: &str) -> Result<Scope, String> {
    let (o, b, h): (String, Vec<u8>, String) = cn
        .query_row(
            "SELECT owner,body,sha256 FROM fund_portfolio_scopes WHERE id=?1",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .map_err(err)?;
    let s: Scope = serde_json::from_slice(&b).map_err(err)?;
    if o != owner
        || s.owner != owner
        || s.id != id
        || bytes_hash(&b) != h
        || serde_json::to_vec(&s).map_err(err)? != b
        || !nanfeng_core::identity::valid_id(id)
    {
        return Err("组合范围身份或冻结内容损坏".into());
    }
    validate_text(&s.label, &s.reason)?;
    if s.cash_accounts.len() + s.groups.len() == 0
        || s.cash_accounts.iter().collect::<BTreeSet<_>>().len() != s.cash_accounts.len()
        || s.groups
            .iter()
            .map(|g| &g.id)
            .collect::<BTreeSet<_>>()
            .len()
            != s.groups.len()
    {
        return Err("组合范围为空或重复".into());
    }
    for g in &s.groups {
        let statement =
            crate::fund_statement_snapshots::load_connection(cn, &g.anchor).map_err(err)?;
        if group(cn, owner, &statement)? != *g || !g.explicit_account {
            return Err("持仓范围锚点不一致或归属未核实".into());
        }
    }
    for id in &s.cash_accounts {
        let bound: String = cn
            .query_row(
                "SELECT owner FROM cash_accounts WHERE account=?1",
                [id],
                |r| r.get(0),
            )
            .map_err(err)?;
        if bound != owner {
            return Err("现金范围身份不一致".into());
        }
    }
    Ok(s)
}
fn validate_text(label: &str, reason: &str) -> Result<(), String> {
    if label.trim().is_empty()
        || label.len() > 120
        || reason.trim().is_empty()
        || reason.len() > 512
    {
        return Err("需要范围名称及账户/份额类别核对理由".into());
    }
    Ok(())
}
fn scope_list(cn: &Connection, owner: &str) -> Result<Vec<Scope>, String> {
    let installed: bool = cn
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='fund_portfolio_scopes')",
            [],
            |r| r.get(0),
        )
        .map_err(err)?;
    if !installed {
        return Ok(vec![]);
    }
    ids(cn, "fund_portfolio_scopes", i64::MAX)?
        .into_iter()
        .map(|id| read_scope(cn, owner, &id))
        .collect()
}
pub(crate) fn audit(cn: &Connection, owner: &str) -> Result<Vec<u8>, String> {
    let s = scope_list(cn, owner)?;
    if s.is_empty() {
        Ok(vec![])
    } else {
        serde_json::to_vec(&s).map_err(err)
    }
}
#[derive(Clone,Debug)]
pub(crate) struct PerformancePosition {
    pub projection:nanfeng_core::fund_position_projection::FundPositionProjectionResult,
    pub has_reinvestment:bool,
    pub currency_conflict:bool,
}
/// Candidate dates only; both endpoints still pass the ordinary valuation and
/// independent income readers with the original prefix and knowledge cutoff.
pub(crate) fn latest_periods(db:&EncryptedDatabase,owner:&str,prefix:&Prefix,portfolio:&Evaluation,at:i64,known:i64)->Result<BTreeMap<String,(i64,i64)>,String>{
    db.read(|cn|Ok((||{
        let sources=statements(cn,owner,prefix.statements,known)?;
        let mut result=BTreeMap::new();
        for row in &portfolio.rows {
            let nanfeng_core::fund_nav::FundNavResolution::Official{nav_date_ms:to,..}=&row.nav else{continue};
            if *to>at{continue;}
            let from=sources.iter().filter(|s|s.account==row.group.account&&s.catalog==row.group.catalog&&s.fund==row.group.fund&&Some(&s.currency)==row.currency.as_ref()&&s.status==nanfeng_core::fund_reconciliation::FundSnapshotStatus::Confirmed&&s.as_of_ms<=at&&s.nav_date_ms<*to).map(|s|s.nav_date_ms).max();
            if let Some(from)=from{result.insert(row.group.id.clone(),(from,*to));}
        }
        Ok::<_,String>(result)
    })())).map_err(err)?
}
pub(crate) fn evaluate(
    db:&EncryptedDatabase,owner:&str,scope_id:&str,prefix:&Prefix,at:i64,known:i64,
    nav_max_age:i64,cash:&BTreeMap<String,i64>,
)->Result<Evaluation,String>{
    evaluate_with_positions(db,owner,scope_id,prefix,at,known,nav_max_age,cash).map(|v|v.0)
}
pub(crate) fn evaluate_with_positions(
    db: &EncryptedDatabase,
    owner: &str,
    scope_id: &str,
    prefix: &Prefix,
    at: i64,
    known: i64,
    nav_max_age: i64,
    cash: &BTreeMap<String, i64>,
) -> Result<(Evaluation,BTreeMap<String,PerformancePosition>), String> {
    evaluate_details(db,owner,scope_id,prefix,at,known,nav_max_age,cash,false).map(|(e,p,_)|(e,p))
}
pub(crate) fn order_source_book(
    db:&EncryptedDatabase,owner:&str,scope_id:&str,prefix:&Prefix,at:i64,known:i64,
    nav_max_age:i64,cash:&BTreeMap<String,i64>,
)->Result<BTreeMap<String,Vec<crate::fund_performance::OrderSource>>,String>{
    Ok(evaluate_details(db,owner,scope_id,prefix,at,known,nav_max_age,cash,true)?.2)
}
fn evaluate_details(
    db:&EncryptedDatabase,owner:&str,scope_id:&str,prefix:&Prefix,at:i64,known:i64,
    nav_max_age:i64,cash:&BTreeMap<String,i64>,include_sources:bool,
) -> Result<(Evaluation,BTreeMap<String,PerformancePosition>,BTreeMap<String,Vec<crate::fund_performance::OrderSource>>), String> {
    db.read(|cn| {
        Ok((|| {
            use nanfeng_core::{
                fund_nav::{FundNavKind as K, FundNavObservation as O, FundNavResolution as N},
                fund_orders::{FundOrderKind, OrderLifecycle, lifecycle_at_known},
                fund_position_projection::{FundPositionProjectionResult as P, project},
                fund_reconciliation::{
                    FundReconciliation as R, FundSnapshotStatus as S, reconcile,
                },
            };
            if !prefix.valid(&Prefix::capture(cn)?) {
                return Err("基金冻结来源前缀无效".into());
            }
            if !(0..=31 * 86400000).contains(&nav_max_age) {
                return Err("基金净值时效须为0–31天".into());
            }
            let scope = read_scope(cn, owner, scope_id)?;
            if scope.cash_accounts.iter().any(|id| !cash.contains_key(id)) {
                return Err("所选现金账户不在冻结前缀".into());
            }
            let mut order_known = BTreeMap::new();
            let mut confirmation_known = BTreeMap::new();
            for fact in crate::identity_fund_orders::read_prefix(cn, owner, prefix.publications)? {
                match fact {
                    crate::identity_fund_orders::Fact::Candidate {
                        preview,
                        recorded_ms,
                    } => {
                        order_known.insert(preview.order.id, recorded_ms);
                    }
                    crate::identity_fund_orders::Fact::Confirmed {
                        preview,
                        recorded_ms,
                        ..
                    } => {
                        confirmation_known.insert(preview.file.id, recorded_ms);
                    }
                    _ => {}
                }
            }
            let mut orders: Vec<FundOrder> = vec![];
            for id in ids(cn, "fund_orders", prefix.orders)? {
                let o = crate::fund_orders::load_order_connection(cn, &id).map_err(err)?;
                if o.owner != owner {
                    return Err("基金订单身份不一致".into());
                }
                let recorded = *order_known.get(&o.id).ok_or("基金订单缺少知识发布事实")?;
                if recorded <= known
                    && o.order_date_ms <= at
                    && o.disclosure_date_ms.is_none_or(|d| d <= known)
                {
                    orders.push(o)
                }
            }
            let order_ids: BTreeSet<_> = orders.iter().map(|o| o.id.clone()).collect();
            let mut confirmations: Vec<FundOrderConfirmation> = vec![];
            for id in ids(cn, "fund_order_confirmations", prefix.confirmations)? {
                let c = crate::fund_orders::load_confirmation_connection(cn, &id).map_err(err)?;
                let recorded = *confirmation_known
                    .get(&id)
                    .ok_or("基金确认缺少知识发布事实")?;
                if order_ids.contains(&c.order_id)
                    && recorded <= known
                    && c.disclosure_date_ms <= known
                    && c.confirmation_date_ms <= at
                {
                    confirmations.push(c)
                }
            }
            let terms = crate::fund_orders::terminations_connection(cn, prefix.terminations)
                .map_err(err)?
                .into_iter()
                .filter(|t| {
                    order_ids.contains(&t.order_id)
                        && t.recorded_ms <= known
                        && t.effective_ms <= at
                })
                .collect::<Vec<_>>();
            let states =
                lifecycle_at_known(&orders, &confirmations, &terms, at, known).map_err(err)?;
            let all_statements = statements(cn, owner, prefix.statements, known)?;
            let receipts = crate::fund_settlements::receipts_prefix(cn, owner, prefix.settlements)?
                .into_iter()
                .filter(|r| r.recorded_ms <= known)
                .collect::<Vec<_>>();
            let mut rows = vec![];let mut positions=BTreeMap::new();let mut source_rows=BTreeMap::new();
            for g in &scope.groups {
                if include_sources{
                    let mut sources=orders.iter().filter(|o|o.account==g.account&&o.catalog==g.catalog&&o.fund==g.fund).map(|o|{
                        let mut confirmations=confirmations.iter().filter(|c|c.order_id==o.id).cloned().collect::<Vec<_>>();
                        confirmations.sort_by(|a,b|(a.confirmation_date_ms,&a.id).cmp(&(b.confirmation_date_ms,&b.id)));
                        let lifecycle=match states.get(&o.id).ok_or("基金订单时点状态缺失")?{OrderLifecycle::Pending=>"pending",OrderLifecycle::Confirmed=>"confirmed",OrderLifecycle::Terminated(_)=>"terminated"};
                        Ok(crate::fund_performance::OrderSource{order:o.clone(),confirmations,terminations:terms.iter().filter(|t|t.order_id==o.id).cloned().collect(),lifecycle:lifecycle.into()})
                    }).collect::<Result<Vec<_>,String>>()?;
                    sources.sort_by(|a,b|(a.order.order_date_ms,&a.order.id).cmp(&(b.order.order_date_ms,&b.order.id)));
                    source_rows.insert(g.id.clone(),sources);
                }
                let relevant = all_statements
                    .iter()
                    .filter(|s| {
                        s.account == g.account
                            && s.catalog == g.catalog
                            && s.fund == g.fund
                            && s.as_of_ms <= at
                    })
                    .collect::<Vec<_>>();
                let latest_date = relevant.iter().map(|s| s.as_of_ms).max();
                let latest = relevant
                    .iter()
                    .copied()
                    .filter(|s| Some(s.as_of_ms) == latest_date)
                    .collect::<Vec<_>>();
                let currency = latest.first().map(|s| s.currency.clone());
                let mut issues = vec![];
                let mut issue = |code: &str, order: Option<String>, known_amount: Option<D>| {
                    issues.push(Issue {
                        code: code.into(),
                        order,
                        known_amount,
                    })
                };
                if latest.is_empty() {
                    issue("missing_statement_at_cutoff", None, None)
                }
                if latest
                    .iter()
                    .any(|s| Some(&s.currency) != currency.as_ref())
                {
                    issue("conflicting_currency", None, None)
                }
                if !latest.iter().any(|s| s.status == S::Confirmed) {
                    issue("no_confirmed_statement_at_cutoff", None, None)
                }
                if latest.iter().any(|s| s.shares != latest[0].shares) {
                    issue("conflicting_statement_shares", None, None)
                }
                for s in &latest {
                    let sp = project(
                        &orders,
                        &confirmations,
                        owner,
                        &g.account,
                        &g.catalog,
                        &g.fund,
                        s.as_of_ms,
                    );
                    match reconcile(&sp, s, currency.as_deref()) {
                        R::Matched | R::Difference { shares: false, .. } => {}
                        R::Difference { shares: true, .. } => {
                            issue("statement_shares_difference", None, None)
                        }
                        R::Unknown { .. } => issue("statement_projection_unknown", None, None),
                    }
                }
                for o in orders.iter().filter(|o| {
                    o.account == g.account && o.catalog == g.catalog && o.fund == g.fund
                }) {
                    match states.get(&o.id) {
                        Some(OrderLifecycle::Terminated(_)) => continue,
                        Some(OrderLifecycle::Pending) | None => {
                            issue(
                                "unconfirmed_order_at_cutoff",
                                Some(o.id.clone()),
                                o.requested_amount,
                            );
                            continue;
                        }
                        Some(OrderLifecycle::Confirmed) => {}
                    }
                    if matches!(o.kind, FundOrderKind::ReinvestDividend | FundOrderKind::OpeningPosition) {
                        continue;
                    }
                    let amount = confirmations
                        .iter()
                        .find(|c| c.order_id == o.id)
                        .and_then(|c| c.confirmed_value);
                    let parts = receipts.iter().filter(|r| r.preview.order.id == o.id).collect::<Vec<_>>();
                    let Some(r) = parts.first() else {
                        issue("missing_settlement_at_cutoff", Some(o.id.clone()), amount);
                        continue;
                    };
                    if r.preview.file.wire.as_ref().is_some_and(|w| w.merge.is_some())
                        && !crate::fund_settlements::merged_complete(&receipts, r)
                    {
                        issue("merged_settlement_incomplete_at_cutoff", Some(o.id.clone()), amount);
                        continue;
                    }
                    if r.preview.file.wire.as_ref().is_some_and(|w| w.merge.is_none())
                        && !crate::fund_settlements::split_complete(&parts) {
                        issue("split_settlement_incomplete_at_cutoff", Some(o.id.clone()), amount);
                        continue;
                    }
                    if parts.iter().any(|r| r.preview.amounts.settlement_ms > at) {
                        issue(
                            "settlement_after_business_cutoff",
                            Some(o.id.clone()),
                            Some(r.preview.amounts.cash_amount),
                        );
                        continue;
                    }
                    for r in parts {
                        let j = crate::events::load(cn, &r.preview.context).map_err(err)?;
                        let end = *cash
                            .get(&r.preview.context.account)
                            .ok_or("结算现金账户不在冻结来源前缀")?;
                        let records = j.records().iter().filter(|v| v.seq <= end).collect::<Vec<_>>();
                        let n = records.iter().take_while(|v| v.recorded_ms <= known).count();
                        if records[n..].iter().any(|v| v.recorded_ms <= known) {
                            return Err("现金知识时间顺序不一致".into());
                        }
                        let seq = if n == 0 { 0 } else { records[n - 1].seq };
                        if !j.heads_at(seq).values().any(|v| {
                            v.event.id == r.cash_record.event.id && v.event.action.fact().is_some()
                        }) {
                            issue("settlement_cash_revised_or_unknown_at_cutoff", Some(o.id.clone()), Some(r.preview.amounts.cash_amount));
                        }
                    }
                }
                let observations = relevant
                    .iter()
                    .filter(|s| s.nav_date_ms <= at)
                    .map(|s| O {
                        id: s.id.clone(),
                        catalog: g.catalog.clone(),
                        fund: g.fund.clone(),
                        currency: s.currency.clone(),
                        kind: if s.status == S::Confirmed {
                            K::OfficialDisclosed
                        } else {
                            K::Estimate
                        },
                        nav: s.nav,
                        nav_date_ms: (s.status == S::Confirmed).then_some(s.nav_date_ms),
                        disclosure_date_ms: (s.status == S::Confirmed)
                            .then_some(s.disclosure_date_ms),
                        collected_ms: s.recorded_ms,
                        qdii: false,
                        source: s.source.clone(),
                        raw_fingerprint: s.evidence_fingerprint.clone(),
                        confidence: "source-declared; external/type unverified".into(),
                    })
                    .collect::<Vec<_>>();
                let nav = currency
                    .as_ref()
                    .map(|currency| {
                        nanfeng_core::fund_nav::resolve(
                            &observations,
                            &g.catalog,
                            &g.fund,
                            currency,
                            known,
                        )
                    })
                    .unwrap_or(N::Unknown {
                        reason: "missing_currency".into(),
                    });
                let projection = project(
                    &orders,
                    &confirmations,
                    owner,
                    &g.account,
                    &g.catalog,
                    &g.fund,
                    at,
                );
                let confirmed_shares = match &projection {
                    P::Ready { projection: p } => Some(p.confirmed_shares),
                    _ => None,
                };
                let value =
                    nanfeng_core::fund_nav::value_at_cutoff(&projection, &nav, at, nav_max_age);
                if let Some(reason) = value.reason {
                    issue(&reason, None, None)
                }
                let mut seen = BTreeSet::new();
                issues.retain(|i| seen.insert((i.code.clone(), i.order.clone())));
                let has_reinvestment=orders.iter().any(|o|o.account==g.account&&o.catalog==g.catalog&&o.fund==g.fund&&o.kind==FundOrderKind::ReinvestDividend&&matches!(states.get(&o.id),Some(OrderLifecycle::Confirmed)));
                let currency_conflict=orders.iter().any(|o|o.account==g.account&&o.catalog==g.catalog&&o.fund==g.fund&&matches!(states.get(&o.id),Some(OrderLifecycle::Confirmed))&&Some(o.currency.as_str())!=currency.as_deref());
                positions.insert(g.id.clone(),PerformancePosition{projection,has_reinvestment,currency_conflict});
                rows.push(Row {
                    pending_distribution:None,
                    group: g.clone(),
                    sources: relevant.iter().map(|s| s.id.clone()).collect(),
                    currency,
                    confirmed_shares,
                    value: value.confirmed_value,
                    nav,
                    converted: None,
                    issues,
                });
            }
            let excluded_groups = available(cn, owner, prefix.statements, known)?
                .into_iter()
                .filter(|g| !scope.groups.iter().any(|s| s.id == g.group.id))
                .map(|g| g.group.id)
                .collect();
            let excluded_cash = cash
                .keys()
                .filter(|id| !scope.cash_accounts.contains(id))
                .cloned()
                .collect();
            Ok((Evaluation {
                scope,
                rows,
                excluded_cash,
                excluded_groups,
                nav_max_age_ms: nav_max_age,
            },positions,source_rows))
        })())
    })
    .map_err(err)?
}
fn inventory_connection(cn: &Connection, owner: &str) -> Result<Inventory, String> {
    crate::identity_funds::bound(cn, owner)?;
    let cash=cn.prepare("SELECT e.id,e.label,c.currency,c.owner FROM engineering_accounts e JOIN cash_accounts c ON e.id=c.account ORDER BY e.rowid").map_err(err)?.query_map([],|r|Ok((CashAccount{id:r.get(0)?,label:r.get(1)?,currency:r.get(2)?},r.get::<_,String>(3)?))).map_err(err)?.collect::<Result<Vec<_>,_>>().map_err(err)?;
    if cash.iter().any(|(_, o)| o != owner) {
        return Err("组合现金目录身份不一致".into());
    }
    Ok(Inventory {
        cash: cash.into_iter().map(|(a, _)| a).collect(),
        groups: available(cn, owner, i64::MAX, i64::MAX)?,
        scopes: scope_list(cn, owner)?,
    })
}
fn scope_basis(inventory: &Inventory) -> Result<String, String> {
    hash(&(&inventory.cash, &inventory.groups, &inventory.scopes))
}
#[derive(Debug, thiserror::Error)]
enum Error {
    #[error(transparent)]
    Vault(#[from] crate::vault::VaultError),
    #[error("{0}")]
    Invalid(String),
}
impl<K: KeyRepository> Ledger<K> {
    pub fn fund_portfolio_inventory(&mut self) -> Result<Inventory, String> {
        self.vault
            .database()
            .read(|cn| Ok(inventory_connection(cn, &self.owner)))
            .map_err(err)?
    }
    pub fn prepare_fund_portfolio_scope(
        &mut self,
        mut draft: Draft,
        now: i64,
    ) -> Result<Preview, String> {
        self.financial_writable()?;
        if !(1..=nanfeng_core::fund_orders::MAX_TIME_MS).contains(&now) {
            return Err("范围时间无效".into());
        }
        validate_text(&draft.label, &draft.reason)?;
        draft.cash_accounts.sort();
        draft.groups.sort();
        if draft.cash_accounts.len() + draft.groups.len() == 0
            || draft.cash_accounts.windows(2).any(|w| w[0] == w[1])
            || draft.groups.windows(2).any(|w| w[0] == w[1])
        {
            return Err("请选择非重复的现金账户与持仓".into());
        }
        let inventory = self.fund_portfolio_inventory()?;
        if draft
            .cash_accounts
            .iter()
            .any(|id| !inventory.cash.iter().any(|c| &c.id == id))
        {
            return Err("现金账户不属于当前身份".into());
        }
        let groups = draft
            .groups
            .iter()
            .map(|id| {
                inventory
                    .groups
                    .iter()
                    .find(|g| &g.group.id == id && g.group.explicit_account)
                    .map(|g| g.group.clone())
                    .ok_or("基金账户归属未核实或持仓不存在".to_string())
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Preview {
            id: KeyId::generate().map_err(err)?.to_string(),
            owner: self.owner.clone(),
            draft,
            groups,
            input_fingerprint: scope_basis(&inventory)?,
            prepared_ms: now,
        })
    }
    pub fn finish_fund_portfolio_scope(
        &mut self,
        p: &Preview,
        publish: bool,
        now: i64,
    ) -> Result<Option<Scope>, String> {
        self.financial_writable()?;
        if !nanfeng_core::identity::valid_id(&p.id)
            || p.owner != self.owner
            || now < p.prepared_ms
            || now - p.prepared_ms > 300000
        {
            return Err("组合范围预览身份不符或过期".into());
        }
        if !publish {
            return Ok(None);
        }
        let current = self.prepare_fund_portfolio_scope(p.draft.clone(), now)?;
        if current.input_fingerprint != p.input_fingerprint || current.groups != p.groups {
            return Err("持仓来源已变化，请重新映射预览".into());
        }
        let scope = Scope {
            id: p.id.clone(),
            owner: self.owner.clone(),
            label: p.draft.label.clone(),
            cash_accounts: p.draft.cash_accounts.clone(),
            groups: p.groups.clone(),
            reason: p.draft.reason.clone(),
            confirmed_ms: now,
        };
        let b = serde_json::to_vec(&scope).map_err(err)?;
        self.vault
            .database()
            .write_domain(|tx| {
                let inventory = inventory_connection(tx, &self.owner).map_err(Error::Invalid)?;
                if scope_basis(&inventory).map_err(Error::Invalid)? != p.input_fingerprint {
                    return Err(Error::Invalid("范围来源在确认事务前已变化".into()));
                }
                tx.execute(
                    "INSERT INTO fund_portfolio_scopes VALUES(?1,?2,?3,?4)",
                    params![scope.id, scope.owner, b, bytes_hash(&b)],
                )
                .map_err(|e| Error::Invalid(err(e)))?;
                Ok(())
            })
            .map_err(err)?;
        Ok(Some(scope))
    }
}
