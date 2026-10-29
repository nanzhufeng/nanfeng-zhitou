use nanfeng_core::{decimal::DecimalValue as D,distribution_endpoint_factors as f,fund_distribution_entitlements as e,fx_reporting::{Conversion,ConversionRequest,ConversionStatus},research::bytes_hash};
fn d(s:&str)->D{s.parse().unwrap()}
fn fixture()->f::Input{
 let identity=e::Identity{owner:format!("{:032x}",1),account:format!("{:032x}",2),catalog:format!("{:032x}",3),fund:format!("{:032x}",4)};
 let mut originals=vec![];let mut events=vec![];
 for(n,at,fee,tax,fee_at,tax_at,event)in[
  (101,225,"0","0",None,None,None),
  (102,230,"1","0",Some("230"),None,None),
  (301,238,"3","0",Some("238"),None,Some(serde_json::json!({"event_id":"fee-2","kind":"fee","amount":"2","effective_ms":"238"}))),
  (302,240,"3","2",Some("238"),Some("240"),Some(serde_json::json!({"event_id":"tax-1","kind":"tax","amount":"2","effective_ms":"240"}))),
  (303,246,"1","2",Some("246"),Some("240"),Some(serde_json::json!({"event_id":"reverse-fee-2","kind":"fee","amount":"2","effective_ms":"246","reverses":"fee-2"}))),
  (304,248,"2.5","2",Some("248"),Some("240"),Some(serde_json::json!({"event_id":"correct-fee","kind":"fee","amount":"1.5","effective_ms":"248"}))),
 ]{
  if n==301{events.push(serde_json::json!({"event_id":format!("{:032x}:fee",102),"kind":"fee","amount":"1","effective_ms":"230"}));}
  if let Some(event)=event{events.push(event);}
  let mut rights=serde_json::json!({"distribution_ref":"actual","currency":"USD","amount":"28","effective_ms":"225","fee":fee,"tax":tax,"source":"independent source"});
  if let Some(at)=fee_at{rights["fee_effective_ms"]=serde_json::json!(at)}if let Some(at)=tax_at{rights["tax_effective_ms"]=serde_json::json!(at)}
  let parent=originals.last().map(|p:&f::OriginalProof|p.publication.original_id.clone());
  let mut body=serde_json::json!({"version":if n==101{1}else if n==102{2}else{3},"account_reference":identity.account,"catalog":identity.catalog,"fund":identity.fund,"rights":rights});
  if let Some(p)=&parent{body["supersedes_original_id"]=serde_json::json!(p)}
  if n>=301{body["cost_events"]=serde_json::json!(events)}
  let document=serde_json::to_vec(&body).unwrap();
  let publication=e::Publication{identity:identity.clone(),rights:serde_json::from_value(rights).unwrap(),cost_events:if n>=301{Some(serde_json::from_value(serde_json::json!(events)).unwrap())}else{None},supersedes_original_id:parent,published_ms:at,known_ms:at,seq:originals.len() as i64+1,receipt_id:format!("receipt-{n}"),original_id:format!("{n:032x}"),original_sha256:bytes_hash(&document),statement_id:"statement".into()};
  originals.push(f::OriginalProof{publication,document});
 }
 f::Input{identity,opening_end:6,closing_end:6,originals,consumptions:vec![],events:vec![]}
}
fn converted(input:&mut f::Input,from:i64,to:i64,eur:bool){
 let chain=input.originals.iter().map(|p|&p.publication).collect::<Vec<_>>();
 input.events=f::planned_events_v7(&chain,from,to).unwrap().into_iter().map(|p|{
  let rate=if eur{match p.at_ms{225=>d("0.82"),230=>d("0.83"),238=>d("0.84"),240=>d("0.85"),246=>d("0.86"),248=>d("0.87"),_=>unreachable!()}}else{d("1")};
  let conversion=Conversion{request:ConversionRequest{owner:input.identity.owner.clone(),base:"USD".into(),quote:if eur{"EUR"}else{"USD"}.into(),amount:p.amount,at_ms:p.at_ms,known_ms:249,max_age_ms:1000},native_amount:p.amount,amount:Some(p.amount.checked_mul_lossless(rate).unwrap()),rate:if eur{Some(rate)}else{None},status:if eur{ConversionStatus::Direct}else{ConversionStatus::NativeCurrency},observation_ids:if eur{vec![format!("fx-{}",p.at_ms)]}else{vec![]},context_ids:if eur{vec![format!("context-{}",p.at_ms)]}else{vec![]},currency_path:vec![],legs:vec![],issue:None};
  f::Event{distribution_ref:p.distribution_ref,original_id:p.original_id,kind:p.kind,amount:p.amount,at_ms:p.at_ms,conversion,event_id:Some(p.event_id),original_sha256:Some(p.original_sha256),reverses:p.reverses}
 }).collect();
}
#[test]
fn independent_event_dates_fx_and_earliest_source_preserve_pending_conservation(){
 let mut input=fixture();converted(&mut input,200,249,true);
 let split=f::calculate_v7(&input,"USD","EUR",200,249,249,d("0.9")).unwrap();
 assert_eq!(split.opening_pending,d("0"));assert_eq!(split.closing_pending,d("23.5"));
 assert_eq!(split.dividend,d("22.96"));assert_eq!(split.fee,d("-2.095"));assert_eq!(split.tax,d("-1.7"));assert_eq!(split.carry,d("1.985"));
 assert_eq!(split.dividend.checked_add_exact(split.fee).unwrap().checked_add_exact(split.tax).unwrap().checked_add_exact(split.carry).unwrap(),d("21.15"));
 assert_eq!(input.events[1].original_id,format!("{:032x}",102));assert_eq!(input.events[2].original_id,format!("{:032x}",301));assert_eq!(input.events[4].original_id,format!("{:032x}",303));
 assert!(f::calculate(&input,"USD","EUR",200,249,249,d("0.9")).is_err(),"v6 cannot interpret v3 source events");
 for mutation in 0..5{let mut bad=input.clone();match mutation{0=>bad.events[2].original_id=bad.originals[5].publication.original_id.clone(),1=>bad.events[2].original_sha256=Some(bad.originals[5].publication.original_sha256.clone()),2=>bad.events[4].reverses=None,3=>bad.events[4].at_ms=248,_=>bad.events.push(bad.events[4].clone())};assert!(f::calculate_v7(&bad,"USD","EUR",200,249,249,d("0.9")).is_err(),"source/event mutation {mutation}");}
 converted(&mut input,241,247,false);let split=f::calculate_v7(&input,"USD","USD",241,247,249,d("1")).unwrap();assert_eq!(split.opening_pending,d("23"));assert_eq!(split.closing_pending,d("25"));assert_eq!(split.fee,d("2"));assert_eq!(split.tax,d("0"));
}
#[test]
fn equal_cumulative_rights_cannot_skip_a_distinct_parent_event_history(){
 let input=fixture();let root=input.originals[0].publication.clone();let mut zero=root.clone();zero.seq=2;zero.original_id="zero-cost-history".into();zero.supersedes_original_id=Some(root.original_id.clone());zero.published_ms=230;zero.known_ms=230;
 zero.cost_events=Some(vec![e::CostEvent{event_id:"debit".into(),kind:"fee".into(),amount:d("1"),effective_ms:230,reverses:None},e::CostEvent{event_id:"reverse".into(),kind:"fee".into(),amount:d("1"),effective_ms:230,reverses:Some("debit".into())}]);
 assert!(e::resolve(&[&root,&zero]).is_ok());let mut next=zero.clone();next.seq=3;next.original_id="next".into();next.published_ms=240;next.known_ms=240;
 next.cost_events.as_mut().unwrap().push(e::CostEvent{event_id:"new-fee".into(),kind:"fee".into(),amount:d("1"),effective_ms:240,reverses:None});next.rights.fee=d("1");next.rights.fee_effective_ms=Some(240);
 assert_eq!(e::resolve(&[&root,&zero,&next]).unwrap_err(),"distribution_cost_parent_history_conflict");next.supersedes_original_id=Some(zero.original_id.clone());assert!(e::resolve(&[&root,&zero,&next]).is_ok());
}
