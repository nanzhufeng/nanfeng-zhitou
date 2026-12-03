//! Read-only index comparison; external cash flows remain owned by the account.
use crate::{decimal::DecimalValue as D, certified_math::{RateInterval,Rat}, portfolio_returns::scoped,strict_xirr::StrictXirrStatus,strict_returns::StrictTwrStatus};
use serde::{Deserialize,Serialize};
pub mod reported;
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Quote {pub day_ms:i64,pub close:D}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct History {pub id:String,pub currency:String,pub timezone:String,pub price_return:bool,pub source:String,pub quotes:Vec<Quote>}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawHistory {pub id:String,pub body:String,pub fetched_ms:i64}
pub fn parse(raw:&RawHistory)->Result<History,String>{
 let (currency,timezone)=if raw.id=="fx_usdcny"{Some(("CNY","Europe/London"))}else{spec(&raw.id)}.ok_or("基准指数身份无效")?;
 if raw.body.len()>1_048_576||raw.fetched_ms<=0{return Err("基准响应无效或过大".into())}
 let v:serde_json::Value=serde_json::from_str(&raw.body).map_err(|_|"基准响应格式无效")?;
 let mut quotes=vec![];
 let day=|s:&str|->Result<i64,String>{let d=s.parse::<jiff::civil::Date>().map_err(|_|"基准交易日期无效")?;Ok(d.to_zoned(jiff::tz::TimeZone::UTC).map_err(|_|"基准交易日期无效")?.timestamp().as_millisecond())};
 let source=if matches!(raw.id.as_str(),"csi300"|"sse"){
  let symbol=if raw.id=="csi300"{"sh000300"}else{"sh000001"};
  if v["code"].as_i64()!=Some(0){return Err("指数历史服务未返回有效结果".into())}
  let rows=v["data"][symbol]["day"].as_array().ok_or("缺少指数日收盘记录")?;
  for r in rows{let date=r[0].as_str().ok_or("指数日期格式无效")?;let close=r[2].as_str().ok_or("指数收盘格式无效")?.parse().map_err(|_|"指数收盘价无效")?;quotes.push(Quote{day_ms:day(date)?,close});}
  format!("腾讯财经 · {symbol} · 日收盘 · 价格指数")
 }else{
  let symbol=if raw.id=="fx_usdcny"{"CNY=X"}else if raw.id=="ndx"{"^NDX"}else{"^GSPC"};
  let rows=v["chart"]["result"].as_array().filter(|a|a.len()==1).ok_or("缺少指数日收盘记录")?;let r=&rows[0];
  if r["meta"]["symbol"]!=symbol||r["meta"]["currency"]!=currency||r["meta"]["exchangeTimezoneName"]!=timezone||r["meta"]["dataGranularity"]!="1d"{return Err("基准指数身份、币种或日线周期不一致".into())}
  let times=r["timestamp"].as_array().ok_or("缺少指数交易日期")?;let closes=r["indicators"]["quote"][0]["close"].as_array().filter(|a|a.len()==times.len()).ok_or("指数日期与收盘记录不一致")?;
  for (t,c) in times.iter().zip(closes){if c.is_null(){continue}let stamp=jiff::Timestamp::from_second(t.as_i64().ok_or("指数时间无效")?).map_err(|_|"指数时间无效")?;let date=stamp.to_zoned(jiff::tz::TimeZone::get(timezone).map_err(|_|"指数时区无效")?).date().to_string();let close=c.to_string().parse().map_err(|_|"指数收盘价无效")?;quotes.push(Quote{day_ms:day(&date)?,close});}
  format!("Yahoo Finance · {symbol} · 日收盘 · {}",if raw.id=="fx_usdcny"{"美元兑人民币即期汇率"}else{"价格指数"})
 };
 // A partial live bar is not an end-of-day benchmark valuation.
 let fetched=jiff::Timestamp::from_millisecond(raw.fetched_ms).map_err(|_|"基准采集时间无效")?;
 let today=day(&fetched.to_zoned(jiff::tz::TimeZone::get(timezone).map_err(|_|"指数时区无效")?).date().to_string())?;
 quotes.retain(|q|q.day_ms<today);
 if quotes.is_empty(){return Err("暂无已完成交易日的指数收盘记录".into())}
 Ok(History{id:raw.id.clone(),currency:currency.into(),timezone:timezone.into(),price_return:raw.id!="fx_usdcny",source,quotes})
}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Comparison {#[serde(default,skip_serializing_if="Option::is_none")]pub reported_daily:Option<reported::Report>,#[serde(default,skip_serializing_if="Vec::is_empty")]pub principal_points:Vec<PrincipalPoint>,pub id:String,pub currency:String,pub timezone:String,pub source:String,pub price_return:bool,pub points:Vec<ComparisonPoint>,pub daily_points:Vec<DailyPoint>,pub issue:Option<String>}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct DailyPoint{pub at_ms:i64,#[serde(default)]pub from_ms:Option<i64>,#[serde(default)]pub period_rate:Option<RateInterval>,#[serde(default)]pub period_issue:Option<String>,pub rate:Option<RateInterval>,pub issue:Option<String>}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct ComparisonPoint {#[serde(default)]pub risk_dates_aligned:bool,pub at_ms:i64,#[serde(default)]pub from_ms:i64,#[serde(default)]pub period_twr:Option<RateInterval>,#[serde(default)]pub period_mwr:Option<RateInterval>,#[serde(default)]pub period_issue:Option<String>,pub quote_ms:i64,pub fx_quote_ms:Option<i64>,pub twr:RateInterval,pub mwr_period:Option<RateInterval>,pub mwr_issue:Option<String>,pub twr_lead_pp:Option<RateInterval>,pub mwr_lead_pp:Option<RateInterval>}
const DAY:i64=86_400_000;
fn spec(id:&str)->Option<(&'static str,&'static str)>{match id{"csi300"|"sse"=>Some(("CNY","Asia/Shanghai")),"sp500"|"ndx"=>Some(("USD","America/New_York")),_=>None}}
fn previous(h:&History,at:i64)->Result<&Quote,String>{h.quotes.iter().rev().find(|q|q.day_ms<=at&&at-q.day_ms<=7*DAY).ok_or("缺少边界附近的真实日收盘价".into())}
fn next(h:&History,at:i64,end:i64)->Result<&Quote,String>{h.quotes.iter().find(|q|q.day_ms>=at&&q.day_ms<=end&&q.day_ms-at<=7*DAY).ok_or("出入金日期后缺少可核对交易报价".into())}
fn lead(a:&RateInterval,b:&RateInterval)->Result<RateInterval,String>{Ok(RateInterval{lower:Rat::decimal(a.lower).sub(&Rat::decimal(b.upper))?.mul(&Rat::int(100))?.interval()?.lower,upper:Rat::decimal(a.upper).sub(&Rat::decimal(b.lower))?.mul(&Rat::int(100))?.interval()?.upper})}
// Unlike rate bounds, accumulated fractional index units can have many distinct
// price denominators. Keep them exact with a separate, bounded integer budget.
struct Units {n:num_bigint::BigInt,d:num_bigint::BigInt}
impl Units {
 fn new(mut n:num_bigint::BigInt,mut d:num_bigint::BigInt)->Result<Self,String>{
  use num_bigint::{BigInt,Sign};let zero=BigInt::from(0);
  if d==zero{return Err("影子份额分母为零".into())}if d.sign()==Sign::Minus{n=-n;d=-d}
  let mut a=if n.sign()==Sign::Minus{-n.clone()}else{n.clone()};let mut b=d.clone();while b!=zero{let r=&a%&b;a=b;b=r}
  n/=&a;d/=&a;if n.bits()>32768||d.bits()>32768{return Err("影子份额超过精确整数预算".into())}Ok(Self{n,d})
 }
 fn decimal(v:D)->Self{let r=Rat::decimal(v);Self{n:r.n.into(),d:r.d.into()}}
 fn zero()->Self{Self{n:0.into(),d:1.into()}}
 fn add(&self,b:&Self)->Result<Self,String>{Self::new(&self.n*&b.d+&b.n*&self.d,&self.d*&b.d)}
 fn mul(&self,b:&Self)->Result<Self,String>{Self::new(&self.n*&b.n,&self.d*&b.d)}
 fn div(&self,b:&Self)->Result<Self,String>{Self::new(&self.n*&b.d,&self.d*&b.n)}
 fn negative(&self)->bool{self.n.sign()==num_bigint::Sign::Minus}
 fn interval(&self)->Result<RateInterval,String>{
  use num_bigint::{BigInt,Sign};let n=&self.n*BigInt::from(1_000_000_000_000i64);let mut lo=&n/&self.d;let rem=&n%&self.d;
  if rem.sign()==Sign::Minus{lo-=1}let hi=&lo+if rem==BigInt::from(0){0}else{1};
  let decimal=|v:BigInt|->Result<D,String>{let c=v.to_string().parse::<i128>().map_err(|_|"影子金额超过显示范围")?;rust_decimal::Decimal::try_from_i128_with_scale(c,12).map(D::from_decimal).map_err(|_|"影子金额超过显示范围".into())};
  Ok(RateInterval{lower:decimal(lo)?,upper:decimal(hi)?})
 }
}
fn price_value(h:&History,q:&Quote,currency:&str,fx:Option<&History>)->Result<Units,String>{
 let value=Units::decimal(q.close);if currency==h.currency{return Ok(value)}
 let fx=fx.ok_or("缺少逐日汇率")?;let conversion=Units::decimal(previous(fx,q.day_ms)?.close);
 match (h.currency.as_str(),currency){("CNY","USD")=>value.div(&conversion),("USD","CNY")=>value.mul(&conversion),_=>Err("该币种尚无可核对汇率".into())}
}
/// Exact rational units; terminal rounding is enclosed before solving both MWR bounds.
fn shadow(h:&History,input:&scoped::Input,currency:&str,fx:Option<&History>)->Result<RateInterval,String>{
 let open=input.opening.filter(|v|v.is_positive()).ok_or("缺少正期初资产")?;
 let first=previous(h,input.from_ms)?;let last=previous(h,input.to_ms)?;
 let mut units=Units::decimal(open).div(&price_value(h,first,currency,fx)?)?;
 let mut cash=Units::zero();
 let mut flows:Vec<_>=input.flows.iter().filter(|f|f.external==Some(true)).collect();flows.sort_by_key(|f|f.at_ms);
 for f in flows {
  let amount=Units::decimal(f.amount.ok_or("出入金金额尚未核对")?);
  // If the interval ends on a closed date, uninvested deposits stay as cash.
  if f.at_ms>last.day_ms {cash=cash.add(&amount)?;if cash.negative(){return Err("末期取款缺少可执行报价".into())}continue}
  let price=next(h,f.at_ms,input.to_ms)?;units=units.add(&amount.div(&price_value(h,price,currency,fx)?)?)?;
  if units.negative(){return Err("基准影子投资不足以支付取款".into())}
 }
 let terminal=units.mul(&price_value(h,last,currency,fx)?)?.add(&cash)?.interval()?;
 if input.flows.iter().all(|f|f.external!=Some(true)){return price_value(h,last,currency,fx)?.div(&price_value(h,first,currency,fx)?)?.add(&Units::decimal("-1".parse().unwrap()))?.interval()}
 let solve=|closing:D|->Result<RateInterval,String>{let mut i=input.clone();i.closing=Some(closing);i.points.clear();let r=scoped::calculate_account_v4(&i);let StrictXirrStatus::Unique{root}=r.xirr.status else{return Err("基准资金加权收益未得到唯一解".into())};super::period_rate::convert(&root,(i.to_ms-i.from_ms)/DAY).map_err(str::to_owned)};
 let low=solve(terminal.lower)?;let high=solve(terminal.upper)?;
 Ok(RateInterval{lower:low.lower,upper:high.upper})
}
pub fn compare(account:&str,currency:&str,segments:&[super::performance::Segment],h:&History)->Result<Comparison,String>{
 compare_with_fx(account,currency,segments,h,None)
}
pub fn compare_with_fx(account:&str,currency:&str,segments:&[super::performance::Segment],h:&History,fx:Option<&History>)->Result<Comparison,String>{
 let Some((expected_currency,timezone))=spec(&h.id)else{return Err("基准指数身份无效".into())};
 if h.currency!=expected_currency||h.timezone!=timezone||!h.price_return||h.source.is_empty()||h.quotes.len()>10000||h.quotes.is_empty()||h.quotes.iter().any(|q|q.day_ms<0||q.day_ms%DAY!=0||!q.close.is_positive())||h.quotes.windows(2).any(|p|p[0].day_ms>=p[1].day_ms){return Err("基准来源、时区或日收盘序列无效".into())}
 if let Some(fx)=fx{if fx.id!="fx_usdcny"||fx.currency!="CNY"||fx.timezone!="Europe/London"||fx.price_return||fx.source.is_empty()||fx.quotes.is_empty()||fx.quotes.len()>10000||fx.quotes.iter().any(|q|!q.close.is_positive()||q.day_ms<0||q.day_ms%DAY!=0)||fx.quotes.windows(2).any(|p|p[0].day_ms>=p[1].day_ms){return Err("历史汇率来源或日线序列无效".into())}}
 let converted=currency==h.currency||fx.is_some()&&matches!((h.currency.as_str(),currency),("CNY","USD")|("USD","CNY"));
 let calculation_currency=if converted{currency}else{h.currency.as_str()};
 let own=super::performance::calculate(account,currency,segments)?;
 let mut result=Comparison{reported_daily:None,principal_points:vec![],id:h.id.clone(),currency:calculation_currency.into(),timezone:h.timezone.clone(),source:if converted&&currency!=h.currency{format!("{} · {}换算{} · {}",h.source,h.currency,currency,fx.unwrap().source)}else{h.source.clone()},price_return:true,points:vec![],daily_points:vec![],issue:(!converted).then(||"缺少逐日汇率，仅展示指数原币价格收益参考".into())};
 let Some(first)=segments.first()else{return Ok(result)};
 let mut input=first.input.clone();input.flows.clear();input.points.clear();input.issues.clear();
 let opening=previous(h,input.from_ms)?;
 let finish=segments.last().unwrap().input.to_ms;
 for (index,quote) in h.quotes.iter().enumerate().filter(|(_,q)|q.day_ms>=input.from_ms&&q.day_ms<=finish){
  let value=price_value(h,quote,calculation_currency,fx).and_then(|p|p.div(&price_value(h,opening,calculation_currency,fx)?)).and_then(|r|r.add(&Units::decimal("-1".parse().unwrap()))).and_then(|r|r.interval());
  let (rate,issue)=match value{Ok(r)=>(Some(r),None),Err(e)=>(None,Some(e))};
  let prior=index.checked_sub(1).and_then(|i|h.quotes.get(i)).filter(|q|quote.day_ms-q.day_ms<=7*DAY);
  let period=prior.ok_or("缺少前一实际交易日收盘价".to_owned()).and_then(|prior|price_value(h,quote,calculation_currency,fx).and_then(|p|p.div(&price_value(h,prior,calculation_currency,fx)?))).and_then(|r|r.add(&Units::decimal("-1".parse().unwrap()))).and_then(|r|r.interval());
  let (period_rate,period_issue)=match period{Ok(r)=>(Some(r),None),Err(e)=>(None,Some(e))};
  result.daily_points.push(DailyPoint{at_ms:quote.day_ms,from_ms:prior.map(|p|p.day_ms),period_rate,period_issue,rate,issue});
 }

 for (i,s) in segments.iter().enumerate(){
  input.to_ms=s.input.to_ms;input.closing=s.input.closing;input.flows.extend(s.input.flows.clone());input.issues.extend(s.input.issues.clone());input.reviewed &=s.input.reviewed;
  let closing=previous(h,input.to_ms)?;
  let ratio=price_value(h,closing,calculation_currency,fx)?.div(&price_value(h,opening,calculation_currency,fx)?)?;let twr=ratio.add(&Units::decimal("-1".parse().unwrap()))?.interval()?;
  let (mwr_period,mwr_issue)=if !converted{(None,result.issue.clone())}else if !own.points[i].issues.is_empty(){(None,Some("账户估值或资金流来源尚未核清".into()))}else{match shadow(h,&input,calculation_currency,fx){Ok(r)=>(Some(r),None),Err(e)=>(None,Some(e))}};
  let twr_lead_pp=if converted{match &own.points[i].twr{StrictTwrStatus::Certified{interval,..}=>Some(lead(interval,&twr)?),_=>None}}else{None};
  let mwr_lead_pp=own.points[i].mwr_period.as_ref().zip(mwr_period.as_ref()).map(|(a,b)|lead(a,b)).transpose()?;
  let period=previous(h,s.input.from_ms).and_then(|p|price_value(h,closing,calculation_currency,fx).and_then(|v|v.div(&price_value(h,p,calculation_currency,fx)?))).and_then(|r|r.add(&Units::decimal("-1".parse().unwrap()))).and_then(|r|r.interval());
  let (period_twr,mut period_issue)=match period{Ok(v)=>(Some(v),None),Err(e)=>(None,Some(e))};
  let period_mwr=if !converted{None}else if !s.input.reviewed||!s.input.issues.is_empty(){period_issue=Some("当期账户估值或资金流尚未核清".into());None}else{match shadow(h,&s.input,calculation_currency,fx){Ok(v)=>Some(v),Err(e)=>{period_issue=Some(e);None}}};
  // Carry-forward prices are useful for a reference chart, but are not
  // observations of an index (or FX) on a missing risk-sampling date.
  let from_day=s.input.from_ms.div_euclid(DAY)*DAY;
  let to_day=s.input.to_ms.div_euclid(DAY)*DAY;
  let risk_dates_aligned=converted && closing.day_ms==to_day
   && previous(h,s.input.from_ms).is_ok_and(|q|q.day_ms==from_day)
   && (currency==h.currency || fx.is_some_and(|f|
      previous(f,from_day).is_ok_and(|q|q.day_ms==from_day)
      && previous(f,to_day).is_ok_and(|q|q.day_ms==to_day)));
  result.points.push(ComparisonPoint{risk_dates_aligned,from_ms:s.input.from_ms,period_twr,period_mwr,period_issue,at_ms:input.to_ms,quote_ms:closing.day_ms,fx_quote_ms:if converted&&currency!=h.currency{fx.map(|f|previous(f,closing.day_ms).map(|q|q.day_ms)).transpose()?}else{None},twr,mwr_period,mwr_issue,twr_lead_pp,mwr_lead_pp});
 }
 Ok(result)
}

#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct PrincipalPoint {
 pub at_ms:i64,pub origin_ms:i64,pub principal:Option<D>,pub rate:Option<RateInterval>,pub lead_pp:Option<RateInterval>,pub quote_ms:Option<i64>,pub issue:Option<String>,
}
/// Full confirmed capital history is deliberately separate from the visible segments.
pub fn compare_principal(basis:&super::principal::Basis,observations:&[super::calendar::PrincipalObservation],h:&History,fx:Option<&History>)->Result<Vec<PrincipalPoint>,String>{
 basis.principal_at(basis.through_ms)?;
 let validated=compare_with_fx(&basis.account,&basis.currency,&[],h,fx)?;
 if validated.currency!=basis.currency{return Err("本金基准缺少对应日期历史汇率".into())}
 if observations.len()>2000 || observations.iter().any(|o|o.account!=basis.account || o.currency!=basis.currency || o.source.is_empty()) {return Err("本金与账户收益来源不一致".into())}
 let mut observations=observations.iter().collect::<Vec<_>>();observations.sort_by_key(|o|o.at_ms);
 if observations.windows(2).any(|w|w[0].at_ms==w[1].at_ms){return Err("同日期本金收益来源重复".into())}
 let mut out=vec![];
 for o in observations {
  let mut point=PrincipalPoint{at_ms:o.at_ms,origin_ms:basis.from_ms,principal:None,rate:None,lead_pp:None,quote_ms:None,issue:None};
  let value=(||->Result<(D,RateInterval,RateInterval,i64),String>{
   let principal=basis.principal_at(o.at_ms)?;
   if !principal.is_positive() || principal!=o.principal{return Err("逐笔投入与该日已确认本金不一致或本金非正".into())}
   let last=previous(h,o.at_ms)?;
   let (mut units,mut cash)=if basis.from_ms>last.day_ms{(Units::zero(),Units::decimal(basis.opening))}else{(Units::decimal(basis.opening).div(&price_value(h,next(h,basis.from_ms,o.at_ms)?,&basis.currency,fx)?)?,Units::zero())};
   for flow in basis.flows.iter().filter(|f|f.at_ms<=o.at_ms){
    if flow.at_ms>last.day_ms {cash=cash.add(&Units::decimal(flow.amount))?;if cash.negative(){return Err("末期本金取出缺少可执行报价".into())}continue}
    let quote=next(h,flow.at_ms,o.at_ms)?;
    units=units.add(&Units::decimal(flow.amount).div(&price_value(h,quote,&basis.currency,fx)?)?)?;
    if units.negative(){return Err("本金取出超过同日指数影子资产".into())}
   }
   let market=units.mul(&price_value(h,last,&basis.currency,fx)?)?.add(&cash)?;
   let negative=Units::new(-Units::decimal(principal).n,Units::decimal(principal).d)?;
   let rate=market.add(&negative)?.div(&Units::decimal(principal))?.interval()?;
   let own=Rat::decimal(o.net_profit).div(&Rat::decimal(principal))?.interval()?;
   let lead=lead(&own,&rate)?;
   Ok((principal,rate,lead,last.day_ms))
  })();
  match value {Ok((principal,rate,lead,quote))=>{point.principal=Some(principal);point.rate=Some(rate);point.lead_pp=Some(lead);point.quote_ms=Some(quote)},Err(issue)=>point.issue=Some(issue)}
  out.push(point);
 }
 Ok(out)
}

