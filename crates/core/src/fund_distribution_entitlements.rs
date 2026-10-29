//! Independent distribution rights. No future confirmation is a source of entitlement.
use crate::{decimal::DecimalValue as D, fund_orders::MAX_TIME_MS, identity::valid_id};
use serde::{Serialize, Deserialize};
use std::collections::BTreeMap;
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Identity { pub owner:String, pub account:String, pub catalog:String, pub fund:String }
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rights {
    pub distribution_ref:String, pub currency:String, pub amount:D,
    #[serde(with="crate::integer_text")] pub effective_ms:i64,
    pub fee:D, pub tax:D,
    #[serde(default, with="optional_time", skip_serializing_if="Option::is_none")] pub fee_effective_ms:Option<i64>,
    #[serde(default, with="optional_time", skip_serializing_if="Option::is_none")] pub tax_effective_ms:Option<i64>,
    pub source:String,
}
mod optional_time {
    use serde::{Serialize,Deserialize,Serializer,Deserializer};
    pub fn serialize<S:Serializer>(v:&Option<i64>,s:S)->Result<S::Ok,S::Error>{v.map(|x|x.to_string()).serialize(s)}
    pub fn deserialize<'de,D:Deserializer<'de>>(d:D)->Result<Option<i64>,D::Error>{Option::<String>::deserialize(d)?.map(|s|s.parse().map_err(serde::de::Error::custom)).transpose()}
}
impl Rights {
    pub fn economic_eq(&self,other:&Self)->bool{
        self.distribution_ref==other.distribution_ref && self.currency==other.currency && self.amount==other.amount
            && self.effective_ms==other.effective_ms && self.fee==other.fee && self.tax==other.tax
            && self.fee_effective_ms==other.fee_effective_ms && self.tax_effective_ms==other.tax_effective_ms
    }
    pub fn validate(&self,published:i64)->Result<(),String>{
        let zero="0".parse::<D>().unwrap();
        if self.distribution_ref.trim().is_empty() || self.distribution_ref.len()>200 || self.source.trim().is_empty()
            || self.source.len()>2000 || self.currency.len()!=3 || !self.currency.bytes().all(|b|b.is_ascii_uppercase())
            || !self.amount.is_positive() || (self.fee!=zero && !self.fee.is_positive()) || (self.tax!=zero && !self.tax.is_positive()) || self.effective_ms<0 || self.effective_ms>published || published>MAX_TIME_MS {
            return Err("distribution_original_fields_invalid".into())
        }
        for(amount,time)in[(self.fee,self.fee_effective_ms),(self.tax,self.tax_effective_ms)] {
            if (amount==zero && time.is_some()) || (amount!=zero && time.is_none())
                || time.is_some_and(|t|t<self.effective_ms || t>published){return Err("distribution_actual_cost_time_invalid".into())}
        }
        if !self.net_at(published)?.is_positive(){return Err("distribution_net_invalid".into())} Ok(())
    }
    pub fn net_at(&self,at:i64)->Result<D,String>{
        let mut value=self.amount;
        for(amount,time)in[(self.fee,self.fee_effective_ms),(self.tax,self.tax_effective_ms)] {
            if time.is_some_and(|t|t<=at){value=value.checked_sub_exact(amount).map_err(|e|e.to_string())?}
        } Ok(value)
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Publication {
    pub identity:Identity, pub rights:Rights,
    #[serde(default,skip_serializing_if="Option::is_none")] pub cost_events:Option<Vec<CostEvent>>,
    #[serde(default, skip_serializing_if="Option::is_none")] pub supersedes_original_id:Option<String>,
    #[serde(with="crate::integer_text")] pub published_ms:i64,
    #[serde(with="crate::integer_text")] pub known_ms:i64,
    #[serde(with="crate::integer_text")] pub seq:i64,
    pub receipt_id:String, pub original_id:String, pub original_sha256:String,pub statement_id:String,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Consumption {
    pub identity:Identity, pub distribution_ref:String, pub currency:String, pub net:D,
    pub confirmation_ms:i64, pub known_ms:i64, pub order_id:String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Pending {pub publication:Publication,pub supporting_publications:Vec<Publication>,pub amount:D}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Evaluation {pub amount:D,pub pending:Vec<Pending>,pub consumed:Vec<String>}
/// Immutable actual cost entries. A reversal credits one exact prior debit once;
/// a correction is a separate debit with a new source event ID.
#[derive(Clone,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CostEvent {
    pub event_id:String,pub kind:String,pub amount:D,
    #[serde(with="crate::integer_text")] pub effective_ms:i64,
    #[serde(default,skip_serializing_if="Option::is_none")] pub reverses:Option<String>,
}
pub fn cost_totals_at(events:&[CostEvent],at:i64)->Result<(D,D),String>{
    let zero="0".parse::<D>().unwrap();let(mut fee,mut tax)=(zero,zero);
    for event in events.iter().filter(|e|e.effective_ms<=at){
        let total=match event.kind.as_str(){"fee"=>&mut fee,"tax"=>&mut tax,_=>return Err("distribution_cost_kind_invalid".into())};
        *total=if event.reverses.is_some(){total.checked_sub_exact(event.amount)}else{total.checked_add_exact(event.amount)}.map_err(|_|"distribution_cost_decimal_limit")?;
    }
    if (fee!=zero&&!fee.is_positive())||(tax!=zero&&!tax.is_positive()){return Err("distribution_cost_balance_invalid".into())}
    Ok((fee,tax))
}
/// Validate complete source snapshots without modifying legacy v1/v2 resolution.
/// Callers must bind event snapshots to the exact original, owner and publication.
pub fn validate_cost_events(previous:&[CostEvent],events:&[CostEvent],rights:&Rights,published:i64)->Result<(),String>{
    rights.validate(published)?;
    if !events.starts_with(previous){return Err("distribution_cost_event_history_changed".into())}
    let mut seen=BTreeMap::<&str,&CostEvent>::new();let mut reversed=std::collections::BTreeSet::new();
    for e in events {
        if e.event_id.trim().is_empty()||e.event_id.len()>200||!matches!(e.kind.as_str(),"fee"|"tax")||!e.amount.is_positive()
            ||e.effective_ms<rights.effective_ms||e.effective_ms>published||seen.contains_key(e.event_id.as_str()) {return Err("distribution_cost_event_invalid".into())}
        if let Some(id)=&e.reverses {
            let target=seen.get(id.as_str()).ok_or("distribution_cost_reversal_target_missing")?;
            if target.reverses.is_some()||target.kind!=e.kind||target.amount!=e.amount||target.effective_ms>e.effective_ms||!reversed.insert(id.as_str()){return Err("distribution_cost_reversal_invalid".into())}
        }
        seen.insert(&e.event_id,e);
    }
    let zero="0".parse::<D>().unwrap();
    for at in events.iter().map(|e|e.effective_ms).chain(std::iter::once(published)) {
        let(fee,tax)=cost_totals_at(events,at)?;
        let net=rights.amount.checked_sub_exact(fee).and_then(|v|v.checked_sub_exact(tax)).map_err(|_|"distribution_cost_decimal_limit")?;
        if !net.is_positive(){return Err("distribution_cost_net_invalid".into())}
    }
    let(fee,tax)=cost_totals_at(events,published)?;
    let last=|kind:&str,total:D|if total==zero{None}else{events.iter().filter(|e|e.kind==kind).map(|e|e.effective_ms).max()};
    if fee!=rights.fee||tax!=rights.tax||last("fee",fee)!=rights.fee_effective_ms||last("tax",tax)!=rights.tax_effective_ms{return Err("distribution_cost_snapshot_mismatch".into())}
    Ok(())
}
/// Resolve immutable reviewed source revisions, preserving every supporting original.
pub fn resolve<'a>(sources:&[&'a Publication])->Result<&'a Publication,String>{
    let mut ordered=sources.to_vec();ordered.sort_by_key(|p|p.seq);
    let mut latest:Option<&Publication>=None;let mut seen:BTreeMap<&str,&Publication>=BTreeMap::new();
    for p in ordered {
        if seen.insert(&p.original_id,p).is_some(){return Err("distribution_original_republished".into())}
        if let Some(previous)=p.supersedes_original_id.as_ref(){
            let parent=seen.get(previous.as_str()).copied().ok_or("distribution_cost_parent_missing")?;
            let old=latest.ok_or("distribution_cost_parent_missing")?;
            if parent.seq>=p.seq || parent.known_ms>p.known_ms || parent.published_ms>p.published_ms
                || parent.identity!=p.identity || !parent.rights.economic_eq(&old.rights)
                || old.rights.amount!=p.rights.amount || old.rights.effective_ms!=p.rights.effective_ms
                || old.rights.currency!=p.rights.currency || old.rights.distribution_ref!=p.rights.distribution_ref {
                return Err("distribution_cost_chain_conflict".into())
            }
            if let Some(events)=&p.cost_events {
                if parent.cost_events!=old.cost_events{return Err("distribution_cost_parent_history_conflict".into())}
                let previous=if let Some(events)=&old.cost_events{events.clone()}else{
                    let mut seed=vec![];
                    for(kind,amount,time)in[("fee",old.rights.fee,old.rights.fee_effective_ms),("tax",old.rights.tax,old.rights.tax_effective_ms)] {
                        if let Some(at)=time {
                            let source=seen.values().filter(|v|v.seq<p.seq&&match kind{"fee"=>v.rights.fee==amount&&v.rights.fee_effective_ms==Some(at),_=>v.rights.tax==amount&&v.rights.tax_effective_ms==Some(at)}).min_by_key(|v|v.seq).ok_or("distribution_cost_seed_missing")?;
                            seed.push(CostEvent{event_id:format!("{}:{kind}",source.original_id),kind:kind.into(),amount,effective_ms:at,reverses:None});
                        }
                    }
                    seed.sort_by_key(|e|e.effective_ms);seed
                };
                validate_cost_events(&previous,events,&p.rights,p.published_ms)?;
            }else{
                if old.cost_events.is_some(){return Err("distribution_cost_event_history_changed".into())}
                let zero="0".parse::<D>().unwrap();
                for(a,ta,b,tb)in[(old.rights.fee,old.rights.fee_effective_ms,p.rights.fee,p.rights.fee_effective_ms),(old.rights.tax,old.rights.tax_effective_ms,p.rights.tax,p.rights.tax_effective_ms)] {
                    if a!=zero && (a!=b || ta!=tb){return Err("distribution_actual_cost_changed".into())}
                }
            }
            latest=Some(p);
        }else if latest.is_some() {
            // A second independent v1 original may support an already published snapshot.
            if !seen.values().any(|v|v.seq<p.seq && v.rights.economic_eq(&p.rights)) {
                return Err("distribution_duplicate_conflict".into())
            }
        }else{if let Some(events)=&p.cost_events{validate_cost_events(&[],events,&p.rights,p.published_ms)?;}latest=Some(p)}
    }
    latest.ok_or("distribution_source_missing".into())
}
pub fn evaluate(identity:&Identity,currency:&str,publications:&[Publication],consumptions:&[Consumption],at:i64,known:i64,end:i64)->Result<Evaluation,String>{
    if ![&identity.owner,&identity.account,&identity.catalog,&identity.fund].into_iter().all(|v|valid_id(v))
        || at<0 || known<0 || at>MAX_TIME_MS || known>MAX_TIME_MS || end<0{return Err("distribution_query_invalid".into())}
    let mut selected:BTreeMap<String,Vec<&Publication>>=BTreeMap::new();
    for p in publications {
        p.rights.validate(p.published_ms)?;
        if p.seq<=0 || p.known_ms<p.published_ms || p.known_ms>MAX_TIME_MS{return Err("distribution_publication_invalid".into())}
        if &p.identity!=identity || p.seq>end || p.known_ms>known || p.published_ms>known || p.rights.effective_ms>at{continue}
        if p.rights.currency!=currency{return Err("distribution_currency_conflict".into())}
        let sources=selected.entry(p.rights.distribution_ref.clone()).or_default();
        sources.push(p);
    }
    let mut pending=vec![];let mut consumed=vec![];let mut amount="0".parse::<D>().unwrap();
    for(reference,sources)in selected {
        let p=resolve(&sources)?;
        let matching=consumptions.iter().filter(|c|&c.identity==identity && c.distribution_ref==reference && c.known_ms<=known && c.confirmation_ms<=at).collect::<Vec<_>>();
        if matching.len()>1{return Err("distribution_consumed_twice".into())}
        if let Some(c)=matching.first(){
            if c.currency!=currency || c.confirmation_ms<p.rights.effective_ms || c.net!=p.rights.net_at(c.confirmation_ms)?
                || p.cost_events.as_ref().is_some_and(|events|events.iter().any(|e|e.effective_ms>c.confirmation_ms))
                || p.rights.fee_effective_ms.is_some_and(|t|t>c.confirmation_ms) || p.rights.tax_effective_ms.is_some_and(|t|t>c.confirmation_ms){return Err("distribution_confirmation_conflict".into())}
            consumed.push(c.order_id.clone());
        }else{
            let value=if let Some(events)=&p.cost_events{let(fee,tax)=cost_totals_at(events,at)?;p.rights.amount.checked_sub_exact(fee).and_then(|v|v.checked_sub_exact(tax)).map_err(|e|e.to_string())?}else{p.rights.net_at(at)?};amount=amount.checked_add_exact(value).map_err(|e|e.to_string())?;
            pending.push(Pending{publication:p.clone(),supporting_publications:sources.into_iter().cloned().collect(),amount:value});
        }
    } Ok(Evaluation{amount,pending,consumed})
}
