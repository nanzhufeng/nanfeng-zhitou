//! Same-series fiscal-period growth. Exact rational ratios, no floating point or ratings.
use super::*;
pub const ALGORITHM:&str="cash-growth-v1";
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum GrowthStatus{Available,InsufficientHistory,PeriodGap,SourceUnavailable}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum GrowthMetricState{Available,Missing,NonPositive,NearZero,NotComparable,Arithmetic}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum Transition{Unknown,Positive,TurnedPositive,TurnedNegative,NonPositive,ToZero,Zero}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GrowthMetric{pub state:GrowthMetricState,pub transition:Transition,pub base:Option<D>,pub current:Option<D>,pub absolute_change:Option<D>,pub total_percent:Option<D>,pub annual_percent:Option<D>}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CashGrowthComparison{pub years:u8,pub intervals:u8,pub status:GrowthStatus,pub source_status:Option<OutcomeStatus>,pub baseline_end:Option<String>,pub points:Vec<CashOutcome>,pub free_cash:GrowthMetric,pub shares:GrowthMetric,pub per_share:GrowthMetric,pub intermediate_non_positive:bool,pub intermediate_missing:bool}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CashGrowth{pub algorithm:String,pub comparisons:Vec<CashGrowthComparison>}
#[derive(Clone)]
struct Fraction{n:BigInt,d:BigInt}
impl Fraction{
 fn value(v:D)->Self{let v=v.decimal();Self{n:BigInt::from(v.mantissa()),d:BigInt::from(10).pow(v.scale())}}
 fn divide(&self,b:&Self)->Self{Self{n:&self.n*&b.d,d:&self.d*&b.n}}
 fn subtract(&self,b:&Self)->Self{Self{n:&self.n*&b.d-&b.n*&self.d,d:&self.d*&b.d}}
 fn positive(&self)->bool{self.n>BigInt::from(0)}
}
fn decimal(mut coefficient:BigInt,mut scale:u32)->Result<D,CashError>{
 while scale>0&&&coefficient%BigInt::from(10)==BigInt::from(0){coefficient/=BigInt::from(10);scale-=1;}
 let n=coefficient.to_string().parse::<i128>().map_err(|_|CashError::Arithmetic)?;
 Decimal::try_from_i128_with_scale(n,scale).map(D::from_decimal).map_err(|_|CashError::Arithmetic)
}
fn display(v:&Fraction)->Result<D,CashError>{
 let n=&v.n*BigInt::from(10).pow(DISPLAY_SCALE);let mut k=&n/&v.d;let r=&n%&v.d;let abs=if r<BigInt::from(0){-r}else{r};
 if abs*BigInt::from(2)>=v.d{k+=if n<BigInt::from(0){-1}else{1};}
 decimal(k,DISPLAY_SCALE)
}
/// round((ratio^(1/years)-1)*100, 8) by integer comparisons at the exact half step.
fn percent(ratio:&Fraction,years:u8)->Result<D,CashError>{
 if !ratio.positive()||ratio.d<=BigInt::from(0)||![1,3,5].contains(&years){return Err(CashError::Arithmetic)}
 let degree=u32::from(years);let scale=BigInt::from(10).pow(DISPLAY_SCALE+2);
 let target=&ratio.n*scale.pow(degree);let mut low=BigInt::from(0);
 let mut high=BigInt::from(Decimal::MAX.mantissa())*BigInt::from(10).pow(DISPLAY_SCALE)+&scale+BigInt::from(1);
 if high.pow(degree)*&ratio.d<=target{return Err(CashError::Arithmetic)}
 while &high-&low>BigInt::from(1){let middle=(&low+&high)/BigInt::from(2);if middle.pow(degree)*&ratio.d<=target{low=middle}else{high=middle}}
 let half=(&low*BigInt::from(2)+BigInt::from(1)).pow(degree)*&ratio.d;
 let exact=&ratio.n*(&scale*BigInt::from(2)).pow(degree);
 // A negative growth half rounds away from zero, toward the lower root coefficient.
 if half<exact||half==exact&&low>=scale{low+=BigInt::from(1);}
 decimal(low-scale,DISPLAY_SCALE)
}
fn empty(state:GrowthMetricState)->GrowthMetric{GrowthMetric{state,transition:Transition::Unknown,base:None,current:None,absolute_change:None,total_percent:None,annual_percent:None}}
fn metric(base:Option<&Fraction>,current:Option<&Fraction>,years:u8,near:bool)->GrowthMetric{
 let (Some(b),Some(c))=(base,current)else{let mut out=empty(GrowthMetricState::Missing);out.base=base.and_then(|v|display(v).ok());out.current=current.and_then(|v|display(v).ok());return out};
 let zero=BigInt::from(0);
 let transition=if c.n==zero{if b.n==zero{Transition::Zero}else{Transition::ToZero}}else if c.n>zero&&b.n<=zero{Transition::TurnedPositive}else if c.n<zero&&b.n>=zero{Transition::TurnedNegative}else if c.n<zero{Transition::NonPositive}else{Transition::Positive};
 let mut out=empty(GrowthMetricState::Available);out.transition=transition;
 let values=(display(b),display(c),display(&c.subtract(b)));
 match values{(Ok(b),Ok(c),Ok(change))=>{out.base=Some(b);out.current=Some(c);out.absolute_change=Some(change)},_=>{out.state=GrowthMetricState::Arithmetic;return out}}
 if !b.positive()||!c.positive(){out.state=GrowthMetricState::NonPositive;return out}
 if near{out.state=GrowthMetricState::NearZero;return out}
 let ratio=c.divide(b);
 match (percent(&ratio,1),percent(&ratio,years)){(Ok(total),Ok(annual))=>{out.total_percent=Some(total);out.annual_percent=Some(annual)},_=>out.state=GrowthMetricState::Arithmetic}
 out
}
type EndValues=(Option<Fraction>,Option<Fraction>,Option<Fraction>);
fn end_values(o:&CashOutcome)->Result<EndValues,CashError>{
 let Some(v)=&o.values else{return Ok((None,None,None))};
 let cash=v.free_cash.map(Fraction::value);
 let weighted=o.inputs.iter().map(|p|p.diluted_shares.map(|s|mul(mul(s,factor(p.share_scale))?,dec(i64::from(days(&p.period).ok_or(CashError::InvalidSnapshot)?)))).transpose()).collect::<Result<Option<Vec<_>>,_>>()?.map(|v|sum(&v)).transpose()?;
 let shares=weighted.map(|w|Fraction::value(w).divide(&Fraction::value(dec(i64::from(o.days)))));
 let per_share=cash.as_ref().zip(shares.as_ref()).map(|(c,s)|c.divide(s));
 Ok((cash,shares,per_share))
}
fn comparison(points:Vec<CashOutcome>,q:&CashQuery,years:u8)->Result<CashGrowthComparison,CashError>{
 let intervals=years*if q.window==CashWindow::Annual{1}else{4};
 let mut out=CashGrowthComparison{years,intervals,status:GrowthStatus::InsufficientHistory,source_status:None,baseline_end:None,points,free_cash:empty(GrowthMetricState::NotComparable),shares:empty(GrowthMetricState::NotComparable),per_share:empty(GrowthMetricState::NotComparable),intermediate_non_positive:false,intermediate_missing:false};
 if out.points.len()!=usize::from(intervals)+1{return Ok(out)}
 out.baseline_end=Some(out.points[0].period_end.clone());
 if let Some(p)=out.points.iter().find(|o|!matches!(o.status,OutcomeStatus::Ready|OutcomeStatus::Partial)){out.status=GrowthStatus::SourceUnavailable;out.source_status=Some(p.status);return Ok(out)}
 if out.points.windows(2).any(|p|p[1].inputs.last().is_none_or(|last|date(&last.period.start)!=date(&p[0].period_end).map(|d|d+1))){out.status=GrowthStatus::PeriodGap;return Ok(out)}
 if q.window!=CashWindow::Annual{
  for block in out.points[1..].chunks(4){let duration:u32=block.iter().map(|o|u32::from(days(&o.inputs.last().expect("available inputs").period).expect("validated"))).sum();if !(350..=380).contains(&duration){out.status=GrowthStatus::PeriodGap;return Ok(out)}}
 }
 let first=end_values(&out.points[0])?;let last=end_values(out.points.last().expect("current point"))?;
 let threshold=Fraction::value(q.near_zero);let near=first.0.as_ref().is_some_and(|v|v.positive()&&&v.n*&threshold.d<=&threshold.n*&v.d);
 out.free_cash=metric(first.0.as_ref(),last.0.as_ref(),years,near);
 out.shares=metric(first.1.as_ref(),last.1.as_ref(),years,false);
 // Per-share growth uses exact cash and weighted-share ratios, never their rounded display.
 out.per_share=metric(first.2.as_ref(),last.2.as_ref(),years,near);
 for p in &out.points[1..out.points.len()-1]{let values=end_values(p)?;out.intermediate_non_positive|=values.0.as_ref().is_some_and(|v|!v.positive());out.intermediate_missing|=values.0.is_none()||values.1.is_none();}
 out.status=GrowthStatus::Available;
 Ok(out)
}
pub fn read_cash_growth(snapshots:&[CashSnapshot],q:&CashQuery)->Result<CashGrowth,CashError>{
 let current=calculate_cash_quality(snapshots,q)?;
 let kind=if q.window==CashWindow::Annual{PeriodKind::Annual}else{PeriodKind::IndependentQuarter};
 let mut ends:std::collections::BTreeSet<String>=snapshots.iter().filter(|p|p.series==q.series&&p.period.kind==kind&&p.period.end<=q.period_end&&p.observed_ms<=q.as_of_ms&&p.recorded_ms<=q.known_ms).map(|p|p.period.end.clone()).collect();ends.insert(q.period_end.clone());
 let limit=if q.window==CashWindow::Annual{6}else{21};let mut points=vec![];
 for end in ends.into_iter().rev().take(limit).collect::<Vec<_>>().into_iter().rev(){let point=if end==q.period_end{current.clone()}else{let mut at=q.clone();at.period_end=end;calculate_cash_quality(snapshots,&at)?};points.push(point);}
 let mut comparisons=vec![];for years in [1,3,5]{let count=usize::from(years)*if q.window==CashWindow::Annual{1}else{4}+1;comparisons.push(comparison(points[points.len().saturating_sub(count)..].to_vec(),q,years)?);}
 Ok(CashGrowth{algorithm:ALGORITHM.into(),comparisons})
}
