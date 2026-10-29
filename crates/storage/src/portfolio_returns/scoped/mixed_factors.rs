//! Source-owning adapter for declared-complete, frozen fund/cash endpoint factors.
use super::*;
use nanfeng_core::{mixed_fund_factors as m, fund_nav::FundNavResolution};

pub(super) fn coverage_refs(report:&Report)->Vec<String> {
    let mut refs=BTreeSet::from([report.sources.opening.fingerprint.clone(),report.sources.closing.fingerprint.clone()]);
    for side in [&report.sources.opening,&report.sources.closing] {
        if let Some(f)=&side.fund_portfolio {for row in &f.rows {refs.extend(row.sources.clone());}}
    }
    refs.into_iter().collect()
}
fn independent_publications(db:&EncryptedDatabase,owner:&str,report:&Report)->Result<Vec<nanfeng_core::fund_distribution_entitlements::Publication>,String>{
    let s=&report.sources;let q=&report.draft.query;
    let portfolio=s.closing.fund_portfolio.as_ref().ok_or("mixed_scope_missing")?;
    let end=s.closing.cursor.funds.as_ref().and_then(|p|p.distribution_entitlements).ok_or("mixed_distribution_prefix_missing")?;
    let mut rows=db.read(|cn|Ok(crate::fund_distribution_entitlements::publications(cn,owner,end))).map_err(err)??;
    rows.retain(|p|p.known_ms<=q.summary.known_ms&&p.published_ms<=q.summary.known_ms&&p.rights.effective_ms<=q.summary.at_ms&&portfolio.scope.groups.iter().any(|g|g.account==p.identity.account&&g.catalog==p.identity.catalog&&g.fund==p.identity.fund));Ok(rows)
}
pub(super) fn independent_refs(db:&EncryptedDatabase,owner:&str,report:&Report)->Result<Vec<String>,String>{
    let mut refs=coverage_refs(report).into_iter().collect::<BTreeSet<_>>();
    for p in independent_publications(db,owner,report)?{refs.insert(format!("distribution-original:{}:{}",p.original_id,p.original_sha256));refs.insert(format!("distribution-publication:{}",p.receipt_id));}
    Ok(refs.into_iter().collect())
}
pub(super) fn validate_coverage(db:&EncryptedDatabase,owner:&str, report:&Report, c:&m::Coverage, now:i64)->Result<(),String> {
    let q=&report.draft.query;
    let scope=report.sources.closing.fund_portfolio.as_ref().ok_or("mixed_scope_missing")?;
    if c.owner!=owner || c.scope_id!=scope.scope.id || c.source_fingerprint!=report.sources.fingerprint
        || c.from_ms!=q.from_ms || c.to_ms!=q.summary.at_ms || c.known_ms!=q.summary.known_ms
        || c.declared_ms<q.summary.known_ms || c.declared_ms>now || !c.complete_period_declared
        || c.source_refs!=if q.summary.valuation_policy==summary::ValuationPolicy::FundEntitlementsV4{independent_refs(db,owner,report)?}else{coverage_refs(report)} || c.evidence.trim().is_empty() || c.evidence.len()>2048 {
        return Err("mixed_period_coverage_invalid".into());
    }
    Ok(())
}
pub(super) fn calculate(db:&EncryptedDatabase,f:&Frozen)->m::Report {
    calculate_parts(db, f, None)
}
// Explicitly frozen general adapter; old v1 and whole-scope v1-v7 stay separate.
pub(super) fn calculate_funds(db:&EncryptedDatabase,f:&Frozen,expected:D)->m::Report {
    calculate_parts(db, f, Some(expected))
}
fn calculate_parts(db:&EncryptedDatabase,f:&Frozen,fund_expected:Option<D>)->m::Report {
    let s=&f.report.sources; let q=&f.report.draft.query;
    let capital_general=fund_expected.is_some() && super::general_factors::capital_version(f.general_factor_version.as_deref());
    let mut result=m::Report {version:"frozen-fund-cash-factors-v1".into(),frozen_id:f.id.clone(),
        from_ms:q.from_ms,to_ms:q.summary.at_ms,known_ms:q.summary.known_ms,currency:q.summary.currency.clone(),
        source_fingerprint:s.fingerprint.clone(),opening_source_fingerprint:s.opening.fingerprint.clone(),
        closing_source_fingerprint:s.closing.fingerprint.clone(),opening_prefix:serde_json::to_string(&s.opening.cursor).unwrap_or_default(),
        closing_prefix:serde_json::to_string(&s.closing.cursor).unwrap_or_default(),
        coverage_status:if f.period_coverage.is_some(){"human_declared_complete_period"}else{"unknown"}.into(),
        coverage:f.period_coverage.clone(),items:vec![],nav_change:None,fx_change:None,total:None,issue:None,dividend:None,fee:None,tax:None};
    let collect=|| -> Result<Vec<m::Item>,String> {
        validate_coverage(db,&f.owner,&f.report,f.period_coverage.as_ref().ok_or("mixed_period_coverage_missing")?,f.created_ms)?;
        if !s.issues.is_empty() || (fund_expected.is_none() && s.flows.iter().any(|flow|flow.proof.as_ref().is_none_or(|p|!p.starts_with("fund-settlement:")))) {return Err("mixed_period_economic_flow_present".into());}
        if fund_expected.is_some() && !capital_general && s.flows.iter().any(|flow|flow.proof.as_ref().is_some_and(|p|p.starts_with("fund-"))) {
            return Err("general_mixed_fund_capital_boundary_unproven".into());
        }
        let a=s.opening.fund_portfolio.as_ref().ok_or("mixed_scope_missing")?;
        let b=s.closing.fund_portfolio.as_ref().ok_or("mixed_scope_missing")?;
        if bytes(&a.scope)?!=bytes(&b.scope)? || a.rows.len()!=a.scope.groups.len() || b.rows.len()!=b.scope.groups.len()
            || (a.scope.groups.is_empty() && !(fund_expected.is_some() && f.general_factor_version.as_deref()==Some(super::general_factors::TERM_ONLY_VERSION))) || s.opening.rows.len()!=a.scope.cash_accounts.len()
            || s.closing.rows.len()!=a.scope.cash_accounts.len(){return Err("mixed_scope_incomplete".into());}
        let prefix=s.closing.cursor.funds.as_ref().ok_or("mixed_fund_prefix_missing")?;
        let facts=db.read(|cn|Ok(crate::identity_fund_orders::audited_sequence(cn,&f.owner,prefix.publications))).map_err(err)??.into_iter().map(|(_,fact)|fact).collect::<Vec<_>>();
        let receipts=db.read(|cn|Ok(crate::fund_settlements::receipts_prefix(cn,&f.owner,prefix.settlements))).map_err(err)??;
        // Published whole history is audited before selecting the exact frozen
        // prefix. Inspect events, not merely equal endpoint share totals.
        let relevant=|account:&str,catalog:&str,fund:&str|a.scope.groups.iter().any(|g|g.account==account&&g.catalog==catalog&&g.fund==fund);
        let internal_confirmed=|order:&nanfeng_core::fund_orders::FundOrder|order.kind==nanfeng_core::fund_orders::FundOrderKind::ReinvestDividend && facts.iter().any(|fact|matches!(fact,
            crate::identity_fund_orders::Fact::Confirmed{preview,recorded_ms,..} if *recorded_ms<=q.summary.known_ms
            && preview.confirmation.order_id==order.id && preview.confirmation.confirmation_date_ms==order.order_date_ms));
        let mut selected_orders=BTreeSet::new();
        for fact in &facts {
            if let crate::identity_fund_orders::Fact::Candidate{preview,recorded_ms}=fact {
                let o=&preview.order;
                if *recorded_ms<=q.summary.known_ms && relevant(&o.account,&o.catalog,&o.fund) {
                    selected_orders.insert(o.id.clone());
                    if o.order_date_ms>q.from_ms && o.order_date_ms<=q.summary.at_ms
                        && !internal_confirmed(o)
                        && !receipts.iter().any(|r|r.preview.order.id==o.id && r.recorded_ms<=q.summary.known_ms
                            && r.preview.amounts.settlement_ms>q.from_ms && r.preview.amounts.settlement_ms<=q.summary.at_ms) {
                        return Err("mixed_period_fund_order_present".into());
                    }
                }
            }
        }
        for fact in &facts {
            match fact {
                crate::identity_fund_orders::Fact::Confirmed{preview,recorded_ms,..}
                    if *recorded_ms<=q.summary.known_ms && selected_orders.contains(&preview.confirmation.order_id)
                    && preview.confirmation.confirmation_date_ms>q.from_ms && preview.confirmation.confirmation_date_ms<=q.summary.at_ms
                    && !facts.iter().any(|fact|matches!(fact,crate::identity_fund_orders::Fact::Candidate{preview:c,..} if c.order.id==preview.confirmation.order_id && internal_confirmed(&c.order)))
                    && !receipts.iter().any(|r|r.preview.confirmation.id==preview.confirmation.id && r.recorded_ms<=q.summary.known_ms
                        && r.preview.amounts.settlement_ms==preview.confirmation.confirmation_date_ms) =>
                        return Err("mixed_period_fund_confirmation_present".into()),
                crate::identity_fund_orders::Fact::Terminated{termination,recorded_ms,..}
                    if *recorded_ms<=q.summary.known_ms && selected_orders.contains(&termination.order_id)
                    && termination.effective_ms>q.from_ms && termination.effective_ms<=q.summary.at_ms =>
                        return Err("mixed_period_fund_termination_present".into()),
                _=>(),
            }
        }
        let mut items=vec![]; let zero="0".parse::<D>().unwrap();
        for row in &s.opening.rows {
            if fund_expected.is_some() && !capital_general { continue; }
            let end=s.closing.rows.iter().find(|r|r.account==row.account).ok_or("mixed_cash_endpoint_missing")?;
            let endpoint=|r:&summary::Row,side:&summary::Report|->Result<m::Endpoint,String>{
                if !r.issues.is_empty() || (!capital_general && (r.holdings!=Some(zero) || r.term_deposit_principal.is_some_and(|v|v!=zero)
                    || r.security_positions.as_ref().is_some_and(|p|!p.is_empty()))) {
                    return Err("mixed_cash_non_cash_asset_present".into());
                }
                let native=r.cash.ok_or("mixed_cash_missing")?;
                let conversion=r.converted_cash.clone().ok_or("mixed_fx_missing")?;
                validate_conversion(&conversion,&f.owner,&r.currency,&q.summary.currency,native,side.query.at_ms,q.summary.known_ms)?;
                Ok(m::Endpoint{native,units:None,nav:None,nav_observation:None,source_refs:vec![side.fingerprint.clone()],conversion})
            };
            if row.currency!=end.currency {return Err("mixed_cash_currency_changed".into());}
            items.push(m::Item{id:format!("account:{}",row.account),account:row.account.clone(),catalog:None,fund:None,native_currency:row.currency.clone(),
                opening:endpoint(row,&s.opening)?,closing:endpoint(end,&s.closing)?,capital_legs:vec![],reinvestment_legs:vec![],distribution:None,dividend:None,fee:None,tax:None,nav_change:None,fx_change:None,total:None});
        }
        for row in &a.rows {
            let end=b.rows.iter().find(|r|r.group.id==row.group.id).ok_or("mixed_fund_endpoint_missing")?;
            if row.group!=end.group || row.currency!=end.currency {return Err("mixed_fund_identity_changed".into());}
            let currency=row.currency.as_ref().ok_or("mixed_fund_currency_missing")?;
            let endpoint=|r:&crate::fund_portfolio::Row,side:&summary::Report|->Result<m::Endpoint,String>{
                if !r.issues.is_empty(){return Err("mixed_fund_endpoint_incomplete".into());}
                let (nav,observation)=match &r.nav {FundNavResolution::Official{nav,observation_id,..}=>(*nav,observation_id.clone()),_=>return Err("mixed_official_nav_missing".into())};
                let native=r.value.ok_or("mixed_fund_value_missing")?;
                let conversion=r.converted.clone().ok_or("mixed_fx_missing")?;
                validate_conversion(&conversion,&f.owner,currency,&q.summary.currency,native,side.query.at_ms,q.summary.known_ms)?;
                Ok(m::Endpoint{native,units:r.confirmed_shares,nav:Some(nav),nav_observation:Some(observation),source_refs:r.sources.clone(),conversion})
            };
            items.push(m::Item{id:format!("fund:{}",row.group.id),account:row.group.account.clone(),catalog:Some(row.group.catalog.clone()),fund:Some(row.group.fund.clone()),
                native_currency:currency.clone(),opening:endpoint(row,&s.opening)?,closing:endpoint(end,&s.closing)?,capital_legs:vec![],reinvestment_legs:vec![],distribution:None,dividend:None,fee:None,tax:None,nav_change:None,fx_change:None,total:None});
        }
        let sum=|closing:bool|D::checked_sum_exact(&items.iter().map(|i|if closing{&i.closing}else{&i.opening}).map(|e|e.conversion.amount.ok_or("mixed_fx_missing")).collect::<Result<Vec<_>,_>>()?).map_err(err);
        if fund_expected.is_none() {
            if Some(sum(false)?)!=s.opening.total || Some(sum(true)?)!=s.closing.total {return Err("mixed_scope_total_mismatch".into());}
            attach_capital(db,f,&receipts,&mut items,false)?;
        }
        if capital_general {attach_capital(db,f,&receipts,&mut items,true)?;}
        if q.summary.valuation_policy==summary::ValuationPolicy::FundEntitlementsV4{attach_independent(db,f,&facts,&mut items)?;}else{attach_reinvestment(db,f,&facts,&mut items)?;}
        Ok(items)
    };
    let issue=match collect(){Ok(items)=>{if items.iter().filter_map(|i|i.distribution.as_ref()).flat_map(|i|&i.originals).any(|p|p.publication.cost_events.is_some()){result.version="frozen-fund-cash-factors-v7".into();}else if items.iter().any(|i|i.distribution.is_some()){result.version="frozen-fund-cash-factors-v6".into();}else if items.iter().flat_map(|i|&i.reinvestment_legs).any(|l|l.reinvestment_at_ms.is_some()){result.version="frozen-fund-cash-factors-v5".into();}else if items.iter().flat_map(|i|&i.reinvestment_legs).any(|l|l.fee!="0".parse::<D>().unwrap() || l.tax!="0".parse::<D>().unwrap()){result.version="frozen-fund-cash-factors-v4".into();}else if items.iter().any(|i|!i.reinvestment_legs.is_empty()){result.version="frozen-fund-cash-factors-v3".into();}else if items.iter().any(|i|!i.capital_legs.is_empty()){result.version="frozen-fund-cash-factors-v2".into();}result.items=items;None},Err(e)=>Some(e)};
    if f.general_factor_version.as_deref()==Some(super::general_factors::TERM_ONLY_VERSION) && fund_expected.is_some() {
        result.version="frozen-term-only-empty-fund-component-v1".into();
        let zero="0".parse::<D>().unwrap();
        if issue.is_none() && result.items.is_empty() && fund_expected==Some(zero) {
            // collect() audited the identical empty group scope and its frozen
            // prefixes. This zero is a proven disjoint component, not a missing value.
            result.nav_change=Some(zero);result.fx_change=Some(zero);result.dividend=Some(zero);
            result.fee=Some(zero);result.tax=Some(zero);result.total=Some(zero);
        } else {result.issue=Some(issue.unwrap_or_else(||"term_only_fund_component_not_empty".into()));}
        result
    } else if capital_general {
        result.version=if f.general_factor_version.as_deref()==Some(super::general_factors::ENTITLEMENT_VERSION){"frozen-general-fund-component-factors-v4-independent-entitlements"}else if f.general_factor_version.as_deref()==Some(super::general_factors::FEE_VERSION){"frozen-general-fund-component-factors-v3-settlement-fees"}else{"frozen-general-fund-component-factors-v2"}.into();
        m::calculate_fund_components(result,fund_expected,issue)
    } else {m::calculate(result,fund_expected.or(f.report.result.money_pnl),issue)}
}
fn attach_independent(db:&EncryptedDatabase,f:&Frozen,facts:&[crate::identity_fund_orders::Fact],items:&mut[m::Item])->Result<(),String>{
    use nanfeng_core::{distribution_endpoint_factors as e,fund_distribution_entitlements as rights};
    use crate::identity_fund_orders::Fact;
    let q=&f.report.draft.query;let sources=independent_publications(db,&f.owner,&f.report)?;let fx=summary::fx_inputs(db,&f.owner,&f.report.sources.closing.cursor)?;
    let opening=f.report.sources.opening.cursor.funds.as_ref().and_then(|p|p.distribution_entitlements).ok_or("mixed_distribution_prefix_missing")?;
    let prefix=f.report.sources.closing.cursor.funds.as_ref().ok_or("mixed_distribution_prefix_missing")?;let closing=prefix.distribution_entitlements.ok_or("mixed_distribution_prefix_missing")?;
    let v7=sources.iter().any(|p|p.cost_events.is_some());
    for item in items.iter_mut().filter(|i|i.fund.is_some()){
        let identity=rights::Identity{owner:f.owner.clone(),account:item.account.clone(),catalog:item.catalog.clone().unwrap(),fund:item.fund.clone().unwrap()};
        let originals=sources.iter().filter(|p|p.identity==identity).map(|p|db.read(|cn|Ok(crate::fund_account_originals::load(cn,&f.owner,&p.original_id))).map_err(err)?.map(|original|e::OriginalProof{publication:p.clone(),document:original.document})).collect::<Result<Vec<_>,String>>()?;
        let mut consumptions=vec![];
        for fact in facts{
            let Fact::Confirmed{preview:p,recorded_ms,..}=fact else{continue};let c=&p.confirmation;
            if *recorded_ms>q.summary.known_ms||c.confirmation_date_ms>q.summary.at_ms{continue}
            let candidate=facts.iter().find_map(|fact|match fact{Fact::Candidate{preview,..}if preview.order.id==c.order_id=>Some(preview),_=>None}).ok_or("mixed_distribution_candidate_missing")?;let o=&candidate.order;
            if o.kind!=nanfeng_core::fund_orders::FundOrderKind::ReinvestDividend||o.account!=identity.account||o.catalog!=identity.catalog||o.fund!=identity.fund{continue}
            let reference=candidate.draft.distribution_ref.as_ref().ok_or("mixed_distribution_reference_missing")?;
            let chain=originals.iter().filter(|p|p.publication.rights.distribution_ref==*reference).map(|p|&p.publication).collect::<Vec<_>>();let source=rights::resolve(&chain)?;
            let actual=p.file.wire.as_ref().and_then(|w|w.distribution_rights.as_ref()).ok_or("mixed_distribution_confirmation_original_missing")?;
            if actual.amount!=source.rights.amount||actual.currency!=source.rights.currency||actual.distribution_ref!=source.rights.distribution_ref||actual.effective_ms!=source.rights.effective_ms||actual.fee!=source.rights.fee||actual.tax!=source.rights.tax||actual.fee_effective_ms!=source.rights.fee_effective_ms||actual.tax_effective_ms!=source.rights.tax_effective_ms||o.reverses.is_some(){return Err("mixed_distribution_confirmation_original_conflict".into())}
            let(order_seq,confirmation_seq)=db.read(|cn|Ok((cn.query_row("SELECT rowid FROM fund_orders WHERE id=?1",[&o.id],|r|r.get::<_,i64>(0))?,cn.query_row("SELECT rowid FROM fund_order_confirmations WHERE id=?1",[&c.id],|r|r.get::<_,i64>(0))?))).map_err(err)?;
            if order_seq>prefix.orders||confirmation_seq>prefix.confirmations{return Err("mixed_distribution_consumption_prefix_invalid".into())}
            consumptions.push(e::ConsumptionProof{consumption:rights::Consumption{identity:identity.clone(),distribution_ref:reference.clone(),currency:o.currency.clone(),net:c.confirmed_value.ok_or("mixed_distribution_net_missing")?,confirmation_ms:c.confirmation_date_ms,known_ms:*recorded_ms,order_id:o.id.clone()},shares:c.confirmed_shares.ok_or("mixed_distribution_shares_missing")?,nav:c.confirmed_nav.ok_or("mixed_distribution_nav_missing")?,confirmation_id:c.id.clone(),source:serde_json::to_string(&serde_json::json!({"candidate":candidate,"confirmed":fact})).map_err(err)?});
        }
        let mut groups=std::collections::BTreeMap::new();for p in &originals{groups.entry(p.publication.rights.distribution_ref.clone()).or_insert_with(Vec::new).push(&p.publication);}
        let mut events=vec![];
        for(reference,chain)in groups{let latest=rights::resolve(&chain)?;
            if v7{
                for event in e::planned_events_v7(&chain,q.from_ms,q.summary.at_ms)?{
                    let mut query=q.summary.clone();query.at_ms=event.at_ms;let conversion=summary::conversion(&fx,&f.owner,&item.native_currency,event.amount,&query);validate_conversion(&conversion,&f.owner,&item.native_currency,&q.summary.currency,event.amount,event.at_ms,q.summary.known_ms)?;
                    events.push(e::Event{distribution_ref:event.distribution_ref,original_id:event.original_id,kind:event.kind,amount:event.amount,at_ms:event.at_ms,conversion,event_id:Some(event.event_id),original_sha256:Some(event.original_sha256),reverses:event.reverses});
                }
                continue;
            }
            for(kind,amount,time)in[("gross",latest.rights.amount,Some(latest.rights.effective_ms)),("fee",latest.rights.fee,latest.rights.fee_effective_ms),("tax",latest.rights.tax,latest.rights.tax_effective_ms)]{
                if let Some(at)=time.filter(|at|*at>q.from_ms&&*at<=q.summary.at_ms){
                    let source=chain.iter().filter(|p|match kind{"gross"=>p.rights.amount==amount,"fee"=>p.rights.fee==amount&&p.rights.fee_effective_ms==Some(at),_=>p.rights.tax==amount&&p.rights.tax_effective_ms==Some(at)}).min_by_key(|p|p.seq).ok_or("mixed_distribution_cost_source_missing")?;
                    let mut query=q.summary.clone();query.at_ms=at;let conversion=summary::conversion(&fx,&f.owner,&item.native_currency,amount,&query);validate_conversion(&conversion,&f.owner,&item.native_currency,&q.summary.currency,amount,at,q.summary.known_ms)?;
                    events.push(e::Event{distribution_ref:reference.clone(),original_id:source.original_id.clone(),kind:kind.into(),amount,at_ms:at,conversion,event_id:None,original_sha256:None,reverses:None});
                }
            }
        }
        item.distribution=Some(e::Input{identity,opening_end:opening,closing_end:closing,originals,consumptions,events});
    }Ok(())
}
fn attach_reinvestment(db:&EncryptedDatabase,f:&Frozen,facts:&[crate::identity_fund_orders::Fact],items:&mut [m::Item])->Result<(),String> {
    use crate::identity_fund_orders::Fact;
    use nanfeng_core::fund_orders::FundOrderKind;
    let q=&f.report.draft.query;let zero="0".parse::<D>().unwrap();
    let fx=summary::fx_inputs(db,&f.owner,&f.report.sources.closing.cursor)?;
    let mut distributions=BTreeSet::new();
    for fact in facts {
        let Fact::Confirmed{preview:p,recorded_ms,..}=fact else{continue;};let c=&p.confirmation;
        if *recorded_ms>q.summary.known_ms || c.confirmation_date_ms<=q.from_ms || c.confirmation_date_ms>q.summary.at_ms{continue;}
        let candidate=facts.iter().find_map(|fact|match fact{Fact::Candidate{preview,..}if preview.order.id==c.order_id=>Some(preview),_=>None}).ok_or("mixed_reinvestment_source_invalid")?;
        let o=&candidate.order;if o.kind!=FundOrderKind::ReinvestDividend{continue;}
        let Some(index)=items.iter().position(|i|i.account==o.account && i.catalog.as_ref()==Some(&o.catalog) && i.fund.as_ref()==Some(&o.fund))else{continue;};
        let wire=p.file.wire.as_ref().ok_or("mixed_reinvestment_source_invalid")?;
        let rights=wire.distribution_rights.as_ref().ok_or("mixed_reinvestment_rights_missing")?;
        let units=c.confirmed_shares.ok_or("mixed_reinvestment_source_invalid")?;let nav=c.confirmed_nav.ok_or("mixed_reinvestment_source_invalid")?;
        let net=rights.amount.checked_sub_exact(rights.fee).and_then(|v|v.checked_sub_exact(rights.tax)).map_err(|_|"mixed_reinvestment_source_invalid")?;
        // Complete original/candidate/confirmed facts have been replayed by the source domain.
        // Keep the original bytes in this read-only DTO; no request or endpoint supplies rights.
        if o.owner!=f.owner || p.file.owner!=f.owner || p.file.order_id!=o.id || o.reverses.is_some()
            || o.currency!=items[index].native_currency || rights.currency!=o.currency
            || candidate.draft.distribution_ref.as_ref()!=Some(&rights.distribution_ref) || wire.distribution_ref.as_ref()!=Some(&rights.distribution_ref)
            || rights.effective_ms<=q.from_ms || rights.effective_ms>c.confirmation_date_ms
            || o.order_date_ms!=c.confirmation_date_ms || c.nav_date_ms!=Some(c.confirmation_date_ms)
            || (rights.fee!=zero && !rights.fee.is_positive()) || (rights.tax!=zero && !rights.tax.is_positive())
            || !rights.amount.is_positive() || !net.is_positive() || c.confirmed_value!=Some(net)
            || !units.is_positive() || !nav.is_positive() || units.checked_mul_lossless(nav).ok()!=Some(net)
            || p.file.received_ms>q.summary.known_ms || wire.disclosure_ms>q.summary.known_ms
            || !distributions.insert((o.account.clone(),o.catalog.clone(),o.fund.clone(),rights.distribution_ref.clone()))
            || !facts.iter().any(|fact|matches!(fact,Fact::File{file}if serde_json::to_vec(file).ok()==serde_json::to_vec(&p.file).ok())) {
            return Err("mixed_reinvestment_source_invalid".into());
        }
        let mut at=q.summary.clone();at.at_ms=rights.effective_ms;
        let conversion=summary::conversion(&fx,&f.owner,&rights.currency,rights.amount,&at);
        validate_conversion(&conversion,&f.owner,&rights.currency,&q.summary.currency,rights.amount,at.at_ms,q.summary.known_ms)?;
        let cost_conversion=|amount:D,effective:Option<i64>| -> Result<Option<nanfeng_core::fx_reporting::Conversion>,String> {
            if rights.effective_ms==c.confirmation_date_ms || amount==zero{return Ok(None);}
            let effective=effective.ok_or("mixed_reinvestment_cost_time_missing")?;
            if effective<rights.effective_ms || effective>c.confirmation_date_ms{return Err("mixed_reinvestment_cost_time_invalid".into());}
            let mut at=q.summary.clone();at.at_ms=effective;
            let value=summary::conversion(&fx,&f.owner,&rights.currency,amount,&at);
            validate_conversion(&value,&f.owner,&rights.currency,&q.summary.currency,amount,effective,q.summary.known_ms)?;
            Ok(Some(value))
        };
        let fee_conversion=cost_conversion(rights.fee,rights.fee_effective_ms)?;
        let tax_conversion=cost_conversion(rights.tax,rights.tax_effective_ms)?;
        let fund_component_id=items[index].id.clone();
        items[index].reinvestment_legs.push(m::ReinvestmentLeg{order_id:o.id.clone(),confirmation_id:c.id.clone(),distribution_ref:rights.distribution_ref.clone(),fund_component_id,at_ms:rights.effective_ms,reinvestment_at_ms:(rights.effective_ms!=c.confirmation_date_ms).then_some(c.confirmation_date_ms),fee_conversion,tax_conversion,share_delta:units,confirmation_nav:nav,native:rights.amount,fee:rights.fee,tax:rights.tax,confirmation_source:serde_json::to_string(&serde_json::json!({"candidate":candidate,"confirmed":fact})).map_err(err)?,conversion});
    }
    for item in items{item.reinvestment_legs.sort_by(|a,b|(a.at_ms,&a.confirmation_id).cmp(&(b.at_ms,&b.confirmation_id)));}
    Ok(())
}
fn attach_capital(db:&EncryptedDatabase,f:&Frozen,receipts:&[crate::fund_settlements::Receipt],items:&mut [m::Item],general:bool)->Result<(),String> {
    use nanfeng_core::fund_orders::FundOrderKind;
    let q=&f.report.draft.query;let s=&f.report.sources;let zero="0".parse::<D>().unwrap();
    // Reuse the established owner adapter's receipt/cash/prefix allocation audit.
    fund_contribution_legs(db,f)?;
    let fx=summary::fx_inputs(db,&f.owner,&s.closing.cursor)?;
    let mut consumed=BTreeSet::new();
    for receipt in receipts {
        let p=&receipt.preview;let o=&p.order;let c=&p.confirmation;let a=&p.amounts;
        if receipt.recorded_ms>q.summary.known_ms || a.settlement_ms<=q.from_ms || a.settlement_ms>q.summary.at_ms {continue;}
        let fund=items.iter().position(|i|i.account==o.account && i.catalog.as_ref()==Some(&o.catalog) && i.fund.as_ref()==Some(&o.fund));
        let cash=items.iter().position(|i|i.fund.is_none() && i.account==p.context.account);
        if fund.is_none() && cash.is_none(){continue;}
        let (fund,cash)=(fund.ok_or("mixed_capital_boundary_incomplete")?,cash.ok_or("mixed_capital_boundary_incomplete")?);
        let wire=p.file.wire.as_ref().ok_or("mixed_capital_source_invalid")?;
        let native=c.confirmed_value.ok_or("mixed_capital_source_invalid")?;
        let fee=a.fee_amount.ok_or("mixed_capital_source_invalid")?;
        let fee_version=general && matches!(f.general_factor_version.as_deref(),Some(super::general_factors::FEE_VERSION|super::general_factors::ENTITLEMENT_VERSION));
        let expected_actual=if o.kind==FundOrderKind::Subscribe{native.checked_add_exact(fee)}else{native.checked_sub_exact(fee)}.map_err(err)?;
        let expected_difference=expected_actual.checked_sub_exact(native).map_err(err)?;
        let units=c.confirmed_shares.ok_or("mixed_capital_source_invalid")?;let nav=c.confirmed_nav.ok_or("mixed_capital_source_invalid")?;
        let fact=receipt.cash_record.event.action.fact().ok_or("mixed_capital_source_invalid")?;
        let flow=s.flows.iter().find(|flow|flow.id==receipt.cash_record.event.id).ok_or("mixed_capital_flow_missing")?;
        if !matches!(o.kind,FundOrderKind::Subscribe|FundOrderKind::Redeem) || o.reverses.is_some()
            || p.owner!=f.owner || o.owner!=f.owner || p.file.owner!=f.owner || p.context.owner!=f.owner
            || o.currency!=items[fund].native_currency || o.currency!=items[cash].native_currency
            || wire.split.is_some() || wire.merge.is_some() || (!fee_version && fee!=zero) || (fee!=zero && !fee.is_positive())
            || a.unexplained_difference!=Some(zero) || a.actual_amount!=expected_actual || a.confirmed_amount!=native
            || a.difference_from_confirmation!=expected_difference || units.checked_mul_lossless(nav).ok()!=Some(native)
            || !units.is_positive() || !nav.is_positive() || c.nav_date_ms!=Some(c.confirmation_date_ms)
            || a.settlement_ms!=c.confirmation_date_ms || a.confirmation_ms!=c.confirmation_date_ms
            || fact.effective_ms!=a.settlement_ms || flow.fixed_external!=Some(false)
            || flow.proof.as_deref()!=Some(format!("fund-settlement:{}",p.id).as_str())
            || !consumed.insert(flow.id.clone()) {
            return Err("mixed_capital_source_invalid".into());
        }
        let signed=if o.kind==FundOrderKind::Subscribe{expected_actual}else{zero.checked_sub_exact(expected_actual).map_err(err)?};
        let share_delta=if o.kind==FundOrderKind::Subscribe{units}else{zero.checked_sub_exact(units).map_err(err)?};
        if signed.checked_add_exact(fact.amount).map_err(err)?!=zero {return Err("mixed_capital_source_invalid".into());}
        let mut at=q.summary.clone();at.at_ms=a.settlement_ms;
        for (index,amount) in [(fund,signed),(cash,fact.amount)] {
            let conversion=summary::conversion(&fx,&f.owner,&o.currency,amount,&at);
            validate_conversion(&conversion,&f.owner,&o.currency,&q.summary.currency,amount,at.at_ms,q.summary.known_ms)?;
            if index==cash && conversion.amount!=flow.converted{return Err("mixed_capital_source_invalid".into());}
            let leg=m::CapitalLeg{receipt_id:p.id.clone(),order_id:o.id.clone(),confirmation_id:c.id.clone(),cash_flow_id:flow.id.clone(),
                fund_component_id:items[fund].id.clone(),cash_component_id:items[cash].id.clone(),at_ms:a.settlement_ms,share_delta,confirmation_nav:nav,
                native:amount,receipt_source:serde_json::to_string(receipt).map_err(err)?,conversion,settlement_fee:if fee_version && fee.is_positive(){Some(fee)}else{None}};
            items[index].capital_legs.push(leg);
        }
    }
    let required=if general{s.flows.iter().filter(|flow|flow.proof.as_ref().is_some_and(|p|p.starts_with("fund-"))).count()}else{s.flows.len()};
    if consumed.len()!=required{return Err("mixed_period_economic_flow_present".into());}
    for item in items {item.capital_legs.sort_by(|a,b|(a.at_ms,&a.receipt_id).cmp(&(b.at_ms,&b.receipt_id)));}
    Ok(())
}
fn validate_conversion(c:&nanfeng_core::fx_reporting::Conversion,owner:&str,native_currency:&str,currency:&str,native:D,at:i64,known:i64)->Result<(),String>{
    if c.request.owner!=owner || c.request.base!=native_currency || c.request.quote!=currency
        || c.request.amount!=native || c.native_amount!=native || c.request.at_ms!=at || c.request.known_ms!=known
        || c.issue.is_some() || (native_currency!=currency && c.rate.is_none()) || c.amount.is_none()
        || (native_currency!=currency && (c.observation_ids.len()!=1 || c.context_ids.len()!=1 || c.currency_path.len()>2)) {
        return Err("mixed_direct_fx_invalid".into());
    }
    Ok(())
}
