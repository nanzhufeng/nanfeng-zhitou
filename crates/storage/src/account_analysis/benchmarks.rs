//! Shared benchmark parsing and exact currency/flow comparison for both sources.
use nanfeng_core::account_analysis::{
    benchmarks::{Comparison, RawHistory},
    performance::Segment,
};
pub(super) fn validate(histories: &[RawHistory]) -> Result<(), String> {
    if histories.len() > 5
        || histories
            .iter()
            .map(|h| &h.id)
            .collect::<std::collections::BTreeSet<_>>()
            .len()
            != histories.len()
    {
        return Err("基准选择重复或超过范围".into());
    }
    Ok(())
}
pub(super) fn read(
    account: &str,
    currency: &str,
    segments: &[Segment],
    histories: &[RawHistory],
) -> Result<Vec<Comparison>, String> {
    validate(histories)?;
    let fx = histories
        .iter()
        .find(|raw| raw.id == "fx_usdcny")
        .and_then(|raw| nanfeng_core::account_analysis::benchmarks::parse(raw).ok());
    let comparisons = histories
        .iter()
        .filter(|raw| raw.id != "fx_usdcny")
        .map(|raw| {
            use nanfeng_core::account_analysis::benchmarks::{
                Comparison, compare, compare_with_fx, parse,
            };
            match parse(raw).and_then(|h| {
                compare_with_fx(account, currency, segments, &h, fx.as_ref()).or_else(|e| {
                    compare(account, currency, segments, &h).map(|mut v| {
                        v.issue = Some(format!("汇率未能对齐：{e}；仅展示原币参考"));
                        v
                    })
                })
            }) {
                Ok(value) => value,
                Err(issue) => Comparison {
                    reported_daily:None,
                    principal_points:vec![],
                    id: raw.id.clone(),
                    currency: String::new(),
                    timezone: String::new(),
                    source: String::new(),
                    price_return: true,
                    points: vec![],
                    daily_points: vec![],
                    issue: Some(issue),
                },
            }
        })
        .collect();
    Ok(comparisons)
}

/// Preserve one result per requested index, including malformed or incomplete receipts.
pub(super) fn read_reported(source:&nanfeng_core::broker_daily::Report,selected:&nanfeng_core::broker_daily::analysis::Series,histories:&[RawHistory])->Result<Vec<Comparison>,String>{
 validate(histories)?;
 use nanfeng_core::account_analysis::benchmarks::{parse,reported};
 let fx=histories.iter().find(|h|h.id=="fx_usdcny").map(parse).transpose();
 Ok(histories.iter().filter(|h|h.id!="fx_usdcny").map(|raw|{
  let result=parse(raw).and_then(|h|{
   if h.currency!=source.currency { if let Err(e)=&fx{return Err(format!("汇率来源无效：{e}"))} }
   let conversion=if h.currency!=source.currency{fx.as_ref().ok().and_then(|f|f.as_ref())}else{None};
   reported::compare(source,selected,&h,conversion)
  });
  result.unwrap_or_else(|issue|Comparison{reported_daily:None,principal_points:vec![],id:raw.id.clone(),currency:source.currency.clone(),timezone:String::new(),source:String::new(),price_return:true,points:vec![],daily_points:vec![],issue:Some(issue)})
 }).collect())
}

/// Attach lifetime capital comparison without cropping its origin to the chart window.
pub(super) fn add_principal(comparisons:&mut [Comparison],histories:&[RawHistory],basis:&nanfeng_core::account_analysis::principal::Basis,observations:&[nanfeng_core::account_analysis::calendar::PrincipalObservation]) {
    use nanfeng_core::account_analysis::benchmarks::{parse,compare_principal,PrincipalPoint};
    let fx=histories.iter().find(|h|h.id=="fx_usdcny").and_then(|h|parse(h).ok());
    for comparison in comparisons {
        let result=histories.iter().find(|h|h.id==comparison.id).ok_or_else(||"本金基准来源缺失".to_owned()).and_then(parse).and_then(|h|compare_principal(basis,observations,&h,fx.as_ref()));
        comparison.principal_points=match result {Ok(points)=>points,Err(issue)=>observations.iter().map(|o|PrincipalPoint{at_ms:o.at_ms,origin_ms:basis.from_ms,principal:None,rate:None,lead_pp:None,quote_ms:None,issue:Some(issue.clone())}).collect()};
    }
}

pub(super) fn add_principal_many(comparisons:&mut[Comparison],histories:&[RawHistory],parts:&[(nanfeng_core::account_analysis::principal::Basis,Vec<nanfeng_core::account_analysis::calendar::PrincipalObservation>)],actual:&[nanfeng_core::account_analysis::calendar::PrincipalObservation]) {
 use nanfeng_core::account_analysis::benchmarks::{parse,compare_principal,combine_principal};
 let fx=histories.iter().find(|h|h.id=="fx_usdcny").and_then(|h|parse(h).ok());
 for comparison in comparisons {let result=histories.iter().find(|h|h.id==comparison.id).ok_or_else(||"指数来源缺失".to_owned()).and_then(parse).and_then(|h|parts.iter().map(|(basis,own)|compare_principal(basis,own,&h,fx.as_ref())).collect::<Result<Vec<_>,_>>()).and_then(|p|combine_principal(&p,actual));if let Ok(points)=result{comparison.principal_points=points;}}
}
