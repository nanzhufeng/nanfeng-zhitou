//! Private read projection of immutable broker evidence. No postings or edits.

pub mod broker_local;
pub mod activity;
mod fund_ledger;
pub mod fund_calendar;
pub mod classification;
pub mod securities_ledger;
mod securities_cash;
mod securities_history;
mod fund_ledger_history;
mod valuation_time;
mod fund_ledger_nav;
pub mod principal_store;
pub use fund_ledger_nav::FundNavSource;
mod fund_ledger_costs;
mod allocation;
mod risk;
mod performance;
mod reporting;
mod benchmarks;
use crate::{ledger_workflow::Ledger,credentials::KeyRepository,broker_months::RawMetadata};
use nanfeng_core::{account_analysis::{BrokerPeriod,SecurityProfit,broker_period,combine_periods},broker_flex_statement::NAVSnapshot};
use rusqlite::params;
use serde::{Serialize,Deserialize};

#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Period {
 pub raw_id:String,pub raw_sha256:String,pub opening_raw_id:Option<String>,
 pub result:BrokerPeriod,pub nav:Option<NAVSnapshot>,
}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct BrokerAnalysis {
 #[serde(default,skip_serializing_if="Option::is_none")]pub risk:Option<nanfeng_core::account_analysis::risk::Report>,
 #[serde(default,skip_serializing_if="Option::is_none")]pub allocation:Option<nanfeng_core::account_analysis::allocation::Allocation>,
 pub version:String,pub account:String,pub selected_raw_id:String,pub periods:Vec<Period>,
 pub rows:Vec<SecurityProfit>,pub from_date:Option<String>,pub to_date:Option<String>,pub issues:Vec<String>,
 pub snapshot:Option<crate::ibkr_screenshot::Record>,
 #[serde(default)]pub exposure:Option<nanfeng_core::account_analysis::Exposure>,
 pub performance:nanfeng_core::account_analysis::performance::Performance,
 pub benchmarks:Vec<nanfeng_core::account_analysis::benchmarks::Comparison>,
 pub calendar:nanfeng_core::account_analysis::calendar::Calendar,
 pub principal_return:nanfeng_core::account_analysis::PrincipalReturn,
 pub principal_dates:Vec<String>,
}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct FundAnalysis {
 #[serde(default,skip_serializing_if="Option::is_none")]pub risk:Option<nanfeng_core::account_analysis::risk::Report>,
 #[serde(default,skip_serializing_if="Option::is_none")]pub allocation:Option<nanfeng_core::account_analysis::allocation::Allocation>,
 #[serde(default,skip_serializing_if="Option::is_none")]pub principal_source:Option<principal_store::Record>,
 #[serde(default,skip_serializing_if="Option::is_none")]pub nav_source:Option<FundNavSource>,
 #[serde(default)]pub benchmarks:Vec<nanfeng_core::account_analysis::benchmarks::Comparison>,
 #[serde(default)]pub scope:Option<crate::fund_portfolio::Scope>,
 pub version:String,pub accounts:Vec<String>,pub rows:Vec<nanfeng_core::account_analysis::funds::FundProfit>,pub from_date:Option<String>,pub to_date:Option<String>,
 pub principal_return:nanfeng_core::account_analysis::PrincipalReturn,
 pub principal_dates:Vec<String>,
 pub performance:Option<nanfeng_core::account_analysis::performance::Performance>,
 pub calendar:Option<nanfeng_core::account_analysis::calendar::Calendar>,
 pub issues:Vec<String>,
}
fn broker_snapshot_principal(
    record: Option<&crate::ibkr_screenshot::Record>,
) -> (nanfeng_core::account_analysis::PrincipalReturn, Vec<String>) {
    let snapshot = record.map(|record| &record.snapshot);
    let principal = snapshot.and_then(|snapshot| snapshot.principal.amount.parse().ok());
    let summary = snapshot.and_then(|snapshot| snapshot.account_summary.as_ref());
    let nav = summary.and_then(|summary| summary.net_asset.parse::<nanfeng_core::decimal::DecimalValue>().ok());
    let net_profit = nav.zip(principal).and_then(|(nav, principal)| nav.checked_sub_exact(principal).ok());
    let dates = summary.and_then(|summary| summary.source_date.clone())
        .or_else(|| snapshot.and_then(|snapshot| snapshot.source_date.clone()))
        .into_iter().collect();
    (nanfeng_core::account_analysis::principal_return(net_profit, principal), dates)
}

