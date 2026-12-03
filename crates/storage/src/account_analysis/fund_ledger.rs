//! Formal fund-account analytics consume the existing replay-verified portfolio
//! and moving-average profit owner. They do not infer orders from screenshots.
use crate::{credentials::KeyRepository,financial_summary::{self,Report},fund_performance::{Performance,Row},ledger_workflow::Ledger};
use nanfeng_core::{account_analysis::{funds::FundProfit,principal_return},decimal::DecimalValue as D};
use std::collections::{BTreeMap,BTreeSet};
use super::FundAnalysis;
fn cutoff(date:&str,end:bool)->Result<i64,String>{
 if date.len()!=10{return Err("基金日期无效".into())}
 let date=chrono::NaiveDate::parse_from_str(date,"%Y-%m-%d").map_err(|_|"基金日期无效")?;
 let ms=date.and_hms_opt(0,0,0).ok_or("基金日期无效")?.and_utc().timestamp_millis();
 if ms<0{return Err("基金日期早于可读取范围".into())}
 Ok(if end{ms+86_399_999}else{ms})
}
pub(super) fn date(ms:i64)->String{chrono::DateTime::from_timestamp_millis(ms).map(|d|d.format("%Y-%m-%d").to_string()).unwrap_or_default()}
fn delta(end:Option<D>,start:Option<D>)->Result<Option<D>,String>{end.zip(start).map(|(a,b)|a.checked_sub_exact(b).map_err(|_|"基金收益超过精确范围".to_owned())).transpose()}
fn income(row:&Row)->Option<D>{let b=row.basis.as_ref()?;D::checked_sum_exact(&[b.cash_dividends,b.pending_distribution,b.reinvestment_income?]).ok()}
impl<K:KeyRepository> Ledger<K>{
 pub fn fund_ledger_account_analysis(&mut self,summary:&Report,accounts:&[String],from:Option<&str>,to:Option<&str>)->Result<FundAnalysis,String>{self.fund_ledger_account_analysis_with_benchmarks(summary,accounts,from,to,&[])}
 pub fn fund_ledger_account_analysis_with_benchmarks(&mut self,summary:&Report,accounts:&[String],from:Option<&str>,to:Option<&str>,histories:&[nanfeng_core::account_analysis::benchmarks::RawHistory])->Result<FundAnalysis,String>{
  self.fund_ledger_account_analysis_at_nav_source(summary,accounts,from,to,histories,None)
 }
 pub fn fund_ledger_account_analysis_at_nav_source(&mut self,summary:&Report,accounts:&[String],from:Option<&str>,to:Option<&str>,histories:&[nanfeng_core::account_analysis::benchmarks::RawHistory],nav_source:Option<&super::FundNavSource>)->Result<FundAnalysis,String>{
  super::benchmarks::validate(histories)?;
  self.broker_month_read_identity()?;
  if matches!((from,to),(Some(a),Some(b))if a>b){return Err("基金日期范围倒置".into())}
  let start=from.map(|d|cutoff(d,false)).transpose()?.map(|date|super::valuation_time::start(&summary.query,date));
  let end=to.map(|d|cutoff(d,false)).transpose()?.map(|date|super::valuation_time::end(&summary.query,date,summary.query.at_ms)).unwrap_or(summary.query.at_ms);
  if start.is_some_and(|s|s>end){return Err("所选区间早于当前来源截止或尚无记录".into())}
  // The calendar renders source date fields verbatim (UTC-normalized date keys).
  // V5 shifts valuation instants to the account day, not those displayed dates.
  // Authenticated replay still owns at/known visibility of every source fact.
  let source_start=if summary.query.valuation_policy.session_at_instant(){from.map(|d|cutoff(d,false)).transpose()?}else{start};
  let source_end=if summary.query.valuation_policy.session_at_instant(){super::valuation_time::key(&summary.query,end)+86_399_999}else{end};
  // Replays every source and prefix before trusting identities or amounts.
  self.fund_performance(summary)?;
  let portfolio=summary.fund_portfolio.as_ref().ok_or("基金统计范围未提供")?;
  if portfolio.scope.owner!=self.owner{return Err("基金统计范围身份不一致".into())}
  let allowed:BTreeSet<_>=portfolio.scope.groups.iter().map(|g|g.account.as_str()).collect();
  let selected:BTreeSet<_>=accounts.iter().map(String::as_str).collect();
  if selected.is_empty()||selected.len()!=accounts.len()||selected.len()>32||selected.iter().any(|a|!allowed.contains(a)){return Err("基金账户范围不一致".into())}
  let (nav_source,nav_observations)=super::fund_ledger_nav::read(self.vault.database(),&self.owner,nav_source)?;
  let at=|this:&mut Self,ms:i64|->Result<(Report,Performance),String>{
   let mut q=summary.query.clone();q.at_ms=ms;
   let report=financial_summary::compute(this.vault.database(),&this.owner,&q,&summary.cursor)?;
   let report=super::fund_ledger_nav::project(report,&nav_source,&nav_observations)?;
   let performance=crate::fund_performance::current(this.vault.database(),&this.owner,&report)?;Ok((report,performance))
  };
  let (closing,performance)=at(self,end)?;
  let mut closing_query=summary.query.clone();closing_query.at_ms=end;
  let closing_source=financial_summary::compute(self.vault.database(),&self.owner,&closing_query,&summary.cursor)?;
  let opening=start.filter(|s|*s>0).map(|s|at(self,s-1)).transpose()?;
  let before:BTreeMap<_,_>=opening.as_ref().map(|(_,p)|p.rows.iter().map(|r|(r.group_id.as_str(),r)).collect()).unwrap_or_default();
  let confirmation_facts=self.vault.database().read(|cn|Ok(crate::identity_fund_orders::audited_sequence(cn,&self.owner,closing.cursor.funds.as_ref().ok_or(rusqlite::Error::InvalidQuery)?.publications))).map_err(|_|"基金日期来源读取失败")??.into_iter().filter_map(|(_,fact)|match fact{crate::identity_fund_orders::Fact::Confirmed{preview,recorded_ms,..}if recorded_ms<=closing.query.known_ms=>Some((preview.confirmation.id,preview.confirmation.order_id,preview.file.received_ms)),_=>None}).collect::<Vec<_>>();
  let collected_by_confirmation=confirmation_facts.iter().map(|(id,_,ms)|(id.clone(),*ms)).collect::<BTreeMap<_,_>>();
  let confirmation_collected=confirmation_facts.into_iter().fold(BTreeMap::new(),|mut map,(_,order,ms)|{map.entry(order).and_modify(|v:&mut i64|*v=(*v).max(ms)).or_insert(ms);map});
  let order_sources=self.fund_profit_order_source_book(&closing_source)?;
  let mut rows=vec![];let mut calendar_events=vec![];
  for group in &closing.fund_portfolio.as_ref().ok_or("基金截止估值缺失")?.rows{
   if !selected.contains(group.group.account.as_str()){continue}
   let p=performance.rows.iter().find(|r|r.group_id==group.group.id).ok_or("基金收益范围未衔接")?;
   let b=before.get(p.group_id.as_str()).copied();
   let costs=super::fund_ledger_costs::read(self.vault.database(),&self.owner,&closing,&group.group,end)?;
   let old_costs=start.map(|s|super::fund_ledger_costs::read(self.vault.database(),&self.owner,&closing,&group.group,s-1)).transpose()?;
   let fee_delta=costs.settlement_fee.checked_sub_exact(old_costs.as_ref().map(|c|c.settlement_fee).unwrap_or("0".parse().unwrap())).map_err(|_|"基金费用超过精确范围")?;
   let fees=if start.is_some(){delta(costs.fees,old_costs.as_ref().and_then(|c|c.fees).or_else(||costs.fees.map(|_|"0".parse().unwrap())))?}else{costs.fees};
   let taxes=if start.is_some(){delta(costs.taxes,old_costs.as_ref().and_then(|c|c.taxes).or_else(||costs.taxes.map(|_|"0".parse().unwrap())))?}else{costs.taxes};
   let mut issues=vec![];if costs.fees.is_none()||costs.taxes.is_none(){issues.push("确认记录未完整单列独立费用与税款，请按原确认净额核对".into());}
   if !group.group.explicit_account{issues.push("历史基金账户归属尚待核实".into());}
   if !p.issues.is_empty(){issues.push("估值、成本或分红来源尚未完整，请核对原确认记录".into());}
   if start.is_some()&&b.and_then(|r|r.cumulative).is_none(){issues.push("区间期初累计收益尚未完整".into());}
   let opening_exact=start.is_none_or(|start|opening.as_ref().and_then(|(r,_)|r.fund_portfolio.as_ref()).and_then(|p|p.rows.iter().find(|r|r.group.id==group.group.id)).is_some_and(|r|r.confirmed_shares==Some("0".parse().unwrap())||matches!(r.nav,nanfeng_core::fund_nav::FundNavResolution::Official{nav_date_ms,..}if nav_date_ms/86_400_000==super::valuation_time::key(&summary.query,start-1)/86_400_000)));
   if !opening_exact{issues.push("区间期初缺少对应日期正式净值，区间收益暂不完整".into());}
   let cumulative=if start.is_some(){delta(p.cumulative,b.and_then(|r|r.cumulative))?}else{p.cumulative};
   let cumulative=cumulative.filter(|_|opening_exact).map(|v|v.checked_sub_exact(fee_delta).map_err(|_|"基金净收益超过精确范围")).transpose()?;
   let realized=p.basis.as_ref().map(|b|b.realized);
   let realized=if start.is_some(){delta(realized,b.and_then(|r|r.basis.as_ref()).map(|b|b.realized))?}else{realized};
   let realized=realized.map(|v|v.checked_sub_exact(fee_delta).map_err(|_|"基金已实现收益超过精确范围")).transpose()?;
   let unrealized=if start.is_some(){delta(p.held,b.and_then(|r|r.held))?}else{p.held};
   let unrealized=unrealized.filter(|_|opening_exact);
   let dividends=if start.is_some(){delta(income(p),b.and_then(income))?}else{income(p)};
   let mut records=vec![];let mut offset=0;
   loop{
    let page=order_sources.page(&group.group.id,offset)?;
    if page.total>2000{return Err("基金订单数量超过单次分析范围".into())}
    for source in page.rows{
     let effective=source.confirmations.iter().map(|c|c.nav_date_ms.unwrap_or(c.confirmation_date_ms)).max().unwrap_or(source.order.order_date_ms);
     let kind=match source.order.kind{nanfeng_core::fund_orders::FundOrderKind::OpeningPosition=>"期初持仓",nanfeng_core::fund_orders::FundOrderKind::Subscribe=>"申购",nanfeng_core::fund_orders::FundOrderKind::Redeem=>"赎回",nanfeng_core::fund_orders::FundOrderKind::CashDividend=>"现金分红",nanfeng_core::fund_orders::FundOrderKind::ReinvestDividend=>"分红再投资"};
     // The authenticated source owner already applies prefix/at/known visibility.
     // Filter each calendar role independently; a late disclosure must not vanish
     // merely because the business/NAV date precedes the selected range.
     let mut add_event=|role:&str,at_ms:i64,c:Option<&nanfeng_core::fund_orders::FundOrderConfirmation>| {
      if at_ms>source_end||source_start.is_some_and(|s|at_ms<s){return}
      calendar_events.push(nanfeng_core::account_analysis::calendar::OrderEvent{
       id:format!("{}:{}:{}",source.order.id,c.map(|c|c.id.as_str()).unwrap_or("order"),role),
       order_id:source.order.id.clone(),group_id:group.group.id.clone(),account:group.group.account.clone(),channel:group.group.label.clone(),symbol:group.group.fund_code.clone(),currency:source.order.currency.clone(),kind:kind.into(),lifecycle:source.lifecycle.clone(),date_role:role.into(),at_ms,
       order_date_ms:source.order.order_date_ms,confirmation_date_ms:c.map(|c|c.confirmation_date_ms),nav_date_ms:c.and_then(|c|c.nav_date_ms),disclosure_date_ms:c.map(|c|c.disclosure_date_ms),collected_ms:c.and_then(|c|collected_by_confirmation.get(&c.id).copied()),evidence_fingerprint:c.map(|c|c.evidence_fingerprint.clone()).unwrap_or_else(||source.order.source_fingerprint.clone())});
     };
     add_event("order",source.order.order_date_ms,None);
     for c in &source.confirmations {
      add_event("confirmation",c.confirmation_date_ms,Some(c));
      if let Some(ms)=c.nav_date_ms{add_event("nav",ms,Some(c));}
      add_event("disclosure",c.disclosure_date_ms,Some(c));
      if let Some(ms)=collected_by_confirmation.get(&c.id){add_event("collection",*ms,Some(c));}
     }
     for term in &source.terminations {
      add_event("termination",term.effective_ms,None);
     }
     for event in calendar_events.iter_mut().filter(|e|e.order_id==source.order.id&&e.date_role=="termination") {
      if let Some(term)=source.terminations.iter().find(|t|t.effective_ms==event.at_ms){event.id=format!("{}:{}:termination",source.order.id,term.id);event.evidence_fingerprint=term.evidence_fingerprint.clone();}
     }
     if source_start.is_some_and(|s|effective<s){continue}
     records.push(serde_json::json!({"kind":"fund_order","source":{"date_time_text":date(source.order.order_date_ms),"report_date":date(effective),"disclosure_date":source.confirmations.iter().map(|c|date(c.disclosure_date_ms)).max(),"collected_date":confirmation_collected.get(&source.order.id).map(|ms|date(*ms)),"price":source.confirmations.iter().filter_map(|c|c.confirmed_nav).last(),"description":kind,"side":source.lifecycle,"quantity":source.confirmations.iter().filter_map(|c|c.confirmed_shares).last(),"money":source.confirmations.iter().filter_map(|c|c.confirmed_value).last(),"confirmations":source.confirmations,"order_id":source.order.id}}));
    }
    let Some(next)=page.next_offset else{break};if next<=offset{return Err("基金订单分页未推进".into())}offset=next;
   }
   rows.push(FundProfit{reporting_profit:None,profit_date:match &group.nav{nanfeng_core::fund_nav::FundNavResolution::Official{nav_date_ms,..}=>Some(date(*nav_date_ms)),_=>None},conid:group.group.id.clone(),account:group.group.account.clone(),channel:group.group.label.clone(),symbol:group.group.fund_code.clone(),name:group.group.fund_code.clone(),category:"FUND".into(),currency:group.currency.clone().unwrap_or_else(||summary.query.currency.clone()),closed:group.confirmed_shares.is_some_and(|s|s=="0".parse::<D>().unwrap()),profit:cumulative,realized,unrealized_change:unrealized,dividends,fees,taxes,value:group.value,quantity:group.confirmed_shares,rate:None,issues,records});
  }
  if portfolio.scope.groups.iter().all(|g|selected.contains(g.account.as_str())) {
   let cash_accounts=portfolio.scope.cash_accounts.iter().cloned().collect();
   rows.extend(super::securities_ledger::mixed_rows(self.vault.database(),&self.owner,summary,&cash_accounts,start,end)?);
  }
  let comparison_fx=financial_summary::fx_inputs(self.vault.database(),&self.owner,&closing.cursor)?;
  for row in &mut rows {row.reporting_profit=super::reporting::profit(&comparison_fx,&self.owner,&closing,&row.currency,row.profit);}
  let mut history=self.fund_ledger_history(summary,accounts,from,end,&nav_source,&nav_observations)?;
  calendar_events.sort_by(|a,b|a.at_ms.cmp(&b.at_ms).then(a.id.cmp(&b.id)));
  history.calendar.events=calendar_events;
  let selected_groups=portfolio.scope.groups.iter().filter(|g|selected.contains(g.account.as_str())).map(|g|g.id.clone()).collect();
  let calendar_start=if summary.query.valuation_policy.session_at_instant(){start.map(|at|super::valuation_time::key(&summary.query,at))}else{start};
  let calendar_end=if summary.query.valuation_policy.session_at_instant(){super::valuation_time::key(&summary.query,end)}else{end};
  history.calendar.day_evidence=super::fund_calendar::read(self.vault.database(),&self.owner,&selected_groups,calendar_start,calendar_end,summary.query.known_ms)?;
  let mut benchmarks=super::benchmarks::read(&history.performance.account,&history.performance.currency,&history.segments,histories)?;
  let mut principal=principal_return(None,None);let mut principal_dates=vec![];let mut principal_source=None;
  if portfolio.scope.groups.iter().all(|g|selected.contains(g.account.as_str())) {
   if let Some((record,basis))=super::principal_store::read(self.vault.database(),&self.owner,&portfolio.scope,&summary.query.currency,summary.query.known_ms)? {
    let lifetime=if from.is_some()||to.is_some(){self.fund_ledger_history(summary,accounts,None,summary.query.at_ms,&nav_source,&nav_observations)?.performance}else{history.performance.clone()};
    let mut actual=vec![];
    for p in lifetime.points.iter().filter(|p|p.issues.is_empty()) {if let (Some(net),Ok(capital))=(p.net_assets,basis.principal_at(p.at_ms)){if let Ok(profit)=net.checked_sub_exact(capital){actual.push(nanfeng_core::account_analysis::calendar::PrincipalObservation{account:basis.account.clone(),currency:basis.currency.clone(),at_ms:p.at_ms,principal:capital,net_profit:profit,source:format!("{}:{}",p.source,record.id)});}}}
    if let Some(last)=actual.last(){principal=principal_return(Some(last.net_profit),Some(last.principal));principal_dates=vec![date(last.at_ms)];}
    for p in &mut history.performance.points {if let Some(o)=actual.iter().find(|o|o.at_ms==p.at_ms){p.principal_return=Some(principal_return(Some(o.net_profit),Some(o.principal)));}}
    for cell in history.calendar.days.iter_mut().chain(&mut history.calendar.weeks).chain(&mut history.calendar.months).chain(&mut history.calendar.years).chain(&mut history.calendar.stage){if let Some(o)=actual.iter().find(|o|o.at_ms==cell.to_ms){cell.principal=principal_return(Some(o.net_profit),Some(o.principal)).rate;}}
    super::benchmarks::add_principal(&mut benchmarks,histories,&basis,&actual);principal_source=Some(record);
   }
  }
  let allocation=Some(super::allocation::funds(self.vault.database(),&self.owner,&closing,&selected)?);
  // Position cost is never substituted for user-confirmed account principal.
  let mut closed_dates=vec![];
  let candidate_dates=history.calendar.day_evidence.iter().map(|e|e.date_ms).collect::<BTreeSet<_>>();
  let cash_accounts=portfolio.scope.cash_accounts.iter().cloned().collect();
  let ordinary_trades=if candidate_dates.is_empty(){vec![]}else{super::securities_ledger::trades_at(self.vault.database(),&self.owner,summary,&cash_accounts,end)?};
  for at in candidate_dates {
   if selected_groups.iter().all(|id|{let facts=history.calendar.day_evidence.iter().filter(|e|e.group_id==*id&&e.date_ms==at).collect::<Vec<_>>();!facts.is_empty()&&facts.iter().all(|e|matches!(e.status,nanfeng_core::account_analysis::calendar::DayStatus::Closed))}) {
    let Some(security_evidence)=super::securities_history::fund_closure_evidence(self.vault.database(),&self.owner,summary,&cash_accounts,&ordinary_trades,at)? else {continue};
    closed_dates.push(nanfeng_core::account_analysis::risk::ClosedDate{at_ms:at,source:history.calendar.day_evidence.iter().filter(|e|e.date_ms==at).map(|e|format!("{} #{}",e.source,e.evidence_fingerprint)).chain(security_evidence).collect::<Vec<_>>().join("；")});
   }
  }
  let risk=Some(super::risk::read_with_calendar(&history.performance.account,&history.performance.currency,&history.performance,&benchmarks,&closed_dates));
  Ok(FundAnalysis{risk,allocation,principal_source,nav_source:Some(nav_source),benchmarks,scope:Some(portfolio.scope.clone()),performance:Some(history.performance),calendar:Some(history.calendar),issues:history.issues,version:"fund-account-analysis-v2".into(),accounts:selected.into_iter().map(str::to_owned).collect(),rows,from_date:from.map(str::to_owned),to_date:Some(date(super::valuation_time::key(&summary.query,end))),principal_return:principal,principal_dates})
 }
}
