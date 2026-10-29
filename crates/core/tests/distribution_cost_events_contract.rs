use nanfeng_core::fund_distribution_entitlements::{CostEvent,Rights,cost_totals_at,validate_cost_events};
fn events()->Vec<CostEvent>{serde_json::from_value(serde_json::json!([
 {"event_id":"first-source:fee","kind":"fee","amount":"1","effective_ms":"230"},
 {"event_id":"bank-fee-second","kind":"fee","amount":"2","effective_ms":"238"},
 {"event_id":"bank-tax-first","kind":"tax","amount":"2","effective_ms":"240"},
 {"event_id":"bank-fee-reversal","kind":"fee","amount":"2","effective_ms":"246","reverses":"bank-fee-second"},
 {"event_id":"bank-fee-corrected","kind":"fee","amount":"1.5","effective_ms":"248"}
])).unwrap()}
fn rights()->Rights{serde_json::from_value(serde_json::json!({"distribution_ref":"actual-chain-225","currency":"USD","amount":"28","effective_ms":"225","fee":"2.5","tax":"2","fee_effective_ms":"248","tax_effective_ms":"240","source":"independent immutable cost ledger"})).unwrap()}
#[test]
fn repeated_actual_debits_exact_reversal_and_correction_keep_each_business_cutoff(){
 let events=events();let rights=rights();validate_cost_events(&events[..1],&events,&rights,249).unwrap();
 for(at,fee,tax,net)in[(225,"0","0","28"),(235,"1","0","27"),(239,"3","0","25"),(241,"3","2","23"),(247,"1","2","25"),(249,"2.5","2","23.5")]{
  let(f,t)=cost_totals_at(&events,at).unwrap();assert_eq!(f.to_string(),fee);assert_eq!(t.to_string(),tax);
  assert_eq!(rights.amount.checked_sub_exact(f).unwrap().checked_sub_exact(t).unwrap().to_string(),net);
 }
}
#[test]
fn missing_mutated_duplicate_or_unbound_reversals_and_inexact_snapshots_are_rejected(){
 let old=events();let rights=rights();
 for mutation in 0..9 {
  let mut rows=old.clone();let mut r=rights.clone();
  match mutation{
   0=>{rows.remove(0);},1=>rows[0].amount="2".parse().unwrap(),
   2=>rows.push(rows[3].clone()),3=>rows[3].reverses=Some("missing-bank-event".into()),
   4=>rows[3].amount="1.5".parse().unwrap(),5=>rows[3].kind="tax".into(),
   6=>rows[3].effective_ms=237,7=>r.fee="3".parse().unwrap(),
   _=>rows.push(CostEvent{event_id:"second-reversal".into(),..rows[3].clone()}),
  }
  assert!(validate_cost_events(&old[..1],&rows,&r,249).is_err(),"mutation {mutation}");
 }
}
