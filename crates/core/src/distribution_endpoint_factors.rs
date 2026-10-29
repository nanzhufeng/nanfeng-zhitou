//! Independent pending assets and internal consumption. No confirmation supplies entitlement.
use crate::{decimal::DecimalValue as D,fund_distribution_entitlements as e,fx_reporting::{Conversion,ConversionStatus}};
use serde::{Serialize,Deserialize};
use std::collections::{BTreeMap,BTreeSet};
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct OriginalProof{pub publication:e::Publication,pub document:Vec<u8>}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct ConsumptionProof{pub consumption:e::Consumption,pub shares:D,pub nav:D,pub confirmation_id:String,pub source:String}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Event{pub distribution_ref:String,pub original_id:String,pub kind:String,pub amount:D,pub at_ms:i64,pub conversion:Conversion,
    #[serde(default,skip_serializing_if="Option::is_none")]pub event_id:Option<String>,
    #[serde(default,skip_serializing_if="Option::is_none")]pub original_sha256:Option<String>,
    #[serde(default,skip_serializing_if="Option::is_none")]pub reverses:Option<String>}
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
pub struct Input{pub identity:e::Identity,pub opening_end:i64,pub closing_end:i64,pub originals:Vec<OriginalProof>,pub consumptions:Vec<ConsumptionProof>,pub events:Vec<Event>}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Wire{version:u32,account_reference:String,catalog:String,fund:String,rights:e::Rights,#[serde(default)]supersedes_original_id:Option<String>,#[serde(default)]cost_events:Option<Vec<e::CostEvent>>}
/// Source-bound event specification, before any report-currency conversion.
pub struct PlannedEvent{pub distribution_ref:String,pub original_id:String,pub original_sha256:String,pub event_id:String,pub kind:String,pub amount:D,pub at_ms:i64,pub reverses:Option<String>}
pub fn planned_events_v7(chain:&[&e::Publication],from:i64,to:i64)->Result<Vec<PlannedEvent>,String>{
    let latest=e::resolve(chain)?;let mut out=vec![];
    let source_for=|kind:&str,amount:D,at:i64|chain.iter().copied().filter(|p|match kind{"gross"=>p.rights.amount==amount&&p.rights.effective_ms==at,"fee"=>p.rights.fee==amount&&p.rights.fee_effective_ms==Some(at),_=>p.rights.tax==amount&&p.rights.tax_effective_ms==Some(at)}).min_by_key(|p|p.seq).ok_or("mixed_distribution_cost_source_missing".to_string());
    let mut push=|source:&e::Publication,id:String,kind:&str,amount:D,at:i64,reverses:Option<String>|{if at>from&&at<=to{out.push(PlannedEvent{distribution_ref:latest.rights.distribution_ref.clone(),original_id:source.original_id.clone(),original_sha256:source.original_sha256.clone(),event_id:id,kind:kind.into(),amount,at_ms:at,reverses});}};
    let gross=source_for("gross",latest.rights.amount,latest.rights.effective_ms)?;push(gross,format!("{}:gross",gross.original_id),"gross",latest.rights.amount,latest.rights.effective_ms,None);
    if let Some(events)=&latest.cost_events{
        for event in events{
            // Legacy seed belongs to the earliest original that introduced its
            // economics; appended entries belong to their first full snapshot.
            let seed=chain.iter().copied().filter(|p|p.cost_events.is_none()&&event.reverses.is_none()&&event.event_id==format!("{}:{}",p.original_id,event.kind)&&match event.kind.as_str(){"fee"=>p.rights.fee==event.amount&&p.rights.fee_effective_ms==Some(event.effective_ms),_=>p.rights.tax==event.amount&&p.rights.tax_effective_ms==Some(event.effective_ms)}).min_by_key(|p|p.seq);
            let source=seed.or_else(||chain.iter().copied().filter(|p|p.cost_events.as_ref().is_some_and(|events|events.contains(event))).min_by_key(|p|p.seq)).ok_or("mixed_distribution_cost_source_missing")?;
            push(source,event.event_id.clone(),&event.kind,event.amount,event.effective_ms,event.reverses.clone());
        }
    }else{for(kind,amount,time)in[("fee",latest.rights.fee,latest.rights.fee_effective_ms),("tax",latest.rights.tax,latest.rights.tax_effective_ms)]{if let Some(at)=time{let source=source_for(kind,amount,at)?;push(source,format!("{}:{kind}",source.original_id),kind,amount,at,None);}}}
    Ok(out)
}
pub struct Split{pub opening_pending:D,pub closing_pending:D,pub consumed:D,pub shares:D,pub dividend:D,pub fee:D,pub tax:D,pub carry:D}
pub fn calculate(input:&Input,currency:&str,report_currency:&str,from:i64,to:i64,known:i64,rb:D)->Result<Split,String>{
    calculate_inner(input,currency,report_currency,from,to,known,rb,false)
}
pub fn calculate_v7(input:&Input,currency:&str,report_currency:&str,from:i64,to:i64,known:i64,rb:D)->Result<Split,String>{
    calculate_inner(input,currency,report_currency,from,to,known,rb,true)
}
fn calculate_inner(input:&Input,currency:&str,report_currency:&str,from:i64,to:i64,known:i64,rb:D,v7:bool)->Result<Split,String>{
    let zero="0".parse::<D>().unwrap();let mut out=Split{opening_pending:zero,closing_pending:zero,consumed:zero,shares:zero,dividend:zero,fee:zero,tax:zero,carry:zero};
    let arithmetic=|r:Result<D,crate::decimal::DecimalOverflow>|r.map_err(|_|"mixed_distribution_decimal_limit".to_string());
    let mut groups=BTreeMap::<String,Vec<&e::Publication>>::new();let mut ids=BTreeSet::new();
    let mut publications=vec![];
    for proof in &input.originals{
        let p=&proof.publication;let wire:Wire=serde_json::from_slice(&proof.document).map_err(|_|"mixed_distribution_original_invalid")?;
        if p.identity!=input.identity || p.rights.currency!=currency || !ids.insert(&p.original_id) || crate::research::bytes_hash(&proof.document)!=p.original_sha256
            || wire.account_reference!=p.identity.account || wire.catalog!=p.identity.catalog || wire.fund!=p.identity.fund || wire.rights!=p.rights
            || wire.supersedes_original_id!=p.supersedes_original_id || wire.cost_events!=p.cost_events
            || !(matches!((wire.version,wire.supersedes_original_id.as_ref(),wire.cost_events.as_ref()),(1,None,None)|(2,Some(_),None)) || v7&&matches!((wire.version,wire.supersedes_original_id.as_ref(),wire.cost_events.as_ref()),(3,Some(_),Some(_))))
            || (!v7&&serde_json::from_slice::<serde_json::Value>(&proof.document).map_err(|_|"mixed_distribution_original_invalid")?.get("cost_events").is_some())
            || p.seq>input.closing_end || p.known_ms>known || p.published_ms>known || p.receipt_id.is_empty() || p.statement_id.is_empty(){return Err("mixed_distribution_original_invalid".into())}
        p.rights.validate(p.published_ms)?;
        groups.entry(p.rights.distribution_ref.clone()).or_default().push(p);publications.push(p.clone());
    }
    let mut consumptions=vec![];let mut confirmations=BTreeSet::new();
    for p in &input.consumptions{
        let c=&p.consumption;
        let source:serde_json::Value=serde_json::from_str(&p.source).map_err(|_|"mixed_distribution_consumption_invalid")?;
        let order=&source["candidate"]["order"];let confirmed=&source["confirmed"];let confirmation=&confirmed["preview"]["confirmation"];let file=&confirmed["preview"]["file"];
        let raw:Vec<u8>=serde_json::from_value(file["raw"].clone()).map_err(|_|"mixed_distribution_consumption_invalid")?;
        let wire:serde_json::Value=serde_json::from_slice(&raw).map_err(|_|"mixed_distribution_consumption_invalid")?;
        let time=|v:&serde_json::Value|v.as_i64().or_else(||v.as_str().and_then(|s|s.parse().ok()));
        let chain=groups.get(&c.distribution_ref).ok_or("mixed_distribution_consumption_source_missing")?;let latest=e::resolve(chain)?;let actual=&wire["distribution_rights"];
        if file["raw_sha256"].as_str()!=Some(crate::research::bytes_hash(&raw).as_str()) || file["wire"]!=wire
            || order["kind"]!=serde_json::to_value(crate::fund_orders::FundOrderKind::ReinvestDividend).map_err(|_|"mixed_distribution_consumption_invalid")? || !order["reverses"].is_null() || confirmed["kind"].as_str()!=Some("confirmed") || file["order_id"].as_str()!=Some(c.order_id.as_str())
            || source["candidate"]["draft"]["distribution_ref"].as_str()!=Some(c.distribution_ref.as_str()) || time(&source["candidate"]["prepared_ms"]).is_none_or(|t|t>known) || time(&order["order_date_ms"])!=Some(c.confirmation_ms)
            || wire["shares"].as_str()!=Some(p.shares.to_string().as_str()) || wire["value"].as_str()!=Some(c.net.to_string().as_str()) || wire["nav"].as_str()!=Some(p.nav.to_string().as_str()) || time(&wire["confirmation_ms"])!=Some(c.confirmation_ms) || time(&wire["nav_ms"])!=Some(c.confirmation_ms) || time(&wire["disclosure_ms"]).is_none_or(|t|t>known)
            || order["id"].as_str()!=Some(c.order_id.as_str()) || order["owner"].as_str()!=Some(input.identity.owner.as_str()) || order["account"].as_str()!=Some(input.identity.account.as_str()) || order["catalog"].as_str()!=Some(input.identity.catalog.as_str()) || order["fund"].as_str()!=Some(input.identity.fund.as_str()) || order["currency"].as_str()!=Some(currency)
            || confirmation["id"].as_str()!=Some(p.confirmation_id.as_str()) || confirmation["order_id"].as_str()!=Some(c.order_id.as_str()) || confirmation["confirmed_shares"].as_str()!=Some(p.shares.to_string().as_str()) || confirmation["confirmed_nav"].as_str()!=Some(p.nav.to_string().as_str()) || confirmation["confirmed_value"].as_str()!=Some(c.net.to_string().as_str())
            || time(&confirmation["confirmation_date_ms"])!=Some(c.confirmation_ms) || time(&confirmed["recorded_ms"])!=Some(c.known_ms) || time(&file["received_ms"]).is_none_or(|t|t>known)
            || file["owner"].as_str()!=Some(input.identity.owner.as_str()) || wire["order_id"].as_str()!=Some(c.order_id.as_str()) || wire["distribution_ref"].as_str()!=Some(c.distribution_ref.as_str())
            || actual["distribution_ref"].as_str()!=Some(c.distribution_ref.as_str()) || actual["currency"].as_str()!=Some(currency) || actual["amount"].as_str()!=Some(latest.rights.amount.to_string().as_str()) || actual["fee"].as_str()!=Some(latest.rights.fee.to_string().as_str()) || actual["tax"].as_str()!=Some(latest.rights.tax.to_string().as_str())
            || time(&actual["effective_ms"])!=Some(latest.rights.effective_ms) || time(&actual["fee_effective_ms"])!=latest.rights.fee_effective_ms || time(&actual["tax_effective_ms"])!=latest.rights.tax_effective_ms {return Err("mixed_distribution_consumption_invalid".into())}
        if c.identity!=input.identity || c.currency!=currency || c.known_ms>known || c.confirmation_ms>to || c.order_id.is_empty()
            || p.confirmation_id.is_empty() || p.source.is_empty() || !confirmations.insert(&p.confirmation_id) || !p.shares.is_positive() || !p.nav.is_positive()
            || p.shares.checked_mul_lossless(p.nav).ok()!=Some(c.net){return Err("mixed_distribution_consumption_invalid".into())}
        consumptions.push(c.clone());
        if c.confirmation_ms>from{out.consumed=arithmetic(out.consumed.checked_add_exact(c.net))?;out.shares=arithmetic(out.shares.checked_add_exact(p.shares))?;}
    }
    out.opening_pending=e::evaluate(&input.identity,currency,&publications,&consumptions,from,known,input.opening_end)?.amount;
    out.closing_pending=e::evaluate(&input.identity,currency,&publications,&consumptions,to,known,input.closing_end)?.amount;
    let mut expected=BTreeMap::new();let mut gross=zero;let mut fees=zero;let mut taxes=zero;
    for(reference,chain)in &groups{
        let latest=e::resolve(chain)?;
        if v7{
            for event in planned_events_v7(chain,from,to)?{
                let signed=if event.reverses.is_some(){arithmetic(zero.checked_sub_exact(event.amount))?}else{event.amount};
                match event.kind.as_str(){"gross"=>gross=arithmetic(gross.checked_add_exact(signed))?,"fee"=>fees=arithmetic(fees.checked_add_exact(signed))?,_=>taxes=arithmetic(taxes.checked_add_exact(signed))?}
                expected.insert((reference.clone(),event.kind.clone(),event.event_id.clone()),(event.amount,event.at_ms,event.original_id,event.original_sha256,event.reverses));
            }
            continue;
        }
        for(kind,amount,time)in[("gross",latest.rights.amount,Some(latest.rights.effective_ms)),("fee",latest.rights.fee,latest.rights.fee_effective_ms),("tax",latest.rights.tax,latest.rights.tax_effective_ms)]{
            if let Some(at)=time.filter(|at|*at>from&&*at<=to){
                let original=chain.iter().filter(|p|match kind{"gross"=>p.rights.amount==amount,"fee"=>p.rights.fee==amount&&p.rights.fee_effective_ms==Some(at),_=>p.rights.tax==amount&&p.rights.tax_effective_ms==Some(at)}).min_by_key(|p|p.seq).ok_or("mixed_distribution_cost_source_missing")?;
                expected.insert((reference.clone(),kind.to_string(),String::new()),(amount,at,original.original_id.clone(),String::new(),None));
                match kind{"gross"=>gross=arithmetic(gross.checked_add_exact(amount))?,"fee"=>fees=arithmetic(fees.checked_add_exact(amount))?,_=>taxes=arithmetic(taxes.checked_add_exact(amount))?}
            }
        }
    }
    let mut seen=BTreeSet::new();
    for event in &input.events{
        let key=(event.distribution_ref.clone(),event.kind.clone(),if v7{event.event_id.clone().ok_or("mixed_distribution_event_invalid")?}else{String::new()});let c=&event.conversion;
        if (!v7&&(event.event_id.is_some()||event.original_sha256.is_some()||event.reverses.is_some())) || !seen.insert(key.clone()) || expected.get(&key)!=Some(&(event.amount,event.at_ms,event.original_id.clone(),if v7{event.original_sha256.clone().ok_or("mixed_distribution_event_invalid")?}else{String::new()},event.reverses.clone())){return Err("mixed_distribution_event_invalid".into())}
        let rate=if currency==report_currency{Some("1".parse::<D>().unwrap())}else{c.rate};
        if c.request.owner!=input.identity.owner || c.request.base!=currency || c.request.quote!=report_currency || c.request.at_ms!=event.at_ms || c.request.known_ms!=known
            || c.request.amount!=event.amount || c.native_amount!=event.amount || c.issue.is_some() || rate.is_none_or(|v|!v.is_positive()) || event.amount.checked_mul_lossless(rate.unwrap()).ok()!=c.amount
            || (currency!=report_currency&&(c.status!=ConversionStatus::Direct||c.observation_ids.len()!=1||c.context_ids.len()!=1||c.observation_ids[0].is_empty()||c.context_ids[0].is_empty()||c.currency_path.len()>2||!c.legs.is_empty()))
            || (currency==report_currency&&(c.status!=ConversionStatus::NativeCurrency||c.rate.is_some_and(|v|v!="1".parse::<D>().unwrap())||!c.observation_ids.is_empty()||!c.context_ids.is_empty()||!c.currency_path.is_empty()||!c.legs.is_empty())){return Err("mixed_distribution_fx_invalid".into())}
        let mut converted=c.amount.unwrap();let mut carry=arithmetic(event.amount.checked_mul_lossless(arithmetic(rb.checked_sub_exact(rate.unwrap()))?))?;
        if event.reverses.is_some(){converted=arithmetic(zero.checked_sub_exact(converted))?;carry=arithmetic(zero.checked_sub_exact(carry))?;}
        match event.kind.as_str(){"gross"=>{out.dividend=arithmetic(out.dividend.checked_add_exact(converted))?;out.carry=arithmetic(out.carry.checked_add_exact(carry))?},"fee"=>{out.fee=arithmetic(out.fee.checked_sub_exact(converted))?;out.carry=arithmetic(out.carry.checked_sub_exact(carry))?},"tax"=>{out.tax=arithmetic(out.tax.checked_sub_exact(converted))?;out.carry=arithmetic(out.carry.checked_sub_exact(carry))?},_=>return Err("mixed_distribution_event_invalid".into())}
    }
    if seen.len()!=expected.len() || arithmetic(out.opening_pending.checked_add_exact(gross).and_then(|v|v.checked_sub_exact(fees)).and_then(|v|v.checked_sub_exact(taxes)).and_then(|v|v.checked_sub_exact(out.consumed)))?!=out.closing_pending{return Err("mixed_distribution_pending_identity_failed".into())}
    Ok(out)
}
