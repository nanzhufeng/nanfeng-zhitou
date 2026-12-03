//! Exact single-account observations. Never portfolio capital or certified returns.
use super::{Report,Row};
use crate::decimal::DecimalValue as D;
use serde::{Serialize,Deserialize};
use std::collections::{BTreeMap,BTreeSet};
use rust_decimal::RoundingStrategy::MidpointAwayFromZero;

pub const COMPONENTS:&[&str]=&["mtm","mtmAtPaxos","realized","changeInUnrealized","costAdjustments","transferredPnlAdjustments","depositsWithdrawals","carbonCredits","donations","internalCashTransfers","paxosTransfers","excessFundSweep","assetTransfers","debitCardActivity","billPay","grantActivity","dividends","withholdingTax","withholding871m","withholdingTaxCollected","changeInDividendAccruals","changeInLiteSurchargeAccruals","changeInCGTWithholdingAccruals","interest","changeInInterestAccruals","changeInIncentiveCouponAccruals","brokerFees","changeInBrokerFeeAccruals","advisorFees","clientFees","otherFees","otherIncome","feesReceivables","commissions","commissionsAtPaxos","referralFee","commissionCreditsRedemption","commissionReceivables","forexCommissions","transactionTax","taxReceivables","salesTax","billableSalesTax","softDollars","netFxTrading","fxTranslation","linkingAdjustments","other","corporateActionProceeds"];
const NEEDS_CLASSIFICATION:&[&str]=&["realized","changeInUnrealized","costAdjustments","transferredPnlAdjustments","internalCashTransfers","paxosTransfers","excessFundSweep","assetTransfers","debitCardActivity","billPay","grantActivity","netFxTrading","linkingAdjustments","corporateActionProceeds"];
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Evidence{pub section:String,pub kind:String,pub byte_start:usize,pub byte_end:usize,pub attributes:BTreeMap<String,String>}
impl From<&Row> for Evidence{fn from(r:&Row)->Self{Self{section:r.section.clone(),kind:r.kind.clone(),byte_start:r.byte_start,byte_end:r.byte_end,attributes:r.attributes.iter().filter(|(k,_)|!["accountId","acctAlias","model"].contains(&k.as_str())).map(|(k,v)|(k.clone(),v.clone())).collect()}}}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Day{
 pub date:String,pub opening:Option<D>,pub closing:Option<D>,pub capital_movement:Option<D>,pub nav_profit:Option<D>,pub profit:Option<D>,
 pub component_gap:Option<D>,pub cash_flow_gap:Option<D>,pub cash_deposit_gap:Option<D>,pub commission_gap:Option<D>,pub cash_commission_gap:Option<D>,pub issues:Vec<String>,
 pub nav:Option<Evidence>,pub cash_report:Option<Evidence>,pub cash:Vec<Evidence>,pub executions:Vec<Evidence>,
}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Amounts{pub version:String,pub sha256:String,pub currency:String,pub basis:String,pub days:Vec<Day>}
fn n(r:&Row,key:&str)->Option<D>{r.attributes.get(key).filter(|v|!v.is_empty()).and_then(|v|v.parse().ok())}
fn zero()->D{"0".parse().unwrap()}
fn sum(values:impl Iterator<Item=Option<D>>)->Option<D>{let values=values.collect::<Option<Vec<_>>>()?;D::checked_sum_exact(&values).ok()}
fn difference(a:Option<D>,b:Option<D>)->Option<D>{a?.checked_sub_exact(b?).ok()}
fn same_zero(v:Option<D>)->bool{v==Some(zero())}
const COMPONENT_GAP: &str = "NAV组成项与净资产变动未精确闭合；保留原差额";
const CASH_ID_GAP: &str = "现金原ID或报告日期缺失、重复或不一致";
const REPEATED_SOURCE_ID: &str = "同份原件跨日重复原ID，修订关系待核对";
const CASH_TYPE_GAP: &str = "存在未解释的现金类型，未认证金额";

fn source_bounds(day: &Day, currency: &str) -> Option<[D; 2]> {
    if let Some(amount) = day.profit {
        return Some([amount, amount]);
    }
    if currency != "USD" || day.issues.as_slice() != [COMPONENT_GAP] {
        return None;
    }
    let nav = day.nav_profit?;
    let components = nav.checked_sub_exact(day.component_gap?).ok()?;
    Some(if nav.decimal() <= components.decimal() { [nav, components] } else { [components, nav] })
}

