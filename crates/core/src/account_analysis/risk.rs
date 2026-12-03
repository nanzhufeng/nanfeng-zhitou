//! Source-aligned interval statistics. No annualization or assumed risk-free rate.
use crate::{
    certified_math::{Rat, RateInterval},
    decimal::DecimalValue as D,
};
use serde::{Deserialize, Serialize};
mod reported;
pub use reported::{ReportedDaily, reported_daily};
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Observation {
    pub from_ms: i64,
    pub to_ms: i64,
    pub rate: RateInterval,
    pub source: String,
    pub certified: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Reference {
    #[serde(default,skip_serializing_if="Option::is_none")]pub sampling:Option<String>,
    #[serde(default)]
    pub interval_ms: Option<i64>,
    pub per_interval: D,
    pub source: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Benchmark {
    pub id: String,
    pub currency: String,
    pub observations: Vec<Observation>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Beta {
    pub id: String,
    pub value: Option<RateInterval>,
    pub issue: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Report {
    #[serde(default, skip_serializing_if="Option::is_none")]
    pub reported_daily: Option<ReportedDaily>,
    #[serde(default,skip_serializing_if="Option::is_none")]pub sampling:Option<String>,
    #[serde(default,skip_serializing_if="Vec::is_empty")]pub calendar_sources:Vec<String>,
    pub mean_return: Option<RateInterval>,
    pub samples: usize,
    pub from_ms: Option<i64>,
    pub to_ms: Option<i64>,
    pub interval_ms: Option<i64>,
    pub annualized: bool,
    pub volatility: Option<RateInterval>,
    pub sharpe: Option<RateInterval>,
    pub beta: Vec<Beta>,
    pub reference: Option<Reference>,
    pub issues: Vec<String>,
}
type R<T> = Result<T, &'static str>;
#[derive(Clone)]
struct I {
    lo: Rat,
    hi: Rat,
}
impl I {
    fn exact(v: Rat) -> Self {
        Self {
            lo: v.clone(),
            hi: v,
        }
    }
    fn rate(v: &RateInterval) -> R<Self> {
        let lo = Rat::decimal(v.lower);
        let hi = Rat::decimal(v.upper);
        if lo.cmp(&hi).is_gt() {
            return Err("收益上下界倒置");
        }
        Ok(Self { lo, hi })
    }
    fn add(&self, b: &Self) -> R<Self> {
        Ok(Self {
            lo: self.lo.add(&b.lo)?,
            hi: self.hi.add(&b.hi)?,
        })
    }
    fn sub(&self, b: &Self) -> R<Self> {
        Ok(Self {
            lo: self.lo.sub(&b.hi)?,
            hi: self.hi.sub(&b.lo)?,
        })
    }
    fn mul(&self, b: &Self) -> R<Self> {
        let mut v = vec![
            self.lo.mul(&b.lo)?,
            self.lo.mul(&b.hi)?,
            self.hi.mul(&b.lo)?,
            self.hi.mul(&b.hi)?,
        ];
        v.sort_by(|a, b| a.cmp(b));
        Ok(Self {
            lo: v[0].clone(),
            hi: v[3].clone(),
        })
    }
    fn div(&self, b: &Self) -> R<Self> {
        if b.lo.sign() <= 0 {
            return Err("风险分母为零或区间跨零");
        }
        self.mul(&Self {
            lo: Rat::int(1).div(&b.hi)?,
            hi: Rat::int(1).div(&b.lo)?,
        })
    }
    fn square(&self) -> R<Self> {
        let a = self.lo.mul(&self.lo)?;
        let b = self.hi.mul(&self.hi)?;
        let lo = if self.lo.sign() <= 0 && self.hi.sign() >= 0 {
            Rat::int(0)
        } else if a.cmp(&b).is_lt() {
            a.clone()
        } else {
            b.clone()
        };
        let hi = if a.cmp(&b).is_gt() { a } else { b };
        Ok(Self { lo, hi })
    }
    fn interval(&self) -> R<RateInterval> {
        Ok(RateInterval {
            lower: self.lo.interval()?.lower,
            upper: self.hi.interval()?.upper,
        })
    }
    fn sqrt(&self) -> R<Self> {
        fn bound(v: &Rat, ceil: bool) -> R<Rat> {
            use num_bigint::BigUint;
            if v.sign() < 0 {
                return Err("风险方差下界为负");
            }
            let scale = BigUint::from(1_000_000_000_000u64);
            let n = BigUint::from(v.n as u128) * &scale * &scale;
            let d = BigUint::from(v.d as u128);
            let q = &n / &d;
            let mut x = if q == BigUint::from(0u8) {
                BigUint::from(0u8)
            } else {
                BigUint::from(1u8) << ((q.bits() + 1) / 2) as usize
            };
            if x != BigUint::from(0u8) {
                loop {
                    let next = (&x + &q / &x) >> 1usize;
                    if next >= x {
                        break;
                    }
                    x = next
                }
            }
            if ceil && &x * &x * &d < n {
                x += BigUint::from(1u8)
            }
            let value = x
                .to_string()
                .parse::<i128>()
                .map_err(|_| "风险平方根超过精确范围")?;
            Rat::new(value, 1_000_000_000_000)
        }
        Ok(Self {
            lo: bound(&self.lo, false)?,
            hi: bound(&self.hi, true)?,
        })
    }
}
fn mean(v: &[I]) -> R<I> {
    v.iter()
        .try_fold(I::exact(Rat::int(0)), |a, b| a.add(b))?
        .div(&I::exact(Rat::int(v.len() as i64)))
}
fn covariance(x: &[I], y: &[I]) -> R<I> {
    let a = mean(x)?;
    let b = mean(y)?;
    x.iter()
        .zip(y)
        .try_fold(I::exact(Rat::int(0)), |sum, (x, y)| {
            sum.add(&x.sub(&a)?.mul(&y.sub(&b)?)?)
        })?
        .div(&I::exact(Rat::int((x.len() - 1) as i64)))
}
fn variance(x: &[I]) -> R<I> {
    let a = mean(x)?;
    x.iter()
        .try_fold(I::exact(Rat::int(0)), |sum, x| {
            sum.add(&x.sub(&a)?.square()?)
        })?
        .div(&I::exact(Rat::int((x.len() - 1) as i64)))
}
pub fn calculate(
    currency: &str,
    observations: &[Observation],
    benchmarks: &[Benchmark],
    reference: Option<&Reference>,
) -> Report {
    let mut out = Report {reported_daily:None,sampling:None,calendar_sources:vec![],
        mean_return: None,
        samples: observations.len(),
        from_ms: observations.first().map(|o| o.from_ms),
        to_ms: observations.last().map(|o| o.to_ms),
        interval_ms: None,
        annualized: false,
        volatility: None,
        sharpe: None,
        beta: vec![],
        reference: reference.cloned(),
        issues: vec![],
    };
    let setup = (|| -> R<Vec<I>> {
        if observations.len() < 20 || observations.len() > 1200 {
            return Err("至少需要20个可靠来源区间，且本次不超过1200个");
        }
        let interval = observations[0].to_ms - observations[0].from_ms;
        if interval <= 0
            || observations.iter().any(|o| {
                !o.certified
                    || o.source.trim().is_empty()
                    || o.from_ms < 0
                    || o.to_ms - o.from_ms != interval
            })
            || observations.windows(2).any(|w| w[0].to_ms != w[1].from_ms)
        {
            return Err("风险统计需要连续、等长且收益已核对的来源区间");
        }
        out.interval_ms = Some(interval);
        observations.iter().map(|o| I::rate(&o.rate)).collect()
    })();
    let own = match setup {
        Ok(v) => v,
        Err(e) => {
            out.issues.push(e.into());
            return out;
        }
    };
    let vol = match variance(&own).and_then(|v| v.sqrt()) {
        Ok(v) => v,
        Err(e) => {
            out.issues.push(format!("风险计算超出精确范围：{e}"));
            return out;
        }
    };
    out.volatility = vol.interval().ok();
    out.mean_return = mean(&own).and_then(|v| v.interval()).ok();
    if let Some(reference) = reference.filter(|r| {
        !r.source.trim().is_empty() && r.sampling.is_none() && r.interval_ms == out.interval_ms && r.interval_ms.is_some()
    }) {
        match mean(&own)
            .and_then(|v| v.sub(&I::exact(Rat::decimal(reference.per_interval))))
            .and_then(|v| v.div(&vol))
            .and_then(|v| v.interval())
        {
            Ok(value) => out.sharpe = Some(value),
            Err(e) => out.issues.push(format!("Sharpe暂不可用：{e}")),
        }
    } else {
        out.issues
            .push("未提供同区间无风险参考收益及来源，Sharpe保持缺失".into())
    }
    for benchmark in benchmarks.iter().take(4) {
        let result = (|| -> R<RateInterval> {
            if benchmark.currency != currency
                || benchmark.observations.len() != observations.len()
                || benchmark
                    .observations
                    .iter()
                    .zip(observations)
                    .any(|(b, o)| {
                        !b.certified
                            || b.source.is_empty()
                            || b.from_ms != o.from_ms
                            || b.to_ms != o.to_ms
                    })
            {
                return Err("账户与指数的日期、币种或可靠来源未对齐");
            };
            let b = benchmark
                .observations
                .iter()
                .map(|b| I::rate(&b.rate))
                .collect::<R<Vec<_>>>()?;
            covariance(&own, &b)?.div(&variance(&b)?)?.interval()
        })();
        out.beta.push(match result {
            Ok(value) => Beta {
                id: benchmark.id.clone(),
                value: Some(value),
                issue: None,
            },
            Err(e) => Beta {
                id: benchmark.id.clone(),
                value: None,
                issue: Some(e.into()),
            },
        })
    }
    out
}

pub fn with_reference(mut report: Report, reference: Reference) -> Report {
    report.sharpe = None;
    report.reference = Some(reference.clone());
    report.issues.retain(|v| !v.contains("无风险参考"));
    let value = (|| -> R<RateInterval> {
        let matches=if report.sampling.as_deref()==Some("trading_sessions"){reference.sampling==report.sampling&&reference.interval_ms.is_none()}else{reference.sampling.is_none()&&reference.interval_ms.is_some()&&reference.interval_ms==report.interval_ms};
        if !matches {
            return Err("无风险参考收益与当前统计区间长度不一致");
        };
        if reference.source.trim().is_empty() || reference.source.len() > 2000 {
            return Err("请提供无风险参考收益的来源或明确假设");
        };
        let mean = I::rate(report.mean_return.as_ref().ok_or("收益样本尚未完整")?)?;
        let vol = I::rate(report.volatility.as_ref().ok_or("风险波动尚未完整")?)?;
        mean.sub(&I::exact(Rat::decimal(reference.per_interval)))?
            .div(&vol)?
            .interval()
    })();
    match value {
        Ok(value) => report.sharpe = Some(value),
        Err(e) => report.issues.push(format!("Sharpe暂不可用：{e}")),
    }
    report
}

/// Recover enclosed interval returns from the already certified cumulative TWR.
/// This reuses the performance owner and avoids solving account MWR again for risk.
pub fn observations(performance: &super::performance::Performance) -> Vec<Observation> {
    let mut from = performance.from_ms.unwrap_or(0);
    let mut previous = Some(I::exact(Rat::int(0)));
    let mut out = vec![];
    for p in &performance.points {
        let current = match &p.twr {
            crate::strict_returns::StrictTwrStatus::Certified { interval, .. } => {
                I::rate(interval).ok()
            }
            _ => None,
        };
        let rate = previous.as_ref().zip(current.as_ref()).and_then(|(a, b)| {
            let one = I::exact(Rat::int(1));
            b.add(&one)
                .and_then(|b| b.div(&a.add(&one)?))
                .and_then(|r| r.sub(&one))
                .and_then(|r| r.interval())
                .ok()
        });
        out.push(Observation {
            from_ms: from,
            to_ms: p.at_ms,
            rate: rate.clone().unwrap_or(RateInterval {
                lower: "0".parse().unwrap(),
                upper: "0".parse().unwrap(),
            }),
            source: p.source.clone(),
            certified: rate.is_some(),
        });
        from = p.at_ms;
        previous = current;
    }
    out
}

#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct ClosedDate{pub at_ms:i64,pub source:String}
pub fn calculate_sessions(currency:&str,observations:&[Observation],benchmarks:&[Benchmark],closed:&[ClosedDate])->Report{
 let fallback=||calculate(currency,observations,benchmarks,None);
 const DAY:i64=86400000;
 if observations.is_empty()||observations.len()>1200||closed.len()>10000{return fallback()}
 if observations.iter().all(|o|o.to_ms-o.from_ms==DAY){return fallback()}
 let mut used=std::collections::BTreeSet::new();
 for o in observations {
  let Some(duration)=o.to_ms.checked_sub(o.from_ms)else{return fallback()};
  if o.from_ms<0||o.from_ms%DAY!=0||o.to_ms%DAY!=0||duration<=0||duration>366*DAY||!o.certified||o.source.trim().is_empty(){return fallback()}
  for at in ((o.from_ms+DAY)..o.to_ms).step_by(DAY as usize){let facts=closed.iter().filter(|c|c.at_ms==at&&!c.source.trim().is_empty()).collect::<Vec<_>>();if facts.is_empty(){return fallback()}for f in facts{used.insert(f.source.clone());}}
 }
 if observations.windows(2).any(|w|w[0].to_ms!=w[1].from_ms){return fallback()}
 let own=observations.iter().enumerate().map(|(i,o)|Observation{from_ms:i as i64*DAY,to_ms:(i+1)as i64*DAY,..o.clone()}).collect::<Vec<_>>();
 let aligned=benchmarks.iter().map(|b|{let dates_match=b.observations.len()==observations.len()&&b.observations.iter().zip(observations).all(|(a,b)|a.from_ms==b.from_ms&&a.to_ms==b.to_ms);Benchmark{id:b.id.clone(),currency:b.currency.clone(),observations:b.observations.iter().enumerate().map(|(i,o)|Observation{from_ms:i as i64*DAY,to_ms:(i+1)as i64*DAY,certified:o.certified&&dates_match,..o.clone()}).collect()}}).collect::<Vec<_>>();
 let mut out=calculate(currency,&own,&aligned,None);out.from_ms=observations.first().map(|o|o.from_ms);out.to_ms=observations.last().map(|o|o.to_ms);out.interval_ms=None;out.sampling=Some("trading_sessions".into());out.calendar_sources=used.into_iter().collect();out
}
