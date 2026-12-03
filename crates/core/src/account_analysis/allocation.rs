pub mod activity;
use crate::{
    certified_math::{Rat, RateInterval},
    decimal::DecimalValue as D,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Entry {
    pub id: String,
    /// Source-confirmed instrument identity, independent of its holding account.
    /// Display names/codes are not identity evidence. Legacy rows stay separate.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub concentration_key: Option<String>,
    pub name: String,
    pub kind: String,
    pub currency: String,
    pub channel: String,
    pub market: Option<String>,
    pub industry: Option<String>,
    pub source_date: i64,
    pub disclosure_date: Option<i64>,
    pub value: Option<D>,
    pub weight: Option<RateInterval>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Bucket {
    pub name: String,
    pub value: D,
    pub weight: Option<RateInterval>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Allocation {
    #[serde(default,skip_serializing_if="Option::is_none")]pub flex_source:Option<crate::broker_flex_daily::allocation::Source>,
    #[serde(default,skip_serializing_if="Option::is_none")]pub reported_source:Option<activity::Source>,
    #[serde(default)]pub classifications:Vec<ClassificationSource>,
    #[serde(default,skip_serializing_if="Vec::is_empty")]pub lookthrough:Vec<LookThrough>,
    pub at_ms: i64,
    pub currency: String,
    pub complete: bool,
    pub net_assets: Option<D>,
    pub holdings: Option<D>,
    pub cash: Option<D>,
    pub financing: Option<D>,
    pub exposure: Option<RateInterval>,
    pub top_five: Option<RateInterval>,
    pub entries: Vec<Entry>,
    pub dimensions: BTreeMap<String, Vec<Bucket>>,
    pub issues: Vec<String>,
}
pub fn calculate(
    at: i64,
    currency: &str,
    mut entries: Vec<Entry>,
    mut issues: Vec<String>,
) -> Result<Allocation, String> {
    let zero = "0".parse::<D>().unwrap();
    if entries.len() > 2000 {
        return Err("资产配置超过读取范围".into());
    }
    if entries.is_empty() {
        issues.push("当前范围没有可核对的资产记录".into())
    }
    if entries
        .iter()
        .any(|e| e.source_date / 86400000 != at / 86400000)
    {
        issues.push("配置来源日期不一致，暂不合并".into())
    }
    if entries.iter().any(|e| e.value.is_none()) {
        issues.push("配置金额或历史汇率缺失".into())
    }
    let mut out = Allocation {flex_source:None,reported_source:None,classifications:vec![],
        lookthrough:vec![],
        at_ms: at,
        currency: currency.into(),
        complete: issues.is_empty(),
        net_assets: None,
        holdings: None,
        cash: None,
        financing: None,
        exposure: None,
        top_five: None,
        entries: vec![],
        dimensions: BTreeMap::new(),
        issues,
    };
    if out.complete {
        let sum = |list: Vec<D>| {
            D::checked_sum_exact(&list).map_err(|_| "资产配置超过精确范围".to_owned())
        };
        let net = sum(entries.iter().filter_map(|e| e.value).collect())?;
        let cash = sum(entries
            .iter()
            .filter(|e| e.kind == "cash")
            .filter_map(|e| e.value)
            .collect())?;
        let holdings = sum(entries
            .iter()
            .filter(|e| e.kind != "cash")
            .filter_map(|e| e.value)
            .collect())?;
        out.net_assets = Some(net);
        out.cash = Some(cash);
        out.holdings = Some(holdings);
        out.financing = Some(sum(entries
            .iter()
            .filter(|e| e.kind == "cash")
            .filter_map(|e| e.value)
            .filter(|v| v.decimal() < zero.decimal())
            .map(|v| zero.checked_sub_exact(v).map_err(|_| "融资超过精确范围"))
            .collect::<Result<Vec<_>, _>>()?)?);
        distribute(&mut out, &mut entries, net, holdings)?;
    }
    out.entries = entries;
    Ok(out)
}

#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct LookThrough {#[serde(default)]pub underlying:Vec<LookThroughComponent>,#[serde(default)]pub sources:Vec<LookThroughSource>,#[serde(default)]pub issues:Vec<crate::fund_overlap::OverlapIssue>,pub group:String,pub fund:String,pub as_of_ms:i64,pub published_ms:i64,pub collected_ms:i64,pub source:String,pub coverage:String,pub quality:String,pub components:Vec<LookThroughComponent>}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct LookThroughComponent {pub instrument:String,pub name:String,pub weight:Option<D>,pub value:Option<D>,pub nested:bool}

#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct LookThroughSource {pub id:String,pub as_of_ms:i64,pub published_ms:i64,pub collected_ms:i64,pub source:String}

#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct ClassificationSource {pub id:String,pub account:String,pub target:String,pub kind:String,pub effective_ms:i64,pub market:String,pub industry:String,pub source:String,pub evidence_fingerprint:String,pub published_ms:i64,pub collected_ms:i64}

fn distribute(out:&mut Allocation, entries:&mut [Entry], net:D, holdings:D)->Result<(),String>{
    let sum = |list: Vec<D>| D::checked_sum_exact(&list).map_err(|_| "资产配置超过精确范围".to_owned());
        let ratio = |v: D, total: D| {
            if total.is_positive() {
                Rat::decimal(v)
                    .div(&Rat::decimal(total))
                    .and_then(|v| v.interval())
                    .ok()
            } else {
                None
            }
        };
        for e in entries.iter_mut() {
            e.weight = e.value.and_then(|v| ratio(v, net));
        }
        out.exposure = ratio(holdings, net);
        let mut by_asset: BTreeMap<(Option<&str>, usize), Vec<D>> = BTreeMap::new();
        for (index, entry) in entries.iter().enumerate().filter(|(_, e)| e.kind != "cash" && e.kind != "accrual") {
            if let Some(value) = entry.value.filter(|v| v.is_positive()) {
                let key = entry.concentration_key.as_deref().filter(|s| !s.is_empty());
                by_asset.entry((key, if key.is_some() { 0 } else { index }))
                    .or_default().push(value);
            }
        }
        let mut positive = by_asset.into_values().map(sum).collect::<Result<Vec<_>, _>>()?;
        positive.sort_by(|a, b| b.decimal().cmp(&a.decimal()));
        out.top_five = ratio(
            sum(positive.iter().take(5).copied().collect())?,
            sum(positive)?,
        );
        for dimension in ["category", "currency", "channel", "market", "industry"] {
            let mut grouped: BTreeMap<String, Vec<D>> = BTreeMap::new();
            for e in entries.iter() {
                let key = match dimension {
                    "category" => e.kind.clone(),
                    "currency" => e.currency.clone(),
                    "channel" => e.channel.clone(),
                    "market" => e.market.clone().unwrap_or("未披露".into()),
                    _ => e.industry.clone().unwrap_or("未披露".into()),
                };
                grouped.entry(key).or_default().push(e.value.unwrap());
            }
            out.dimensions.insert(
                dimension.into(),
                grouped
                    .into_iter()
                    .map(|(name, v)| {
                        let value = sum(v)?;
                        Ok(Bucket {
                            name,
                            value,
                            weight: ratio(value, net),
                        })
                    })
                    .collect::<Result<_, String>>()?,
            );
        }
    Ok(())
}
