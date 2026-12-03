//! Source-date allocation only. No current valuation, financing or return inference.
use super::{Report,Row};
use crate::{account_analysis::allocation::{self,Allocation,Entry},decimal::DecimalValue as D};
use std::collections::{BTreeSet,BTreeMap};
use serde::{Serialize,Deserialize};
#[derive(Clone,Debug,Serialize,Deserialize)]pub struct Source{pub sha256:String,pub date:String,pub equity:BTreeMap<String,String>,pub positions:Vec<Position>}
#[derive(Clone,Debug,Serialize,Deserialize)]pub struct Position{pub entry_id:String,pub symbol:String,pub currency:String,pub value:Option<D>,pub quantity:Option<D>,pub row:Row}
fn number(r:&Row,k:&str)->Result<Option<D>,String>{r.attributes.get(k).filter(|s|!s.is_empty()).map(|s|s.parse().map_err(|_|format!("Flex原数字段{k}无效"))).transpose()}
fn text<'a>(r:&'a Row,k:&str)->Result<&'a str,String>{r.attributes.get(k).filter(|s|!s.is_empty()).map(String::as_str).ok_or_else(||format!("Flex缺少{k}"))}
pub fn calculate(local_account:&str,report:&Report,date:&str)->Result<Allocation,String>{
 let day=report.days.iter().find(|d|d.date==date).ok_or("未找到所选Flex日报日期")?;
 let compact=date.replace('-',"");let equity=day.rows.iter().filter(|r|r.section=="EquitySummaryInBase"&&r.kind=="EquitySummaryByReportDateInBase"&&r.attributes.get("reportDate")==Some(&compact)).collect::<Vec<_>>();
 if equity.len()!=1{return Err("Flex当日净资产来源不唯一".into())}let equity=equity[0];let currency=text(equity,"currency")?;
 if currency.len()!=3||!currency.bytes().all(|c|c.is_ascii_uppercase()){return Err("Flex基准币种无效".into())}
 let at=date.parse::<jiff::civil::Date>().map_err(|_|"Flex日期无效")?.to_zoned(jiff::tz::TimeZone::UTC).map_err(|_|"Flex日期无效")?.timestamp().as_millisecond(); // Date-axis convention, not broker valuation UTC time.
 let mut entries=vec![];let mut positions=vec![];let mut identities=BTreeSet::new();let mut issues=vec!["日报未单独披露融资余额，不从负现金推算融资".into(),"Flex来源配置未认证完整资产分布".into()];
 for row in day.rows.iter().filter(|r|r.section=="OpenPositions"&&r.kind=="OpenPosition"){
  if text(row,"reportDate")?!=compact||text(row,"levelOfDetail")?!="SUMMARY"{issues.push("非当日汇总持仓保留原件，未合并配置".into());continue}
  let conid=text(row,"conid")?;let code=text(row,"currency")?;if !conid.bytes().all(|c|c.is_ascii_digit())||conid.bytes().all(|c|c==b'0')||code.len()!=3||!code.bytes().all(|c|c.is_ascii_uppercase()){return Err("Flex持仓身份无效".into())}
  if !identities.insert((conid.to_owned(),code.to_owned())){return Err("Flex同日报持仓身份重复，未合并".into())}
  let value=number(row,"positionValue")?;
  let base=if code==currency{value}else{match(value,number(row,"fxRateToBase")?){(Some(v),Some(fx)) if fx.is_positive()=>Some(v.checked_mul_exact(fx).map_err(|_|"Flex基准币换算超过精确范围")?),_=>{issues.push("持仓缺少原报到基准币汇率，保留原币金额".into());None}}};
  let kind=match (text(row,"assetCategory")?,row.attributes.get("subCategory").map(String::as_str)){("STK",Some("ETF"))=>"etf",("STK",Some("ADR"))=>"adr",("STK",_)=>"stock",_=>"security"};
  let id=format!("flex:{}:{}:{}",report.sha256,date,row.byte_start);positions.push(Position{entry_id:id.clone(),symbol:text(row,"symbol")?.into(),currency:code.into(),value,quantity:number(row,"position")?,row:row.clone()});
  entries.push(Entry{id,concentration_key:Some(format!("ibkr:{conid}")),name:row.attributes.get("description").filter(|s|!s.is_empty()).cloned().unwrap_or(text(row,"symbol")?.into()),kind:kind.into(),currency:code.into(),channel:local_account.into(),market:row.attributes.get("listingExchange").filter(|s|!s.is_empty()).cloned(),industry:None,source_date:at,disclosure_date:None,value:base,weight:None});
 }
 for (field,kind) in [("cash","cash"),("interestAccruals","accrual"),("dividendAccruals","accrual")]{if let Some(value)=number(equity,field)?{entries.push(Entry{id:format!("flex:{}:{date}:{field}",report.sha256),concentration_key:None,name:field.into(),kind:kind.into(),currency:currency.into(),channel:local_account.into(),market:None,industry:None,source_date:at,disclosure_date:None,value:Some(value),weight:None});}}
 let fields=["stock","options","bonds","commodities","notes","funds","crypto"];
 let security_values=fields.iter().map(|f|number(equity,f)).collect::<Result<Option<Vec<D>>,String>>()?;
 let holdings=security_values.map(|v|D::checked_sum_exact(&v).map_err(|_|"Flex证券合计超过精确范围")).transpose()?;
 let net=number(equity,"total")?;let mut out=allocation::calculate(at,currency,entries,issues)?;out.net_assets=net;out.cash=number(equity,"cash")?;out.holdings=holdings;out.financing=None;out.flex_source=Some(Source{sha256:report.sha256.clone(),date:date.into(),equity:equity.attributes.clone(),positions});
 out.exposure=match(holdings,net){(Some(h),Some(n)) if n.is_positive()=>crate::certified_math::Rat::decimal(h).div(&crate::certified_math::Rat::decimal(n)).and_then(|r|r.interval()).ok(),_=>None};Ok(out)
}
