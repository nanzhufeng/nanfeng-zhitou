use nanfeng_core::{corporate_action_sources::*,corporate_actions::*};
fn id(n:u32)->String{format!("{n:032x}")}
fn fixture()->(Context,Input){let c=Context{id:id(1),owner:id(2),catalog:id(3),instrument:id(4),listing:id(5),revision:1,currency:"USD".into(),received_ms:1000};let events=vec![Event{event_key:"dividend".into(),kind:CorporateActionKind::CashDividend,state:CorporateActionState::Pending,terms:CorporateActionTerms{ratio_numerator:None,ratio_denominator:None,cash_per_unit:Some("10".parse().unwrap()),cash_in_lieu_per_fractional_successor_unit:None,successor_instrument:None,successors:vec![]},effective_ms:200,order:1,date_basis:DateBasis::ExEntitlement,payment_ms:Some(210),cash_currency:Some("USD".into())},Event{event_key:"split".into(),kind:CorporateActionKind::Split,state:CorporateActionState::Pending,terms:CorporateActionTerms{ratio_numerator:Some("2".parse().unwrap()),ratio_denominator:Some("1".parse().unwrap()),cash_per_unit:None,cash_in_lieu_per_fractional_successor_unit:None,successor_instrument:None,successors:vec![]},effective_ms:300,order:1,date_basis:DateBasis::CorporateEffective,payment_ms:None,cash_currency:None}];let i=Input{listing:id(5),source:"synthetic-actions".into(),source_namespace:"synthetic-official-event-ids".into(),version:"1".into(),from_ms:100,to_ms:400,coverage:Coverage::Complete,raw:serde_json::to_vec(&File{events}).unwrap(),reason:"Confirm declared source only".into()};(c,i)}
#[test]
fn legacy_native_frozen_source_retains_original_raw_hash_and_exact_body(){
 let original=include_str!("fixtures/corporate-legacy-native-sd-body.json");
 assert_eq!(nanfeng_core::research::bytes_hash(original.as_bytes()),"d179d3b4c5f47fb377f45fb0c2e8f9a072a17c6371fef195be0352331ae6f633");
 let body:Body=serde_json::from_str(original).unwrap();
 assert_eq!(body.raw_sha256,nanfeng_core::research::bytes_hash(&body.input.raw));
 check(&body).expect("existing Native archive must still replay");
 assert_eq!(prepare(&body.context,&body.input).unwrap(),body);
 assert_eq!(serde_json::to_value(&body).unwrap(),serde_json::from_str::<serde_json::Value>(original).unwrap());
}
#[test]
fn structured_review_preserves_complete_metadata_with_bounded_object_and_legacy_text_limits(){
 let(c,mut input)=fixture();
 input.reason=format!("{{\"independent_review\":\"{}\"}}","r".repeat(1001));assert_eq!(input.reason.len(),1026);
 let body=prepare(&c,&input).expect("complete structured provenance must fit without deleting review fields");
 assert_eq!(body.input.reason,input.reason);assert_eq!(body.input.raw,input.raw);assert_eq!(prepare(&c,&input).unwrap(),body);
 input.reason=format!("{{\"independent_review\":\"{}\"}}","r".repeat(4071));assert_eq!(input.reason.len(),4096);assert!(prepare(&c,&input).is_ok());
 input.reason=format!("{{\"independent_review\":\"{}\"}}","r".repeat(4072));assert_eq!(input.reason.len(),4097);assert!(prepare(&c,&input).is_err());
 input.reason="r".repeat(1000);assert!(prepare(&c,&input).is_ok());input.reason.push('r');assert!(prepare(&c,&input).is_err());
 for reason in [format!("[\"{}\"]","r".repeat(1022)),format!("\"{}\"","r".repeat(1024)),format!("{{\"incomplete\":\"{}","r".repeat(1026)),format!("{{\n\"independent_review\":\"{}\"}}","r".repeat(1001))]{input.reason=reason;assert!(prepare(&c,&input).is_err());}
}
#[test]
fn source_set_preserves_original_file_and_explicit_dates_without_applying_actions(){let(c,i)=fixture();let b=prepare(&c,&i).unwrap();assert_eq!(b.input.raw,i.raw);assert_eq!(b.events.len(),2);assert_eq!(b.events[0].event.payment_ms,Some(210));assert_eq!(b.events[0].observation.as_ref().unwrap().terms.cash_per_unit.unwrap().to_string(),"10");assert_eq!(b.events[1].observation.as_ref().unwrap().kind,CorporateActionKind::Split);assert_eq!(prepare(&c,&i).unwrap(),b);}
#[test]
fn empty_source_sets_preserve_each_explicit_coverage_state(){let(c,mut i)=fixture();i.raw=br#"{"events":[]}"#.to_vec();for coverage in [Coverage::Complete,Coverage::Partial,Coverage::Unknown]{i.coverage=coverage.clone();let b=prepare(&c,&i).unwrap();assert_eq!(b.input.coverage,coverage);assert_eq!(b.input.raw,i.raw);assert!(b.events.is_empty());}}
#[test]
fn same_currency_missing_payment_keeps_entitlement_but_marks_cash_timing_unknown(){let(c,mut i)=fixture();let mut f:File=serde_json::from_slice(&i.raw).unwrap();f.events[0].payment_ms=None;i.raw=serde_json::to_vec(&f).unwrap();let b=prepare(&c,&i).unwrap();assert_eq!(b.input.raw,i.raw);assert!(b.events[0].observation.is_some());assert_eq!(b.events[0].issues,vec!["payment_time_unknown"]);}
#[test]
fn known_payment_in_foreign_currency_is_not_normalized_as_listing_currency(){let(c,mut i)=fixture();let mut f:File=serde_json::from_slice(&i.raw).unwrap();f.events[0].cash_currency=Some("HKD".into());i.raw=serde_json::to_vec(&f).unwrap();let b=prepare(&c,&i).unwrap();assert_eq!(b.input.raw,i.raw);assert_eq!(b.events[0].event.payment_ms,Some(210));assert!(b.events[0].observation.is_none());assert_eq!(b.events[0].issues,vec!["cash_currency_unknown_or_not_representable_by_canonical_terms"]);}
#[test]
fn unknown_date_basis_remains_explicit_even_when_terms_are_normalizable(){let(c,mut i)=fixture();let mut f:File=serde_json::from_slice(&i.raw).unwrap();f.events[0].date_basis=DateBasis::Unknown;i.raw=serde_json::to_vec(&f).unwrap();let b=prepare(&c,&i).unwrap();assert_eq!(b.input.raw,i.raw);assert!(b.events[0].observation.is_some());assert_eq!(b.events[0].issues,vec!["cash_entitlement_date_basis_unknown"]);}
#[test]
fn payment_before_entitlement_is_preserved_as_unresolved_cash_chronology(){let(c,mut i)=fixture();let mut f:File=serde_json::from_slice(&i.raw).unwrap();f.events[0].payment_ms=Some(190);i.raw=serde_json::to_vec(&f).unwrap();let b=prepare(&c,&i).unwrap();assert_eq!(b.input.raw,i.raw);assert!(b.events[0].observation.is_some());assert_eq!(b.events[0].issues,vec!["payment_before_entitlement"]);}
#[test]
fn duplicate_event_keys_order_and_invalid_ranges_or_terms_are_not_silently_normalized(){let(c,i)=fixture();for mode in 0..5{let mut x=i.clone();let mut f:File=serde_json::from_slice(&x.raw).unwrap();match mode{0=>f.events[1].event_key=f.events[0].event_key.clone(),1=>f.events[1].effective_ms=f.events[0].effective_ms,2=>x.to_ms=1001,3=>f.events[0].terms.cash_per_unit=Some("-10".parse().unwrap()),_=>f.events[0].effective_ms=99};x.raw=serde_json::to_vec(&f).unwrap();assert!(prepare(&c,&x).is_err(),"case {mode}");}}

#[test]
fn cross_archive_same_economic_event_links_versions_and_conflicts_are_explicit(){let(c,i)=fixture();let a=prepare(&c,&i).unwrap();let mut next=c.clone();next.id=id(10);next.received_ms=1100;let mut v=i.clone();v.version="2".into();let b=prepare(&next,&v).unwrap();assert_ne!(a.events[0].observation.as_ref().unwrap().id,b.events[0].observation.as_ref().unwrap().id);assert_eq!(a.events[0].economic_key,b.events[0].economic_key);assert!(relations(&[a.clone(),b]).unwrap().iter().all(|r|r.status==RelationStatus::Repeated));let mut f:File=serde_json::from_slice(&v.raw).unwrap();f.events[0].terms.cash_per_unit=Some("11".parse().unwrap());f.events[0].effective_ms=201;v.raw=serde_json::to_vec(&f).unwrap();let b=prepare(&next,&v).unwrap();let r=relations(&[a.clone(),b]).unwrap();assert_eq!(r.iter().find(|r|r.economic_key==a.events[0].economic_key).unwrap().status,RelationStatus::Conflicting);}

#[test]
fn complete_archive_omission_conflicts_but_unknown_coverage_does_not_assert_absence(){let(c,i)=fixture();let a=prepare(&c,&i).unwrap();let mut next=c.clone();next.id=id(10);let mut empty=i.clone();empty.raw=br#"{"events":[]}"#.to_vec();let b=prepare(&next,&empty).unwrap();assert!(relations(&[a.clone(),b]).unwrap().iter().all(|r|r.status==RelationStatus::Conflicting));empty.coverage=Coverage::Unknown;let b=prepare(&next,&empty).unwrap();assert!(relations(&[a,b]).unwrap().iter().all(|r|r.status==RelationStatus::Single));}
