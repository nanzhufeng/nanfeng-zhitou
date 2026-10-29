//! Additive endpoint accounting attribution for a proven securities/cash scope.
//! Price includes execution/valuation gains; it is not benchmark or causal attribution.
use crate::{decimal::DecimalValue as D, security_pnl, account_fx_split};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CashKind { Dividend, Interest, Fee, Tax, PaymentInLieu }
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecurityIncomeSource {pub catalog:String,pub instrument:String,pub listing:String,pub listing_revision:u32,
    pub symbol:String,pub raw_id:String,pub raw_sha256:String,pub stable_id:String}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PaymentInLieuItem {pub cash_event_id:String,pub account:String,pub security:SecurityIncomeSource,
    pub native_currency:String,pub native_amount:D,pub amount:D}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cash { pub id: String, pub account: String, pub currency: String, pub at_ms: i64,
    pub amount: D, pub kind: CashKind, pub source: String,
    #[serde(default,skip_serializing_if="Option::is_none")] pub security:Option<SecurityIncomeSource> }
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cost { pub id: String, pub account: String, pub catalog: String, pub instrument: String,
    pub currency: String, pub at_ms: i64, pub fee: D, pub tax: D, pub source: String }
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Report { pub version: String, pub frozen_id: String, pub from_ms: i64, pub to_ms: i64,
    pub currency: String, pub cash: Vec<Cash>, pub trades: Vec<crate::trade_executions::TradeExecution>, pub costs: Vec<Cost>, pub price: Option<D>,
    pub dividend: Option<D>, pub interest: Option<D>, pub fee: Option<D>, pub tax: Option<D>,
    pub fx: Option<D>, pub total: Option<D>, pub issue: Option<String>,
    #[serde(default,skip_serializing_if="Option::is_none")] pub payment_in_lieu:Option<D>,
    #[serde(default,skip_serializing_if="Vec::is_empty")] pub payment_in_lieu_items:Vec<PaymentInLieuItem>,
    #[serde(default,skip_serializing_if="Vec::is_empty")] pub paid_dividend_corrections:Vec<crate::contribution_attribution::FrozenPaidDividendCorrection> }

pub fn calculate(native: &security_pnl::Report, currency: &str, fx: &account_fx_split::Report,
    cash: Vec<Cash>, trades: Vec<crate::trade_executions::TradeExecution>, known_ms: i64, expected: D, source_issue: Option<&str>) -> Report {
    calculate_verified(native,currency,fx,cash,trades,known_ms,expected,source_issue,&[])
}
pub fn calculate_with_paid_dividend_corrections(native:&security_pnl::Report,currency:&str,fx:&account_fx_split::Report,
    cash:Vec<Cash>,trades:Vec<crate::trade_executions::TradeExecution>,known_ms:i64,expected:D,source_issue:Option<&str>,proofs:&[crate::contribution_attribution::PaidDividendCorrectionProof])->Report{
    calculate_verified(native,currency,fx,cash,trades,known_ms,expected,source_issue,proofs)
}
fn calculate_verified(native:&security_pnl::Report,currency:&str,fx:&account_fx_split::Report,
    cash:Vec<Cash>,trades:Vec<crate::trade_executions::TradeExecution>,known_ms:i64,expected:D,source_issue:Option<&str>,proofs:&[crate::contribution_attribution::PaidDividendCorrectionProof])->Report{
    let mut out=Report {version:"frozen-security-cash-additive-v1".into(), frozen_id:native.frozen_id.clone(),
        from_ms:native.from_ms,to_ms:native.to_ms,currency:currency.into(),cash,trades,costs:vec![],
        price:None,dividend:None,interest:None,fee:None,tax:None,fx:None,total:None,issue:None,payment_in_lieu:None,payment_in_lieu_items:vec![],paid_dividend_corrections:vec![]};
    if out.cash.iter().any(|c|matches!(c.kind,CashKind::PaymentInLieu)){out.version="frozen-security-cash-additive-v2-pil".into();}
    if !proofs.is_empty(){out.version="frozen-security-cash-additive-v3-paid-dividend-correction".into();}
    let compute=|| -> Result<([D;8],Vec<Cost>,Vec<PaymentInLieuItem>), &str> {
        if let Some(issue)=source_issue { return Err(issue); }
        let mut corrections=BTreeSet::new();
        let mut paid_context=std::collections::BTreeMap::new();
        for proof in proofs {
            let context=(&proof.account,&proof.currency,proof.original_net);
            if paid_context.insert(&proof.original_paid_receipt,context).is_some_and(|previous|previous!=context){return Err("attribution_paid_dividend_proof_invalid")}
            let item=out.cash.iter().find(|c|c.id==proof.cash_event_id).ok_or("attribution_paid_dividend_proof_invalid")?;
            if !matches!(item.kind,CashKind::Dividend)||!item.source.starts_with(&format!("{}:",proof.source_ref))||!corrections.insert(item.id.as_str()){return Err("attribution_paid_dividend_proof_invalid")}
        }
        for native_currency in proofs.iter().map(|p|p.currency.as_str()).collect::<BTreeSet<_>>() {
            let group=proofs.iter().filter(|p|p.currency==native_currency).cloned().collect::<Vec<_>>();
            let items=out.cash.iter().filter(|c|group.iter().any(|p|p.cash_event_id==c.id)).map(|c|crate::contribution_attribution::DeclaredDividendItem{cash_event_id:c.id.clone(),account:c.account.clone(),at_ms:c.at_ms,source_ref:group.iter().find(|p|p.cash_event_id==c.id).unwrap().source_ref.clone(),native_currency:c.currency.clone(),native_amount:c.amount,report_currency:c.currency.clone(),amount:c.amount,fx_observation_ids:vec![],fx_context_ids:vec![]}).collect();
            if crate::contribution_attribution::declared_dividend_cash_with_paid_corrections(&native.frozen_id,native.from_ms,native.to_ms,native_currency,items,None,&group).issue.is_some(){return Err("attribution_paid_dividend_proof_invalid")}
        }
        let reporting=security_pnl::reporting(native,currency,fx);
        if reporting.issue.is_some() { return Err("attribution_security_or_fx_unavailable"); }
        let active=crate::trade_executions::active_at(&out.trades,out.to_ms,known_ms)
            .map_err(|_|"attribution_trade_history_invalid")?;
        let costs=active.into_iter().filter(|t|t.trade_ms>out.from_ms).map(|t|Cost {
            id:t.id.clone(),account:t.account.clone(),catalog:t.catalog.clone(),instrument:t.instrument.clone(),currency:t.currency.clone(),
            at_ms:t.trade_ms,fee:t.fee,tax:t.tax,source:t.source.clone()}).collect::<Vec<_>>();
        let zero="0".parse::<D>().unwrap();
        let mut ids=BTreeSet::new(); let mut parts=[zero;6];let mut pil_items=vec![];
        let mut arithmetic=|| -> Result<[D;8],crate::decimal::DecimalOverflow> {
            parts[0]=D::checked_sum_exact(&reporting.items.iter().map(|i|i.security_pnl).collect::<Vec<_>>())?;
            for cost in &costs {
                let rate=fx.items.iter().find(|i|i.source.account==cost.account).unwrap().source.closing.rate;
                let fee=cost.fee.checked_mul_lossless(rate)?; let tax=cost.tax.checked_mul_lossless(rate)?;
                parts[0]=parts[0].checked_add_exact(fee)?.checked_add_exact(tax)?;
                parts[3]=parts[3].checked_sub_exact(fee)?; parts[4]=parts[4].checked_sub_exact(tax)?;
            }
            for cash in &out.cash {
                let rate=fx.items.iter().find(|i|i.source.account==cash.account).unwrap().source.closing.rate;
                let index=match cash.kind {CashKind::Dividend=>1,CashKind::Interest=>2,CashKind::Fee=>3,CashKind::Tax=>4,CashKind::PaymentInLieu=>5};
                let amount=cash.amount.checked_mul_lossless(rate)?;parts[index]=parts[index].checked_add_exact(amount)?;
                if let Some(security)=cash.security.as_ref(){pil_items.push(PaymentInLieuItem{cash_event_id:cash.id.clone(),account:cash.account.clone(),security:security.clone(),native_currency:cash.currency.clone(),native_amount:cash.amount,amount});}
            }
            let fx_amount=fx.fx_change.ok_or(crate::decimal::DecimalOverflow)?;
            let total=D::checked_sum_exact(&parts)?.checked_add_exact(fx_amount)?;
            Ok([parts[0],parts[1],parts[2],parts[3],parts[4],fx_amount,total,parts[5]])
        };
        for cost in &costs {
            if cost.id.is_empty() || !ids.insert(&cost.id) || cost.source.is_empty()
                || cost.at_ms<=out.from_ms || cost.at_ms>out.to_ms || cost.fee.decimal()<zero.decimal() || cost.tax.decimal()<zero.decimal()
                || !reporting.items.iter().any(|i|i.account==cost.account && i.catalog==cost.catalog && i.instrument==cost.instrument && i.source.native_currency==cost.currency) {
                return Err("attribution_trade_source_invalid");
            }
        }
        for cash in &out.cash {
            if cash.id.is_empty() || !ids.insert(&cash.id) || cash.source.is_empty()
                || cash.at_ms<=out.from_ms || cash.at_ms>out.to_ms
                || !fx.items.iter().any(|i|i.source.account==cash.account && i.source.native_currency==cash.currency)
                || match cash.kind {CashKind::Dividend=>cash.amount.decimal()<zero.decimal()&&!corrections.contains(cash.id.as_str()),CashKind::Interest=>cash.amount.decimal()<zero.decimal(),CashKind::Fee|CashKind::Tax=>cash.amount.decimal()>zero.decimal(),CashKind::PaymentInLieu=>false}
                || match (&cash.kind,&cash.security){(CashKind::PaymentInLieu,Some(s))=>s.catalog.is_empty()||s.instrument.is_empty()||s.listing.is_empty()||s.listing_revision<=0||s.symbol.is_empty()||s.raw_id.is_empty()||s.stable_id.is_empty()||s.raw_sha256.len()!=64||!s.raw_sha256.bytes().all(|b|b.is_ascii_hexdigit()),(CashKind::PaymentInLieu,None)=>true,(_,Some(_))=>true,(_,None)=>false} {
                return Err("attribution_cash_source_invalid");
            }
        }
        let values=arithmetic().map_err(|_|"attribution_decimal_limit")?;
        if values[6]!=expected || D::checked_sum_exact(&fx.items.iter().map(|i|i.source.expected_contribution).collect::<Vec<_>>()).ok()!=Some(expected) {
            return Err("attribution_total_mismatch");
        }
        Ok((values,costs,pil_items))
    };
    match compute() {Ok((v,costs,pil_items))=> {out.costs=costs;out.price=Some(v[0]);out.dividend=Some(v[1]);out.interest=Some(v[2]);out.fee=Some(v[3]);out.tax=Some(v[4]);out.fx=Some(v[5]);out.total=Some(v[6]);if !pil_items.is_empty(){if proofs.is_empty(){out.version="frozen-security-cash-additive-v2-pil".into();}out.payment_in_lieu=Some(v[7]);out.payment_in_lieu_items=pil_items;}},Err(e)=>out.issue=Some(e.into())}
    out
}
