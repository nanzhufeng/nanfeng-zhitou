//! Read-only fund profit components at one validated valuation cutoff.
use crate::decimal::{DecimalOverflow,DecimalValue as D};
use serde::{Deserialize,Serialize};

pub const VERSION:&str="fund-profit-components-v1";
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Profit {pub held:Option<D>,pub cumulative:Option<D>}

pub fn calculate(market_value:D,book_cost:D,realized:D,income:Option<D>)->Result<Profit,DecimalOverflow>{
 let held=market_value.checked_sub_exact(book_cost)?;
 let cumulative=income.map(|income|held.checked_add_exact(realized)?.checked_add_exact(income)).transpose()?;
 Ok(Profit{held:Some(held),cumulative})
}

#[cfg(test)]mod tests{
 use super::*;
 fn d(value:&str)->D{value.parse().unwrap()}
 #[test]fn fund_profit_components_keep_cost_realized_and_income_separate(){
  let profit=calculate(d("27"),d("18"),d("2"),Some(d("1"))).unwrap();
  assert_eq!(profit.held,Some(d("9")));assert_eq!(profit.cumulative,Some(d("12")));
 }
 #[test]fn fund_profit_components_preserve_losses_precision_and_unknown_income(){
  let p=calculate(d("0.1000000000000000000000000001"),d("0.2"),d("0"),None).unwrap();
  assert_eq!(p.held,Some(d("-0.0999999999999999999999999999")));assert_eq!(p.cumulative,None);
 }
 #[test]fn fund_profit_components_do_not_round_or_replace_overflow_with_zero(){
  assert!(calculate(d("79228162514264337593543950335"),d("0"),d("1"),Some(d("0"))).is_err());
 }
}