impl<K:KeyRepository> Ledger<K> {
 pub fn fund_account_analysis(&mut self,accounts:&[String],histories:&std::collections::BTreeMap<String,nanfeng_core::account_analysis::funds::NavHistory>,from:Option<&str>,to:Option<&str>)->Result<FundAnalysis,String>{self.fund_account_analysis_with_benchmarks(accounts,histories,from,to,&[])}
 pub fn fund_account_analysis_with_benchmarks(&mut self,accounts:&[String],histories:&std::collections::BTreeMap<String,nanfeng_core::account_analysis::funds::NavHistory>,from:Option<&str>,to:Option<&str>,benchmark_histories:&[nanfeng_core::account_analysis::benchmarks::RawHistory])->Result<FundAnalysis,String>{
  benchmarks::validate(benchmark_histories)?;
  self.broker_month_read_identity()?;
  let view=self.fund_view()?;
  let enabled:std::collections::BTreeSet<_>=view.accounts.iter().filter(|a|a.profile.enabled).map(|a|a.account.id.as_str()).collect();
  let selected:std::collections::BTreeSet<_>=accounts.iter().map(String::as_str).collect();
  if selected.len()!=accounts.len()||selected.len()>32||selected.iter().any(|id|!enabled.contains(id)){return Err("基金账户范围不一致".into())}
  let selected=if selected.is_empty(){enabled}else{selected};
  let mut observations=vec![];
  let mut summaries=std::collections::BTreeMap::new();
  let mut principal_bases=vec![];
  for saved in self.fund_display_bootstrap()? {
   if !selected.contains(saved.account.as_str()){continue}
   let stamp=(saved.snapshot["asOf"].as_str().unwrap_or("").to_owned(),saved.collected,saved.id.clone());
   if summaries.get(&saved.account).is_none_or(|(old,_)|&stamp>old){summaries.insert(saved.account.clone(),(stamp,saved.snapshot["profitSummary"].clone()));}
   if let (Some(principal),Some(net_profit),Some(at_ms))=(saved.snapshot["profitSummary"]["cumulativeCapital"].as_str().and_then(|v|v.parse::<nanfeng_core::decimal::DecimalValue>().ok()).filter(|v|v.is_positive()),saved.snapshot["profitSummary"]["cumulative"].as_str().and_then(|v|v.parse().ok()),saved.snapshot["asOf"].as_str().and_then(|s|chrono::NaiveDate::parse_from_str(s,"%Y-%m-%d").ok()).and_then(|d|d.and_hms_opt(0,0,0)).map(|d|d.and_utc().timestamp_millis())){
    principal_bases.push(nanfeng_core::account_analysis::calendar::PrincipalObservation{account:saved.account.clone(),currency:"CNY".into(),at_ms,principal,net_profit,source:saved.id.clone()});
   }
   let snapshot=serde_json::from_value(saved.snapshot).map_err(|_|"基金截图分析资料无效")?;
   observations.push(nanfeng_core::account_analysis::funds::Observation{account:saved.account,id:saved.id,sha256:saved.sha256,collected:saved.collected,snapshot});
  }
  let rows=nanfeng_core::account_analysis::funds::analyze(&observations,histories,from,to)?;
  let sum=|field:&str|->Option<nanfeng_core::decimal::DecimalValue>{if summaries.len()!=selected.len()||summaries.is_empty(){return None}let values=summaries.values().map(|(_,s)|s[field].as_str()?.parse().ok()).collect::<Option<Vec<nanfeng_core::decimal::DecimalValue>>>()?;if field=="cumulativeCapital"&&values.iter().any(|v|!v.is_positive()){return None}nanfeng_core::decimal::DecimalValue::checked_sum_exact(&values).ok()};
  // Lifetime numerator advances with each latest confirmed unchanged holding's NAV.
  // The visible date window never changes principal or substitutes interval profit.
  let lifetime=nanfeng_core::account_analysis::funds::analyze(&observations,histories,None,None)?;
  let mut principal_dates=std::collections::BTreeSet::new();
  let changes=selected.iter().map(|account|->Option<nanfeng_core::decimal::DecimalValue>{
   let (stamp,_)=summaries.get(*account)?;
   let source=observations.iter().find(|o|o.account==*account&&o.id==stamp.2)?;
   if !source.snapshot.unchanged{return None}
   let changes=source.snapshot.rows.iter().map(|holding|{
    let row=lifetime.iter().find(|r|r.account==*account&&r.symbol==holding.code&&!r.closed)?;
    principal_dates.insert(row.profit_date.clone()?);
    row.value?.checked_sub_exact(holding.amount).ok()
   }).collect::<Option<Vec<_>>>()?;
   if changes.is_empty(){principal_dates.insert(source.snapshot.as_of.clone());}
   nanfeng_core::decimal::DecimalValue::checked_sum_exact(&changes).ok()
  }).collect::<Option<Vec<_>>>();
  let latest_profit=sum("cumulative").zip(changes).and_then(|(profit,changes)|{
   let delta=nanfeng_core::decimal::DecimalValue::checked_sum_exact(&changes).ok()?;
   profit.checked_add_exact(delta).ok()
  });
  let principal_return=nanfeng_core::account_analysis::principal_return(latest_profit,sum("cumulativeCapital"));
  let principal_dates=if latest_profit.is_some(){principal_dates.into_iter().collect()}else{vec![]};
  let selected=selected.into_iter().map(str::to_owned).collect::<Vec<_>>();
  let bases=principal_bases;
  let series=if selected.is_empty(){None}else{Some(nanfeng_core::account_analysis::fund_series::calculate(&selected,&observations,histories,&bases,from,to)?)};
  let principal_dates=series.as_ref().filter(|s|s.principal_return.net_profit.is_some()).map(|s|s.principal_dates.clone()).unwrap_or(principal_dates);
  let principal_return=series.as_ref().filter(|s|s.principal_return.net_profit.is_some()).map(|s|s.principal_return.clone()).unwrap_or(principal_return);
  let issues=series.as_ref().map(|s|s.issues.clone()).unwrap_or_default();
  let mut benchmarks=series.as_ref().map(|s|benchmarks::read(&s.performance.account,&s.performance.currency,&s.segments,benchmark_histories)).transpose()?.unwrap_or_default();
  let mut capital_parts=vec![];
  for account in &selected {
   if let Some((stamp,summary))=summaries.get(account.as_str()) {
    if let Some(raw)=summary.get("principalHistory") {
     let history:nanfeng_core::account_analysis::principal::SourceHistory=serde_json::from_value(raw.clone()).map_err(|_|"基金本金投入来源无效")?;
     let basis=history.bind(account,"CNY",&stamp.0,&stamp.2)?;
     let expected=summary["cumulativeCapital"].as_str().and_then(|v|v.parse::<nanfeng_core::decimal::DecimalValue>().ok()).ok_or("基金本金合计缺失")?;
     let source_at=chrono::NaiveDate::parse_from_str(&stamp.0,"%Y-%m-%d").map_err(|_|"基金本金日期无效")?.and_hms_opt(0,0,0).unwrap().and_utc().timestamp_millis();
     if source_at<=basis.through_ms && basis.principal_at(source_at)?!=expected{return Err("基金本金逐笔投入与已确认合计不一致".into())}
     let own=nanfeng_core::account_analysis::fund_series::calculate(&[account.clone()],&observations.iter().filter(|o|o.account==*account).cloned().collect::<Vec<_>>(),histories,&bases.iter().filter(|b|b.account==*account).cloned().collect::<Vec<_>>(),None,None)?;
     let actual=own.performance.points.iter().filter_map(|p|{let own=p.principal_return.as_ref()?;Some(nanfeng_core::account_analysis::calendar::PrincipalObservation{account:account.clone(),currency:"CNY".into(),at_ms:p.at_ms,principal:own.principal?,net_profit:own.net_profit?,source:p.source.clone()})}).collect();
     capital_parts.push((basis,actual));
    }
   }
  }
  if capital_parts.len()==selected.len()&&!capital_parts.is_empty(){
   let actual=series.as_ref().map(|s|s.performance.points.iter().filter_map(|p|{let own=p.principal_return.as_ref()?;Some(nanfeng_core::account_analysis::calendar::PrincipalObservation{account:s.performance.account.clone(),currency:s.performance.currency.clone(),at_ms:p.at_ms,principal:own.principal?,net_profit:own.net_profit?,source:p.source.clone()})}).collect::<Vec<_>>()).unwrap_or_default();
   benchmarks::add_principal_many(&mut benchmarks,benchmark_histories,&capital_parts,&actual);
  }
  let risk=series.as_ref().map(|s|risk::read(&s.performance.account,&s.performance.currency,&s.performance,&benchmarks));
  let performance=series.as_ref().map(|s|s.performance.clone());let calendar=series.and_then(|s|(!s.calendar.days.is_empty()).then_some(s.calendar));
  Ok(FundAnalysis{risk,allocation:None,principal_source:None,nav_source:None,benchmarks,scope:None,version:"fund-account-analysis-v1".into(),accounts:selected,rows,from_date:from.map(str::to_owned),to_date:to.map(str::to_owned),principal_return,principal_dates,performance,calendar,issues})
 }
 pub fn broker_account_analysis(&mut self,raw_id:&str,from_date:Option<&str>,to_date:Option<&str>)->Result<BrokerAnalysis,String>{
  self.broker_account_analysis_with_benchmarks(raw_id,from_date,to_date,&[])
 }
 pub fn broker_account_analysis_with_benchmarks(&mut self,raw_id:&str,from_date:Option<&str>,to_date:Option<&str>,histories:&[nanfeng_core::account_analysis::benchmarks::RawHistory])->Result<BrokerAnalysis,String>{
  if histories.len()>5||histories.iter().map(|h|&h.id).collect::<std::collections::BTreeSet<_>>().len()!=histories.len(){return Err("基准选择重复或超过范围".into())}
  // The mobile adapter separately validates its live provider stamp. Storage
  // validates the authenticated vault identity and immutable owner-bound raw ID.
  self.broker_month_source_identity()?;
  for date in [from_date,to_date].into_iter().flatten(){if chrono::NaiveDate::parse_from_str(date,"%Y-%m-%d").is_err()||date.len()!=10{return Err("日期范围无效".into())}}
  if matches!((from_date,to_date),(Some(a),Some(b)) if a>b){return Err("起始日期不能晚于结束日期".into())}
  let selected=self.broker_month_metadata(raw_id)?.ok_or("BROKER_MONTH_RAW_UNAVAILABLE")?;
  let metas:Vec<String>=self.vault.database().read(|db|{
   let mut s=db.prepare("SELECT metadata FROM broker_month_raw WHERE owner=?1 AND account=?2 AND period<=?3 ORDER BY period,version DESC LIMIT 1201")?;
   s.query_map(params![self.owner,selected.account,selected.period],|r|r.get(0))?.collect()
  }).map_err(|_|"账户分析来源读取失败")?;
  if metas.len()>1200{return Err("账户历史超过本次读取范围，请缩小来源范围".into())}
  let mut chosen=std::collections::BTreeMap::new();
  for raw in metas {
   let m:RawMetadata=serde_json::from_str(&raw).map_err(|_|"账户来源清单损坏")?;
   if m.envelope_accepted&&m.format=="flex_xml"{chosen.entry(m.period.clone()).or_insert(m);}
  }
  // The user-selected report is authoritative even when an older revision was selected.
  chosen.insert(selected.period.clone(),selected.clone());
  let mut segments=vec![];let mut periods=vec![];let mut previous:Option<(String,nanfeng_core::broker_flex_statement::StandardMonth)>=None;
  for meta in chosen.into_values(){
   let parsed=self.broker_month_statement_read(&meta.id)?;
   let result=broker_period(&parsed.source,previous.as_ref().map(|(_,s)|s))?;
   if let Some(segment)=performance::broker_segment(&parsed.source,&meta.id)?{segments.push(segment);}
   periods.push(Period{raw_id:meta.id.clone(),raw_sha256:meta.sha256,opening_raw_id:previous.as_ref().map(|(id,_)|id.clone()),nav:parsed.source.nav_snapshots.first().cloned(),result});
   previous=Some((meta.id,parsed.source));
  }
  let snapshot=self.ibkr_screenshot_read(&selected.account)?;
  let exposure=snapshot.as_ref().and_then(|record|{
   let summary=record.snapshot.account_summary.as_ref()?;let date=summary.source_date.as_ref()?;
   let parse=|v:&str|v.parse::<nanfeng_core::decimal::DecimalValue>().ok();
   Some(nanfeng_core::account_analysis::exposure(&selected.account,&record.snapshot.currency,&summary.source_hash,date,summary.securities_value.as_deref().and_then(parse),parse(&summary.net_asset),summary.cash_balance.as_deref().and_then(parse),summary.financing.as_deref().and_then(parse)))
  });
  let (principal_return, principal_dates) = broker_snapshot_principal(snapshot.as_ref());
  let principal = principal_return.principal;
  let net_profit = principal_return.net_profit;
  let date=|s:&str|format!("{}-{}-{}",&s[..4],&s[4..6],&s[6..]);
  let included:Vec<_>=periods.iter().filter(|p|p.nav.as_ref().is_some_and(|n|from_date.is_none_or(|d|date(&n.from_date).as_str()>=d)&&to_date.is_none_or(|d|date(&n.to_date).as_str()<=d))).collect();
  let rows=combine_periods(&included.iter().map(|p|p.result.clone()).collect::<Vec<_>>())?;
  let actual_from=included.first().and_then(|p|p.nav.as_ref()).map(|n|date(&n.from_date));let actual_to=included.last().and_then(|p|p.nav.as_ref()).map(|n|date(&n.to_date));
  let mut issues=vec![];if from_date.is_some_and(|d|Some(d)!=actual_from.as_deref())||to_date.is_some_and(|d|Some(d)!=actual_to.as_deref()){issues.push("当前月报只支持完整自然月；所选首尾缺少日级估值".into())}
  let calendar_currency=segments.first().map(|s|s.currency.as_str()).unwrap_or("");
  let principal_observations=snapshot.as_ref().filter(|s|s.snapshot.currency==calendar_currency).and_then(|s|{
   let at=principal_dates.first().and_then(|date|chrono::NaiveDate::parse_from_str(date,"%Y-%m-%d").ok())?.and_hms_opt(0,0,0)?.and_utc().timestamp_millis();
   Some(nanfeng_core::account_analysis::calendar::PrincipalObservation{account:selected.account.clone(),currency:calendar_currency.into(),at_ms:at,principal:principal?,net_profit:net_profit?,source:s.id.clone()})
  }).into_iter().collect::<Vec<_>>();
  let mut calendar=nanfeng_core::account_analysis::calendar::build(&selected.account,calendar_currency,&segments,&principal_observations)?;
  let included_ids:std::collections::BTreeSet<_>=included.iter().map(|p|p.raw_id.as_str()).collect();
  let segments:Vec<_>=segments.into_iter().filter(|s|included_ids.contains(s.source.as_str())).collect();
  let currency=segments.first().map(|s|s.currency.as_str()).unwrap_or("");
  let performance=nanfeng_core::account_analysis::performance::calculate(&selected.account,currency,&segments)?;
  if calendar.stage.first().map(|c|c.source_dates.len()).unwrap_or(0)!=segments.len(){calendar.stage=if segments.is_empty(){vec![]}else{nanfeng_core::account_analysis::calendar::build(&selected.account,currency,&segments,&principal_observations)?.stage};}
  for cell in calendar.days.iter_mut().chain(&mut calendar.weeks).chain(&mut calendar.months).chain(&mut calendar.years).chain(&mut calendar.stage){
   let from=chrono::DateTime::from_timestamp_millis(cell.from_ms).ok_or("日历日期无效")?.format("%Y%m%d").to_string();let to=chrono::DateTime::from_timestamp_millis(cell.to_ms).ok_or("日历日期无效")?.format("%Y%m%d").to_string();
   let selected_periods=periods.iter().filter(|p|p.nav.as_ref().is_some_and(|n|n.from_date>=from&&n.to_date<=to)).map(|p|p.result.clone()).collect::<Vec<_>>();
   cell.contributions=combine_periods(&selected_periods)?.iter().map(|r|nanfeng_core::account_analysis::calendar::Contribution{reporting_profit:None,id:r.conid.clone(),symbol:r.symbol.clone(),name:r.name.clone(),currency:r.currency.clone(),profit:r.profit,rate:r.rate,closed:r.closed}).collect();
  }

  let mut benchmarks=benchmarks::read(&selected.account,currency,&segments,histories)?;
  if let Some(saved)=&snapshot {
   if let (Some(history),Some(through))=(saved.snapshot.principal.history.as_ref(),principal_dates.first()) {
    let basis=history.bind(&selected.account,&saved.snapshot.currency,through,&saved.id)?;
    benchmarks::add_principal(&mut benchmarks,histories,&basis,&principal_observations);
   }
  }
  let allocation=if let Some(value)=snapshot.as_ref().and_then(|s|allocation::broker(self.vault.database(),&self.owner,&s.snapshot).ok()){Some(value)}else{
   let selected_statement=self.broker_month_display_read(raw_id)?;
   Some(allocation::broker_statement(&selected_statement.parsed.source,&selected_statement.cash_balances,selected_statement.cash_available)?)
  };
  let risk=Some(risk::read(&selected.account,currency,&performance,&benchmarks));
  Ok(BrokerAnalysis{risk,allocation,exposure,calendar,benchmarks,performance,version:"broker-account-analysis-v1".into(),account:selected.account,selected_raw_id:raw_id.into(),periods,rows,from_date:actual_from,to_date:actual_to,issues,snapshot,principal_return,principal_dates})
 }
}