fn display_agreement(bounds: [D; 2], currency: &str) -> Option<D> {
    let [lower, upper] = bounds;
    if currency != "USD" || lower == upper {
        return None;
    }
    let cents = |amount: D| amount.decimal().round_dp_with_strategy(2, MidpointAwayFromZero);
    (cents(lower) == cents(upper)).then(|| D::from_decimal(cents(lower)))
}
fn converted(r:&Row,amount:&str,code:&str,base:&str)->Option<D>{
 let value=n(r,amount)?;if code==base{return Some(value)}
 let fx=n(r,"fxRateToBase")?;if !fx.is_positive(){return None}value.checked_mul_lossless(fx).ok()
}
pub fn calculate(report:&Report,currency:&str,dates:&[String])->Result<Amounts,String>{
 if report.version!=super::VERSION||report.authenticity_verified||dates.len()>4096{return Err("Flex金额来源版本或范围无效".into())}
 let selected=dates.iter().collect::<BTreeSet<_>>();let mut out=Amounts{version:"ibkr-flex-account-amounts-v1".into(),sha256:report.sha256.clone(),currency:currency.into(),basis:"单一券商账户；同日报NAV变动减账户资金变动，费用已含在NAV中不重复扣除。仅逐项精确闭合时进入金额收益；不认证TWR、XIRR或组合外部本金。".into(),days:vec![]};
 let mut original_ids=BTreeMap::new();for r in report.days.iter().flat_map(|d|&d.rows){for key in if r.section=="CashTransactions"{&["transactionID"][..]}else if r.section=="Trades"&&r.attributes.get("levelOfDetail").map(String::as_str)==Some("EXECUTION"){&["tradeID","ibExecID"][..]}else{&[][..]}{if let Some(id)=r.attributes.get(*key).filter(|v|!v.is_empty()){*original_ids.entry((r.section.as_str(),*key,id.as_str())).or_insert(0usize)+=1}}}
 for day in report.days.iter().filter(|d|selected.contains(&d.date)){
  let rows=|section:&str,kind:&str|day.rows.iter().filter(move|r|r.section==section&&r.kind==kind).collect::<Vec<_>>();
  let navs=rows("ChangeInNAV","ChangeInNAV");let reports=rows("CashReport","CashReportCurrency").into_iter().filter(|r|r.attributes.get("currency").map(String::as_str)==Some("BASE_SUMMARY")&&r.attributes.get("levelOfDetail").map(String::as_str)==Some("BaseCurrency")).collect::<Vec<_>>();
  let cash=rows("CashTransactions","CashTransaction");let trades=rows("Trades","Trade").into_iter().filter(|r|r.attributes.get("levelOfDetail").map(String::as_str)==Some("EXECUTION")).collect::<Vec<_>>();
  let mut d=Day{date:day.date.clone(),opening:None,closing:None,capital_movement:None,nav_profit:None,profit:None,component_gap:None,cash_flow_gap:None,cash_deposit_gap:None,commission_gap:None,cash_commission_gap:None,issues:vec![],nav:None,cash_report:None,cash:cash.iter().map(|r|Evidence::from(*r)).collect(),executions:trades.iter().map(|r|Evidence::from(*r)).collect()};
  if ["ChangeInNAV","CashReport","CashTransactions","Trades","EquitySummaryInBase"].iter().any(|s|!day.sections.contains(*s)){d.issues.push("日报缺少必要来源区段，不能将缺项视为零".into())}
  if navs.len()!=1{d.issues.push("当日NAV变动来源缺失或不唯一".into());out.days.push(d);continue}
  let nav=navs[0];d.nav=Some(nav.into());let compact=day.date.replace('-',"");
  if nav.attributes.get("currency").map(String::as_str)!=Some(currency){return Err("Flex金额与PA币种不一致".into())}
  if nav.attributes.get("fromDate")!=Some(&compact)||nav.attributes.get("toDate")!=Some(&compact){d.issues.push("NAV变动日期不匹配".into())}
  d.opening=n(nav,"startingValue");d.closing=n(nav,"endingValue");d.capital_movement=n(nav,"depositsWithdrawals");let change=difference(d.closing,d.opening);d.nav_profit=difference(change,d.capital_movement);
  let equities=rows("EquitySummaryInBase","EquitySummaryByReportDateInBase");let current=equities.iter().filter(|r|r.attributes.get("reportDate")==Some(&compact)&&r.attributes.get("currency").map(String::as_str)==Some(currency)).collect::<Vec<_>>();let previous=equities.iter().filter(|r|r.attributes.get("reportDate")!=Some(&compact)&&r.attributes.get("currency").map(String::as_str)==Some(currency)).collect::<Vec<_>>();
  if current.len()!=1||previous.len()!=1||n(current[0],"total")!=d.closing||n(previous[0],"total")!=d.opening||!previous[0].attributes.get("reportDate").is_some_and(|v|v<&compact){d.issues.push("NAV期初期末与同源权益摘要未精确闭合".into())}
  let components=sum(COMPONENTS.iter().map(|k|n(nav,k)));d.component_gap=difference(change,components);
  if !same_zero(d.component_gap){d.issues.push(COMPONENT_GAP.into())}
  if NEEDS_CLASSIFICATION.iter().any(|k|!same_zero(n(nav,k))){d.issues.push("存在尚未解释的转移或替代盈亏字段".into())}
  if nav.attributes.keys().any(|k|!COMPONENTS.contains(&k.as_str())&&!["accountId","acctAlias","model","currency","fromDate","toDate","startingValue","endingValue","twr"].contains(&k.as_str())){d.issues.push("存在未知NAV字段，未认证金额".into())}
  let mut ids=BTreeSet::new();let cash_valid=cash.iter().all(|r|r.attributes.get("transactionID").is_some_and(|id|!id.is_empty()&&ids.insert(id.clone()))&&r.attributes.get("reportDate")==Some(&compact));
  let cash_deposits=sum(cash.iter().filter(|r|r.attributes.get("type").map(String::as_str)==Some("Deposits/Withdrawals")).map(|r|r.attributes.get("currency").and_then(|code|converted(r,"amount",code,currency))));
  if !cash_valid{d.issues.push(CASH_ID_GAP.into())}
  if cash.iter().any(|r|r.attributes.get("transactionID").is_some_and(|id|original_ids.get(&("CashTransactions","transactionID",id.as_str()))!=Some(&1)))||trades.iter().any(|r|["tradeID","ibExecID"].iter().any(|key|r.attributes.get(*key).is_some_and(|id|original_ids.get(&("Trades",*key,id.as_str()))!=Some(&1)))){d.issues.push(REPEATED_SOURCE_ID.into())}
  if cash.iter().any(|r|!r.attributes.get("type").is_some_and(|v|["Deposits/Withdrawals","Dividends","Withholding Tax","Broker Interest Paid","Broker Interest Received","Other Fees"].contains(&v.as_str()))){d.issues.push(CASH_TYPE_GAP.into())}
  if cash.iter().any(|r|r.attributes.get("currency").and_then(|code|converted(r,"amount",code,currency)).is_none()){d.issues.push("现金原币金额或到基准币汇率缺失".into())}
  let mut exec_ids=BTreeSet::new();let mut trade_ids=BTreeSet::new();let trades_valid=trades.iter().all(|r|r.attributes.get("ibExecID").is_some_and(|id|!id.is_empty()&&exec_ids.insert(id.clone()))&&r.attributes.get("tradeID").is_some_and(|id|!id.is_empty()&&trade_ids.insert(id.clone()))&&r.attributes.get("reportDate")==Some(&compact));
  if !trades_valid{d.issues.push("执行原ID或报告日期缺失、重复或不一致".into())}
  let commission=sum(trades.iter().map(|r|{
   let code=r.attributes.get("ibCommissionCurrency")?;if code==currency{return n(r,"ibCommission")}
   if r.attributes.get("currency")==Some(code){return converted(r,"ibCommission",code,currency)}
   let rates=day.rows.iter().filter(|x|x.section=="ConversionRates"&&x.kind=="ConversionRate"&&x.attributes.get("fromCurrency")==Some(code)&&x.attributes.get("toCurrency").map(String::as_str)==Some(currency)&&x.attributes.get("reportDate")==Some(&compact)).collect::<Vec<_>>();
   if rates.len()!=1{return None}let fx=n(rates[0],"rate")?;if !fx.is_positive(){return None}n(r,"ibCommission")?.checked_mul_lossless(fx).ok()
  }));d.commission_gap=difference(n(nav,"commissions"),commission);
  if !same_zero(d.commission_gap){d.issues.push("执行费用与NAV佣金未精确闭合或缺原币汇率".into())}
  if reports.len()!=1{d.issues.push("基准币现金摘要缺失或不唯一".into())}else{
   let cash_report=reports[0];d.cash_report=Some(cash_report.into());
   if cash_report.attributes.get("fromDate")!=Some(&compact)||cash_report.attributes.get("toDate")!=Some(&compact){d.issues.push("现金摘要日期与日报不一致".into())}
   let movement=sum([n(cash_report,"depositWithdrawals"),n(cash_report,"accountTransfers"),n(cash_report,"internalTransfers")].into_iter());d.cash_flow_gap=difference(d.capital_movement,movement);
   d.cash_deposit_gap=difference(n(cash_report,"depositWithdrawals"),cash_deposits);d.cash_commission_gap=difference(n(cash_report,"commissions"),commission);
   if !same_zero(d.cash_flow_gap)||!same_zero(d.cash_deposit_gap){d.issues.push("现金及账户转移与NAV资金变动未精确闭合".into())}
   if !same_zero(d.cash_commission_gap){d.issues.push("现金摘要与执行佣金未精确闭合".into())}
  }
  if d.nav_profit.is_none(){d.issues.push("同源NAV或资金变动数值缺失".into())}
  if d.issues.is_empty(){d.profit=d.nav_profit}
  out.days.push(d);
 }
 Ok(out)
}

