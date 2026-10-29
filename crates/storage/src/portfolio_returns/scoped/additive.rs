//! Reuses only validated frozen prefixes; never fills a missing source with current data.
use super::*;
use nanfeng_core::{security_attribution as a, trade_executions};

pub(super) fn calculate(db: &EncryptedDatabase, frozen: &Frozen,
    contribution: &nanfeng_core::contribution_attribution::ContributionReport) -> Option<a::Report> {
    calculate_parts(db, frozen, contribution, None)
}
pub(super) fn calculate_accounts(db: &EncryptedDatabase, frozen: &Frozen,
    contribution: &nanfeng_core::contribution_attribution::ContributionReport, expected:D,
    term_cash:Vec<a::Cash>) -> Option<a::Report> {
    calculate_parts(db, frozen, contribution, Some((expected,term_cash)))
}
fn calculate_parts(db: &EncryptedDatabase, frozen: &Frozen,
    contribution: &nanfeng_core::contribution_attribution::ContributionReport,
    general:Option<(D,Vec<a::Cash>)>) -> Option<a::Report> {
    let native=contribution.security_pnl.as_ref()?;
    let fx=contribution.account_fx_split.as_ref()?;
    let expected=general.as_ref().map(|v|v.0).or(contribution.total_money_contribution)?;
    let mut cash=vec![]; let mut trades=vec![];
    let collect=|| -> Result<(Vec<a::Cash>,Vec<trade_executions::TradeExecution>),String> {
        let report=&frozen.report; let q=&report.draft.query;
        let capital=general.is_some() && super::general_factors::capital_version(frozen.general_factor_version.as_deref());
        if capital { fund_contribution_legs(db,frozen)?; }
        for source in [&report.sources.opening,&report.sources.closing] {
            let scope=&source.fund_portfolio.as_ref().ok_or("attribution_scope_missing")?.scope;
            if general.is_none() && !scope.groups.is_empty() { return Err("attribution_fund_scope_unsupported".into()); }
            for row in &source.rows {
                if general.is_none() && row.term_deposit_principal.is_some_and(|v|v.to_string()!="0") {return Err("attribution_deposit_scope_unsupported".into());}
                let positions=row.security_positions.as_ref().ok_or("attribution_security_scope_missing")?;
                let mut values=vec![];
                for p in positions {
                    let p=p.position.as_ref().ok_or("attribution_position_missing")?;
                    let quantity=p.settled_quantity.checked_add_exact(p.unsettled_quantity).map_err(err)?;
                    let value=if quantity.to_string()=="0" {quantity} else {
                        let market=row.markets.iter().find(|m|m.query.catalog==p.catalog && m.instrument.id==p.instrument && m.query.currency==p.currency)
                            .ok_or("attribution_quote_missing")?;
                        quantity.checked_mul_lossless(market.value.ok_or("attribution_quote_missing")?).map_err(err)?
                    };
                    values.push(value);
                }
                if row.holdings!=Some(D::checked_sum_exact(&values).map_err(err)?) {
                    return Err("attribution_holdings_scope_mismatch".into());
                }
            }
        }
        let mut cash=vec![];
        for flow in &report.sources.flows {
            if capital && flow.proof.as_ref().is_some_and(|p|p.starts_with("fund-settlement:")||p.starts_with("fund-only-settlement:")){continue;}
            if general.is_some() && flow.fixed_external==Some(false)
                && flow.proof.as_ref().is_some_and(|p|p.starts_with("term-deposit:")) { continue; }
            let choice=report.draft.choices.iter().find(|c|c.id==flow.id).ok_or("attribution_flow_choice_missing")?;
            let pil=if matches!(&choice.kind,Kind::Within{category:IncomeExpense::PaymentInLieu,source_ref,not_transfer_confirmed:true} if flow.fixed_external==Some(false)&&flow.proof.as_deref()==Some(source_ref.as_str())){
                let record=serde_json::from_str::<nanfeng_core::events::RecordedEvent>(&flow.source).map_err(err)?;
                let fact=record.event.action.fact().ok_or("attribution_payment_in_lieu_source_invalid")?;
                if flow.owner!=frozen.owner||record.event.id!=flow.id||fact.currency!=flow.currency||fact.amount!=flow.amount||fact.effective_ms!=flow.at_ms{return Err("attribution_payment_in_lieu_source_invalid".into());}
                crate::broker_economic_events::payment_in_lieu_security(db,&frozen.owner,&flow.account,&record)?
            }else{None};
            let broker_dividend=matches!(&choice.kind,Kind::Within{category,source_ref,not_transfer_confirmed:true} if super::source_bound_dividend_leg(flow,source_ref,category));
            if (flow.fixed_external.is_some() || flow.proof.is_some())&&!broker_dividend&&pil.is_none() {return Err("attribution_settlement_scope_unsupported".into());}
            match &choice.kind {
                Kind::External=>(),
                Kind::Within{category,source_ref,not_transfer_confirmed} if *not_transfer_confirmed && !source_ref.trim().is_empty()=> {
                    cash.push(a::Cash{id:flow.id.clone(),account:flow.account.clone(),currency:flow.currency.clone(),at_ms:flow.at_ms,
                        amount:flow.amount,source:format!("{}:{}",source_ref,flow.source),kind:match category {
                            IncomeExpense::Dividend=>a::CashKind::Dividend,IncomeExpense::Interest=>a::CashKind::Interest,
                            IncomeExpense::PaymentInLieu=>{if pil.is_none(){return Err("attribution_payment_in_lieu_source_invalid".into());}a::CashKind::PaymentInLieu},
                            IncomeExpense::Fee=>a::CashKind::Fee,IncomeExpense::Tax=>a::CashKind::Tax},security:pil});
                },
                _=>return Err("attribution_flow_scope_unsupported".into()),
            }
        }
        let prefix_ids:BTreeSet<String>=db.read(|cn|cn.prepare("SELECT id FROM trade_executions WHERE rowid<=?1 AND owner=?2")?
            .query_map(params![report.sources.closing.cursor.trades,&frozen.owner],|row|row.get(0))?.collect()).map_err(err)?;
        let mut trades=vec![];
        for item in &fx.items {
            trades.extend(crate::trade_executions::list(db,&frozen.owner,&item.source.account).map_err(err)?.into_iter().filter(|t|prefix_ids.contains(&t.id)));
        }
        // Independently bind complete history to each frozen endpoint. Amount
        // reconciliation alone cannot prove costs, because add-back cancels debit.
        for endpoint in [&report.sources.opening,&report.sources.closing] {
            let endpoint_ids:BTreeSet<String>=db.read(|cn|cn.prepare("SELECT id FROM trade_executions WHERE rowid<=?1 AND owner=?2")?
                .query_map(params![endpoint.cursor.trades,&frozen.owner],|row|row.get(0))?.collect()).map_err(err)?;
            for row in &endpoint.rows {
                for source in row.security_positions.as_ref().ok_or("attribution_security_scope_missing")? {
                    let position=source.position.as_ref().ok_or("attribution_position_missing")?;
                    let complete=trades.iter().filter(|t|endpoint_ids.contains(&t.id) && t.account==position.account
                        && t.catalog==position.catalog && t.instrument==position.instrument && t.recorded_ms<=source.request.known_ms)
                        .cloned().collect::<Vec<_>>();
                    if let Some(action)=&source.action_report {
                        let sorted=|mut list:Vec<trade_executions::TradeExecution>| {list.sort_by(|a,b|a.id.cmp(&b.id));list};
                        if sorted(action.inputs.trades.clone())!=sorted(complete) {
                            return Err("attribution_action_trade_prefix_mismatch".into());
                        }
                    } else {
                        let recalculated=nanfeng_core::position_projection::project_at(&complete,position.as_of_ms,source.request.known_ms).map_err(err)?;
                        if &recalculated!=position { return Err("attribution_position_trade_prefix_mismatch".into()); }
                    }
                }
            }
        }
        let active=trade_executions::active_at(&trades,q.summary.at_ms,q.summary.known_ms).map_err(err)?;
        for t in active.into_iter().filter(|t|t.trade_ms>q.from_ms) {
            if !native.items.iter().any(|p|p.account==t.account && p.catalog==t.catalog && p.instrument==t.instrument && p.currency==t.currency) {
                return Err("attribution_trade_scope_mismatch".into());
            }
            if crate::financial_files::is_file_trade_source(&t.source) {
                crate::financial_files::FileReader{db,owner:&frozen.owner}.import_source(t).map_err(err)?;
            } else {
                db.read(|cn|cn.query_row("SELECT evidence FROM engineering_trade_sources WHERE token=?1",[&t.id],|row|row.get::<_,String>(0))).map_err(err)?;
            }
        }
        if let Some((_,term_cash))=&general { cash.extend(term_cash.clone()); }
        Ok((cash,trades))
    };
    let issue=match collect(){Ok((c,t))=>{cash=c;trades=t;None},Err(e)=>Some(e)};
    let corrections=frozen.report.sources.flows.iter().filter(|flow|flow.owner==frozen.owner).filter_map(|flow|{
        let choice=frozen.report.draft.choices.iter().find(|c|c.id==flow.id)?;
        let Kind::Within{category:IncomeExpense::Dividend,source_ref,not_transfer_confirmed:true}=&choice.kind else{return None};
        super::source_bound_paid_dividend_correction(flow,source_ref)
    }).collect::<Vec<_>>();
    if corrections.is_empty(){Some(a::calculate(native,&frozen.report.draft.query.summary.currency,fx,cash,trades,frozen.report.draft.query.summary.known_ms,expected,issue.as_deref()))}
    else{
        let serialized=match super::frozen_paid_dividend_corrections(frozen){Ok(value)=>value,Err(error)=>return Some(a::calculate(native,&frozen.report.draft.query.summary.currency,fx,cash,trades,frozen.report.draft.query.summary.known_ms,expected,Some(&error)))};
        let mut result=a::calculate_with_paid_dividend_corrections(native,&frozen.report.draft.query.summary.currency,fx,cash,trades,frozen.report.draft.query.summary.known_ms,expected,issue.as_deref(),&corrections);
        if result.issue.is_none(){result.paid_dividend_corrections=serialized;}
        Some(result)
    }
}
