//! Explicitly bound PDF history enters the shared analysis projection, read-only.
use crate::{credentials::KeyRepository,ledger_workflow::Ledger};
use nanfeng_core::account_analysis::{self,activity::{Month,Profit}};
use nanfeng_core::broker_flex_daily::{amounts, recent};
use serde::Serialize;
#[derive(Clone,Debug,Serialize)]
pub struct Analysis {
 pub version:String,pub account:String,pub local_account:String,pub selected_raw_id:String,
 pub periods:Vec<super::Period>,pub rows:Vec<Profit>,pub activity_history:Vec<Month>,
 pub from_date:Option<String>,pub to_date:Option<String>,pub issues:Vec<String>,
 pub snapshot:Option<crate::ibkr_screenshot::Record>,pub allocation:Option<account_analysis::allocation::Allocation>,
 pub exposure:Option<account_analysis::Exposure>,pub risk:Option<account_analysis::risk::Report>,
 pub performance:account_analysis::performance::Performance,pub calendar:account_analysis::calendar::Calendar,
 pub benchmarks:Vec<account_analysis::benchmarks::Comparison>,pub principal_return:account_analysis::PrincipalReturn,pub principal_dates:Vec<String>,
 #[serde(skip_serializing_if="std::ops::Not::not")]pub archive_pending:bool,
 #[serde(skip_serializing_if="Option::is_none")]pub flex_history:Option<nanfeng_core::broker_flex_daily::history::History>,
}
pub(crate) fn point_date(point: &account_analysis::performance::Point) -> Option<String> {
 chrono::DateTime::from_timestamp_millis(point.at_ms).map(|at| at.format("%Y-%m-%d").to_string())
}

struct DailyProjection {
 projection: nanfeng_core::broker_daily::analysis::Projection,
 benchmarks: Vec<account_analysis::benchmarks::Comparison>,
 archive_pending: bool,
}

impl<K:KeyRepository> Ledger<K>{
 fn archived_flex_for_daily(pa:&crate::broker_daily_sources::Archive,projection:&nanfeng_core::broker_daily::analysis::Projection,records:&[crate::broker_flex_daily_sources::Archive])->Option<crate::broker_flex_daily_sources::Archive>{
  let series=projection.performance.reported_daily.as_ref()?;
  let (first,last)=(series.points.first()?,series.points.last()?);
  let mut matching=records.iter().filter(|archive|
   archive.account==pa.account&&archive.broker_account==pa.broker_account
    &&archive.from_date<=first.twr_original.date&&archive.to_date>=last.twr_original.date);
  let (Some(archive),None)=(matching.next(),matching.next())else{return None};
  Some(archive.clone())
 }
 pub(crate) fn attach_flex_principal(&mut self,report:&nanfeng_core::broker_flex_daily::Report,performance:&mut account_analysis::performance::Performance){
  let Some(snapshot)=self.ibkr_screenshot_read(&performance.account).ok().flatten()
   .filter(|record| record.snapshot.currency==performance.currency) else{return};
  let (principal,dates)=super::broker_snapshot_principal(Some(&snapshot));
  let (Some(capital),[anchor])=(principal.principal,dates.as_slice()) else{return};
  if principal.rate.is_none(){return}
  let Ok(rates)=nanfeng_core::broker_flex_daily::amounts::principal_returns_from_anchor(report,&performance.currency,anchor,capital) else{return};
  for point in &mut performance.points {
   let Some(at)=chrono::DateTime::from_timestamp_millis(point.at_ms) else{continue};
   if let Some(rate)=rates.get(&at.format("%Y-%m-%d").to_string()) {
    point.principal_return=Some(rate.clone());
   }
  }
 }
 fn project_daily_analysis(
  &mut self,
  archive: &crate::broker_daily_sources::Archive,
  records: &[crate::broker_daily_sources::Archive],
  from: Option<&str>,
  to: Option<&str>,
  histories: &[account_analysis::benchmarks::RawHistory],
  defer_archive: bool,
 ) -> Result<DailyProjection, String> {
  let twr = self.broker_daily_report(&archive.id)?;
  let mwr = records.iter().find(|r| {
   r.account == archive.account && r.broker_account == archive.broker_account
    && r.currency == archive.currency && r.measure == "MWR"
    && r.from_date == archive.from_date && r.to_date == archive.to_date
  }).map(|r| self.broker_daily_report(&r.id)).transpose()?;
  let mut projection = nanfeng_core::broker_daily::analysis::project(&twr, mwr.as_ref(), from, to)?;
  let flex_records = self.broker_flex_daily_sources().map(|sources| sources.records).unwrap_or_default();
  let flex = Self::archived_flex_for_daily(archive, &projection, &flex_records);
  let newer = flex_records.iter().filter(|candidate| {
   candidate.account == archive.account && candidate.broker_account == archive.broker_account
    && candidate.to_date > archive.to_date
    && from.is_none_or(|date| candidate.to_date.as_str() >= date)
    && to.is_none_or(|date| date > archive.to_date.as_str() && candidate.from_date.as_str() <= date)
  }).collect::<Vec<_>>();
  let archive_pending = defer_archive && (flex.is_some() || !newer.is_empty());
  if !defer_archive {
   let historical = flex.as_ref().map(|source| self.broker_flex_daily_report(&source.id)).transpose()?;
   if let Some(report) = &historical {
    amounts::apply(report, &mut projection.performance, &mut projection.calendar)?;
   }
   let mut recent_sources = Vec::new();
   for source in newer {
    let loaded;
    let report = if flex.as_ref().is_some_and(|old| old.id == source.id) {
     historical.as_ref().unwrap()
    } else {
     let Ok(report) = self.broker_flex_daily_report(&source.id) else { continue };
     loaded = report;
     &loaded
    };
    if let Ok(source) = recent::read(report, &twr.currency, &archive.to_date, from, to) {
     recent_sources.push(source);
    }
   }
   recent::append(recent_sources, &mut projection.performance, &mut projection.calendar)?;
   if let Some(report) = &historical {
    self.attach_flex_principal(report, &mut projection.performance);
   }
  }
  let series = projection.performance.reported_daily.as_ref().ok_or("原报序列缺失")?;
  let benchmarks = super::benchmarks::read_reported(&twr, series, histories)?;
  Ok(DailyProjection { projection, benchmarks, archive_pending })
 }

