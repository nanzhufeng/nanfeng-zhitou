//! Same-source gross margin. Amount fields share the parent currency and scale.
use super::*;
use rust_decimal::Decimal;

#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum GrossMarginStatus {Available,Missing,NonPositiveRevenue,ConflictingProfit,InvalidCost,Overflow}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum GrossMarginBasis {DisclosedProfit,RevenueLessCost}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GrossMargin {pub status:GrossMarginStatus,pub basis:Option<GrossMarginBasis>,pub percent:Option<DecimalValue>}

/// Called only after source, period, currency, correction and both time gates pass.
pub(super) fn read_gross_margin(parent:&CashSnapshot,supplement:&FinancialSupplement)->GrossMargin {
 let absent=|status|GrossMargin{status,basis:None,percent:None};
 let Some(revenue)=parent.revenue.map(|v|v.decimal()) else{return absent(GrossMarginStatus::Missing)};
 if revenue<=Decimal::ZERO{return absent(GrossMarginStatus::NonPositiveRevenue)}
 let fields=&supplement.draft.values;
 let disclosed=fields.get(&FinancialField::GrossProfit).map(|v|v.decimal());
 let cost=fields.get(&FinancialField::CostOfRevenue).map(|v|v.decimal());
 if cost.is_some_and(|v|v<Decimal::ZERO){return absent(GrossMarginStatus::InvalidCost)}
 let derived=match cost{Some(v)=>match revenue.checked_sub(v){Some(n)=>Some(n),None=>return absent(GrossMarginStatus::Overflow)},None=>None};
 if disclosed.zip(derived).is_some_and(|(a,b)|a!=b){return absent(GrossMarginStatus::ConflictingProfit)}
 let (profit,basis)=match(disclosed,derived){(Some(v),_)=>(v,GrossMarginBasis::DisclosedProfit),(None,Some(v))=>(v,GrossMarginBasis::RevenueLessCost),_=>return absent(GrossMarginStatus::Missing)};
 // Decimal ratio, percentage rounded once to eight places. Negative profit is valid.
 match profit.checked_div(revenue).and_then(|v|v.checked_mul(Decimal::from(100))){
  Some(v)=>GrossMargin{status:GrossMarginStatus::Available,basis:Some(basis),percent:Some(DecimalValue::from_decimal(v.round_dp(8)))},
  None=>absent(GrossMarginStatus::Overflow),
 }
}
