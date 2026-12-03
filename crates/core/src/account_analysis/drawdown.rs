//! Drawdown of certified flow-adjusted wealth at actual observed endpoints.
use crate::{certified_math::{Rat, RateInterval}, strict_returns::StrictTwrStatus};
use serde::{Serialize,Deserialize};
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct Drawdown {
 pub rate:RateInterval,
 pub peak_ms:i64,
 pub trough_ms:i64,
 pub recovery_ms:Option<i64>,
 pub coverage:String,
}
pub(super) fn calculate(from_ms:i64, points:&[super::performance::Point])->Result<Drawdown,String>{
 if points.is_empty(){return Err("暂无可核对收益序列".into())}
 let mut peak=Rat::int(1);let mut peak_ms=from_ms;let mut maximum=Rat::int(0);
 let mut result=Drawdown{rate:maximum.interval().map_err(str::to_owned)?,peak_ms:from_ms,trough_ms:from_ms,recovery_ms:None,coverage:"source_endpoints_only".into()};
 let mut recovery_peak=Rat::int(1);
 for p in points{
  let StrictTwrStatus::Certified{numerator,denominator,..}=&p.twr else{return Err("部分日期缺少可核对时间加权净值，暂不计算回撤".into())};
  let wealth=Rat::new(numerator.parse().map_err(|_|"回撤精度无效")?,denominator.parse().map_err(|_|"回撤精度无效")?).and_then(|r|r.add(&Rat::int(1))).map_err(str::to_owned)?;
  if wealth.sign()<0||peak.sign()<=0{return Err("账户净值不支持当前回撤口径".into())}
  if maximum.sign()>0&&result.recovery_ms.is_none()&&!wealth.cmp(&recovery_peak).is_lt(){result.recovery_ms=Some(p.at_ms)}
  if wealth.cmp(&peak).is_gt(){peak=wealth;peak_ms=p.at_ms;continue}
  let decline=peak.sub(&wealth).and_then(|r|r.div(&peak)).map_err(str::to_owned)?;
  if decline.cmp(&maximum).is_gt(){maximum=decline;recovery_peak=peak.clone();result.rate=maximum.interval().map_err(str::to_owned)?;result.peak_ms=peak_ms;result.trough_ms=p.at_ms;result.recovery_ms=None}
 }
 Ok(result)
}
