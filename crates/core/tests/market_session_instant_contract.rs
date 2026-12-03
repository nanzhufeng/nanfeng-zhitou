use nanfeng_core::market_sessions::{self as sessions, MarketSessionObservation as Observation, MarketSessionQuery as Query, MarketSessionResolution as Resolution, MarketSessionStatus as Status};
#[path="support/market_intake_fixture.rs"] mod fixture;
fn observation(id:u8, effective_ms:i64, status:Status)->Observation {
 Observation{id:format!("{id:032x}"),catalog:format!("{:032x}",1),listing:format!("{:032x}",2),listing_revision:1,timezone:"America/New_York".into(),utc_offset_minutes:-300,market_date:"2026-01-02".into(),effective_ms,recorded_ms:1769904000000,source:"independent session source".into(),semantic_version:"1".into(),tzdb_ruleset:sessions::CURRENT_TZDB_RULESET.into(),status}
}
#[test]
fn future_same_local_day_cannot_change_earlier_state_and_legacy_is_preserved(){
 let opening=observation(3,1767312000000+52200000,Status::Trading);
 let future=observation(4,1767312000000+61200000,Status::Closed);
 let records=vec![opening.clone(),future];
 let query=Query{catalog:&opening.catalog,listing:&opening.listing,listing_revision:1,timezone:&opening.timezone,utc_offset_minutes:-300,instant_ms:1767312000000+57600000,as_of:1769904000000};
 assert!(matches!(sessions::resolve(&records,query).unwrap(),Resolution::Observed{status:Status::Closed,..}));
 assert!(matches!(sessions::resolve_frozen(&records,query).unwrap(),Resolution::Observed{status:Status::Closed,..}));
 assert!(matches!(sessions::resolve_at_instant(&records,query).unwrap(),Resolution::Observed{status:Status::Trading,..}));
 assert!(matches!(sessions::resolve_at_instant(&records,Query{instant_ms:opening.effective_ms-1,..query}).unwrap(),Resolution::Unknown{..}));
 assert!(matches!(sessions::resolve_at_instant(&records,Query{instant_ms:1767312000000+61200000,..query}).unwrap(),Resolution::Observed{status:Status::Closed,..}));
}
#[test]
fn knowledge_boundary_and_equal_effective_conflict_are_retained(){
 let a=observation(3,1767312000000+52200000,Status::Trading);
 let b=observation(4,a.effective_ms,Status::Closed);
 let query=Query{catalog:&a.catalog,listing:&a.listing,listing_revision:1,timezone:&a.timezone,utc_offset_minutes:-300,instant_ms:a.effective_ms,as_of:a.recorded_ms};
 assert!(matches!(sessions::resolve_at_instant(&[a.clone(),b.clone()],query).unwrap(),Resolution::Conflict{..}));
 assert!(matches!(sessions::resolve_at_instant(&[a.clone(),b],Query{as_of:a.recorded_ms-1,..query}).unwrap(),Resolution::Unknown{..}));
}
#[test]
fn named_iana_session_survives_an_offset_change_inside_its_local_date(){
 use nanfeng_core::market_intake::{self as intake,DataKind,WireObservation,Quality};
 use nanfeng_core::market_prices::{PriceStatus,Interval};
 // Independent UTC boundaries for New York spring-forward and fall-back dates.
 for (date,start,at,before,after) in [("2026-03-08",1772946000000,1772985600000,-300,-240),("2026-11-01",1793505600000,1793552400000,-240,-300)] {
 assert_eq!(sessions::iana_market_date_at(start,"America/New_York").unwrap(),(date.into(),before));
 assert_eq!(sessions::iana_market_date_at(at,"America/New_York").unwrap(),(date.into(),after));
 let mut book=fixture::book();book.listing_versions[0].timezone="America/New_York".into();
 let mut session_req=fixture::input(15200,DataKind::Session);session_req.timezone="America/New_York".into();session_req.utc_offset_minutes=before;session_req.market_date=date.into();session_req.received_ms=at+100;session_req.source.to_ms=at+86400000;
 let mut quote_req=session_req.clone();quote_req.id=fixture::id(15201);quote_req.source.kind=DataKind::Quote;quote_req.utc_offset_minutes=after;
 let rows=vec![fixture::record(&session_req,&WireObservation::Session{effective_ms:start,status:Status::Trading}),fixture::record(&quote_req,&WireObservation::Quote{effective_ms:at,price:Some("12.5".parse().unwrap()),status:PriceStatus::OfficialDelayed,interval:Interval::Tick})];
 let mut query=fixture::query();query.timezone="America/New_York".into();query.utc_offset_minutes=after;query.market_date=date.into();query.target_ms=at;query.known_at_ms=at+100;
 let legacy=intake::preview(&rows,&book,&query).unwrap();let legacy_bytes=serde_json::to_vec(&legacy).unwrap();assert!(legacy.blocked);
 let view=intake::preview_at_instant(&rows,&book,&query).unwrap();
 assert!(!view.blocked,"IANA-valid observation keeps its own effective-time offset");assert_eq!(view.quality,Quality::DeclaredOfficialDelayed);assert_eq!(view.value.unwrap().to_string(),"12.5");assert_eq!(view.version,intake::INSTANT_SESSION_VERSION);assert_ne!(view.input_fingerprint,legacy.input_fingerprint);
 assert_eq!(serde_json::to_vec(&intake::preview(&rows,&book,&query).unwrap()).unwrap(),legacy_bytes);
 }
}