 fn project_activity_analysis(
  &mut self,
  selected: &crate::broker_activity_sources::BoundReport,
  reports: &[crate::broker_activity_sources::BoundReport],
  from: Option<&str>,
  to: Option<&str>,
  histories: &[account_analysis::benchmarks::RawHistory],
  daily: Option<DailyProjection>,
 ) -> Result<Analysis, String> {
  let mut chosen = std::collections::BTreeMap::new();
  for report in reports {
   if report.binding.account == selected.binding.account && report.binding.broker_account == selected.binding.broker_account
    && report.binding.period <= selected.binding.period {
    chosen.entry(report.binding.period.clone()).or_insert(report);
   }
  }
  // An explicitly selected revision keeps its own month.
  chosen.insert(selected.binding.period.clone(), selected);
  let months = chosen.into_values().map(|r| Month { raw_id: r.archive.id.clone(), raw_sha256: r.archive.sha256.clone(), report: r.report.clone() }).collect::<Vec<_>>();
  let account = &selected.binding.broker_account;
  let currency = &selected.report.currency;
  let projected = account_analysis::activity::project(account, &months, from, to)?;
  let (performance, calendar, benchmarks, archive_pending) = if let Some(daily) = daily {
   (daily.projection.performance, daily.projection.calendar, daily.benchmarks, daily.archive_pending)
  } else {
   let segments = account_analysis::activity::segments(account, &projected.activity_history)?;
   let performance = account_analysis::performance::calculate(account, currency, &segments)?;
   let mut calendar = account_analysis::calendar::build(account, currency, &segments, &[])?;
   for cell in calendar.months.iter_mut().chain(&mut calendar.years).chain(&mut calendar.stage) {
    let from = chrono::DateTime::from_timestamp_millis(cell.from_ms).ok_or("日历日期无效")?.format("%Y-%m-%d").to_string();
    let to = chrono::DateTime::from_timestamp_millis(cell.to_ms).ok_or("日历日期无效")?.format("%Y-%m-%d").to_string();
    cell.contributions = account_analysis::activity::project(account, &projected.activity_history, Some(&from), Some(&to))?
     .rows.into_iter().map(|r| account_analysis::calendar::Contribution { reporting_profit: None, id: r.conid, symbol: r.symbol, name: r.name, currency: r.currency, profit: r.profit, rate: None, closed: r.closed }).collect();
   }
   let benchmarks = super::benchmarks::read(account, currency, &segments, histories)?;
   (performance, calendar, benchmarks, false)
  };
  let exposure = projected.activity_history.last().map(|m| account_analysis::exposure(account, currency, &m.raw_id,
   projected.to_date.as_deref().unwrap_or(""), m.report.nav.get("Stock").map(|v| v.closing),
   Some(m.report.nav["Total"].closing), m.report.nav.get("Cash").map(|v| v.closing), None));
  let (principal_return, principal_dates) = self.analysis_principal(account, currency);
  Ok(Analysis {
   version: "broker-account-analysis-v1".into(), account: account.clone(), local_account: selected.binding.account.clone(),
   selected_raw_id: selected.archive.id.clone(), periods: vec![], rows: projected.rows, activity_history: projected.activity_history,
   from_date: projected.from_date, to_date: projected.to_date, issues: projected.issues, snapshot: None,
   allocation: projected.allocation, exposure, risk: None, performance, calendar, benchmarks, principal_return, principal_dates, archive_pending, flex_history: None,
  })
 }