/// Roll verified account capital from a confirmed, dated balance. A missing or
/// unclassified transfer ends coverage in that direction.
pub fn principal_returns_from_anchor(
    report: &Report,
    currency: &str,
    anchor_date: &str,
    anchor_capital: D,
) -> Result<BTreeMap<String, crate::account_analysis::PrincipalReturn>, String> {
    if !anchor_capital.is_positive() || anchor_date.parse::<jiff::civil::Date>().is_err() {
        return Err("本金确认日期或金额无效".into());
    }
    let dates = report.days.iter().map(|day| day.date.clone()).collect::<Vec<_>>();
    let amounts = calculate(report, currency, &dates)?;
    let days = amounts.days.as_slice();
    let close = |index: usize| -> Option<D> {
        let day = &days[index];
        let nav = day.nav.as_ref()?;
        let key = day.date.replace('-', "");
        if nav.attributes.get("fromDate") != Some(&key) || nav.attributes.get("toDate") != Some(&key) {
            return None;
        }
        let mut equities = report.days[index].rows.iter().filter(|row|
            row.section == "EquitySummaryInBase" && row.kind == "EquitySummaryByReportDateInBase"
                && row.attributes.get("reportDate") == Some(&key)
                && row.attributes.get("currency").map(String::as_str) == Some(currency));
        let equity = n(equities.next()?, "total")?;
        (equities.next().is_none() && day.closing == Some(equity)).then_some(equity)
    };
    let movement = |index: usize| -> Option<D> {
        let day = &days[index];
        let previous = &days[index - 1];
        let previous_close = close(index - 1)?;
        close(index)?;
        if previous.date >= day.date || day.opening != Some(previous_close)
            || !same_zero(day.cash_flow_gap) || !same_zero(day.cash_deposit_gap)
            || !report.days[index].sections.contains("CashTransactions")
            || day.issues.iter().any(|issue| [CASH_ID_GAP, REPEATED_SOURCE_ID, CASH_TYPE_GAP].contains(&issue.as_str()))
        {
            return None;
        }
        let key = day.date.replace('-', "");
        let cash = &day.cash_report.as_ref()?.attributes;
        if cash.get("fromDate") != Some(&key) || cash.get("toDate") != Some(&key) {
            return None;
        }
        let is_zero = |attributes: &BTreeMap<String, String>, key: &str| {
            attributes.get(key).and_then(|value| value.parse().ok()) == Some(zero())
        };
        let nav = &day.nav.as_ref()?.attributes;
        if !["accountTransfers", "internalTransfers"].iter().all(|key| is_zero(cash, key))
            || !["internalCashTransfers", "assetTransfers", "paxosTransfers", "excessFundSweep", "linkingAdjustments",
                "debitCardActivity", "billPay", "grantActivity", "donations", "carbonCredits"]
                .iter().all(|key| is_zero(nav, key))
        {
            return None;
        }
        let previous_key = previous.date.replace('-', "");
        let prior_equity = report.days[index].rows.iter().filter(|row|
            row.section == "EquitySummaryInBase" && row.kind == "EquitySummaryByReportDateInBase"
                && row.attributes.get("reportDate") == Some(&previous_key)
                && row.attributes.get("currency").map(String::as_str) == Some(currency)
                && n(row, "total") == Some(previous_close)).count();
        if prior_equity != 1 {
            return None;
        }
        day.capital_movement
    };
    let mut rates = BTreeMap::new();
    let Some(anchor) = days.partition_point(|day| day.date.as_str() <= anchor_date).checked_sub(1) else {
        return Ok(rates);
    };
    if days[anchor].date != anchor_date && (anchor + 1 == days.len() || !same_zero(movement(anchor + 1))) {
        return Ok(rates);
    }
    let mut record = |index: usize, capital: D| {
        let profit = close(index)?.checked_sub_exact(capital).ok()?;
        let rate = crate::account_analysis::principal_return(Some(profit), Some(capital));
        rate.rate.as_ref()?;
        rates.insert(days[index].date.clone(), rate);
        Some(())
    };
    if record(anchor, anchor_capital).is_none() {
        return Ok(rates);
    }
    let mut capital = anchor_capital;
    for index in (1..=anchor).rev() {
        let Some(previous) = movement(index).and_then(|amount| capital.checked_sub_exact(amount).ok()) else { break };
        if record(index - 1, previous).is_none() { break }
        capital = previous;
    }
    capital = anchor_capital;
    for index in anchor + 1..days.len() {
        let Some(next) = movement(index).and_then(|amount| capital.checked_add_exact(amount).ok()) else { break };
        if record(index, next).is_none() { break }
        capital = next;
    }
    Ok(rates)
}

