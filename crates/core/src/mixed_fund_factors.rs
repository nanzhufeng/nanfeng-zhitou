//! Exact endpoint factor split. Coverage is a human declaration, not external verification.
use crate::{decimal::DecimalValue as D, fx_reporting::Conversion};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Coverage {
    pub owner: String, pub scope_id: String, pub source_fingerprint: String,
    pub from_ms: i64, pub to_ms: i64, pub known_ms: i64, pub declared_ms: i64,
    pub complete_period_declared: bool, pub source_refs: Vec<String>, pub evidence: String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Endpoint {
    pub native: D, pub units: Option<D>, pub nav: Option<D>,
    pub nav_observation: Option<String>, pub source_refs: Vec<String>, pub conversion: Conversion,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CapitalLeg {
    pub receipt_id: String, pub order_id: String, pub confirmation_id: String,
    pub cash_flow_id: String, pub fund_component_id: String, pub cash_component_id: String,
    pub at_ms: i64, pub share_delta: D, pub confirmation_nav: D, pub native: D,
    pub receipt_source: String, pub conversion: Conversion,
    #[serde(default,skip_serializing_if="Option::is_none")]
    pub settlement_fee: Option<D>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    pub id: String, pub account: String, pub catalog: Option<String>, pub fund: Option<String>,
    pub native_currency: String, pub opening: Endpoint, pub closing: Endpoint,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub capital_legs: Vec<CapitalLeg>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reinvestment_legs: Vec<ReinvestmentLeg>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    pub distribution:Option<crate::distribution_endpoint_factors::Input>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dividend: Option<D>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fee: Option<D>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tax: Option<D>,
    pub nav_change: Option<D>, pub fx_change: Option<D>, pub total: Option<D>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReinvestmentLeg {
    pub order_id: String, pub confirmation_id: String, pub distribution_ref: String,
    pub fund_component_id: String, pub at_ms: i64, pub share_delta: D,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reinvestment_at_ms: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fee_conversion: Option<Conversion>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tax_conversion: Option<Conversion>,
    pub confirmation_nav: D, pub native: D, pub fee: D, pub tax: D,
    pub confirmation_source: String, pub conversion: Conversion,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Report {
    pub version: String, pub frozen_id: String, pub from_ms: i64, pub to_ms: i64,
    pub known_ms: i64, pub currency: String, pub source_fingerprint: String,
    pub opening_source_fingerprint: String, pub closing_source_fingerprint: String,
    pub opening_prefix: String, pub closing_prefix: String,
    pub coverage_status: String, pub coverage: Option<Coverage>, pub items: Vec<Item>,
    pub nav_change: Option<D>, pub fx_change: Option<D>, pub total: Option<D>, pub issue: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dividend: Option<D>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fee: Option<D>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tax: Option<D>,
}
pub fn calculate(r: Report, expected: Option<D>, source_issue: Option<String>) -> Report {
    calculate_parts(r,expected,source_issue,false)
}
/// Cash items retain authentic endpoint and settlement boundary proofs. Their
/// income belongs to the account adapter, so no cash subtotal is made here.
pub fn calculate_fund_components(r:Report,expected:Option<D>,source_issue:Option<String>)->Report {
    calculate_parts(r,expected,source_issue,true)
}
fn calculate_parts(mut r: Report, expected: Option<D>, source_issue: Option<String>,fund_only:bool) -> Report {
    let zero="0".parse::<D>().unwrap();
    r.nav_change=None; r.fx_change=None; r.total=None; r.issue=None;r.dividend=None;r.fee=None;r.tax=None;
    for item in &mut r.items {item.nav_change=None;item.fx_change=None;item.total=None;item.dividend=None;item.fee=None;item.tax=None;}
    let compute=|| -> Result<(Vec<Item>,D,D,D,D,D,D),String> {
        if let Some(e)=source_issue {return Err(e);}
        if r.coverage.as_ref().is_none_or(|c|!c.complete_period_declared) {return Err("mixed_period_coverage_missing".into());}
        let coverage=r.coverage.as_ref().unwrap();
        if !crate::identity::valid_id(&coverage.owner) || coverage.scope_id.is_empty()
            || coverage.source_fingerprint!=r.source_fingerprint || r.source_fingerprint.is_empty()
            || coverage.from_ms!=r.from_ms || coverage.to_ms!=r.to_ms || coverage.known_ms!=r.known_ms
            || r.from_ms<0 || r.from_ms>=r.to_ms || r.to_ms>r.known_ms
            || coverage.declared_ms<r.known_ms || coverage.declared_ms>crate::trade_executions::MAX_TIME_MS
            || coverage.evidence.trim().is_empty() || coverage.evidence.len()>2048
            || coverage.source_refs.is_empty() || coverage.source_refs.iter().any(|s|s.is_empty())
            || coverage.source_refs.iter().collect::<BTreeSet<_>>().len()!=coverage.source_refs.len()
            || !coverage.source_refs.contains(&r.opening_source_fingerprint)
            || !coverage.source_refs.contains(&r.closing_source_fingerprint)
            || r.opening_prefix.is_empty() || r.closing_prefix.is_empty()
            || r.coverage_status!="human_declared_complete_period" {
            return Err("mixed_period_coverage_invalid".into());
        }
        let has_capital=r.items.iter().any(|i|!i.capital_legs.is_empty());
        let independent_component=fund_only && r.version=="frozen-general-fund-component-factors-v4-independent-entitlements";
        let capital_fee=fund_only && (independent_component || r.version=="frozen-general-fund-component-factors-v3-settlement-fees");
        let independent=r.items.iter().any(|i|i.distribution.is_some());
        let event_history=r.items.iter().filter_map(|i|i.distribution.as_ref()).flat_map(|i|&i.originals).any(|p|p.publication.cost_events.is_some());
        let has_reinvestment=independent || r.items.iter().any(|i|!i.reinvestment_legs.is_empty());
        let has_cost=capital_fee || independent || r.items.iter().flat_map(|i|&i.reinvestment_legs).any(|l|l.fee!=zero || l.tax!=zero);
        let has_cross_date=r.items.iter().flat_map(|i|&i.reinvestment_legs).any(|l|l.reinvestment_at_ms.is_some());
        if (independent_component && !independent) || r.version!=if independent_component{"frozen-general-fund-component-factors-v4-independent-entitlements"}else if capital_fee{"frozen-general-fund-component-factors-v3-settlement-fees"}else if fund_only{"frozen-general-fund-component-factors-v2"}else if event_history{"frozen-fund-cash-factors-v7"}else if independent{"frozen-fund-cash-factors-v6"}else if has_cross_date{"frozen-fund-cash-factors-v5"}else if has_cost{"frozen-fund-cash-factors-v4"}else if has_reinvestment{"frozen-fund-cash-factors-v3"}else if has_capital{"frozen-fund-cash-factors-v2"}else{"frozen-fund-cash-factors-v1"} {
            return Err("mixed_factor_version_invalid".into());
        }
        let mut paired=std::collections::BTreeMap::<String,Vec<(&Item,&CapitalLeg)>>::new();
        for i in &r.items {for leg in &i.capital_legs {paired.entry(leg.receipt_id.clone()).or_default().push((i,leg));}}
        for pair in paired.values() {
            if pair.len()!=2 {return Err("mixed_capital_boundary_incomplete".into());}
            let (fund,a)=pair.iter().copied().find(|(i,_)|i.fund.is_some()).ok_or("mixed_capital_boundary_incomplete")?;
            let (cash,b)=pair.iter().copied().find(|(i,_)|i.fund.is_none()).ok_or("mixed_capital_boundary_incomplete")?;
            if a.fund_component_id!=fund.id || a.cash_component_id!=cash.id || a.order_id!=b.order_id
                || a.confirmation_id!=b.confirmation_id || a.cash_flow_id!=b.cash_flow_id
                || a.fund_component_id!=b.fund_component_id || a.cash_component_id!=b.cash_component_id
                || a.at_ms!=b.at_ms || a.share_delta!=b.share_delta || a.confirmation_nav!=b.confirmation_nav
                || a.receipt_source!=b.receipt_source || a.settlement_fee!=b.settlement_fee || fund.native_currency!=cash.native_currency
                || a.native.checked_add_exact(b.native).ok()!=Some(zero)
                || a.conversion.amount.and_then(|v|v.checked_add_exact(b.conversion.amount?).ok())!=Some(zero) {
                return Err("mixed_capital_boundary_incomplete".into());
            }
        }
        let mut ids=BTreeSet::new(); let mut distributions=BTreeSet::new();let mut confirmations=BTreeSet::new();let mut items=r.items.clone();
        for i in &mut items {
            if !ids.insert(&i.id) || i.id.is_empty() || i.opening.source_refs.is_empty() || i.closing.source_refs.is_empty()
                || i.opening.conversion.request.base!=i.native_currency || i.closing.conversion.request.base!=i.native_currency
                || i.opening.conversion.request.quote!=r.currency || i.closing.conversion.request.quote!=r.currency {
                return Err("mixed_component_identity_invalid".into());
            }
            let a=&i.opening; let b=&i.closing;
            let rate=|e:&Endpoint|if i.native_currency==r.currency {Some("1".parse::<D>().unwrap())}else{e.conversion.rate};
            for (e,at) in [(a,r.from_ms),(b,r.to_ms)] {
                let c=&e.conversion;
                if c.request.owner!=coverage.owner || c.request.at_ms!=at || c.request.known_ms!=r.known_ms
                    || c.native_amount!=e.native || c.request.amount!=e.native || c.issue.is_some()
                    || rate(e).is_none_or(|rate|!rate.is_positive())
                    || rate(e).and_then(|rate|e.native.checked_mul_lossless(rate).ok())!=c.amount
                    || (i.native_currency!=r.currency && (c.status!=crate::fx_reporting::ConversionStatus::Direct
                        || c.observation_ids.len()!=1 || c.context_ids.len()!=1 || c.observation_ids[0].is_empty()
                        || c.context_ids[0].is_empty() || c.currency_path.len()>2 || !c.legs.is_empty()))
                    || (i.native_currency==r.currency && (c.status!=crate::fx_reporting::ConversionStatus::NativeCurrency
                        || c.rate.is_some_and(|v|v!="1".parse::<D>().unwrap()) || !c.observation_ids.is_empty() || !c.context_ids.is_empty()
                        || !c.currency_path.is_empty() || !c.legs.is_empty())) {
                    return Err("mixed_direct_fx_invalid".into());
                }
            }
            let ra=rate(a).ok_or("mixed_fx_missing")?; let rb=rate(b).ok_or("mixed_fx_missing")?;
            let mut native_principal=zero; let mut converted_principal=zero; let mut flow_fx=zero;let mut shares=zero;let mut capital_fee_total=zero;
            let mut receipts=BTreeSet::new();
            for leg in &i.capital_legs {
                let c=&leg.conversion;let lr=if i.native_currency==r.currency{Some("1".parse::<D>().unwrap())}else{c.rate};
                let principal=leg.share_delta.checked_mul_lossless(leg.confirmation_nav).map_err(|_|"mixed_decimal_limit")?;
                let cost=leg.settlement_fee.unwrap_or(zero);
                if (!capital_fee && leg.settlement_fee.is_some()) || (leg.settlement_fee.is_some() && !cost.is_positive()) {return Err("mixed_capital_source_invalid".into());}
                let boundary=principal.checked_add_exact(cost).map_err(|_|"mixed_decimal_limit")?;
                let expected=if i.fund.is_some(){boundary}else{zero.checked_sub_exact(boundary).map_err(|_|"mixed_decimal_limit")?};
                if !receipts.insert(&leg.receipt_id) || leg.receipt_id.is_empty() || leg.order_id.is_empty()
                    || leg.confirmation_id.is_empty() || leg.cash_flow_id.is_empty() || leg.receipt_source.is_empty()
                    || leg.at_ms<=r.from_ms || leg.at_ms>r.to_ms || leg.share_delta==zero || !leg.confirmation_nav.is_positive()
                    || leg.native!=expected || c.request.owner!=coverage.owner || c.request.at_ms!=leg.at_ms
                    || c.request.known_ms!=r.known_ms || c.request.base!=i.native_currency || c.request.quote!=r.currency
                    || c.request.amount!=leg.native || c.native_amount!=leg.native || c.issue.is_some()
                    || lr.is_none_or(|v|!v.is_positive()) || lr.and_then(|v|leg.native.checked_mul_lossless(v).ok())!=c.amount
                    || (i.native_currency!=r.currency && (c.status!=crate::fx_reporting::ConversionStatus::Direct || c.observation_ids.len()!=1 || c.context_ids.len()!=1 || c.observation_ids[0].is_empty() || c.context_ids[0].is_empty() || c.currency_path.len()>2 || !c.legs.is_empty()))
                    || (i.native_currency==r.currency && (c.status!=crate::fx_reporting::ConversionStatus::NativeCurrency || c.rate.is_some_and(|v|v!="1".parse::<D>().unwrap()) || !c.observation_ids.is_empty() || !c.context_ids.is_empty() || !c.currency_path.is_empty() || !c.legs.is_empty())) {
                    return Err("mixed_capital_source_invalid".into());
                }
                let economic=if i.fund.is_some(){principal}else{leg.native};
                native_principal=native_principal.checked_add_exact(economic).map_err(|_|"mixed_decimal_limit")?;
                converted_principal=converted_principal.checked_add_exact(c.amount.unwrap()).map_err(|_|"mixed_decimal_limit")?;
                flow_fx=flow_fx.checked_add_exact(economic.checked_mul_lossless(rb.checked_sub_exact(lr.unwrap()).map_err(|_|"mixed_decimal_limit")?).map_err(|_|"mixed_decimal_limit")?).map_err(|_|"mixed_decimal_limit")?;
                if i.fund.is_some(){capital_fee_total=capital_fee_total.checked_sub_exact(cost.checked_mul_lossless(lr.unwrap()).map_err(|_|"mixed_decimal_limit")?).map_err(|_|"mixed_decimal_limit")?;}
                shares=shares.checked_add_exact(leg.share_delta).map_err(|_|"mixed_decimal_limit")?;
            }
            let mut rights=zero;let mut dividend=zero;let mut fee=capital_fee_total;let mut tax=zero;
            if fund_only && i.fund.is_none() {
                if !i.reinvestment_legs.is_empty() || i.distribution.is_some() || a.units.is_some() || b.units.is_some()
                    || i.id!=format!("account:{}",i.account) {return Err("mixed_cash_boundary_invalid".into());}
                // Both capital legs have already passed the same source/FX
                // checks. Other cash changes are audited by the account owner.
                continue;
            }
            let mut pa=zero;let mut pb=zero;
            if let Some(input)=&i.distribution{
                if !i.reinvestment_legs.is_empty() || input.identity.owner!=coverage.owner || input.identity.account!=i.account || Some(&input.identity.catalog)!=i.catalog.as_ref() || Some(&input.identity.fund)!=i.fund.as_ref(){return Err("mixed_distribution_identity_invalid".into())}
                let prefix_end=|text:&str|serde_json::from_str::<serde_json::Value>(text).ok()?.get("funds")?.get("distribution_entitlements")?.as_i64();
                if prefix_end(&r.opening_prefix)!=Some(input.opening_end)||prefix_end(&r.closing_prefix)!=Some(input.closing_end){return Err("mixed_distribution_prefix_invalid".into())}
                let split=if event_history{crate::distribution_endpoint_factors::calculate_v7(input,&i.native_currency,&r.currency,r.from_ms,r.to_ms,r.known_ms,rb)}else{crate::distribution_endpoint_factors::calculate(input,&i.native_currency,&r.currency,r.from_ms,r.to_ms,r.known_ms,rb)}?;
                pa=split.opening_pending;pb=split.closing_pending;rights=split.consumed;dividend=split.dividend;fee=if independent_component{fee.checked_add_exact(split.fee).map_err(|_|"mixed_decimal_limit")?}else{split.fee};tax=split.tax;
                shares=shares.checked_add_exact(split.shares).map_err(|_|"mixed_decimal_limit")?;flow_fx=flow_fx.checked_add_exact(split.carry).map_err(|_|"mixed_decimal_limit")?;
            }else if independent && i.fund.is_some(){return Err("mixed_distribution_identity_invalid".into())}
            for leg in &i.reinvestment_legs {
                let c=&leg.conversion;let lr=if i.native_currency==r.currency{Some("1".parse::<D>().unwrap())}else{c.rate};
                let net=leg.native.checked_sub_exact(leg.fee).and_then(|v|v.checked_sub_exact(leg.tax)).map_err(|_|"mixed_decimal_limit")?;
                let cost_rate=|amount:D,conversion:&Option<Conversion>| -> Result<D,String> {
                    if leg.reinvestment_at_ms.is_none() {
                        if conversion.is_some(){return Err("mixed_reinvestment_cost_time_invalid".into());}
                        return lr.ok_or("mixed_fx_missing".into());
                    }
                    if amount==zero {
                        if conversion.is_some(){return Err("mixed_reinvestment_cost_time_invalid".into());}
                        return lr.ok_or("mixed_fx_missing".into());
                    }
                    let v=conversion.as_ref().ok_or("mixed_reinvestment_cost_time_missing")?;
                    let rate=if i.native_currency==r.currency{Some("1".parse::<D>().unwrap())}else{v.rate};
                    if v.request.at_ms<leg.at_ms || v.request.at_ms>leg.reinvestment_at_ms.unwrap()
                        || v.request.owner!=coverage.owner || v.request.known_ms!=r.known_ms
                        || v.request.base!=i.native_currency || v.request.quote!=r.currency
                        || v.request.amount!=amount || v.native_amount!=amount || v.issue.is_some()
                        || rate.is_none_or(|rate|!rate.is_positive())
                        || rate.and_then(|rate|amount.checked_mul_lossless(rate).ok())!=v.amount
                        || (i.native_currency!=r.currency && (v.status!=crate::fx_reporting::ConversionStatus::Direct || v.observation_ids.len()!=1 || v.context_ids.len()!=1 || v.observation_ids[0].is_empty() || v.context_ids[0].is_empty() || v.currency_path.len()>2 || !v.legs.is_empty()))
                        || (i.native_currency==r.currency && (v.status!=crate::fx_reporting::ConversionStatus::NativeCurrency || v.rate.is_some_and(|v|v!="1".parse::<D>().unwrap()) || !v.observation_ids.is_empty() || !v.context_ids.is_empty() || !v.currency_path.is_empty() || !v.legs.is_empty())) {
                        return Err("mixed_reinvestment_cost_time_invalid".into());
                    }
                    rate.ok_or("mixed_fx_missing".into())
                };
                let fee_rate=cost_rate(leg.fee,&leg.fee_conversion)?;
                let tax_rate=cost_rate(leg.tax,&leg.tax_conversion)?;
                if i.fund.is_none() || leg.fund_component_id!=i.id || leg.order_id.is_empty() || leg.confirmation_id.is_empty()
                    || leg.distribution_ref.is_empty() || leg.confirmation_source.is_empty()
                    || !distributions.insert((i.account.clone(),i.catalog.clone(),i.fund.clone(),leg.distribution_ref.clone()))
                    || !confirmations.insert(leg.confirmation_id.clone()) || leg.at_ms<=r.from_ms || leg.at_ms>r.to_ms
                    || leg.reinvestment_at_ms.is_some_and(|at|at<=leg.at_ms || at>r.to_ms)
                    || !leg.native.is_positive() || !leg.share_delta.is_positive() || !leg.confirmation_nav.is_positive()
                    || (leg.fee!=zero && !leg.fee.is_positive()) || (leg.tax!=zero && !leg.tax.is_positive()) || !net.is_positive()
                    || leg.share_delta.checked_mul_lossless(leg.confirmation_nav).ok()!=Some(net)
                    || c.request.owner!=coverage.owner || c.request.at_ms!=leg.at_ms || c.request.known_ms!=r.known_ms
                    || c.request.base!=i.native_currency || c.request.quote!=r.currency || c.request.amount!=leg.native
                    || c.native_amount!=leg.native || c.issue.is_some() || lr.is_none_or(|v|!v.is_positive())
                    || lr.and_then(|v|leg.native.checked_mul_lossless(v).ok())!=c.amount
                    || (i.native_currency!=r.currency && (c.status!=crate::fx_reporting::ConversionStatus::Direct || c.observation_ids.len()!=1 || c.context_ids.len()!=1 || c.observation_ids[0].is_empty() || c.context_ids[0].is_empty() || c.currency_path.len()>2 || !c.legs.is_empty()))
                    || (i.native_currency==r.currency && (c.status!=crate::fx_reporting::ConversionStatus::NativeCurrency || c.rate.is_some_and(|v|v!="1".parse::<D>().unwrap()) || !c.observation_ids.is_empty() || !c.context_ids.is_empty() || !c.currency_path.is_empty() || !c.legs.is_empty())) {
                    return Err("mixed_reinvestment_source_invalid".into());
                }
                rights=rights.checked_add_exact(net).map_err(|_|"mixed_decimal_limit")?;
                dividend=dividend.checked_add_exact(c.amount.unwrap()).map_err(|_|"mixed_decimal_limit")?;
                fee=fee.checked_sub_exact(leg.fee.checked_mul_lossless(fee_rate).map_err(|_|"mixed_decimal_limit")?).map_err(|_|"mixed_decimal_limit")?;
                tax=tax.checked_sub_exact(leg.tax.checked_mul_lossless(tax_rate).map_err(|_|"mixed_decimal_limit")?).map_err(|_|"mixed_decimal_limit")?;
                flow_fx=flow_fx.checked_add_exact(net.checked_mul_lossless(rb.checked_sub_exact(lr.unwrap()).map_err(|_|"mixed_decimal_limit")?).map_err(|_|"mixed_decimal_limit")?).map_err(|_|"mixed_decimal_limit")?;
                for (amount,rate) in [(leg.fee,fee_rate),(leg.tax,tax_rate)] {
                    flow_fx=flow_fx.checked_add_exact(amount.checked_mul_lossless(rate.checked_sub_exact(lr.unwrap()).map_err(|_|"mixed_decimal_limit")?).map_err(|_|"mixed_decimal_limit")?).map_err(|_|"mixed_decimal_limit")?;
                }
                shares=shares.checked_add_exact(leg.share_delta).map_err(|_|"mixed_decimal_limit")?;
            }
            let arithmetic=|| -> Result<(D,D,D),crate::decimal::DecimalOverflow> {
                let nav=b.native.checked_sub_exact(pb)?.checked_sub_exact(a.native.checked_sub_exact(pa)?)?.checked_sub_exact(native_principal)?.checked_sub_exact(rights)?.checked_mul_lossless(rb)?;
                let fx=a.native.checked_mul_lossless(rb.checked_sub_exact(ra)?)?.checked_add_exact(flow_fx)?;
                let total=nav.checked_add_exact(fx)?.checked_add_exact(dividend)?.checked_add_exact(fee)?.checked_add_exact(tax)?;
                if b.conversion.amount.and_then(|v|v.checked_sub_exact(a.conversion.amount?).ok()?.checked_sub_exact(converted_principal).ok())!=Some(total) {
                    return Err(crate::decimal::DecimalOverflow);
                }
                Ok((nav,fx,total))
            };
            if i.fund.is_some() {
                if a.units.and_then(|v|v.checked_add_exact(shares).ok())!=b.units || a.units.is_none() || a.nav_observation.is_none() || b.nav_observation.is_none()
                    || a.units.and_then(|u|u.checked_mul_lossless(a.nav?).ok())!=a.native.checked_sub_exact(pa).ok()
                    || b.units.and_then(|u|u.checked_mul_lossless(b.nav?).ok())!=b.native.checked_sub_exact(pb).ok() {
                    return Err("mixed_fund_endpoint_invalid".into());
                }
            } else if a.native.checked_add_exact(native_principal).ok()!=Some(b.native) || a.units.is_some() || b.units.is_some() {
                return Err("mixed_cash_changed_without_flow".into());
            }
            let (nav,fx,total)=arithmetic().map_err(|_|"mixed_decimal_or_endpoint_mismatch")?;
            i.nav_change=Some(nav); i.fx_change=Some(fx); i.total=Some(total);if has_reinvestment{i.dividend=Some(dividend);}
            if has_cost{i.fee=Some(fee);i.tax=Some(tax);}
        }
        if items.is_empty(){return Err("mixed_scope_empty".into());}
        let sum=|values:Vec<D>|D::checked_sum_exact(&values).map_err(|_|"mixed_decimal_limit".to_string());
        let nav=sum(items.iter().map(|i|i.nav_change.unwrap_or(zero)).collect())?;
        let fx=sum(items.iter().map(|i|i.fx_change.unwrap_or(zero)).collect())?;
        let dividend=sum(items.iter().map(|i|i.dividend.unwrap_or(zero)).collect())?;
        let fee=sum(items.iter().map(|i|i.fee.unwrap_or(zero)).collect())?;
        let tax=sum(items.iter().map(|i|i.tax.unwrap_or(zero)).collect())?;
        let total=nav.checked_add_exact(fx).and_then(|v|v.checked_add_exact(dividend)).and_then(|v|v.checked_add_exact(fee)).and_then(|v|v.checked_add_exact(tax)).map_err(|_|"mixed_decimal_limit")?;
        if Some(total)!=expected {return Err("mixed_frozen_total_mismatch".into());}
        Ok((items,nav,fx,total,dividend,fee,tax))
    };
    match compute(){Ok((items,nav,fx,total,dividend,fee,tax))=>{r.items=items;r.nav_change=Some(nav);r.fx_change=Some(fx);r.total=Some(total);if matches!(r.version.as_str(),"frozen-general-fund-component-factors-v4-independent-entitlements"|"frozen-fund-cash-factors-v3"|"frozen-fund-cash-factors-v4"|"frozen-fund-cash-factors-v5"|"frozen-fund-cash-factors-v6"|"frozen-fund-cash-factors-v7"){r.dividend=Some(dividend);}if matches!(r.version.as_str(),"frozen-general-fund-component-factors-v4-independent-entitlements"|"frozen-general-fund-component-factors-v3-settlement-fees"|"frozen-fund-cash-factors-v4"|"frozen-fund-cash-factors-v6"|"frozen-fund-cash-factors-v7") || (r.version=="frozen-fund-cash-factors-v5" && r.items.iter().flat_map(|i|&i.reinvestment_legs).any(|l|l.fee!=zero || l.tax!=zero)){r.fee=Some(fee);r.tax=Some(tax);}},Err(e)=>r.issue=Some(e)}
    r
}