 fn analysis_principal(&mut self, account: &str, currency: &str) -> (account_analysis::PrincipalReturn, Vec<String>) {
  let snapshot = self.ibkr_screenshot_read(account).ok().flatten().filter(|record| record.snapshot.currency == currency);
  super::broker_snapshot_principal(snapshot.as_ref())
 }

 pub fn broker_activity_analysis(&mut self, id: &str, source: &str, from: Option<&str>, to: Option<&str>, histories: &[account_analysis::benchmarks::RawHistory]) -> Result<Analysis, String> {
  self.broker_activity_analysis_with_archive(id, source, from, to, histories, false)
 }

 pub fn broker_activity_analysis_with_archive(&mut self, id: &str, source: &str, from: Option<&str>, to: Option<&str>, histories: &[account_analysis::benchmarks::RawHistory], defer_archive: bool) -> Result<Analysis, String> {
  super::benchmarks::validate(histories)?;
  let sources = self.broker_activity_sources()?;
  if source != sources.source { return Err("BROKER_PDF_SOURCE_CHANGED".into()); }
  let selected = sources.reports.iter().find(|r| r.archive.id == id).ok_or("BROKER_ACTIVITY_BOUND_SOURCE_REQUIRED")?;
  let twr = sources.daily_sources.iter().find(|r| {
   r.account == selected.binding.account && r.broker_account == selected.binding.broker_account
    && r.currency == selected.report.currency && r.measure == "TWR"
  });
  let daily = twr.map(|r| self.project_daily_analysis(r, &sources.daily_sources, from, to, histories, defer_archive)).transpose()?;
  let mut result = self.project_activity_analysis(selected, &sources.reports, from, to, histories, daily)?;
  if let Some(twr) = twr {
   result.from_date = Some(from.unwrap_or(&twr.from_date).to_owned());
   result.to_date = if result.performance.reported_daily.as_ref().is_some_and(|series| !series.recent_flex_amounts.is_empty()) {
    result.performance.points.last().and_then(point_date)
   } else {
    Some(to.unwrap_or(&twr.to_date).to_owned())
   };
   result.issues.clear();
  }
  result.risk = Some(super::risk::read(&result.account, &selected.report.currency, &result.performance, &result.benchmarks));
  Ok(result)
 }

 pub fn broker_daily_account_analysis(&mut self, id: &str, source: &str, from: Option<&str>, to: Option<&str>, histories: &[account_analysis::benchmarks::RawHistory]) -> Result<Analysis, String> {
  self.broker_daily_account_analysis_with_archive(id, source, from, to, histories, false)
 }

 pub fn broker_daily_account_analysis_with_archive(&mut self, id: &str, source: &str, from: Option<&str>, to: Option<&str>, histories: &[account_analysis::benchmarks::RawHistory], defer_archive: bool) -> Result<Analysis, String> {
  super::benchmarks::validate(histories)?;
  let sources = self.broker_daily_sources()?;
  if source != sources.source { return Err("日级来源或身份已变化".into()); }
  let selected = sources.records.iter().find(|r| r.id == id && r.measure == "TWR").ok_or("须选择已明确绑定的每日TWR来源")?;
  let reports = self.broker_activity_reports()?;
  let monthly = reports.iter().find(|r| {
   r.binding.account == selected.account && r.binding.broker_account == selected.broker_account
    && r.report.currency == selected.currency && r.binding.period.as_str() <= &selected.to_date[..7]
  });
  let daily = self.project_daily_analysis(selected, &sources.records, from, to, histories, defer_archive)?;
  let mut result = if let Some(monthly) = monthly {
   self.project_activity_analysis(monthly, &reports, from, to, histories, Some(daily))?
  } else {
   let (principal_return, principal_dates) = self.analysis_principal(&selected.broker_account, &selected.currency);
   Analysis {
    version: "broker-account-analysis-v1".into(), account: selected.broker_account.clone(), local_account: selected.account.clone(),
    selected_raw_id: id.into(), periods: vec![], rows: vec![], activity_history: vec![], from_date: None, to_date: None,
    issues: vec![], snapshot: None, allocation: None, exposure: None, risk: None,
    performance: daily.projection.performance, calendar: daily.projection.calendar, benchmarks: daily.benchmarks,
    principal_return, principal_dates, archive_pending: daily.archive_pending, flex_history: None,
   }
  };
  result.selected_raw_id = id.into();
  result.from_date = result.performance.points.first().and_then(point_date);
  result.to_date = result.performance.points.last().and_then(point_date);
  result.risk = Some(super::risk::read(&selected.broker_account, &selected.currency, &result.performance, &[]));
  result.issues.clear();
  Ok(result)
 }
}