/// Reuse the selected PA date axis and rate series; source amounts never fill missing days.
pub fn apply(report:&Report,performance:&mut crate::account_analysis::performance::Performance,calendar:&mut crate::account_analysis::calendar::Calendar)->Result<(),String>{
 if report.account!=performance.account||report.account!=calendar.account{return Err("Flex金额账户不匹配".into())}
 let dates=performance.points.iter().map(|p|jiff::Timestamp::from_millisecond(p.at_ms).map(|t|t.to_zoned(jiff::tz::TimeZone::UTC).date().to_string()).map_err(|_|"金额日期无效")).collect::<Result<Vec<_>,_>>()?;
 let result=calculate(report,&performance.currency,&dates)?;let by_date=result.days.iter().map(|d|(d.date.as_str(),d)).collect::<BTreeMap<_,_>>();
 let source_order=report.days.iter().enumerate().map(|(i,d)|(d.date.as_str(),i)).collect::<BTreeMap<_,_>>();
 let currency = performance.currency.as_str();
 let extend = |(previous, total): (Option<(&Day, usize)>, [D; 2]), date: &str| {
  let day = *by_date.get(date)?;
  let index = *source_order.get(date)?;
  if previous.is_some_and(|(p, i)| i + 1 != index || p.closing != day.opening) { return None }
  let [lower, upper] = source_bounds(day, currency)?;
  Some((Some((day, index)), [total[0].checked_add_exact(lower).ok()?, total[1].checked_add_exact(upper).ok()?]))
 };
 let empty = (None, [zero(), zero()]);
 let aggregate=|dates:&[&str]|->Option<[D; 2]>{
  if dates.is_empty() { return None }
  dates.iter().try_fold(empty, |acc, date| extend(acc, date)).map(|(_, total)| total)
 };
 let exact=|[lower,upper]:[D; 2]|(lower==upper).then_some(lower);
 let mut running = Some(empty);
 for (point, date) in performance.points.iter_mut().zip(&dates) {
  running = running.and_then(|acc| extend(acc, date));
  let total = running.map(|(_, total)| total);
  point.profit=total.and_then(exact);
  point.source_profit_display=total.and_then(|total|display_agreement(total,currency));
 }
 for cell in calendar.days.iter_mut().chain(&mut calendar.weeks).chain(&mut calendar.months).chain(&mut calendar.years).chain(&mut calendar.stage){
  let dates=performance.points.iter().zip(&dates).filter(|(p,_)|p.at_ms>=cell.from_ms&&p.at_ms<=cell.to_ms).map(|(_,date)|date.as_str()).collect::<Vec<_>>();
  let total=aggregate(&dates);
  cell.profit=total.and_then(exact);
  cell.source_profit_display=total.and_then(|total|display_agreement(total,currency));
  if cell.profit.is_some(){cell.issues.retain(|s|s!="券商来源收益率；金额盈亏缺少完整资金流与费用依据");cell.issues.push("同源单账户金额；不代表组合外部本金或软件认证收益率".into())}
 }
 let series=performance.reported_daily.as_mut().ok_or("金额须附属于已选PA日源")?;series.flex_amounts=Some(result);Ok(())
}
