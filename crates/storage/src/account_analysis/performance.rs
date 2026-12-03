use nanfeng_core::{account_analysis::performance::Segment, broker_flex_statement::StandardMonth, decimal::DecimalValue as D, portfolio_returns::scoped::{Input, Flow}};
use chrono::NaiveDate;
fn day(s: &str) -> Result<i64, String> {
    NaiveDate::parse_from_str(s, "%Y%m%d").map_err(|_| "收益来源日期无效".to_owned())?
        .and_hms_opt(0,0,0).ok_or("收益来源日期无效".to_owned()).map(|d|d.and_utc().timestamp_millis())
}
pub(super) fn broker_segment(month: &StandardMonth, source: &str) -> Result<Option<Segment>, String> {
    let Some(nav) = month.nav_snapshots.first() else { return Ok(None) };
    let zero: D = "0".parse().unwrap();
    let mut issues = vec![];
    if nav.account != month.account || nav.starting.currency != nav.base_currency || nav.ending.currency != nav.base_currency { return Err("收益估值账户或币种不一致".into()) }
    // Absent external legs are unknown. A reconciled change alone cannot prove zero deposits.
    for key in ["depositsWithdrawals", "internalCashTransfers", "assetTransfers"] {
        if !nav.components.contains_key(key) { issues.push(format!("月报缺少资金流核对字段：{key}")); }
    }
    let sum = D::checked_sum_exact(&nav.components.values().copied().collect::<Vec<_>>()).map_err(|e|e.to_string())?;
    if nav.ending.amount.checked_sub_exact(nav.starting.amount).map_err(|e|e.to_string())? != sum { issues.push("月报资产变动未与收益和资金流核平".into()); }
    if ["internalCashTransfers", "assetTransfers"].iter().any(|k| nav.components.get(*k).is_some_and(|v|*v != zero)) { issues.push("资产或内部转移尚需核对外部资金流边界".into()); }
    let mut flows = vec![];
    for flow in &month.cash_flows {
        if flow.money.currency != nav.base_currency || flow.source_type != "Deposits/Withdrawals" { issues.push("出入金币种或类别尚需核对".into()); continue }
        flows.push(Flow { id: flow.stable_id.clone(), at_ms: day(flow.report_date.as_deref().unwrap_or(flow.date_time_text.split(';').next().unwrap_or("")))?, amount: Some(flow.money.amount), external: Some(true) });
    }
    let total = D::checked_sum_exact(&flows.iter().filter_map(|f|f.amount).collect::<Vec<_>>()).map_err(|e|e.to_string())?;
    if nav.components.get("depositsWithdrawals") != Some(&total) { issues.push("逐笔出入金与月报净入金未核平".into()); }
    Ok(Some(Segment { account: month.account.clone(), currency: nav.base_currency.clone(), source: source.into(), input: Input {
        from_ms: day(&nav.from_date)? - 86_400_000, to_ms: day(&nav.to_date)?, opening: Some(nav.starting.amount), closing: Some(nav.ending.amount),
        flows, points: vec![], reviewed: issues.is_empty(), approximate_requested: false, issues, fee_tax_proofs: vec![],
    }}))
}
