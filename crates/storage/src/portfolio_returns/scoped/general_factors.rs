//! Explicit new freeze version: disjoint ledger-account and fund factors.
use super::*;
use nanfeng_core::{contribution_attribution::GeneralMixedFactors, security_attribution as a};
pub(super) const VERSION:&str="frozen-general-mixed-factors-v1";
pub(super) const CAPITAL_VERSION:&str="frozen-general-mixed-factors-v2-capital-boundaries";
pub(super) const FEE_VERSION:&str="frozen-general-mixed-factors-v3-settlement-fees";
pub(super) const ENTITLEMENT_VERSION:&str="frozen-general-mixed-factors-v4-independent-entitlements";
pub(super) const TERM_ONLY_VERSION:&str="frozen-general-mixed-factors-v5-term-only";
pub(super) fn capital_version(version:Option<&str>)->bool {matches!(version,Some(CAPITAL_VERSION|FEE_VERSION|ENTITLEMENT_VERSION))}
pub(super) fn version_for(db:&EncryptedDatabase,owner:&str,report:&Report)->Result<&'static str,String> {
    if report.sources.closing.fund_portfolio.as_ref().is_some_and(|p|p.scope.groups.is_empty())
        && [&report.sources.opening,&report.sources.closing].iter().all(|s|s.rows.iter().all(|r|r.security_positions.as_ref().is_none_or(|p|p.is_empty())))
        && [&report.sources.opening,&report.sources.closing].iter().any(|s|s.rows.iter().any(|r|r.term_deposit_principal.is_some_and(|p|p.is_positive()))) {
        return Ok(TERM_ONLY_VERSION);
    }
    if report.draft.query.summary.valuation_policy==summary::ValuationPolicy::FundEntitlementsV4{return Ok(ENTITLEMENT_VERSION);}
    if !report.sources.flows.iter().any(|flow|flow.proof.as_ref().is_some_and(|p|p.starts_with("fund-"))){return Ok(VERSION);}
    let cap=report.sources.closing.cursor.funds.as_ref().ok_or("missing fund prefix")?.settlements;
    let receipts=db.read(|cn|Ok(crate::fund_settlements::receipts_prefix(cn,owner,cap))).map_err(err)??;
    let fee=receipts.iter().any(|r|r.recorded_ms<=report.draft.query.summary.known_ms
        && report.sources.flows.iter().any(|f|f.proof.as_deref()==Some(format!("fund-settlement:{}",r.preview.id).as_str()))
        && r.preview.amounts.fee_amount.is_some_and(|v|v.is_positive()));
    Ok(if fee{FEE_VERSION}else{CAPITAL_VERSION})
}
pub(super) fn has_account_assets(report:&Report)->bool {
    [&report.sources.opening,&report.sources.closing].iter().any(|s|s.rows.iter().any(|r|
        r.security_positions.as_ref().is_some_and(|p|!p.is_empty()) || r.term_deposit_principal.is_some_and(|v|v.to_string()!="0")))
}
pub(super) fn calculate(db:&EncryptedDatabase,f:&Frozen,c:&nanfeng_core::contribution_attribution::ContributionReport)->Option<GeneralMixedFactors> {
    let version=f.general_factor_version.as_deref()?;
    let s=&f.report.sources;let q=&f.report.draft.query;
    let mut out=GeneralMixedFactors{version:version.into(),frozen_id:f.id.clone(),source_fingerprint:s.fingerprint.clone(),
        opening_prefix:serde_json::to_string(&s.opening.cursor).unwrap_or_default(),closing_prefix:serde_json::to_string(&s.closing.cursor).unwrap_or_default(),
        accounts:None,funds:None,term_sources:vec![],price:None,nav:None,dividend:None,interest:None,fee:None,tax:None,fx:None,total:None,issue:None};
    let collect=||->Result<(a::Report,nanfeng_core::mixed_fund_factors::Report,Vec<String>),String>{
        if version!=VERSION && version!=TERM_ONLY_VERSION && !capital_version(Some(version)){return Err("general_mixed_version_unknown".into());}
        mixed_factors::validate_coverage(db,&f.owner,&f.report,f.period_coverage.as_ref().ok_or("mixed_period_coverage_missing")?,f.created_ms)?;
        let total=c.total_money_contribution.ok_or("general_mixed_contribution_missing")?;
        if Some(total)!=f.report.result.money_pnl{return Err("general_mixed_total_mismatch".into());}
        let sum=|prefix:&str|->Result<D,String>{D::checked_sum_exact(&c.components.iter().filter(|i|i.component_id.starts_with(prefix))
            .map(|i|i.money_contribution.ok_or("general_mixed_component_missing")).collect::<Result<Vec<_>,_>>()?).map_err(err)};
        let account_total=sum("account:")?;let fund_total=sum("fund:")?;
        if account_total.checked_add_exact(fund_total).map_err(err)?!=total
            || c.components.iter().any(|i|!i.component_id.starts_with("account:")&&!i.component_id.starts_with("fund:")){return Err("general_mixed_scope_incomplete".into());}
        let mut account_input=c.clone();
        if capital_version(Some(version)) {fund_contribution_legs(db,f)?;}
        account_input.account_fx_split=Some(account_fx_split_components(f,c,true));
        let zero="0".parse::<D>().unwrap();let mut cash=vec![];let mut sources=vec![];let mut proven=BTreeSet::new();
        for side in [&s.opening,&s.closing]{
            let cursor=&side.cursor;
            for row in &side.rows{
                let ctx=AccountContext{owner:f.owner.clone(),account:row.account.clone(),currency:row.currency.clone()};
                let seq=*cursor.cash.get(&row.account).ok_or("general_mixed_cash_prefix_missing")?;
                let views=crate::term_deposits::view_at(db,&ctx,side.query.at_ms,q.summary.known_ms,cursor.term_deposits,
                    cursor.term_settlements,cursor.term_maturity_revisions,cursor.term_settlement_revisions,cursor.term_funding_revisions,
                    cursor.term_settled_cash_corrections,seq).map_err(err)?;
                let principal=D::checked_sum_exact(&views.iter().map(|v|v.projection.outstanding_principal).collect::<Vec<_>>()).map_err(err)?;
                // Summary omits an independently proven zero principal. This is
                // not permission to replace absent/unreadable deposit facts by zero.
                let expected_principal=if principal.is_positive(){Some(principal)}else{None};
                if row.term_deposit_principal!=expected_principal || !row.issues.is_empty()
                    || (principal==zero && row.converted_term_deposit_principal.is_some()){
                    return Err("general_mixed_deposit_endpoint_mismatch".into());
                }
                sources.push(serde_json::to_string(&serde_json::json!({"account":row.account,"at_ms":side.query.at_ms,"prefix":cursor,"deposits":views})).map_err(err)?);
                if side.query.at_ms!=q.summary.at_ms{continue;}
                for view in views{
                    for(phase,root)in[("funding",Some(&view.funding_cash)),("settlement",view.receipt_cash.as_ref())]{
                        let Some(root)=root else{continue;};if root.effective_ms<=q.from_ms||root.effective_ms>q.summary.at_ms{continue;}
                        let proof=format!("term-deposit:{}:{phase}",view.terms.id);
                        let matches=s.flows.iter().filter(|flow|flow.proof.as_deref()==Some(&proof)).collect::<Vec<_>>();
                        if matches.len()!=1{return Err("general_mixed_deposit_flow_missing".into());}
                        let flow=matches[0];
                        if !root.active||root.context!=ctx||flow.account!=ctx.account||flow.currency!=ctx.currency
                            ||flow.amount!=root.amount||flow.at_ms!=root.effective_ms||flow.fixed_external!=Some(false)||!proven.insert(flow.id.clone()){
                            return Err("general_mixed_deposit_flow_invalid".into());
                        }
                    }
                    let Some(settlement)=&view.settlement else{continue;};
                    if settlement.settled_ms<=q.from_ms||settlement.settled_ms>q.summary.at_ms{continue;}
                    let net=settlement.interest.checked_sub_exact(settlement.tax).and_then(|v|v.checked_sub_exact(settlement.penalty)).map_err(err)?;
                    if view.projection.net_interest!=Some(net){return Err("general_mixed_deposit_interest_invalid".into());}
                    let source=serde_json::to_string(&view).map_err(err)?;
                    for(name,amount,kind)in[("interest",settlement.interest,a::CashKind::Interest),
                        ("tax",zero.checked_sub_exact(settlement.tax).map_err(err)?,a::CashKind::Tax),
                        ("penalty",zero.checked_sub_exact(settlement.penalty).map_err(err)?,a::CashKind::Fee)]{
                        if amount==zero{continue;}
                        cash.push(a::Cash{id:format!("term:{}:{name}",settlement.id),account:row.account.clone(),currency:row.currency.clone(),
                            at_ms:settlement.settled_ms,amount,kind,source:source.clone(),security:None});
                    }
                }
            }
        }
        if s.flows.iter().filter(|flow|flow.proof.as_ref().is_some_and(|p|p.starts_with("term-deposit:"))).any(|flow|!proven.contains(&flow.id)){
            return Err("general_mixed_deposit_flow_unproven".into());
        }
        let accounts=additive::calculate_accounts(db,f,&account_input,account_total,cash).ok_or("general_mixed_security_missing")?;
        if let Some(issue)=&accounts.issue{return Err(issue.clone());}
        let funds=mixed_factors::calculate_funds(db,f,fund_total);
        if let Some(issue)=&funds.issue{return Err(issue.clone());}
        Ok((accounts,funds,sources))
    };
    match collect(){Err(issue)=>out.issue=Some(issue),Ok((accounts,funds,sources))=>{
        let zero="0".parse::<D>().unwrap();
        let combine=|a:Option<D>,b:Option<D>|a.unwrap_or(zero).checked_add_exact(b.unwrap_or(zero)).map_err(err);
        let compute=||->Result<[D;8],String>{
            let price=accounts.price.ok_or("general_mixed_price_missing")?;
            let nav=funds.nav_change.ok_or("general_mixed_nav_missing")?;
            let dividend=combine(accounts.dividend,funds.dividend)?;let interest=accounts.interest.ok_or("general_mixed_interest_missing")?;
            let fee=combine(accounts.fee,funds.fee)?;let tax=combine(accounts.tax,funds.tax)?;
            let fx=combine(accounts.fx,funds.fx_change)?;
            let total=D::checked_sum_exact(&[price,nav,dividend,interest,fee,tax,fx]).map_err(err)?;
            if Some(total)!=f.report.result.money_pnl||Some(total)!=c.total_money_contribution{return Err("general_mixed_factor_sum_mismatch".into());}
            Ok([price,nav,dividend,interest,fee,tax,fx,total])
        };
        match compute(){Err(issue)=>out.issue=Some(issue),Ok(v)=>{
            out.price=Some(v[0]);out.nav=Some(v[1]);out.dividend=Some(v[2]);out.interest=Some(v[3]);out.fee=Some(v[4]);out.tax=Some(v[5]);out.fx=Some(v[6]);out.total=Some(v[7]);
        }}
        out.accounts=Some(accounts);out.funds=Some(funds);out.term_sources=sources;
    }}
    Some(out)
}
