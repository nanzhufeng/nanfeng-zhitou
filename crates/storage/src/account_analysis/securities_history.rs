//! Formal account series share the return/calendar and allocation domain owners.
use std::collections::BTreeSet;
use nanfeng_core::{decimal::DecimalValue as D, account_analysis::{performance::{self,Segment,Performance},calendar::{self,Calendar},allocation::{self,Allocation,Entry}},portfolio_returns::scoped as returns};
use crate::{financial_summary as summary,vault::EncryptedDatabase};
use super::{securities_ledger::Point,securities_cash::Cash};
const DAY:i64=86400000;
/// A fund-only holiday cannot certify another asset's market calendar. Check
/// actual frozen holdings at both edges and intraday trades; never infer an
/// exchange closure from its name, a weekend, or an unchanged price.
pub(super) fn fund_closure_evidence(db:&EncryptedDatabase,owner:&str,source:&summary::Report,accounts:&BTreeSet<String>,trades:&[nanfeng_core::trade_executions::TradeExecution],at:i64)->Result<Option<Vec<String>>,String>{
    use nanfeng_core::market_intake::{DataKind,Coverage,Quality};
    let at=super::valuation_time::start(&source.query,at);
    if accounts.is_empty(){return Ok(Some(vec![]))}
    if trades.is_empty()&&source.cursor.term_deposits==0{return Ok(Some(vec![]))}
    if trades.iter().any(|t|t.trade_ms>=at&&t.trade_ms<at+DAY){return Ok(None)}
    let zero="0".parse::<D>().unwrap();let mut evidence=BTreeSet::new();
    for instant in [at.saturating_sub(1),(at+DAY-1).min(source.query.at_ms)] {
        let mut query=source.query.clone();query.at_ms=instant;
        let snapshot=summary::compute(db,owner,&query,&source.cursor)?;
        for row in snapshot.rows.iter().filter(|r|accounts.contains(&r.account)) {
            if row.term_deposit_principal.is_some_and(|v|v!=zero)||row.issues.iter().any(|i|i.starts_with("term_deposit_")){return Ok(None)}
            if row.security_positions.is_none()&&row.holdings.is_none_or(|v|v!=zero){return Ok(None)}
            for position in row.security_positions.iter().flatten() {
                let quantity=position.position.as_ref().map(|p|p.settled_quantity.checked_add_exact(p.unsettled_quantity)).transpose().map_err(|_|"交易日持仓数量超过精确范围")?;
                if quantity==Some(zero){continue}
                if quantity.is_none(){return Ok(None)}
                let scope=&position.request.scope;
                let Some(market)=row.markets.iter().find(|m|m.query.catalog==scope.catalog&&m.query.listing==scope.listing&&m.query.listing_revision==scope.listing_revision)else{return Ok(None)};
                // Both edges of the analysis day must be closed in the listing's
                // own IANA zone. A cross-zone day may require two source dates.
                for session_at in [at,(at+DAY-1).min(source.query.at_ms)] {
                    let mut q=market.query.clone();q.kind=DataKind::Session;q.input_ids=None;q.target_ms=session_at;
                    let (date,offset)=nanfeng_core::market_sessions::iana_market_date_at(session_at,&q.timezone).map_err(|_|"交易日时区无效")?;
                    if !source.query.valuation_policy.session_at_instant() {
                        q.target_ms=chrono::NaiveDate::parse_from_str(&date,"%Y-%m-%d").map_err(|_|"交易日日期无效")?.and_hms_opt(0,0,0).ok_or("交易日日期无效")?.and_utc().timestamp_millis()-i64::from(offset)*60000+DAY-1;
                    }
                    q.market_date=date;q.utc_offset_minutes=offset;
                    let reviewed=crate::market_intake::reviewed_prefix(db,&q,source.cursor.market,source.cursor.decisions).map_err(|_|"交易日来源前缀读取失败")?;
                    let inputs=reviewed.into_iter().filter(|r|!r.excluded).map(|r|r.input).filter(|r|match &r.observation {Some(nanfeng_core::market_intake::Observation::Session(o))=>o.market_date==q.market_date,_=>r.request.source.kind==DataKind::Session}).collect::<Vec<_>>();
                    let book=crate::securities::read_book(db,&q.catalog).map_err(|_|"交易日证券身份读取失败")?.snapshot();
                    let preview=if source.query.valuation_policy.session_at_instant(){nanfeng_core::market_intake::preview_at_instant}else{nanfeng_core::market_intake::preview};
                    let view=preview(&inputs,&book,&q).map_err(|_|"交易日来源校验失败")?;
                    if view.blocked||view.coverage!=Coverage::Complete||view.quality!=Quality::MarketClosed||view.session_conflict{return Ok(None)}
                    for r in &view.records {if let Some(nanfeng_core::market_intake::Observation::Session(o))=&r.observation {if o.market_date==q.market_date{evidence.insert(format!("market {} {} #{} [{}]",q.listing,o.market_date,r.raw_sha256,r.request.source.name));}}}
                }
            }
        }
    }
    Ok(Some(evidence.into_iter().collect()))
}
pub(super) fn series(db:&EncryptedDatabase,owner:&str,source:&summary::Report,accounts:&BTreeSet<String>,opening:&Point,points:&[Point],cash:&[Cash])->Result<(Performance,Calendar,Vec<Segment>),String>{
    let account=source.fund_portfolio.as_ref().filter(|p|p.scope.groups.is_empty()&&p.scope.cash_accounts.iter().cloned().collect::<BTreeSet<_>>()==*accounts).map(|p|p.scope.id.clone()).unwrap_or_else(||accounts.iter().cloned().collect::<Vec<_>>().join("+"));
    let currency=&source.query.currency;let offset=i64::from(source.query.market_offset)*60000;
    let date=|at:i64|(at+offset).div_euclid(DAY)*DAY;
    let fx=summary::fx_inputs(db,owner,&source.cursor)?;
    let mut previous=opening;let mut segments=vec![];
    for p in points {
        let flows=cash.iter().filter(|c|c.at_ms>previous.at_ms&&c.at_ms<=p.at_ms).map(|c|{
            let mut query=source.query.clone();query.at_ms=c.at_ms;
            returns::Flow{id:c.event.event.id.clone(),at_ms:date(c.at_ms),amount:summary::conversion(&fx,owner,&c.currency,c.amount,&query).amount,external:c.external}
        }).collect();
        let mut issues=previous.issues.iter().chain(&p.issues).cloned().collect::<Vec<_>>();
        if date(p.at_ms)<=date(previous.at_ms){return Err("证券历史日期未推进".into())}
        // Actual valuation intervals remain intervals; calendar does not invent daily values.
        if previous.net_assets.is_none()||p.net_assets.is_none(){issues.push("账户区间缺少可靠期初或期末净资产".into());}
        segments.push(Segment{account:account.clone(),currency:currency.clone(),source:p.summary_fingerprint.clone(),input:returns::Input{from_ms:date(previous.at_ms),to_ms:date(p.at_ms),opening:previous.net_assets,closing:p.net_assets,flows,points:vec![],reviewed:true,approximate_requested:false,issues,fee_tax_proofs:vec![]}});
        previous=p;
    }
    let performance=performance::calculate(&account,currency,&segments)?;
    let mut calendar=calendar::build_nav_dates(&account,currency,&segments,&[])?;
    let mut interval_sources=std::collections::BTreeMap::new();
    let mut comparison_sources=std::collections::BTreeMap::new();
    // Attribution is an interval difference of canonical position P&L plus cash.
    for cell in calendar.days.iter_mut().chain(&mut calendar.weeks).chain(&mut calendar.months).chain(&mut calendar.years).chain(&mut calendar.stage){
        let Some(closing)=points.iter().find(|p|date(p.at_ms)==cell.to_ms) else{continue};
        let from=cell.from_ms-DAY;
        let begin=std::iter::once(opening).chain(points).find(|p|date(p.at_ms)==from);
        let Some(begin)=begin else{continue};
        add_contributions(owner,begin,closing,cash,cell)?;
        let mut q=source.query.clone();q.at_ms=closing.at_ms;
        if !comparison_sources.contains_key(&closing.at_ms) {comparison_sources.insert(closing.at_ms,summary::compute(db,owner,&q,&source.cursor)?);}
        for contribution in &mut cell.contributions {contribution.reporting_profit=super::reporting::profit(&fx,owner,&comparison_sources[&closing.at_ms],&contribution.currency,contribution.profit);}
        if source.fund_portfolio.as_ref().is_some_and(|p|p.scope.groups.is_empty()&&p.scope.cash_accounts.iter().cloned().collect::<BTreeSet<_>>()==*accounts) {
            let key=(begin.at_ms,closing.at_ms);
            if !interval_sources.contains_key(&key) {
                interval_sources.insert(key,crate::portfolio_returns::scoped::source(db,owner,&crate::portfolio_returns::scoped::Query{summary:q,from_ms:begin.at_ms},&source.cursor)?);
            }
            cell.fx_split=Some(super::reporting::split(owner,&interval_sources[&key],accounts,cell.profit));
        }
    }
    Ok((performance,calendar,segments))
}
/// Shared canonical position-P&L and actual cash attribution for any portfolio.
pub(super) fn add_contributions(owner:&str,begin:&Point,closing:&Point,cash:&[Cash],cell:&mut calendar::Cell)->Result<(),String>{
        for c in &closing.positions{
            let Some(o)=begin.positions.iter().find(|o|o.account==c.account&&o.catalog==c.catalog&&o.instrument==c.instrument)else{continue};
            let pnl=nanfeng_core::security_pnl::calculate(owner,begin.at_ms,closing.at_ms,nanfeng_core::security_pnl::Item{account:c.account.clone(),catalog:c.catalog.clone(),instrument:c.instrument.clone(),currency:c.currency.clone(),opening:o.endpoint.clone(),closing:c.endpoint.clone(),realized_change:None,unrealized_change:None,security_pnl:None,issue:o.issues.iter().chain(&c.issues).next().cloned()});
            let matching=cash.iter().filter(|r|r.account==c.account&&r.catalog.as_deref()==Some(&c.catalog)&&r.instrument.as_deref()==Some(&c.instrument)&&r.at_ms>begin.at_ms&&r.at_ms<=closing.at_ms&&r.external==Some(false)).collect::<Vec<_>>();
            let extra=D::checked_sum_exact(&matching.iter().map(|c|c.amount).collect::<Vec<_>>()).map_err(|_|"证券日历现金超过精确范围")?;
            let profit=if cell.profit.is_some(){pnl.security_pnl.and_then(|p|p.checked_add_exact(extra).ok())}else{None};
            cell.contributions.push(calendar::Contribution{reporting_profit:None,id:format!("{}:{}:{}",c.account,c.catalog,c.instrument),symbol:c.symbol.clone(),name:c.name.clone(),currency:c.currency.clone(),profit,rate:None,closed:c.quantity==Some("0".parse().unwrap())});
        }
 Ok(())
}
/// One valuation owner for ordinary securities/cash/deposits in standalone and mixed scopes.
pub(super) fn ordinary_entries(db:&EncryptedDatabase,owner:&str,source:&summary::Report,accounts:&BTreeSet<String>,at:i64)->Result<(Vec<Entry>,Vec<String>),String>{
    let offset=i64::from(source.query.market_offset)*60000;let day=|at:i64|(at+offset).div_euclid(DAY)*DAY;
    let zero="0".parse::<D>().unwrap();let fx=summary::fx_inputs(db,owner,&source.cursor)?;let mut entries=vec![];let mut issues=vec![];
    for row in source.rows.iter().filter(|r|accounts.contains(&r.account)){
        issues.extend(row.issues.clone());
        entries.push(Entry{concentration_key:None,id:row.account.clone(),name:row.label.clone(),kind:"cash".into(),currency:row.currency.clone(),channel:row.label.clone(),market:None,industry:None,source_date:at,disclosure_date:None,value:row.converted_cash.as_ref().and_then(|v|v.amount),weight:None});
        if row.term_deposit_principal.is_some_and(|v|v!=zero){entries.push(Entry{concentration_key:None,id:format!("deposit:{}",row.account),name:format!("{}定期存款",row.label),kind:"term_deposit".into(),currency:row.currency.clone(),channel:row.label.clone(),market:None,industry:None,source_date:at,disclosure_date:None,value:row.converted_term_deposit_principal.as_ref().and_then(|v|v.amount),weight:None});}
        if row.security_positions.is_none()&&row.holdings.is_some_and(|v|v!=zero){issues.push("证券配置缺少正式持仓来源前缀".into());}
        for p in row.security_positions.iter().flatten(){
            let scope=&p.request.scope;let book=crate::securities::read_book(db,&scope.catalog).map_err(|_|"证券配置身份读取失败")?.snapshot();let instrument=book.instruments.iter().find(|i|i.id==scope.instrument).ok_or("证券配置身份缺失")?;
            let quantity=p.position.as_ref().map(|p|p.settled_quantity.checked_add_exact(p.unsettled_quantity)).transpose().map_err(|_|"证券配置数量超过精确范围")?;
            let market=row.markets.iter().find(|m|m.query.catalog==scope.catalog&&m.instrument.id==scope.instrument&&m.query.currency==scope.context.currency);
            let native=if quantity==Some(zero){Some(zero)}else{quantity.zip(market.and_then(|m|m.value)).map(|(q,v)|q.checked_mul_lossless(v)).transpose().map_err(|_|"证券配置市值超过精确范围")?};
            let value=native.and_then(|v|summary::conversion(&fx,owner,&scope.context.currency,v,&source.query).amount);
            let kind=match instrument.kind{nanfeng_core::securities::InstrumentKind::Stock=>"stock",nanfeng_core::securities::InstrumentKind::Etf=>"etf",nanfeng_core::securities::InstrumentKind::Bond=>"bond",nanfeng_core::securities::InstrumentKind::DepositaryReceipt=>"adr",_=>"security"};
            entries.push(Entry{concentration_key:Some(serde_json::to_string(&("security",&scope.catalog,&scope.instrument)).map_err(|e|e.to_string())?),id:format!("{}:{}:{}",row.account,scope.catalog,scope.instrument),name:instrument.name.clone(),kind:kind.into(),currency:scope.context.currency.clone(),channel:row.label.clone(),market:None,industry:None,source_date:if quantity==Some(zero){at}else{market.and_then(|m|m.effective_ms).map(day).unwrap_or(at)},disclosure_date:None,value,weight:None});
            issues.extend(p.issue.clone());
        }
    }
    Ok((entries,issues))
}
pub(super) fn allocation(db:&EncryptedDatabase,owner:&str,source:&summary::Report,accounts:&BTreeSet<String>,point:&Point)->Result<Allocation,String>{
    let mut query=source.query.clone();query.at_ms=point.at_ms;let report=summary::compute(db,owner,&query,&source.cursor)?;
    let at=(point.at_ms+i64::from(query.market_offset)*60000).div_euclid(DAY)*DAY;
    let (mut entries,mut issues)=ordinary_entries(db,owner,&report,accounts,at)?;issues.extend(point.issues.clone());
    let account_map=point.positions.iter().map(|p|(format!("{}:{}:{}",p.account,p.catalog,p.instrument),p.account.clone())).collect();
    let (classifications,classification_issues)=super::classification::apply_at_prefix(db,owner,&mut entries,&account_map,"security",at,query.known_ms,source.cursor.asset_classifications.unwrap_or(0))?;
    let mut result=allocation::calculate(at,&query.currency,entries,issues)?;result.classifications=classifications;result.issues.extend(classification_issues);Ok(result)
}
