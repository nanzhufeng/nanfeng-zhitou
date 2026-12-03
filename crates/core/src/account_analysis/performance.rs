//! Account-scoped, source-linked return series. No interpolation or financial writes.
use crate::{decimal::DecimalValue as D, portfolio_returns::scoped, strict_returns::StrictTwrStatus, strict_xirr::StrictXirrResult};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Segment {
    pub account: String,
    pub currency: String,
    pub source: String,
    pub input: scoped::Input,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Point {
    pub at_ms: i64,
    pub source: String,
    pub net_assets: Option<D>,
    pub profit: Option<D>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    pub source_profit_display: Option<D>,
    pub twr: StrictTwrStatus,
    pub mwr_annualized: StrictXirrResult,
    pub mwr_period: Option<crate::certified_math::RateInterval>,
    pub mwr_period_issue: Option<String>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    pub principal_return:Option<super::PrincipalReturn>,
    pub external_flows: Vec<scoped::Flow>,
    pub issues: Vec<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Performance {
    #[serde(default,skip_serializing_if="Option::is_none")]
    pub reported_daily:Option<crate::broker_daily::analysis::Series>,
    pub account: String,
    pub currency: String,
    pub from_ms: Option<i64>,
    pub points: Vec<Point>,
    pub observed_drawdown: Option<super::drawdown::Drawdown>,
    pub drawdown_issue: Option<String>,
}
/// A calendar bucket needs one interval result, without solving every prefix again.
pub fn summarize(account:&str,currency:&str,segments:&[Segment])->Result<Option<Point>,String>{
 if segments.len()>1200{return Err("账户收益来源超过读取范围".into())}
 let Some(first)=segments.first()else{return Ok(None)};
 let mut combined=first.clone();combined.input.flows.clear();combined.input.points.clear();combined.input.issues.clear();combined.input.fee_tax_proofs.clear();
 let mut previous=None;let mut sources=std::collections::BTreeSet::new();
 for segment in segments{
  if segment.account!=account||segment.currency!=currency||segment.source.is_empty()||!sources.insert(&segment.source){return Err("收益来源账户、币种或身份不一致".into())}
  let input=&segment.input;
  if let Some((end,closing))=previous{if input.to_ms<=end{return Err("收益来源日期顺序无效".into())}if input.from_ms!=end||input.opening!=closing{combined.input.issues.push("历史估值不连续，请核对缺月或期初资产".into())}}
  combined.input.to_ms=input.to_ms;combined.input.closing=input.closing;combined.input.flows.extend(input.flows.clone());combined.input.points.extend(input.points.clone());combined.input.issues.extend(input.issues.clone());combined.input.fee_tax_proofs.extend(input.fee_tax_proofs.clone());combined.input.reviewed &=input.reviewed;previous=Some((input.to_ms,input.closing));
 }
 Ok(calculate(account,currency,&[combined])?.points.into_iter().last())
}
/// Each endpoint is recomputed from the selected opening and all preceding flows.
/// Missing months, different currencies and inconsistent openings never form a line.
pub fn calculate(account: &str, currency: &str, segments: &[Segment]) -> Result<Performance, String> {
    let mut out = Performance { reported_daily:None,account: account.into(), currency: currency.into(), from_ms: segments.first().map(|s| s.input.from_ms), points: vec![], observed_drawdown: None, drawdown_issue: Some("暂无可核对收益序列".into()) };
    let Some(first) = segments.first() else { return Ok(out) };
    if segments.len() > 1200 { return Err("账户收益来源超过读取范围".into()) }
    let mut input = first.input.clone();
    input.flows.clear(); input.points.clear(); input.issues.clear();
    let mut previous = None;
    let mut sources = std::collections::BTreeSet::new();
    for segment in segments {
        let next = &segment.input;
        if segment.account != account || segment.currency != currency || segment.source.is_empty() || !sources.insert(&segment.source) {
            return Err("收益来源账户、币种或身份不一致".into())
        }
        if let Some((to, closing)) = previous {
            if next.from_ms != to || next.opening != closing { input.issues.push("历史估值不连续，请核对缺月或期初资产".into()); }
            if next.to_ms <= to { return Err("收益来源日期顺序无效".into()) }
        }
        input.to_ms = next.to_ms;
        input.closing = next.closing;
        input.flows.extend(next.flows.clone());
        input.points.extend(next.points.clone());
        input.issues.extend(next.issues.clone());
        input.reviewed &= next.reviewed;
        let result = scoped::calculate_account_v4(&input);
        let exact_no_flow=if input.flows.iter().all(|f|f.external!=Some(true)){match &result.twr{StrictTwrStatus::Certified{interval,..}=>Some(interval.clone()),_=>None}}else{None};
        let (mwr_period,mwr_period_issue) = if let Some(interval)=exact_no_flow{(Some(interval),None)}else{match &result.xirr.status {
            crate::strict_xirr::StrictXirrStatus::Unique{root} => {
                // No external flow: interval MWR equals the exact endpoint ratio.
                let converted=if input.flows.iter().all(|f|f.external!=Some(true)) {
                    match &result.twr { StrictTwrStatus::Certified{interval,..}=>Ok(interval.clone()),_=>super::period_rate::convert(root,input.to_ms/86_400_000-input.from_ms/86_400_000) }
                } else {super::period_rate::convert(root,input.to_ms/86_400_000-input.from_ms/86_400_000)};
                match converted {Ok(r)=>(Some(r),None),Err(e)=>(None,Some(e.into()))}
            },
            _ => (None,Some("资金加权收益未得到唯一解".into()))
        }};
        out.points.push(Point { principal_return:None,at_ms: next.to_ms, source: segment.source.clone(), net_assets: next.closing,
            mwr_period, mwr_period_issue, profit: result.money_pnl, source_profit_display:None, twr: result.twr, mwr_annualized: result.xirr,
            external_flows: next.flows.iter().filter(|f| f.external == Some(true)).cloned().collect(), issues: result.issues });
        previous = Some((next.to_ms, next.closing));
    }
    match super::drawdown::calculate(first.input.from_ms,&out.points) {
        Ok(value)=>{out.observed_drawdown=Some(value);out.drawdown_issue=None},
        Err(issue)=>out.drawdown_issue=Some(issue),
    }
    Ok(out)
}