/// Sum enclosed shadow profits by confirmed principal; percentages are never averaged equally.
pub fn combine_principal(parts:&[Vec<PrincipalPoint>],actual:&[super::calendar::PrincipalObservation])->Result<Vec<PrincipalPoint>,String>{
 if parts.is_empty()||parts.len()>32{return Err("本金渠道范围无效".into())}
 let mut out=vec![];
 for own in actual {
  let mut p=PrincipalPoint{at_ms:own.at_ms,origin_ms:0,principal:None,rate:None,lead_pp:None,quote_ms:None,issue:None};
  let result=(||->Result<(D,RateInterval,i64,i64),String>{
   let mut capital="0".parse::<D>().unwrap();let mut lo=Rat::int(0);let mut hi=Rat::int(0);let mut origin=own.at_ms;let mut quote=own.at_ms;
   for channel in parts{let row=channel.iter().find(|p|p.at_ms==own.at_ms).ok_or("渠道本金收益缺少共同日期")?;
    let(c,r)=row.principal.zip(row.rate.as_ref()).ok_or("渠道本金或同起点指数来源不完整")?;
    capital=capital.checked_add_exact(c).map_err(|_|"本金超过精确范围")?;lo=lo.add(&Rat::decimal(r.lower).mul(&Rat::decimal(c))?)?;hi=hi.add(&Rat::decimal(r.upper).mul(&Rat::decimal(c))?)?;origin=origin.min(row.origin_ms);quote=quote.min(row.quote_ms.ok_or("渠道指数日期缺失")?);
   }
   if capital!=own.principal||!capital.is_positive(){return Err("渠道本金合计与账户本金不一致".into())}
   let rate=RateInterval{lower:lo.div(&Rat::decimal(capital))?.interval()?.lower,upper:hi.div(&Rat::decimal(capital))?.interval()?.upper};Ok((capital,rate,origin,quote))
  })();
  match result{Ok((capital,rate,origin,quote))=>{p.lead_pp=Some(lead(&Rat::decimal(own.net_profit).div(&Rat::decimal(capital))?.interval()?,&rate)?);p.rate=Some(rate);p.principal=Some(capital);p.origin_ms=origin;p.quote_ms=Some(quote)},Err(issue)=>p.issue=Some(issue.into())}out.push(p);
 }Ok(out)
}
