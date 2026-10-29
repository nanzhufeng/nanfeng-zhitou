#[path = "../test-support/action_application_fixture.rs"]
mod fixture;
use fixture::*;
use nanfeng_core::{
    action_application::{
        AbandonRightsEntitlement, ApplySuccessorPositionEffect, BindMergerCashReceivableCash,
        BindRightsExerciseCash,
        ConfirmMergerCashReceivable, DeliverSuccessorPosition,
        ExerciseRightsEntitlement,
        RevokeMergerCashReceivable, RevokeMergerCashReceivableCashBinding,
        RevokeRightsEntitlementAbandonment,
        RevokeRightsEntitlementExercise,
        RevokeRightsExerciseCashBinding,
        RevokeRightsEntitlementSale, SellRightsEntitlement,
        RevokeSuccessorPositionDelivery, SuccessorAllocation, SuccessorAllocationFxProof,
        SuccessorPositionEffect, SuccessorPositionRequest, SuccessorFxProof,
    },
    corporate_actions::{CorporateActionKind, SuccessorTerms},
    fx_rates::{FxRateObservation, FxStatus},
    fx_reporting::FxContext,
    market_sessions::MarketSessionStatus,
    events::{Action as CashAction, CashFact, Command as CashCommand, Evidence, NewEvent},
    portfolio_projection::{CostStatus, ProjectionActor},
    securities::InstrumentKind,
    research::fingerprint,
};
use nanfeng_storage::{
    accounts,
    action_application as store,
    events::{append as append_cash, audit_cash_store},
    fx_rates, fx_reporting,
    vault::{DatabaseKey, EncryptedDatabase},
};
#[test]
fn cross_currency_successor_requires_saved_direct_fx_proof() {
    let (dir, mut db) = database();
    let mut input = inputs(); input.trades.truncate(1);
    let action=&mut input.observations[0]; action.kind=CorporateActionKind::MergerAcquisition;
    action.terms.ratio_numerator=Some("3".parse().unwrap()); action.terms.ratio_denominator=Some("2".parse().unwrap()); action.terms.successor_instrument=Some(id(20000));
    prepare_inputs(&mut db,&input);
    let eur=accounts::register_currency(&mut db,&id(15000),"EUR",2,DAY+90).unwrap();
    accounts::set_currency_enabled(&mut db,&id(15000),"EUR",eur.revision,true,DAY+91).unwrap();
    let mut details=details(DAY+50); details.successor_listing=Some(id(19993)); details.successor_listing_revision=Some(1);
    details.successor_fx=Some(SuccessorFxProof{base_currency:"USD".into(),quote_currency:"EUR".into(),rate:"0.9".parse().unwrap(),observation_id:id(19830),context_id:id(19831),effective_ms:DAY+50,known_ms:DAY+500,max_age_ms:1000});
    assert!(store::preview(&db,&request(),&id(19101),&details).is_err());
    let mut late_details=details.clone(); late_details.successor_fx.as_mut().unwrap().observation_id=id(19832); late_details.successor_fx.as_mut().unwrap().context_id=id(19833);
    let late_rate=FxRateObservation{id:id(19832),base_currency:"USD".into(),quote_currency:"EUR".into(),rate:Some("0.9".parse().unwrap()),effective_ms:DAY+50,recorded_ms:DAY+550,source:"synthetic late direct USD/EUR".into(),semantic_version:"1".into(),status:FxStatus::Official};
    fx_rates::save(&mut db,&late_rate).unwrap();
    fx_reporting::save_context(&mut db,&FxContext{id:id(19833),owner:id(15000),observation_id:late_rate.id.clone(),timezone:"Etc/UTC".into(),utc_offset_minutes:0,market_date:"1970-01-02".into(),session:MarketSessionStatus::Trading,source:late_rate.source.clone(),evidence:"human confirmed late direct USD/EUR corporate action rate".into(),confirmed_by:id(15000),recorded_ms:DAY+551},&human()).unwrap();
    let mut later_request=request(); later_request.known_ms=DAY+600;
    assert!(store::preview(&db,&later_request,&id(19101),&late_details).is_err());
    let rate=FxRateObservation{id:id(19830),base_currency:"USD".into(),quote_currency:"EUR".into(),rate:Some("0.9".parse().unwrap()),effective_ms:DAY+50,recorded_ms:DAY+100,source:"synthetic direct USD/EUR".into(),semantic_version:"1".into(),status:FxStatus::Official};
    fx_rates::save(&mut db,&rate).unwrap();
    fx_reporting::save_context(&mut db,&FxContext{id:id(19831),owner:id(15000),observation_id:rate.id.clone(),timezone:"Etc/UTC".into(),utc_offset_minutes:0,market_date:"1970-01-02".into(),session:MarketSessionStatus::Trading,source:rate.source.clone(),evidence:"human confirmed direct USD/EUR corporate action rate".into(),confirmed_by:id(15000),recorded_ms:DAY+101},&human()).unwrap();
    let candidate=store::preview(&db,&request(),&id(19101),&details).unwrap().1.unwrap();
    assert_eq!(candidate.version,nanfeng_core::action_application::CROSS_CURRENCY_SUCCESSOR_VERSION);
    store::apply(&mut db, &command(&candidate, 91), &human()).unwrap();
    let mut delivered_request=request(); delivered_request.known_ms=DAY+600;
    let pending=store::inspect(&db,&delivered_request).unwrap();
    let entitlement=pending.successor_positions.first().unwrap();
    assert_eq!((entitlement.source_book_cost.as_ref().unwrap().to_string(), entitlement.cost_currency.as_str()), ("10010".to_string(), "EUR"));
    store::deliver_successor_position(&mut db,&DeliverSuccessorPosition{
        id:id(19591),request:delivered_request.clone(),application_id:entitlement.application_id.clone(),expected_entitlement_fingerprint:fingerprint(entitlement),recorded_ms:DAY+610,evidence:"human confirmed frozen EUR successor delivery".into()
    },&human()).unwrap();
    delivered_request.known_ms=DAY+700;
    let target=SuccessorPositionRequest{context:delivered_request.scope.context.clone(),catalog:delivered_request.scope.catalog.clone(),instrument:id(20000),listing:id(19993),listing_revision:1,business_ms:delivered_request.business_ms,known_ms:delivered_request.known_ms};
    let position=store::inspect_successor_position(&db,&target).unwrap().position.unwrap();
    assert_eq!((position.currency.as_str(),position.book_cost.to_string()),("EUR","9009".to_string()));
    let mut sale=trade(92,nanfeng_core::trade_executions::TradeSide::Sell,"150","80",DAY+100);
    sale.instrument=id(20000); sale.listing=id(19993); sale.listing_revision=1;
    sale.currency="EUR".into(); sale.fee="0".parse().unwrap(); sale.tax="0".parse().unwrap();
    nanfeng_storage::trade_executions::save(&mut db,&sale).unwrap();
    let expected=store::inspect_successor_position(&db,&target).unwrap();
    let position=expected.position.as_ref().unwrap();
    assert_eq!((position.currency.as_str(),position.settled_quantity.to_string(),position.book_cost.to_string(),position.realized_pnl.to_string()),("EUR","0".into(),"0".into(),"2991".into()));
    assert!(!expected.writes_trades_or_cash);
    assert!(audit_cash_store(&db).is_ok());
    drop(db);
    let db=EncryptedDatabase::open(&dir.path().join("market.db"),Some(&DatabaseKey::from_bytes([26;32]))).unwrap();
    assert_eq!(store::inspect_successor_position(&db,&target).unwrap(),expected);
    assert!(audit_cash_store(&db).is_ok());
    let mut inverse=details.clone(); inverse.successor_fx.as_mut().unwrap().rate="1.1".parse().unwrap();
    assert!(store::preview(&db,&request(),&id(19101),&inverse).is_err());
}

#[test]
fn cross_currency_stock_plus_cash_merger_reopens_with_eur_successor_and_usd_receivable() {
    let (dir, mut db) = database();
    let mut input = inputs(); input.trades.truncate(1);
    let action = &mut input.observations[0];
    action.kind = CorporateActionKind::MergerAcquisition;
    action.terms.ratio_numerator = Some("3".parse().unwrap());
    action.terms.ratio_denominator = Some("2".parse().unwrap());
    action.terms.cash_per_unit = Some("1".parse().unwrap());
    action.terms.successor_instrument = Some(id(20000));
    prepare_inputs(&mut db, &input);
    let rate = FxRateObservation { id: id(19870), base_currency: "USD".into(), quote_currency: "EUR".into(), rate: Some("0.9".parse().unwrap()), effective_ms: DAY + 50, recorded_ms: DAY + 100, source: "synthetic USD/EUR stock-plus-cash merger".into(), semantic_version: "1".into(), status: FxStatus::Official };
    fx_rates::save(&mut db, &rate).unwrap();
    fx_reporting::save_context(&mut db, &FxContext { id: id(19871), owner: id(15000), observation_id: rate.id.clone(), timezone: "Etc/UTC".into(), utc_offset_minutes: 0, market_date: "1970-01-02".into(), session: MarketSessionStatus::Trading, source: rate.source.clone(), evidence: "human confirmed direct USD/EUR stock-plus-cash merger rate".into(), confirmed_by: id(15000), recorded_ms: DAY + 101 }, &human()).unwrap();
    let mut details = details(DAY + 50);
    details.payable_ms = Some(DAY + 60);
    details.successor_cost_numerator = Some("4".parse().unwrap());
    details.successor_cost_denominator = Some("5".parse().unwrap());
    details.successor_listing = Some(id(19993));
    details.successor_listing_revision = Some(1);
    details.successor_fx = Some(SuccessorFxProof { base_currency: "USD".into(), quote_currency: "EUR".into(), rate: "0.9".parse().unwrap(), observation_id: rate.id.clone(), context_id: id(19871), effective_ms: DAY + 50, known_ms: DAY + 500, max_age_ms: 1_000 });
    let candidate = store::preview(&db, &request(), &id(19101), &details).unwrap().1.unwrap();
    assert_eq!(candidate.version, nanfeng_core::action_application::CROSS_CURRENCY_SUCCESSOR_CASH_VERSION);
    store::apply(&mut db, &command(&candidate, 103), &human()).unwrap();
    let mut visible = current_request();
    let pending = store::inspect(&db, &visible).unwrap();
    let successor = pending.successor_positions[0].clone();
    let receivable = pending.merger_cash_receivables[0].clone();
    assert_eq!((successor.book_cost.to_string(), successor.source_book_cost.as_ref().unwrap().to_string(), successor.cost_currency.as_str(), receivable.currency.as_str(), receivable.amount.to_string(), receivable.book_cost.to_string()), ("7207.2".into(), "8008".into(), "EUR", "USD", "100".into(), "2002".into()));
    let confirmation = ConfirmMergerCashReceivable { id: id(19872), request: visible.clone(), application_id: receivable.application_id.clone(), expected_entitlement_fingerprint: fingerprint(&receivable), recorded_ms: DAY + 601, evidence: "human confirmed USD stock-plus-cash merger receivable".into() };
    assert!(store::confirm_merger_cash_receivable(&mut db, &confirmation, &ProjectionActor::Automated).is_err());
    store::confirm_merger_cash_receivable(&mut db, &confirmation, &human()).unwrap();
    let delivery = DeliverSuccessorPosition { id: id(19873), request: visible.clone(), application_id: successor.application_id.clone(), expected_entitlement_fingerprint: fingerprint(&successor), recorded_ms: DAY + 602, evidence: "human confirmed EUR stock-plus-cash merger successor delivery".into() };
    store::deliver_successor_position(&mut db, &delivery, &human()).unwrap();
    visible.known_ms = DAY + 620;
    let expected = store::inspect(&db, &visible).unwrap();
    assert!(expected.merger_cash_receivables[0].receivable_confirmed);
    assert!(expected.successor_positions[0].position_booked);
    let target = SuccessorPositionRequest { context: visible.scope.context.clone(), catalog: visible.scope.catalog.clone(), instrument: id(20000), listing: id(19993), listing_revision: 1, business_ms: visible.business_ms, known_ms: visible.known_ms };
    let position = store::inspect_successor_position(&db, &target).unwrap().position.unwrap();
    assert_eq!((position.currency.as_str(), position.settled_quantity.to_string(), position.book_cost.to_string()), ("EUR", "150".into(), "7207.2".into()));
    assert!(!expected.writes_trades_or_cash && audit_cash_store(&db).is_ok());
    drop(db);
    let db = EncryptedDatabase::open(&dir.path().join("market.db"), Some(&DatabaseKey::from_bytes([26; 32]))).unwrap();
    assert_eq!(store::inspect(&db, &visible).unwrap(), expected);
    assert!(audit_cash_store(&db).is_ok());
}

#[test]
fn cross_currency_stock_plus_cash_tax_merger_reopens_with_eur_successor_and_usd_net_receivable() {
    let (dir, mut db) = database();
    let mut input = inputs(); input.trades.truncate(1);
    let action = &mut input.observations[0];
    action.kind = CorporateActionKind::MergerAcquisition;
    action.terms.ratio_numerator = Some("3".parse().unwrap()); action.terms.ratio_denominator = Some("2".parse().unwrap());
    action.terms.cash_per_unit = Some("1".parse().unwrap()); action.terms.successor_instrument = Some(id(20000));
    prepare_inputs(&mut db, &input);
    let eur = accounts::register_currency(&mut db, &id(15000), "EUR", 2, DAY + 90).unwrap();
    accounts::set_currency_enabled(&mut db, &id(15000), "EUR", eur.revision, true, DAY + 91).unwrap();
    let rate = FxRateObservation { id: id(19890), base_currency: "USD".into(), quote_currency: "EUR".into(), rate: Some("0.9".parse().unwrap()), effective_ms: DAY + 50, recorded_ms: DAY + 100, source: "synthetic USD/EUR stock-plus-cash tax merger".into(), semantic_version: "1".into(), status: FxStatus::Official };
    fx_rates::save(&mut db, &rate).unwrap();
    fx_reporting::save_context(&mut db, &FxContext { id: id(19891), owner: id(15000), observation_id: rate.id.clone(), timezone: "Etc/UTC".into(), utc_offset_minutes: 0, market_date: "1970-01-02".into(), session: MarketSessionStatus::Trading, source: rate.source.clone(), evidence: "human confirmed direct USD/EUR stock-plus-cash tax merger rate".into(), confirmed_by: id(15000), recorded_ms: DAY + 101 }, &human()).unwrap();
    let mut details = details(DAY + 50);
    details.payable_ms = Some(DAY + 60); details.successor_cost_numerator = Some("4".parse().unwrap()); details.successor_cost_denominator = Some("5".parse().unwrap());
    details.successor_listing = Some(id(19993)); details.successor_listing_revision = Some(1);
    details.withholding_tax = Some("7".parse().unwrap()); details.withholding_tax_jurisdiction = Some("US".into());
    details.successor_fx = Some(SuccessorFxProof { base_currency: "USD".into(), quote_currency: "EUR".into(), rate: "0.9".parse().unwrap(), observation_id: rate.id.clone(), context_id: id(19891), effective_ms: DAY + 50, known_ms: DAY + 500, max_age_ms: 1_000 });
    let candidate = store::preview(&db, &request(), &id(19101), &details).unwrap().1.unwrap();
    assert_eq!(candidate.version, nanfeng_core::action_application::CROSS_CURRENCY_SUCCESSOR_CASH_TAX_VERSION);
    store::apply(&mut db, &command(&candidate, 5), &human()).unwrap();
    let mut visible = current_request();
    let pending = store::inspect(&db, &visible).unwrap();
    let successor = pending.successor_positions[0].clone(); let receivable = pending.merger_cash_receivables[0].clone();
    assert_eq!((successor.book_cost.to_string(), successor.source_book_cost.as_ref().unwrap().to_string(), successor.cost_currency.as_str()), ("7207.2".into(), "8008".into(), "EUR"));
    assert_eq!((receivable.currency.as_str(), receivable.amount.to_string(), receivable.book_cost.to_string(), receivable.withholding_tax_jurisdiction.as_deref()), ("USD", "93".into(), "2002".into(), Some("US")));
    let confirmation = ConfirmMergerCashReceivable { id: id(19892), request: visible.clone(), application_id: receivable.application_id.clone(), expected_entitlement_fingerprint: fingerprint(&receivable), recorded_ms: DAY + 601, evidence: "human confirmed USD tax-net merger receivable".into() };
    store::confirm_merger_cash_receivable(&mut db, &confirmation, &human()).unwrap();
    let delivery = DeliverSuccessorPosition { id: id(19893), request: visible.clone(), application_id: successor.application_id.clone(), expected_entitlement_fingerprint: fingerprint(&successor), recorded_ms: DAY + 602, evidence: "human confirmed EUR tax merger successor delivery".into() };
    store::deliver_successor_position(&mut db, &delivery, &human()).unwrap();
    visible.known_ms = DAY + 620;
    let expected = store::inspect(&db, &visible).unwrap();
    assert!(expected.merger_cash_receivables[0].receivable_confirmed && expected.successor_positions[0].position_booked && !expected.writes_trades_or_cash && audit_cash_store(&db).is_ok());
    drop(db);
    let db = EncryptedDatabase::open(&dir.path().join("market.db"), Some(&DatabaseKey::from_bytes([26; 32]))).unwrap();
    assert_eq!(store::inspect(&db, &visible).unwrap(), expected);
    assert!(audit_cash_store(&db).is_ok());
}

#[test]
fn cross_currency_fractional_cash_merger_reopens_with_eur_successor_and_usd_receivable() {
    let (dir, mut db) = database();
    let mut input = inputs(); input.trades.truncate(1); input.trades[0].quantity = "101".parse().unwrap();
    let action = &mut input.observations[0];
    action.kind = CorporateActionKind::MergerAcquisition;
    action.terms.ratio_numerator = Some("1".parse().unwrap()); action.terms.ratio_denominator = Some("2".parse().unwrap());
    action.terms.cash_per_unit = Some("1".parse().unwrap()); action.terms.cash_in_lieu_per_fractional_successor_unit = Some("8".parse().unwrap()); action.terms.successor_instrument = Some(id(20000));
    prepare_inputs(&mut db, &input);
    let eur = accounts::register_currency(&mut db, &id(15000), "EUR", 2, DAY + 90).unwrap(); accounts::set_currency_enabled(&mut db, &id(15000), "EUR", eur.revision, true, DAY + 91).unwrap();
    let rate = FxRateObservation { id: id(19910), base_currency: "USD".into(), quote_currency: "EUR".into(), rate: Some("0.9".parse().unwrap()), effective_ms: DAY + 50, recorded_ms: DAY + 100, source: "synthetic USD/EUR fractional cash merger".into(), semantic_version: "1".into(), status: FxStatus::Official };
    fx_rates::save(&mut db, &rate).unwrap();
    fx_reporting::save_context(&mut db, &FxContext { id: id(19911), owner: id(15000), observation_id: rate.id.clone(), timezone: "Etc/UTC".into(), utc_offset_minutes: 0, market_date: "1970-01-02".into(), session: MarketSessionStatus::Trading, source: rate.source.clone(), evidence: "human confirmed direct USD/EUR fractional cash merger rate".into(), confirmed_by: id(15000), recorded_ms: DAY + 101 }, &human()).unwrap();
    let mut details = details(DAY + 50); details.payable_ms = Some(DAY + 60); details.successor_cost_numerator = Some("1".parse().unwrap()); details.successor_cost_denominator = Some("2".parse().unwrap()); details.successor_listing = Some(id(19993)); details.successor_listing_revision = Some(1);
    details.successor_fx = Some(SuccessorFxProof { base_currency: "USD".into(), quote_currency: "EUR".into(), rate: "0.9".parse().unwrap(), observation_id: rate.id.clone(), context_id: id(19911), effective_ms: DAY + 50, known_ms: DAY + 500, max_age_ms: 1_000 });
    let candidate = store::preview(&db, &request(), &id(19101), &details).unwrap().1.unwrap();
    assert_eq!(candidate.version, nanfeng_core::action_application::CROSS_CURRENCY_SUCCESSOR_FRACTIONAL_CASH_VERSION);
    store::apply(&mut db, &command(&candidate, 6), &human()).unwrap();
    let mut visible = current_request(); let pending = store::inspect(&db, &visible).unwrap(); let successor = pending.successor_positions[0].clone(); let receivable = pending.merger_cash_receivables[0].clone();
    assert_eq!((successor.book_cost.to_string(), successor.source_book_cost.as_ref().unwrap().to_string(), successor.cost_currency.as_str(), receivable.currency.as_str(), receivable.amount.to_string(), receivable.book_cost.to_string()), ("4549.5".into(), "5055".into(), "EUR", "USD", "105".into(), "5055".into()));
    store::confirm_merger_cash_receivable(&mut db, &ConfirmMergerCashReceivable { id: id(19912), request: visible.clone(), application_id: receivable.application_id.clone(), expected_entitlement_fingerprint: fingerprint(&receivable), recorded_ms: DAY + 601, evidence: "human confirmed USD fractional merger receivable".into() }, &human()).unwrap();
    store::deliver_successor_position(&mut db, &DeliverSuccessorPosition { id: id(19913), request: visible.clone(), application_id: successor.application_id.clone(), expected_entitlement_fingerprint: fingerprint(&successor), recorded_ms: DAY + 602, evidence: "human confirmed EUR fractional merger successor delivery".into() }, &human()).unwrap();
    visible.known_ms = DAY + 620; let expected = store::inspect(&db, &visible).unwrap();
    assert!(expected.merger_cash_receivables[0].receivable_confirmed && expected.successor_positions[0].position_booked && !expected.writes_trades_or_cash && audit_cash_store(&db).is_ok());
    drop(db); let db = EncryptedDatabase::open(&dir.path().join("market.db"), Some(&DatabaseKey::from_bytes([26; 32]))).unwrap();
    assert_eq!(store::inspect(&db, &visible).unwrap(), expected); assert!(audit_cash_store(&db).is_ok());
}

#[test]
fn cross_currency_fractional_cash_tax_merger_reopens_with_eur_successor_and_usd_net_receivable() {
    let (dir, mut db) = database();
    let mut input = inputs(); input.trades.truncate(1); input.trades[0].quantity = "101".parse().unwrap();
    let action = &mut input.observations[0];
    action.kind = CorporateActionKind::MergerAcquisition;
    action.terms.ratio_numerator = Some("1".parse().unwrap()); action.terms.ratio_denominator = Some("2".parse().unwrap());
    action.terms.cash_per_unit = Some("1".parse().unwrap()); action.terms.cash_in_lieu_per_fractional_successor_unit = Some("8".parse().unwrap()); action.terms.successor_instrument = Some(id(20000));
    prepare_inputs(&mut db, &input);
    let eur = accounts::register_currency(&mut db, &id(15000), "EUR", 2, DAY + 90).unwrap(); accounts::set_currency_enabled(&mut db, &id(15000), "EUR", eur.revision, true, DAY + 91).unwrap();
    let rate = FxRateObservation { id: id(19920), base_currency: "USD".into(), quote_currency: "EUR".into(), rate: Some("0.9".parse().unwrap()), effective_ms: DAY + 50, recorded_ms: DAY + 100, source: "synthetic USD/EUR fractional cash tax merger".into(), semantic_version: "1".into(), status: FxStatus::Official };
    fx_rates::save(&mut db, &rate).unwrap();
    fx_reporting::save_context(&mut db, &FxContext { id: id(19921), owner: id(15000), observation_id: rate.id.clone(), timezone: "Etc/UTC".into(), utc_offset_minutes: 0, market_date: "1970-01-02".into(), session: MarketSessionStatus::Trading, source: rate.source.clone(), evidence: "human confirmed direct USD/EUR fractional cash tax merger rate".into(), confirmed_by: id(15000), recorded_ms: DAY + 101 }, &human()).unwrap();
    let mut details = details(DAY + 50); details.payable_ms = Some(DAY + 60); details.successor_cost_numerator = Some("1".parse().unwrap()); details.successor_cost_denominator = Some("2".parse().unwrap()); details.successor_listing = Some(id(19993)); details.successor_listing_revision = Some(1); details.withholding_tax = Some("5".parse().unwrap()); details.withholding_tax_jurisdiction = Some("US".into());
    details.successor_fx = Some(SuccessorFxProof { base_currency: "USD".into(), quote_currency: "EUR".into(), rate: "0.9".parse().unwrap(), observation_id: rate.id.clone(), context_id: id(19921), effective_ms: DAY + 50, known_ms: DAY + 500, max_age_ms: 1_000 });
    let candidate = store::preview(&db, &request(), &id(19101), &details).unwrap().1.unwrap();
    assert_eq!(candidate.version, nanfeng_core::action_application::CROSS_CURRENCY_SUCCESSOR_FRACTIONAL_CASH_TAX_VERSION);
    store::apply(&mut db, &command(&candidate, 20), &human()).unwrap();
    let mut visible = current_request(); let pending = store::inspect(&db, &visible).unwrap(); let successor = pending.successor_positions[0].clone(); let receivable = pending.merger_cash_receivables[0].clone();
    assert_eq!((successor.book_cost.to_string(), successor.source_book_cost.as_ref().unwrap().to_string(), successor.cost_currency.as_str(), receivable.currency.as_str(), receivable.amount.to_string(), receivable.book_cost.to_string(), receivable.withholding_tax_jurisdiction.as_deref()), ("4549.5".into(), "5055".into(), "EUR", "USD", "100".into(), "5055".into(), Some("US")));
    store::confirm_merger_cash_receivable(&mut db, &ConfirmMergerCashReceivable { id: id(19922), request: visible.clone(), application_id: receivable.application_id.clone(), expected_entitlement_fingerprint: fingerprint(&receivable), recorded_ms: DAY + 601, evidence: "human confirmed USD net fractional merger receivable".into() }, &human()).unwrap();
    store::deliver_successor_position(&mut db, &DeliverSuccessorPosition { id: id(19923), request: visible.clone(), application_id: successor.application_id.clone(), expected_entitlement_fingerprint: fingerprint(&successor), recorded_ms: DAY + 602, evidence: "human confirmed EUR fractional merger successor delivery".into() }, &human()).unwrap();
    visible.known_ms = DAY + 620; let expected = store::inspect(&db, &visible).unwrap();
    assert!(expected.merger_cash_receivables[0].receivable_confirmed && expected.successor_positions[0].position_booked && !expected.writes_trades_or_cash && audit_cash_store(&db).is_ok());
    drop(db); let db = EncryptedDatabase::open(&dir.path().join("market.db"), Some(&DatabaseKey::from_bytes([26; 32]))).unwrap();
    assert_eq!(store::inspect(&db, &visible).unwrap(), expected); assert!(audit_cash_store(&db).is_ok());
}

#[test]
fn cross_currency_successor_target_split_reopens_without_new_fx_or_cash() {
    let (dir, mut db) = database();
    let mut input = inputs(); input.trades.truncate(1);
    let action = &mut input.observations[0];
    action.kind = CorporateActionKind::MergerAcquisition;
    action.terms.ratio_numerator = Some("3".parse().unwrap()); action.terms.ratio_denominator = Some("2".parse().unwrap()); action.terms.successor_instrument = Some(id(20000));
    prepare_inputs(&mut db, &input);
    let eur = accounts::register_currency(&mut db, &id(15000), "EUR", 2, DAY + 90).unwrap();
    accounts::set_currency_enabled(&mut db, &id(15000), "EUR", eur.revision, true, DAY + 91).unwrap();
    let rate = FxRateObservation { id: id(19860), base_currency: "USD".into(), quote_currency: "EUR".into(), rate: Some("0.9".parse().unwrap()), effective_ms: DAY + 50, recorded_ms: DAY + 100, source: "synthetic target split USD/EUR".into(), semantic_version: "1".into(), status: FxStatus::Official };
    fx_rates::save(&mut db, &rate).unwrap();
    fx_reporting::save_context(&mut db, &FxContext { id: id(19861), owner: id(15000), observation_id: rate.id.clone(), timezone: "Etc/UTC".into(), utc_offset_minutes: 0, market_date: "1970-01-02".into(), session: MarketSessionStatus::Trading, source: rate.source.clone(), evidence: "human confirmed direct USD/EUR target split rate".into(), confirmed_by: id(15000), recorded_ms: DAY + 101 }, &human()).unwrap();
    let mut details = details(DAY + 50); details.successor_listing = Some(id(19993)); details.successor_listing_revision = Some(1);
    details.successor_fx = Some(SuccessorFxProof { base_currency: "USD".into(), quote_currency: "EUR".into(), rate: "0.9".parse().unwrap(), observation_id: rate.id.clone(), context_id: id(19861), effective_ms: DAY + 50, known_ms: DAY + 500, max_age_ms: 1_000 });
    let candidate = store::preview(&db, &request(), &id(19101), &details).unwrap().1.unwrap();
    store::apply(&mut db, &command(&candidate, 96), &human()).unwrap();
    let delivery_request = current_request();
    let entitlement = store::inspect(&db, &delivery_request).unwrap().successor_positions[0].clone();
    store::deliver_successor_position(&mut db, &DeliverSuccessorPosition { id: id(19862), request: delivery_request.clone(), application_id: entitlement.application_id.clone(), expected_entitlement_fingerprint: fingerprint(&entitlement), recorded_ms: DAY + 601, evidence: "human confirmed EUR successor delivery before target split".into() }, &human()).unwrap();
    let mut target = delivery_request.clone(); target.known_ms = DAY + 620;
    let target = SuccessorPositionRequest { context: target.scope.context, catalog: target.scope.catalog, instrument: id(20000), listing: id(19993), listing_revision: 1, business_ms: target.business_ms, known_ms: target.known_ms };
    let mut split = observation(98, CorporateActionKind::Split, DAY + 100); split.instrument = id(20000); split.listing = id(19993); split.listing_revision = 1; split.terms.ratio_numerator = Some("2".parse().unwrap()); split.terms.ratio_denominator = Some("1".parse().unwrap());
    nanfeng_storage::corporate_actions::save(&mut db, &split).unwrap();
    let before = store::inspect_successor_position(&db, &target).unwrap();
    let mut effect_request = target.clone(); effect_request.known_ms = DAY + 610;
    store::save_successor_position_effect(&mut db, &ApplySuccessorPositionEffect { id: id(19863), request: effect_request, action_observation_id: split.id.clone(), effect: SuccessorPositionEffect { id: id(19864), effective_ms: DAY + 100, numerator: "2".parse().unwrap(), denominator: "1".parse().unwrap() }, expected_delivery_fingerprint: fingerprint(&before.delivered), recorded_ms: DAY + 611, evidence: "human reviewed EUR target split".into() }, &human()).unwrap();
    let expected = store::inspect_successor_position(&db, &target).unwrap();
    let position = expected.position.as_ref().unwrap();
    assert_eq!((position.currency.as_str(), position.settled_quantity.to_string(), position.book_cost.to_string(), position.average_cost.as_ref().unwrap().to_string(), position.realized_pnl.to_string()), ("EUR", "300".into(), "9009".into(), "30.03".into(), "0".into()));
    assert!(!expected.writes_trades_or_cash && audit_cash_store(&db).is_ok());
    let mut sale = trade(99, nanfeng_core::trade_executions::TradeSide::Sell, "60", "80", DAY + 110);
    sale.instrument = id(20000);
    sale.listing = id(19993);
    sale.listing_revision = 1;
    sale.currency = "EUR".into();
    sale.fee = "0".parse().unwrap();
    sale.tax = "0".parse().unwrap();
    nanfeng_storage::trade_executions::save(&mut db, &sale).unwrap();
    let expected = store::inspect_successor_position(&db, &target).unwrap();
    let position = expected.position.as_ref().unwrap();
    assert_eq!(
        (
            position.currency.as_str(),
            position.settled_quantity.to_string(),
            position.book_cost.to_string(),
            position.average_cost.as_ref().unwrap().to_string(),
            position.realized_pnl.to_string(),
        ),
        (
            "EUR",
            "240".into(),
            "7207.2".into(),
            "30.03".into(),
            "2998.2".into(),
        )
    );
    assert!(!expected.writes_trades_or_cash && audit_cash_store(&db).is_ok());
    drop(db);
    let db = EncryptedDatabase::open(&dir.path().join("market.db"), Some(&DatabaseKey::from_bytes([26; 32]))).unwrap();
    assert_eq!(store::inspect_successor_position(&db, &target).unwrap(), expected);
    assert!(audit_cash_store(&db).is_ok());
}

#[test]
fn multi_successor_cross_currency_exchange_reopens_with_one_frozen_direct_fx_proof() {
    let (dir, mut db) = database();
    let mut input = inputs(); input.trades.truncate(1);
    let action = &mut input.observations[0];
    action.kind = CorporateActionKind::MergerAcquisition;
    action.terms.ratio_numerator = None; action.terms.ratio_denominator = None;
    action.terms.cash_per_unit = None; action.terms.successor_instrument = None;
    action.terms.successors = vec![
        SuccessorTerms { instrument: id(20000), ratio_numerator: "3".parse().unwrap(), ratio_denominator: "2".parse().unwrap() },
        SuccessorTerms { instrument: id(20001), ratio_numerator: "1".parse().unwrap(), ratio_denominator: "2".parse().unwrap() },
    ];
    prepare_inputs(&mut db, &input);
    let eur = accounts::register_currency(&mut db, &id(15000), "EUR", 2, DAY + 90).unwrap();
    accounts::set_currency_enabled(&mut db, &id(15000), "EUR", eur.revision, true, DAY + 91).unwrap();
    let rate = FxRateObservation { id: id(19830), base_currency: "USD".into(), quote_currency: "EUR".into(), rate: Some("0.9".parse().unwrap()), effective_ms: DAY + 50, recorded_ms: DAY + 100, source: "synthetic multi successor USD/EUR".into(), semantic_version: "1".into(), status: FxStatus::Official };
    fx_rates::save(&mut db, &rate).unwrap();
    fx_reporting::save_context(&mut db, &FxContext { id: id(19831), owner: id(15000), observation_id: rate.id.clone(), timezone: "Etc/UTC".into(), utc_offset_minutes: 0, market_date: "1970-01-02".into(), session: MarketSessionStatus::Trading, source: rate.source.clone(), evidence: "human confirmed direct USD/EUR multi successor rate".into(), confirmed_by: id(15000), recorded_ms: DAY + 101 }, &human()).unwrap();
    let mut details = details(DAY + 50);
    details.successor_allocations = vec![
        SuccessorAllocation { instrument: id(20000), listing: id(19993), listing_revision: 1, cost_numerator: "4".parse().unwrap(), cost_denominator: "5".parse().unwrap() },
        SuccessorAllocation { instrument: id(20001), listing: id(19992), listing_revision: 1, cost_numerator: "1".parse().unwrap(), cost_denominator: "5".parse().unwrap() },
    ];
    details.successor_fx = Some(SuccessorFxProof { base_currency: "USD".into(), quote_currency: "EUR".into(), rate: "0.9".parse().unwrap(), observation_id: id(19830), context_id: id(19831), effective_ms: DAY + 50, known_ms: DAY + 500, max_age_ms: 1_000 });
    let candidate = store::preview(&db, &request(), &id(19101), &details).unwrap().1.unwrap();
    assert_eq!(candidate.version, nanfeng_core::action_application::MULTI_SUCCESSOR_CROSS_CURRENCY_VERSION);
    store::apply(&mut db, &command(&candidate, 3), &human()).unwrap();
    let pending = store::inspect(&db, &current_request()).unwrap();
    assert_eq!((pending.successor_positions[0].book_cost.to_string(), pending.successor_positions[0].source_book_cost.as_ref().unwrap().to_string(), pending.successor_positions[0].cost_currency.as_str()), ("7207.2".into(), "8008".into(), "EUR"));
    assert_eq!((pending.successor_positions[1].book_cost.to_string(), pending.successor_positions[1].source_book_cost.as_ref().unwrap().to_string(), pending.successor_positions[1].cost_currency.as_str()), ("1801.8".into(), "2002".into(), "EUR"));
    let mut delivery_records = Vec::new();
    for (n, entitlement) in pending.successor_positions.iter().enumerate() {
        delivery_records.push(store::deliver_successor_position(&mut db, &DeliverSuccessorPosition { id: id(19840 + n as u32), request: current_request(), application_id: entitlement.application_id.clone(), expected_entitlement_fingerprint: fingerprint(entitlement), recorded_ms: DAY + 610 + n as i64, evidence: "human confirmed frozen EUR multi successor delivery".into() }, &human()).unwrap());
    }
    let mut later = current_request(); later.known_ms = DAY + 700;
    let delivered = store::inspect(&db, &later).unwrap();
    for (instrument, listing, quantity, cost) in [(id(20000), id(19993), "150", "7207.2"), (id(20001), id(19992), "50", "1801.8")] {
        let target = SuccessorPositionRequest { context: later.scope.context.clone(), catalog: later.scope.catalog.clone(), instrument, listing, listing_revision: 1, business_ms: later.business_ms, known_ms: later.known_ms };
        let position = store::inspect_successor_position(&db, &target).unwrap().position.unwrap();
        assert_eq!((position.currency.as_str(), position.settled_quantity.to_string(), position.book_cost.to_string()), ("EUR", quantity.into(), cost.into()));
    }
    let first = SuccessorPositionRequest { context: later.scope.context.clone(), catalog: later.scope.catalog.clone(), instrument: id(20000), listing: id(19993), listing_revision: 1, business_ms: later.business_ms, known_ms: later.known_ms };
    let second = SuccessorPositionRequest { context: later.scope.context.clone(), catalog: later.scope.catalog.clone(), instrument: id(20001), listing: id(19992), listing_revision: 1, business_ms: later.business_ms, known_ms: later.known_ms };
    let mut split = observation(99, CorporateActionKind::Split, DAY + 100);
    split.instrument = id(20000); split.listing = id(19993); split.listing_revision = 1;
    split.terms.ratio_numerator = Some("2".parse().unwrap()); split.terms.ratio_denominator = Some("1".parse().unwrap());
    nanfeng_storage::corporate_actions::save(&mut db, &split).unwrap();
    let before = store::inspect_successor_position(&db, &first).unwrap();
    let mut effect_request = first.clone(); effect_request.known_ms = DAY + 650;
    store::save_successor_position_effect(&mut db, &ApplySuccessorPositionEffect {
        id: id(19855), request: effect_request, action_observation_id: split.id.clone(),
        effect: SuccessorPositionEffect { id: id(19856), effective_ms: DAY + 100, numerator: "2".parse().unwrap(), denominator: "1".parse().unwrap() },
        expected_delivery_fingerprint: fingerprint(&before.delivered), recorded_ms: DAY + 651,
        evidence: "human reviewed first EUR multi-successor target split".into(),
    }, &human()).unwrap();
    let mut sale = trade(93, nanfeng_core::trade_executions::TradeSide::Sell, "60", "80", DAY + 110);
    sale.instrument = id(20000); sale.listing = id(19993); sale.listing_revision = 1;
    sale.currency = "EUR".into(); sale.fee = "0".parse().unwrap(); sale.tax = "0".parse().unwrap();
    nanfeng_storage::trade_executions::save(&mut db, &sale).unwrap();
    let first_view = store::inspect_successor_position(&db, &first).unwrap();
    let first_position = first_view.position.as_ref().unwrap();
    assert_eq!((first_position.currency.as_str(), first_position.settled_quantity.to_string(), first_position.book_cost.to_string(), first_position.average_cost.as_ref().unwrap().to_string(), first_position.realized_pnl.to_string()), ("EUR", "240".into(), "5765.76".into(), "24.024".into(), "3358.56".into()));
    let second_view = store::inspect_successor_position(&db, &second).unwrap();
    let second_position = second_view.position.as_ref().unwrap();
    assert_eq!((second_position.currency.as_str(), second_position.settled_quantity.to_string(), second_position.book_cost.to_string(), second_position.realized_pnl.to_string()), ("EUR", "50".into(), "1801.8".into(), "0".into()));
    assert!(!first_view.writes_trades_or_cash && !second_view.writes_trades_or_cash);
    let audit = audit_cash_store(&db).unwrap(); drop(db);
    let mut db = EncryptedDatabase::open(&dir.path().join("market.db"), Some(&DatabaseKey::from_bytes([26; 32]))).unwrap();
    assert_eq!(store::inspect(&db, &later).unwrap(), delivered);
    assert_eq!(store::inspect_successor_position(&db, &first).unwrap(), first_view);
    assert_eq!(store::inspect_successor_position(&db, &second).unwrap(), second_view);
    assert_eq!(audit_cash_store(&db).unwrap(), audit);
    store::revoke_successor_position_delivery(&mut db, &RevokeSuccessorPositionDelivery { id: id(19850), request: later.clone(), target: delivery_records[0].id.clone(), recorded_ms: DAY + 710, reason: "synthetic EUR first successor custody correction".into() }, &human()).unwrap();
    let mut after_revoke = later.clone(); after_revoke.known_ms = DAY + 720;
    let revoked = store::inspect(&db, &after_revoke).unwrap();
    assert!(!revoked.successor_positions[0].position_booked);
    assert!(revoked.successor_positions[1].position_booked);
    let target = SuccessorPositionRequest { context: after_revoke.scope.context.clone(), catalog: after_revoke.scope.catalog.clone(), instrument: id(20000), listing: id(19993), listing_revision: 1, business_ms: after_revoke.business_ms, known_ms: after_revoke.known_ms };
    assert_eq!(store::inspect_successor_position(&db, &target).unwrap().status, CostStatus::Unknown);
    assert!(audit_cash_store(&db).is_ok());
}

#[test]
fn multi_successor_cross_currency_cash_tax_merger_reopens_with_eur_targets_and_usd_net_receivable() {
    let (dir, mut db) = database();
    let mut input = inputs(); input.trades.truncate(1);
    let action = &mut input.observations[0];
    action.kind = CorporateActionKind::MergerAcquisition;
    action.terms.ratio_numerator = None; action.terms.ratio_denominator = None;
    action.terms.cash_per_unit = Some("1".parse().unwrap()); action.terms.successor_instrument = None;
    action.terms.successors = vec![
        SuccessorTerms { instrument: id(20000), ratio_numerator: "3".parse().unwrap(), ratio_denominator: "2".parse().unwrap() },
        SuccessorTerms { instrument: id(20001), ratio_numerator: "1".parse().unwrap(), ratio_denominator: "2".parse().unwrap() },
    ];
    prepare_inputs(&mut db, &input);
    let eur = accounts::register_currency(&mut db, &id(15000), "EUR", 2, DAY + 90).unwrap();
    accounts::set_currency_enabled(&mut db, &id(15000), "EUR", eur.revision, true, DAY + 91).unwrap();
    let rate = FxRateObservation { id: id(19880), base_currency: "USD".into(), quote_currency: "EUR".into(), rate: Some("0.9".parse().unwrap()), effective_ms: DAY + 50, recorded_ms: DAY + 100, source: "synthetic multi-successor stock-plus-cash USD/EUR".into(), semantic_version: "1".into(), status: FxStatus::Official };
    fx_rates::save(&mut db, &rate).unwrap();
    fx_reporting::save_context(&mut db, &FxContext { id: id(19881), owner: id(15000), observation_id: rate.id.clone(), timezone: "Etc/UTC".into(), utc_offset_minutes: 0, market_date: "1970-01-02".into(), session: MarketSessionStatus::Trading, source: rate.source.clone(), evidence: "human confirmed direct USD/EUR multi-successor stock-plus-cash rate".into(), confirmed_by: id(15000), recorded_ms: DAY + 101 }, &human()).unwrap();
    let mut details = details(DAY + 50);
    details.payable_ms = Some(DAY + 60);
    details.withholding_tax = Some("7".parse().unwrap());
    details.withholding_tax_jurisdiction = Some("US".into());
    details.successor_allocations = vec![
        SuccessorAllocation { instrument: id(20000), listing: id(19993), listing_revision: 1, cost_numerator: "4".parse().unwrap(), cost_denominator: "5".parse().unwrap() },
        SuccessorAllocation { instrument: id(20001), listing: id(19992), listing_revision: 1, cost_numerator: "1".parse().unwrap(), cost_denominator: "10".parse().unwrap() },
    ];
    details.successor_fx = Some(SuccessorFxProof { base_currency: "USD".into(), quote_currency: "EUR".into(), rate: "0.9".parse().unwrap(), observation_id: rate.id.clone(), context_id: id(19881), effective_ms: DAY + 50, known_ms: DAY + 500, max_age_ms: 1_000 });
    let candidate = store::preview(&db, &request(), &id(19101), &details).unwrap().1.unwrap();
    assert_eq!(candidate.version, nanfeng_core::action_application::MULTI_SUCCESSOR_CROSS_CURRENCY_CASH_TAX_VERSION);
    store::apply(&mut db, &command(&candidate, 4), &human()).unwrap();
    let mut visible = current_request();
    let pending = store::inspect(&db, &visible).unwrap();
    assert_eq!((pending.successor_positions[0].book_cost.to_string(), pending.successor_positions[0].source_book_cost.as_ref().unwrap().to_string(), pending.successor_positions[0].cost_currency.as_str()), ("7207.2".into(), "8008".into(), "EUR"));
    assert_eq!((pending.successor_positions[1].book_cost.to_string(), pending.successor_positions[1].source_book_cost.as_ref().unwrap().to_string(), pending.successor_positions[1].cost_currency.as_str()), ("900.9".into(), "1001".into(), "EUR"));
    let receivable = pending.merger_cash_receivables[0].clone();
    assert_eq!((receivable.currency.as_str(), receivable.amount.to_string(), receivable.book_cost.to_string(), receivable.withholding_tax_jurisdiction.as_deref()), ("USD", "93".into(), "1001".into(), Some("US")));
    let confirmation = ConfirmMergerCashReceivable { id: id(19882), request: visible.clone(), application_id: receivable.application_id.clone(), expected_entitlement_fingerprint: fingerprint(&receivable), recorded_ms: DAY + 601, evidence: "human confirmed USD multi-successor merger receivable".into() };
    assert!(store::confirm_merger_cash_receivable(&mut db, &confirmation, &ProjectionActor::Automated).is_err());
    store::confirm_merger_cash_receivable(&mut db, &confirmation, &human()).unwrap();
    for (n, entitlement) in pending.successor_positions.iter().enumerate() {
        store::deliver_successor_position(&mut db, &DeliverSuccessorPosition { id: id(19883 + n as u32), request: visible.clone(), application_id: entitlement.application_id.clone(), expected_entitlement_fingerprint: fingerprint(entitlement), recorded_ms: DAY + 602 + n as i64, evidence: "human confirmed EUR multi-successor stock-plus-cash delivery".into() }, &human()).unwrap();
    }
    visible.known_ms = DAY + 620;
    let expected = store::inspect(&db, &visible).unwrap();
    assert!(expected.merger_cash_receivables[0].receivable_confirmed && expected.successor_positions.iter().all(|value| value.position_booked));
    for (instrument, listing, quantity, cost) in [(id(20000), id(19993), "150", "7207.2"), (id(20001), id(19992), "50", "900.9")] {
        let target = SuccessorPositionRequest { context: visible.scope.context.clone(), catalog: visible.scope.catalog.clone(), instrument, listing, listing_revision: 1, business_ms: visible.business_ms, known_ms: visible.known_ms };
        let position = store::inspect_successor_position(&db, &target).unwrap().position.unwrap();
        assert_eq!((position.currency.as_str(), position.settled_quantity.to_string(), position.book_cost.to_string()), ("EUR", quantity.into(), cost.into()));
    }
    assert!(!expected.writes_trades_or_cash && audit_cash_store(&db).is_ok());
    drop(db);
    let db = EncryptedDatabase::open(&dir.path().join("market.db"), Some(&DatabaseKey::from_bytes([26; 32]))).unwrap();
    assert_eq!(store::inspect(&db, &visible).unwrap(), expected);
    assert!(audit_cash_store(&db).is_ok());
}

#[test]
fn multi_successor_cross_currency_fractional_cash_tax_merger_reopens_with_eur_targets_and_usd_net_receivable() {
    let (dir, mut db) = database();
    let mut input = inputs(); input.trades.truncate(1); input.trades[0].quantity = "101".parse().unwrap();
    let action = &mut input.observations[0];
    action.kind = CorporateActionKind::MergerAcquisition;
    action.terms.ratio_numerator = None; action.terms.ratio_denominator = None;
    action.terms.cash_per_unit = Some("1".parse().unwrap()); action.terms.cash_in_lieu_per_fractional_successor_unit = Some("8".parse().unwrap()); action.terms.successor_instrument = None;
    action.terms.successors = vec![
        SuccessorTerms { instrument: id(20000), ratio_numerator: "1".parse().unwrap(), ratio_denominator: "2".parse().unwrap() },
        SuccessorTerms { instrument: id(20001), ratio_numerator: "1".parse().unwrap(), ratio_denominator: "1".parse().unwrap() },
    ];
    prepare_inputs(&mut db, &input);
    let eur = accounts::register_currency(&mut db, &id(15000), "EUR", 2, DAY + 90).unwrap(); accounts::set_currency_enabled(&mut db, &id(15000), "EUR", eur.revision, true, DAY + 91).unwrap();
    let rate = FxRateObservation { id: id(19930), base_currency: "USD".into(), quote_currency: "EUR".into(), rate: Some("0.9".parse().unwrap()), effective_ms: DAY + 50, recorded_ms: DAY + 100, source: "synthetic multi-successor fractional cash tax USD/EUR".into(), semantic_version: "1".into(), status: FxStatus::Official };
    fx_rates::save(&mut db, &rate).unwrap();
    fx_reporting::save_context(&mut db, &FxContext { id: id(19931), owner: id(15000), observation_id: rate.id.clone(), timezone: "Etc/UTC".into(), utc_offset_minutes: 0, market_date: "1970-01-02".into(), session: MarketSessionStatus::Trading, source: rate.source.clone(), evidence: "human confirmed direct USD/EUR multi-successor fractional cash tax rate".into(), confirmed_by: id(15000), recorded_ms: DAY + 101 }, &human()).unwrap();
    let mut details = details(DAY + 50); details.payable_ms = Some(DAY + 60);
    details.successor_allocations = vec![
        SuccessorAllocation { instrument: id(20000), listing: id(19993), listing_revision: 1, cost_numerator: "1".parse().unwrap(), cost_denominator: "2".parse().unwrap() },
        SuccessorAllocation { instrument: id(20001), listing: id(19992), listing_revision: 1, cost_numerator: "2".parse().unwrap(), cost_denominator: "5".parse().unwrap() },
    ];
    details.successor_fx = Some(SuccessorFxProof { base_currency: "USD".into(), quote_currency: "EUR".into(), rate: "0.9".parse().unwrap(), observation_id: rate.id.clone(), context_id: id(19931), effective_ms: DAY + 50, known_ms: DAY + 500, max_age_ms: 1_000 });
    let untaxed = store::preview(&db, &request(), &id(19101), &details).unwrap().1.unwrap();
    assert_eq!(untaxed.version, nanfeng_core::action_application::MULTI_SUCCESSOR_CROSS_CURRENCY_FRACTIONAL_CASH_VERSION);
    details.withholding_tax = Some("5".parse().unwrap()); details.withholding_tax_jurisdiction = Some("US".into());
    let candidate = store::preview(&db, &request(), &id(19101), &details).unwrap().1.unwrap();
    assert_eq!(candidate.version, nanfeng_core::action_application::MULTI_SUCCESSOR_CROSS_CURRENCY_FRACTIONAL_CASH_TAX_VERSION);
    store::apply(&mut db, &command(&candidate, 22), &human()).unwrap();
    let mut visible = current_request(); let pending = store::inspect(&db, &visible).unwrap();
    assert_eq!((pending.successor_positions[0].book_cost.to_string(), pending.successor_positions[0].source_book_cost.as_ref().unwrap().to_string(), pending.successor_positions[0].cost_currency.as_str()), ("4549.5".into(), "5055".into(), "EUR"));
    assert_eq!((pending.successor_positions[1].book_cost.to_string(), pending.successor_positions[1].source_book_cost.as_ref().unwrap().to_string(), pending.successor_positions[1].cost_currency.as_str()), ("3639.6".into(), "4044".into(), "EUR"));
    let receivable = pending.merger_cash_receivables[0].clone();
    assert_eq!((receivable.currency.as_str(), receivable.amount.to_string(), receivable.book_cost.to_string(), receivable.withholding_tax_jurisdiction.as_deref()), ("USD", "100".into(), "1011".into(), Some("US")));
    store::confirm_merger_cash_receivable(&mut db, &ConfirmMergerCashReceivable { id: id(19932), request: visible.clone(), application_id: receivable.application_id.clone(), expected_entitlement_fingerprint: fingerprint(&receivable), recorded_ms: DAY + 601, evidence: "human confirmed USD multi-successor fractional net receivable".into() }, &human()).unwrap();
    for (n, entitlement) in pending.successor_positions.iter().enumerate() {
        store::deliver_successor_position(&mut db, &DeliverSuccessorPosition { id: id(19933 + n as u32), request: visible.clone(), application_id: entitlement.application_id.clone(), expected_entitlement_fingerprint: fingerprint(entitlement), recorded_ms: DAY + 602 + n as i64, evidence: "human confirmed EUR multi-successor fractional delivery".into() }, &human()).unwrap();
    }
    visible.known_ms = DAY + 620; let expected = store::inspect(&db, &visible).unwrap();
    assert!(expected.merger_cash_receivables[0].receivable_confirmed && expected.successor_positions.iter().all(|value| value.position_booked) && !expected.writes_trades_or_cash && audit_cash_store(&db).is_ok());
    drop(db); let db = EncryptedDatabase::open(&dir.path().join("market.db"), Some(&DatabaseKey::from_bytes([26; 32]))).unwrap();
    assert_eq!(store::inspect(&db, &visible).unwrap(), expected); assert!(audit_cash_store(&db).is_ok());
}

#[test]
fn multi_quote_fractional_cash_tax_merger_reopens_with_eur_and_hkd_targets() {
    let (dir, mut db) = database();
    let mut input = inputs(); input.trades.truncate(1); input.trades[0].quantity = "101".parse().unwrap();
    let action = &mut input.observations[0];
    action.kind = CorporateActionKind::MergerAcquisition;
    action.terms.ratio_numerator = None; action.terms.ratio_denominator = None;
    action.terms.cash_per_unit = Some("1".parse().unwrap()); action.terms.cash_in_lieu_per_fractional_successor_unit = Some("8".parse().unwrap()); action.terms.successor_instrument = None;
    action.terms.successors = vec![
        SuccessorTerms { instrument: id(20000), ratio_numerator: "1".parse().unwrap(), ratio_denominator: "2".parse().unwrap() },
        SuccessorTerms { instrument: id(20002), ratio_numerator: "1".parse().unwrap(), ratio_denominator: "1".parse().unwrap() },
    ];
    prepare_inputs(&mut db, &input);
    for currency in ["EUR", "HKD"] {
        let registered = accounts::register_currency(&mut db, &id(15000), currency, 2, DAY + 90).unwrap();
        accounts::set_currency_enabled(&mut db, &id(15000), currency, registered.revision, true, DAY + 91).unwrap();
    }
    let eur_rate = FxRateObservation { id: id(19940), base_currency: "USD".into(), quote_currency: "EUR".into(), rate: Some("0.9".parse().unwrap()), effective_ms: DAY + 50, recorded_ms: DAY + 100, source: "synthetic direct USD/EUR multi-quote merger".into(), semantic_version: "1".into(), status: FxStatus::Official };
    let hkd_rate = FxRateObservation { id: id(19942), base_currency: "USD".into(), quote_currency: "HKD".into(), rate: Some("7.8".parse().unwrap()), effective_ms: DAY + 50, recorded_ms: DAY + 100, source: "synthetic direct USD/HKD multi-quote merger".into(), semantic_version: "1".into(), status: FxStatus::Official };
    for (rate, context_id, evidence) in [(&eur_rate, id(19941), "human confirmed direct USD/EUR multi-quote rate"), (&hkd_rate, id(19943), "human confirmed direct USD/HKD multi-quote rate")] {
        fx_rates::save(&mut db, rate).unwrap();
        fx_reporting::save_context(&mut db, &FxContext { id: context_id, owner: id(15000), observation_id: rate.id.clone(), timezone: "Etc/UTC".into(), utc_offset_minutes: 0, market_date: "1970-01-02".into(), session: MarketSessionStatus::Trading, source: rate.source.clone(), evidence: evidence.into(), confirmed_by: id(15000), recorded_ms: DAY + 101 }, &human()).unwrap();
    }
    let mut details = details(DAY + 50); details.payable_ms = Some(DAY + 60);
    details.withholding_tax = Some("5".parse().unwrap()); details.withholding_tax_jurisdiction = Some("US".into());
    details.successor_allocations = vec![
        SuccessorAllocation { instrument: id(20000), listing: id(19993), listing_revision: 1, cost_numerator: "1".parse().unwrap(), cost_denominator: "2".parse().unwrap() },
        SuccessorAllocation { instrument: id(20002), listing: id(19991), listing_revision: 1, cost_numerator: "2".parse().unwrap(), cost_denominator: "5".parse().unwrap() },
    ];
    let proof = |instrument: u32, listing: u32, quote: &str, rate: &str, observation_id: u32, context_id: u32| SuccessorAllocationFxProof { instrument: id(instrument), listing: id(listing), listing_revision: 1, proof: SuccessorFxProof { base_currency: "USD".into(), quote_currency: quote.into(), rate: rate.parse().unwrap(), observation_id: id(observation_id), context_id: id(context_id), effective_ms: DAY + 50, known_ms: DAY + 500, max_age_ms: 1_000 } };
    details.successor_allocation_fx = vec![proof(20000, 19993, "EUR", "0.9", 19940, 19941), proof(20002, 19991, "HKD", "7.8", 19942, 19943)];
    let candidate = store::preview(&db, &request(), &id(19101), &details).unwrap().1.unwrap();
    assert_eq!(candidate.version, nanfeng_core::action_application::MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_FRACTIONAL_CASH_TAX_VERSION);
    store::apply(&mut db, &command(&candidate, 30), &human()).unwrap();
    let mut visible = current_request(); let pending = store::inspect(&db, &visible).unwrap();
    assert_eq!((pending.successor_positions[0].book_cost.to_string(), pending.successor_positions[0].source_book_cost.as_ref().unwrap().to_string(), pending.successor_positions[0].cost_currency.as_str()), ("4549.5".into(), "5055".into(), "EUR"));
    assert_eq!((pending.successor_positions[1].book_cost.to_string(), pending.successor_positions[1].source_book_cost.as_ref().unwrap().to_string(), pending.successor_positions[1].cost_currency.as_str()), ("31543.2".into(), "4044".into(), "HKD"));
    let receivable = pending.merger_cash_receivables[0].clone();
    assert_eq!((receivable.currency.as_str(), receivable.amount.to_string(), receivable.book_cost.to_string(), receivable.withholding_tax_jurisdiction.as_deref()), ("USD", "100".into(), "1011".into(), Some("US")));
    store::confirm_merger_cash_receivable(&mut db, &ConfirmMergerCashReceivable { id: id(19944), request: visible.clone(), application_id: receivable.application_id.clone(), expected_entitlement_fingerprint: fingerprint(&receivable), recorded_ms: DAY + 601, evidence: "human confirmed USD multi-quote net receivable".into() }, &human()).unwrap();
    for (n, entitlement) in pending.successor_positions.iter().enumerate() {
        store::deliver_successor_position(&mut db, &DeliverSuccessorPosition { id: id(19945 + n as u32), request: visible.clone(), application_id: entitlement.application_id.clone(), expected_entitlement_fingerprint: fingerprint(entitlement), recorded_ms: DAY + 602 + n as i64, evidence: "human confirmed multi-quote successor delivery".into() }, &human()).unwrap();
    }
    visible.known_ms = DAY + 620; let expected = store::inspect(&db, &visible).unwrap();
    assert!(expected.merger_cash_receivables[0].receivable_confirmed && expected.successor_positions.iter().all(|value| value.position_booked) && !expected.writes_trades_or_cash && audit_cash_store(&db).is_ok());
    for (instrument, listing, currency, cost) in [(id(20000), id(19993), "EUR", "4549.5"), (id(20002), id(19991), "HKD", "31543.2")] {
        let target = SuccessorPositionRequest { context: visible.scope.context.clone(), catalog: visible.scope.catalog.clone(), instrument, listing, listing_revision: 1, business_ms: visible.business_ms, known_ms: visible.known_ms };
        let position = store::inspect_successor_position(&db, &target).unwrap().position.unwrap();
        assert_eq!((position.currency.as_str(), position.book_cost.to_string()), (currency, cost.into()));
    }
    drop(db); let db = EncryptedDatabase::open(&dir.path().join("market.db"), Some(&DatabaseKey::from_bytes([26; 32]))).unwrap();
    assert_eq!(store::inspect(&db, &visible).unwrap(), expected); assert!(audit_cash_store(&db).is_ok());
}

#[test]
fn multi_successor_cross_currency_multi_quote_exchange_reopens_with_eur_hkd_targets() {
    let (dir, mut db) = database();
    let mut input = inputs(); input.trades.truncate(1);
    let action = &mut input.observations[0];
    action.kind = CorporateActionKind::MergerAcquisition;
    action.terms.ratio_numerator = None; action.terms.ratio_denominator = None;
    action.terms.cash_per_unit = None; action.terms.cash_in_lieu_per_fractional_successor_unit = None; action.terms.successor_instrument = None;
    action.terms.successors = vec![
        SuccessorTerms { instrument: id(20000), ratio_numerator: "3".parse().unwrap(), ratio_denominator: "2".parse().unwrap() },
        SuccessorTerms { instrument: id(20001), ratio_numerator: "1".parse().unwrap(), ratio_denominator: "2".parse().unwrap() },
    ];
    prepare_inputs(&mut db, &input);
    let mut hkd_listing = book().listing_versions.into_iter().find(|listing| listing.id == id(19992)).unwrap();
    hkd_listing.id = id(19990); hkd_listing.currency = "HKD".into();
    nanfeng_storage::securities::save_listing(&mut db, hkd_listing).unwrap();
    for currency in ["EUR", "HKD"] {
        let registered = accounts::register_currency(&mut db, &id(15000), currency, 2, DAY + 90).unwrap();
        accounts::set_currency_enabled(&mut db, &id(15000), currency, registered.revision, true, DAY + 91).unwrap();
    }
    let eur_rate = FxRateObservation { id: id(19930), base_currency: "USD".into(), quote_currency: "EUR".into(), rate: Some("0.9".parse().unwrap()), effective_ms: DAY + 50, recorded_ms: DAY + 100, source: "synthetic multi-quote exchange USD/EUR".into(), semantic_version: "1".into(), status: FxStatus::Official };
    let hkd_rate = FxRateObservation { id: id(19932), base_currency: "USD".into(), quote_currency: "HKD".into(), rate: Some("7.8".parse().unwrap()), effective_ms: DAY + 50, recorded_ms: DAY + 100, source: "synthetic multi-quote exchange USD/HKD".into(), semantic_version: "1".into(), status: FxStatus::Official };
    for (rate, context_id) in [(&eur_rate, 19931), (&hkd_rate, 19933)] {
        fx_rates::save(&mut db, rate).unwrap();
        fx_reporting::save_context(&mut db, &FxContext { id: id(context_id), owner: id(15000), observation_id: rate.id.clone(), timezone: "Etc/UTC".into(), utc_offset_minutes: 0, market_date: "1970-01-02".into(), session: MarketSessionStatus::Trading, source: rate.source.clone(), evidence: "human confirmed direct multi-quote exchange rate".into(), confirmed_by: id(15000), recorded_ms: DAY + 101 }, &human()).unwrap();
    }
    let mut details = details(DAY + 50);
    details.successor_allocations = vec![
        SuccessorAllocation { instrument: id(20000), listing: id(19993), listing_revision: 1, cost_numerator: "4".parse().unwrap(), cost_denominator: "5".parse().unwrap() },
        SuccessorAllocation { instrument: id(20001), listing: id(19990), listing_revision: 1, cost_numerator: "1".parse().unwrap(), cost_denominator: "5".parse().unwrap() },
    ];
    details.successor_allocation_fx = vec![
        SuccessorAllocationFxProof { instrument: id(20000), listing: id(19993), listing_revision: 1, proof: SuccessorFxProof { base_currency: "USD".into(), quote_currency: "EUR".into(), rate: "0.9".parse().unwrap(), observation_id: eur_rate.id.clone(), context_id: id(19931), effective_ms: DAY + 50, known_ms: DAY + 500, max_age_ms: 1_000 } },
        SuccessorAllocationFxProof { instrument: id(20001), listing: id(19990), listing_revision: 1, proof: SuccessorFxProof { base_currency: "USD".into(), quote_currency: "HKD".into(), rate: "7.8".parse().unwrap(), observation_id: hkd_rate.id.clone(), context_id: id(19933), effective_ms: DAY + 50, known_ms: DAY + 500, max_age_ms: 1_000 } },
    ];
    let candidate = store::preview(&db, &request(), &id(19101), &details).unwrap().1.unwrap();
    assert_eq!(candidate.version, nanfeng_core::action_application::MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_VERSION);
    store::apply(&mut db, &command(&candidate, 23), &human()).unwrap();
    let mut visible = current_request(); let pending = store::inspect(&db, &visible).unwrap();
    assert!(pending.merger_cash_receivables.is_empty());
    assert_eq!((pending.successor_positions[0].cost_currency.as_str(), pending.successor_positions[0].book_cost.to_string(), pending.successor_positions[1].cost_currency.as_str(), pending.successor_positions[1].book_cost.to_string()), ("EUR", "7207.2".into(), "HKD", "15615.6".into()));
    for (n, entitlement) in pending.successor_positions.iter().enumerate() {
        store::deliver_successor_position(&mut db, &DeliverSuccessorPosition { id: id(19934 + n as u32), request: visible.clone(), application_id: entitlement.application_id.clone(), expected_entitlement_fingerprint: fingerprint(entitlement), recorded_ms: DAY + 601 + n as i64, evidence: "human confirmed multi-quote exchange successor delivery".into() }, &human()).unwrap();
    }
    visible.known_ms = DAY + 620; let expected = store::inspect(&db, &visible).unwrap();
    for (instrument, listing, currency, cost) in [(20000, 19993, "EUR", "7207.2"), (20001, 19990, "HKD", "15615.6")] {
        let target = SuccessorPositionRequest { context: visible.scope.context.clone(), catalog: visible.scope.catalog.clone(), instrument: id(instrument), listing: id(listing), listing_revision: 1, business_ms: visible.business_ms, known_ms: visible.known_ms };
        let position = store::inspect_successor_position(&db, &target).unwrap().position.unwrap();
        assert_eq!((position.currency.as_str(), position.settled_quantity.to_string(), position.book_cost.to_string()), (currency, if instrument == 20000 { "150".into() } else { "50".into() }, cost.into()));
    }
    let eur_target = SuccessorPositionRequest { context: visible.scope.context.clone(), catalog: visible.scope.catalog.clone(), instrument: id(20000), listing: id(19993), listing_revision: 1, business_ms: visible.business_ms, known_ms: visible.known_ms };
    let mut split = observation(99, CorporateActionKind::Split, DAY + 80);
    split.instrument = id(20000); split.listing = id(19993); split.listing_revision = 1; split.terms.ratio_numerator = Some("2".parse().unwrap()); split.terms.ratio_denominator = Some("1".parse().unwrap()); split.terms.cash_per_unit = None; split.terms.cash_in_lieu_per_fractional_successor_unit = None; split.terms.successor_instrument = None; split.terms.successors = vec![];
    nanfeng_storage::corporate_actions::save(&mut db, &split).unwrap();
    let before_effect = store::inspect_successor_position(&db, &eur_target).unwrap();
    let mut effect_request = eur_target.clone(); effect_request.known_ms = DAY + 610;
    store::save_successor_position_effect(&mut db, &ApplySuccessorPositionEffect { id: id(19936), request: effect_request, action_observation_id: split.id.clone(), effect: SuccessorPositionEffect { id: id(19937), effective_ms: DAY + 80, numerator: "2".parse().unwrap(), denominator: "1".parse().unwrap() }, expected_delivery_fingerprint: fingerprint(&before_effect.delivered), recorded_ms: DAY + 611, evidence: "human reviewed EUR multi-quote successor split".into() }, &human()).unwrap();
    let mut sale = trade(36, nanfeng_core::trade_executions::TradeSide::Sell, "60", "80", DAY + 110);
    sale.instrument = id(20000); sale.listing = id(19993); sale.listing_revision = 1; sale.currency = "EUR".into(); sale.fee = "0".parse().unwrap(); sale.tax = "0".parse().unwrap();
    nanfeng_storage::trade_executions::save(&mut db, &sale).unwrap();
    let target_after_sale = store::inspect_successor_position(&db, &eur_target).unwrap();
    let position = target_after_sale.position.as_ref().unwrap();
    assert_eq!((position.currency.as_str(), position.settled_quantity.to_string(), position.book_cost.to_string(), position.average_cost.as_ref().unwrap().to_string(), position.realized_pnl.to_string()), ("EUR", "240".into(), "5765.76".into(), "24.024".into(), "3358.56".into()));
    let hkd_target = SuccessorPositionRequest { context: visible.scope.context.clone(), catalog: visible.scope.catalog.clone(), instrument: id(20001), listing: id(19990), listing_revision: 1, business_ms: visible.business_ms, known_ms: visible.known_ms };
    let hkd_position = store::inspect_successor_position(&db, &hkd_target).unwrap().position.unwrap();
    assert_eq!((hkd_position.currency.as_str(), hkd_position.settled_quantity.to_string(), hkd_position.book_cost.to_string(), hkd_position.realized_pnl.to_string()), ("HKD", "50".into(), "15615.6".into(), "0".into()));
    assert!(expected.successor_positions.iter().all(|value| value.position_booked) && !expected.writes_trades_or_cash && audit_cash_store(&db).is_ok());
    drop(db); let db = EncryptedDatabase::open(&dir.path().join("market.db"), Some(&DatabaseKey::from_bytes([26; 32]))).unwrap();
    assert_eq!(store::inspect(&db, &visible).unwrap(), expected); assert!(audit_cash_store(&db).is_ok());
    assert_eq!(store::inspect_successor_position(&db, &eur_target).unwrap(), target_after_sale);
    assert_eq!(store::inspect_successor_position(&db, &hkd_target).unwrap().position.unwrap(), hkd_position);
}

#[test]
fn multi_successor_cross_currency_multi_quote_cash_reopens_with_eur_hkd_targets() {
    let (dir, mut db) = database();
    let mut input = inputs(); input.trades.truncate(1);
    let action = &mut input.observations[0];
    action.kind = CorporateActionKind::MergerAcquisition;
    action.terms.ratio_numerator = None; action.terms.ratio_denominator = None;
    action.terms.cash_per_unit = Some("1".parse().unwrap()); action.terms.cash_in_lieu_per_fractional_successor_unit = None; action.terms.successor_instrument = None;
    action.terms.successors = vec![
        SuccessorTerms { instrument: id(20000), ratio_numerator: "3".parse().unwrap(), ratio_denominator: "2".parse().unwrap() },
        SuccessorTerms { instrument: id(20001), ratio_numerator: "1".parse().unwrap(), ratio_denominator: "2".parse().unwrap() },
    ];
    prepare_inputs(&mut db, &input);
    let mut hkd_listing = book().listing_versions.into_iter().find(|listing| listing.id == id(19992)).unwrap();
    hkd_listing.id = id(19990); hkd_listing.currency = "HKD".into();
    nanfeng_storage::securities::save_listing(&mut db, hkd_listing).unwrap();
    for currency in ["EUR", "HKD"] {
        let registered = accounts::register_currency(&mut db, &id(15000), currency, 2, DAY + 90).unwrap();
        accounts::set_currency_enabled(&mut db, &id(15000), currency, registered.revision, true, DAY + 91).unwrap();
    }
    let eur_rate = FxRateObservation { id: id(19920), base_currency: "USD".into(), quote_currency: "EUR".into(), rate: Some("0.9".parse().unwrap()), effective_ms: DAY + 50, recorded_ms: DAY + 100, source: "synthetic multi-quote cash USD/EUR".into(), semantic_version: "1".into(), status: FxStatus::Official };
    let hkd_rate = FxRateObservation { id: id(19922), base_currency: "USD".into(), quote_currency: "HKD".into(), rate: Some("7.8".parse().unwrap()), effective_ms: DAY + 50, recorded_ms: DAY + 100, source: "synthetic multi-quote cash USD/HKD".into(), semantic_version: "1".into(), status: FxStatus::Official };
    for (rate, context_id) in [(&eur_rate, 19921), (&hkd_rate, 19923)] {
        fx_rates::save(&mut db, rate).unwrap();
        fx_reporting::save_context(&mut db, &FxContext { id: id(context_id), owner: id(15000), observation_id: rate.id.clone(), timezone: "Etc/UTC".into(), utc_offset_minutes: 0, market_date: "1970-01-02".into(), session: MarketSessionStatus::Trading, source: rate.source.clone(), evidence: "human confirmed direct multi-quote cash rate".into(), confirmed_by: id(15000), recorded_ms: DAY + 101 }, &human()).unwrap();
    }
    let mut details = details(DAY + 50); details.payable_ms = Some(DAY + 60);
    details.successor_allocations = vec![
        SuccessorAllocation { instrument: id(20000), listing: id(19993), listing_revision: 1, cost_numerator: "4".parse().unwrap(), cost_denominator: "5".parse().unwrap() },
        SuccessorAllocation { instrument: id(20001), listing: id(19990), listing_revision: 1, cost_numerator: "1".parse().unwrap(), cost_denominator: "10".parse().unwrap() },
    ];
    details.successor_allocation_fx = vec![
        SuccessorAllocationFxProof { instrument: id(20000), listing: id(19993), listing_revision: 1, proof: SuccessorFxProof { base_currency: "USD".into(), quote_currency: "EUR".into(), rate: "0.9".parse().unwrap(), observation_id: eur_rate.id.clone(), context_id: id(19921), effective_ms: DAY + 50, known_ms: DAY + 500, max_age_ms: 1_000 } },
        SuccessorAllocationFxProof { instrument: id(20001), listing: id(19990), listing_revision: 1, proof: SuccessorFxProof { base_currency: "USD".into(), quote_currency: "HKD".into(), rate: "7.8".parse().unwrap(), observation_id: hkd_rate.id.clone(), context_id: id(19923), effective_ms: DAY + 50, known_ms: DAY + 500, max_age_ms: 1_000 } },
    ];
    let candidate = store::preview(&db, &request(), &id(19101), &details).unwrap().1.unwrap();
    assert_eq!(candidate.version, nanfeng_core::action_application::MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_CASH_VERSION);
    store::apply(&mut db, &command(&candidate, 22), &human()).unwrap();
    let mut visible = current_request(); let pending = store::inspect(&db, &visible).unwrap();
    assert_eq!((pending.successor_positions[0].cost_currency.as_str(), pending.successor_positions[0].book_cost.to_string(), pending.successor_positions[1].cost_currency.as_str(), pending.successor_positions[1].book_cost.to_string()), ("EUR", "7207.2".into(), "HKD", "7807.8".into()));
    let receivable = pending.merger_cash_receivables[0].clone();
    assert_eq!((receivable.currency.as_str(), receivable.amount.to_string(), receivable.book_cost.to_string(), receivable.withholding_tax_jurisdiction.as_deref()), ("USD", "100".into(), "1001".into(), None));
    store::confirm_merger_cash_receivable(&mut db, &ConfirmMergerCashReceivable { id: id(19924), request: visible.clone(), application_id: receivable.application_id.clone(), expected_entitlement_fingerprint: fingerprint(&receivable), recorded_ms: DAY + 601, evidence: "human confirmed USD multi-quote cash receivable".into() }, &human()).unwrap();
    for (n, entitlement) in pending.successor_positions.iter().enumerate() {
        store::deliver_successor_position(&mut db, &DeliverSuccessorPosition { id: id(19925 + n as u32), request: visible.clone(), application_id: entitlement.application_id.clone(), expected_entitlement_fingerprint: fingerprint(entitlement), recorded_ms: DAY + 602 + n as i64, evidence: "human confirmed multi-quote cash successor delivery".into() }, &human()).unwrap();
    }
    visible.known_ms = DAY + 620; let expected = store::inspect(&db, &visible).unwrap();
    for (instrument, listing, currency, cost) in [(20000, 19993, "EUR", "7207.2"), (20001, 19990, "HKD", "7807.8")] {
        let target = SuccessorPositionRequest { context: visible.scope.context.clone(), catalog: visible.scope.catalog.clone(), instrument: id(instrument), listing: id(listing), listing_revision: 1, business_ms: visible.business_ms, known_ms: visible.known_ms };
        let position = store::inspect_successor_position(&db, &target).unwrap().position.unwrap();
        assert_eq!((position.currency.as_str(), position.settled_quantity.to_string(), position.book_cost.to_string()), (currency, if instrument == 20000 { "150".into() } else { "50".into() }, cost.into()));
    }
    let mut sale = trade(26, nanfeng_core::trade_executions::TradeSide::Sell, "60", "80", DAY + 100);
    sale.instrument = id(20000); sale.listing = id(19993); sale.listing_revision = 1;
    sale.currency = "EUR".into(); sale.fee = "0".parse().unwrap(); sale.tax = "0".parse().unwrap();
    nanfeng_storage::trade_executions::save(&mut db, &sale).unwrap();
    let eur_target = SuccessorPositionRequest { context: visible.scope.context.clone(), catalog: visible.scope.catalog.clone(), instrument: id(20000), listing: id(19993), listing_revision: 1, business_ms: visible.business_ms, known_ms: visible.known_ms };
    let eur_after_sale = store::inspect_successor_position(&db, &eur_target).unwrap();
    let eur_position = eur_after_sale.position.as_ref().unwrap();
    assert_eq!((eur_position.settled_quantity.to_string(), eur_position.book_cost.to_string(), eur_position.realized_pnl.to_string()), ("90".into(), "4324.32".into(), "1917.12".into()));
    assert!(expected.merger_cash_receivables[0].receivable_confirmed && expected.successor_positions.iter().all(|value| value.position_booked) && !expected.writes_trades_or_cash && audit_cash_store(&db).is_ok());
    drop(db); let db = EncryptedDatabase::open(&dir.path().join("market.db"), Some(&DatabaseKey::from_bytes([26; 32]))).unwrap();
    assert_eq!(store::inspect(&db, &visible).unwrap(), expected); assert_eq!(store::inspect_successor_position(&db, &eur_target).unwrap(), eur_after_sale); assert!(audit_cash_store(&db).is_ok());
}

#[test]
fn multi_successor_cross_currency_multi_quote_cash_tax_reopens_with_eur_hkd_targets() {
    let (dir, mut db) = database();
    let mut input = inputs(); input.trades.truncate(1);
    let action = &mut input.observations[0];
    action.kind = CorporateActionKind::MergerAcquisition;
    action.terms.ratio_numerator = None; action.terms.ratio_denominator = None;
    action.terms.cash_per_unit = Some("1".parse().unwrap()); action.terms.cash_in_lieu_per_fractional_successor_unit = None; action.terms.successor_instrument = None;
    action.terms.successors = vec![
        SuccessorTerms { instrument: id(20000), ratio_numerator: "3".parse().unwrap(), ratio_denominator: "2".parse().unwrap() },
        SuccessorTerms { instrument: id(20001), ratio_numerator: "1".parse().unwrap(), ratio_denominator: "2".parse().unwrap() },
    ];
    prepare_inputs(&mut db, &input);
    let mut hkd_listing = book().listing_versions.into_iter().find(|listing| listing.id == id(19992)).unwrap();
    hkd_listing.id = id(19990); hkd_listing.currency = "HKD".into();
    nanfeng_storage::securities::save_listing(&mut db, hkd_listing).unwrap();
    for currency in ["EUR", "HKD"] {
        let registered = accounts::register_currency(&mut db, &id(15000), currency, 2, DAY + 90).unwrap();
        accounts::set_currency_enabled(&mut db, &id(15000), currency, registered.revision, true, DAY + 91).unwrap();
    }
    let eur_rate = FxRateObservation { id: id(19940), base_currency: "USD".into(), quote_currency: "EUR".into(), rate: Some("0.9".parse().unwrap()), effective_ms: DAY + 50, recorded_ms: DAY + 100, source: "synthetic multi-quote USD/EUR".into(), semantic_version: "1".into(), status: FxStatus::Official };
    let hkd_rate = FxRateObservation { id: id(19942), base_currency: "USD".into(), quote_currency: "HKD".into(), rate: Some("7.8".parse().unwrap()), effective_ms: DAY + 50, recorded_ms: DAY + 100, source: "synthetic multi-quote USD/HKD".into(), semantic_version: "1".into(), status: FxStatus::Official };
    for (rate, context_id) in [(&eur_rate, 19941), (&hkd_rate, 19943)] {
        fx_rates::save(&mut db, rate).unwrap();
        fx_reporting::save_context(&mut db, &FxContext { id: id(context_id), owner: id(15000), observation_id: rate.id.clone(), timezone: "Etc/UTC".into(), utc_offset_minutes: 0, market_date: "1970-01-02".into(), session: MarketSessionStatus::Trading, source: rate.source.clone(), evidence: "human confirmed direct multi-quote successor rate".into(), confirmed_by: id(15000), recorded_ms: DAY + 101 }, &human()).unwrap();
    }
    let mut details = details(DAY + 50); details.payable_ms = Some(DAY + 60);
    details.successor_allocations = vec![
        SuccessorAllocation { instrument: id(20000), listing: id(19993), listing_revision: 1, cost_numerator: "4".parse().unwrap(), cost_denominator: "5".parse().unwrap() },
        SuccessorAllocation { instrument: id(20001), listing: id(19990), listing_revision: 1, cost_numerator: "1".parse().unwrap(), cost_denominator: "10".parse().unwrap() },
    ];
    details.successor_allocation_fx = vec![
        SuccessorAllocationFxProof { instrument: id(20000), listing: id(19993), listing_revision: 1, proof: SuccessorFxProof { base_currency: "USD".into(), quote_currency: "EUR".into(), rate: "0.9".parse().unwrap(), observation_id: eur_rate.id.clone(), context_id: id(19941), effective_ms: DAY + 50, known_ms: DAY + 500, max_age_ms: 1_000 } },
        SuccessorAllocationFxProof { instrument: id(20001), listing: id(19990), listing_revision: 1, proof: SuccessorFxProof { base_currency: "USD".into(), quote_currency: "HKD".into(), rate: "7.8".parse().unwrap(), observation_id: hkd_rate.id.clone(), context_id: id(19943), effective_ms: DAY + 50, known_ms: DAY + 500, max_age_ms: 1_000 } },
    ];
    let untaxed = store::preview(&db, &request(), &id(19101), &details).unwrap().1.unwrap();
    assert_eq!(untaxed.version, nanfeng_core::action_application::MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_CASH_VERSION);
    details.withholding_tax = Some("5".parse().unwrap()); details.withholding_tax_jurisdiction = Some("US".into());
    let candidate = store::preview(&db, &request(), &id(19101), &details).unwrap().1.unwrap();
    assert_eq!(candidate.version, nanfeng_core::action_application::MULTI_SUCCESSOR_CROSS_CURRENCY_MULTI_QUOTE_CASH_TAX_VERSION);
    let mut forged = candidate.clone(); forged.details.successor_allocation_fx[1].proof.observation_id = eur_rate.id.clone();
    assert!(store::apply(&mut db, &command(&forged, 25), &human()).is_err());
    store::apply(&mut db, &command(&candidate, 24), &human()).unwrap();
    let mut visible = current_request(); let pending = store::inspect(&db, &visible).unwrap();
    assert_eq!((pending.successor_positions[0].cost_currency.as_str(), pending.successor_positions[0].book_cost.to_string(), pending.successor_positions[1].cost_currency.as_str(), pending.successor_positions[1].book_cost.to_string()), ("EUR", "7207.2".into(), "HKD", "7807.8".into()));
    let receivable = pending.merger_cash_receivables[0].clone();
    assert_eq!((receivable.currency.as_str(), receivable.amount.to_string(), receivable.book_cost.to_string(), receivable.withholding_tax_jurisdiction.as_deref()), ("USD", "95".into(), "1001".into(), Some("US")));
    store::confirm_merger_cash_receivable(&mut db, &ConfirmMergerCashReceivable { id: id(19944), request: visible.clone(), application_id: receivable.application_id.clone(), expected_entitlement_fingerprint: fingerprint(&receivable), recorded_ms: DAY + 601, evidence: "human confirmed USD multi-quote net receivable".into() }, &human()).unwrap();
    for (n, entitlement) in pending.successor_positions.iter().enumerate() {
        store::deliver_successor_position(&mut db, &DeliverSuccessorPosition { id: id(19945 + n as u32), request: visible.clone(), application_id: entitlement.application_id.clone(), expected_entitlement_fingerprint: fingerprint(entitlement), recorded_ms: DAY + 602 + n as i64, evidence: "human confirmed multi-quote successor delivery".into() }, &human()).unwrap();
    }
    visible.known_ms = DAY + 620; let expected = store::inspect(&db, &visible).unwrap();
    for (instrument, listing, currency, cost) in [(20000, 19993, "EUR", "7207.2"), (20001, 19990, "HKD", "7807.8")] {
        let target = SuccessorPositionRequest { context: visible.scope.context.clone(), catalog: visible.scope.catalog.clone(), instrument: id(instrument), listing: id(listing), listing_revision: 1, business_ms: visible.business_ms, known_ms: visible.known_ms };
        let position = store::inspect_successor_position(&db, &target).unwrap().position.unwrap();
        assert_eq!((position.currency.as_str(), position.settled_quantity.to_string(), position.book_cost.to_string()), (currency, if instrument == 20000 { "150".into() } else { "50".into() }, cost.into()));
    }
    let mut sale = trade(27, nanfeng_core::trade_executions::TradeSide::Sell, "60", "80", DAY + 100);
    sale.instrument = id(20000); sale.listing = id(19993); sale.listing_revision = 1;
    sale.currency = "EUR".into(); sale.fee = "0".parse().unwrap(); sale.tax = "0".parse().unwrap();
    nanfeng_storage::trade_executions::save(&mut db, &sale).unwrap();
    let eur_target = SuccessorPositionRequest { context: visible.scope.context.clone(), catalog: visible.scope.catalog.clone(), instrument: id(20000), listing: id(19993), listing_revision: 1, business_ms: visible.business_ms, known_ms: visible.known_ms };
    let eur_after_sale = store::inspect_successor_position(&db, &eur_target).unwrap();
    let eur_position = eur_after_sale.position.as_ref().unwrap();
    assert_eq!((eur_position.settled_quantity.to_string(), eur_position.book_cost.to_string(), eur_position.realized_pnl.to_string()), ("90".into(), "4324.32".into(), "1917.12".into()));
    assert!(expected.merger_cash_receivables[0].receivable_confirmed && expected.successor_positions.iter().all(|value| value.position_booked) && !expected.writes_trades_or_cash && audit_cash_store(&db).is_ok());
    drop(db); let db = EncryptedDatabase::open(&dir.path().join("market.db"), Some(&DatabaseKey::from_bytes([26; 32]))).unwrap();
    assert_eq!(store::inspect(&db, &visible).unwrap(), expected); assert_eq!(store::inspect_successor_position(&db, &eur_target).unwrap(), eur_after_sale); assert!(audit_cash_store(&db).is_ok());
}
#[test]
fn human_application_is_idempotent_and_never_writes_trade_or_cash_facts() {
    let (_dir, mut db) = database();
    prepare(&mut db);
    let before = counts(&db);
    let c = apply_command(&db);
    assert_eq!(counts(&db), before);
    assert!(store::apply(&mut db, &c, &ProjectionActor::Automated).is_err());
    let r = store::apply(&mut db, &c, &human()).unwrap();
    assert_eq!(store::apply(&mut db, &c, &human()).unwrap(), r);
    assert!(store::apply(&mut db, &c, &ProjectionActor::Automated).is_err());
    let s = snapshot_command(&db, &current_request(), 1);
    let old = store::save_snapshot(&mut db, &s, &human()).unwrap();
    assert_eq!(store::save_snapshot(&mut db, &s, &human()).unwrap(), old);
    let view = store::refresh(&mut db, &id(19650), &current_request()).unwrap();
    assert_eq!(view.position.unwrap().book_cost.to_string(), "8008");
    assert_eq!(counts(&db), [2, 0, 1, 1]);
    let a = audit_cash_store(&db).unwrap();
    assert_eq!(
        (
            a.audit_version,
            a.action_applications,
            a.action_projection_snapshots,
            a.action_projection_caches
        ),
        (52, 1, 1, 1)
    );
}
#[test]
fn append_revocation_stales_current_cache_but_keeps_frozen_snapshot() {
    let (_dir, mut db) = database();
    let old = populate(&mut db);
    store::refresh(&mut db, &id(19650), &current_request()).unwrap();
    let cmd = revoke_command();
    store::revoke(&mut db, &cmd, &human()).unwrap();
    assert!(store::load_cache(&db, &request().scope.context, &id(19650)).is_err());
    assert!(audit_cash_store(&db).is_err());
    assert_eq!(
        store::load_snapshot(&db, &request().scope.context, &id(19601)).unwrap(),
        old
    );
    let r = store::refresh(&mut db, &id(19650), &revoked_request()).unwrap();
    assert_eq!(r.status, CostStatus::Blocked);
    assert_eq!(store::revoke(&mut db, &cmd, &human()).unwrap().id, cmd.id);
    assert_eq!(counts(&db), [2, 0, 2, 1]);
    assert!(audit_cash_store(&db).is_ok());
}
#[test]
fn corrected_trade_requires_new_human_review_and_old_snapshot_replays() {
    let (_dir, mut db) = database();
    let old = populate(&mut db);
    store::refresh(&mut db, &id(19650), &current_request()).unwrap();
    correct(&mut db);
    assert!(store::load_cache(&db, &request().scope.context, &id(19650)).is_err());
    assert_eq!(
        store::load_snapshot(&db, &request().scope.context, &id(19601)).unwrap(),
        old
    );
    let mut q = current_request();
    q.known_ms = DAY + 900;
    assert_eq!(store::inspect(&db, &q).unwrap().status, CostStatus::Blocked);
    let mut rev = revoke_command();
    rev.request = q.clone();
    rev.recorded_ms = DAY + 901;
    store::revoke(&mut db, &rev, &human()).unwrap();
    q.known_ms = DAY + 902;
    let c = store::preview(&db, &q, &id(19101), &details(DAY + 50))
        .unwrap()
        .1
        .unwrap();
    store::apply(&mut db, &command(&c, 2), &human()).unwrap();
    q.known_ms = DAY + 906;
    let r = store::refresh(&mut db, &id(19650), &q).unwrap();
    assert_eq!(r.position.unwrap().book_cost.to_string(), "9608");
    assert!(audit_cash_store(&db).is_ok());
    assert_eq!(counts(&db), [4, 0, 3, 1]);
}
#[test]
fn unknown_history_and_unconfirmed_scope_are_saved_without_application() {
    let (_dir, mut db) = database();
    prepare(&mut db);
    let mut q = request();
    q.scope.history = None;
    let c = snapshot_command(&db, &q, 1);
    let s = store::save_snapshot(&mut db, &c, &human()).unwrap();
    assert_eq!(s.report.status, CostStatus::Unknown);
    store::refresh(&mut db, &id(19650), &q).unwrap();
    assert!(
        store::preview(&db, &q, &id(19101), &details(DAY + 50))
            .unwrap()
            .1
            .is_none()
    );
    assert_eq!(counts(&db), [2, 0, 0, 1]);
    assert!(audit_cash_store(&db).is_ok());
}
#[test]
fn self_hashed_result_permission_and_omitted_trade_forgeries_are_rejected() {
    for kind in ["cache", "record", "result", "records"] {
        let (_dir, mut db) = database();
        populate(&mut db);
        store::refresh(&mut db, &id(19650), &current_request()).unwrap();
        forge(&mut db, kind);
        assert!(audit_cash_store(&db).is_err(), "{kind}");
        if kind == "cache" {
            assert!(store::load_cache(&db, &request().scope.context, &id(19650)).is_err());
            store::refresh(&mut db, &id(19650), &current_request()).unwrap();
            assert!(audit_cash_store(&db).is_ok());
        } else if kind == "record" {
            assert!(store::load_record(&db, &request().scope.context, &id(19401)).is_err());
        } else {
            assert!(store::load_snapshot(&db, &request().scope.context, &id(19601)).is_err());
        }
    }
}
#[test]
fn immutable_application_snapshot_and_owner_scope_survive_reopen() {
    let (dir, mut db) = database();
    let old = populate(&mut db);
    let report = store::refresh(&mut db, &id(19650), &current_request()).unwrap();
    for table in [
        "corporate_action_applications",
        "action_projection_snapshots",
    ] {
        for sql in [
            format!("UPDATE {table} SET recorded_ms=0"),
            format!("DELETE FROM {table}"),
            format!("INSERT OR REPLACE INTO {table} SELECT * FROM {table}"),
        ] {
            assert!(db.write(|tx| tx.execute_batch(&sql)).is_err());
        }
    }
    let mut other = request().scope.context;
    other.owner = id(19999);
    assert!(store::load_snapshot(&db, &other, &id(19601)).is_err());
    assert!(store::load_record(&db, &other, &id(19401)).is_err());
    let before = audit_cash_store(&db).unwrap();
    drop(db);
    let db = EncryptedDatabase::open(
        &dir.path().join("market.db"),
        Some(&DatabaseKey::from_bytes([26; 32])),
    )
    .unwrap();
    assert_eq!(
        store::load_snapshot(&db, &request().scope.context, &id(19601)).unwrap(),
        old
    );
    assert_eq!(
        store::load_cache(&db, &request().scope.context, &id(19650)).unwrap(),
        report
    );
    assert_eq!(audit_cash_store(&db).unwrap(), before);
}

#[test]
fn stock_dividend_application_and_projection_survive_encrypted_reopen() {
    let (dir, mut db) = database();
    let mut input = inputs();
    input.observations[0].kind = CorporateActionKind::StockDividend;
    input.observations[0].terms.ratio_numerator = Some("11".parse().unwrap());
    input.observations[0].terms.ratio_denominator = Some("10".parse().unwrap());
    prepare_inputs(&mut db, &input);

    let candidate = store::preview(&db, &request(), &id(19101), &details(DAY + 50))
        .unwrap()
        .1
        .unwrap();
    store::apply(&mut db, &command(&candidate, 1), &human()).unwrap();
    let report = store::refresh(&mut db, &id(19650), &current_request()).unwrap();
    assert_eq!(
        report
            .position
            .as_ref()
            .unwrap()
            .settled_quantity
            .to_string(),
        "70"
    );
    assert_eq!(
        report.position.as_ref().unwrap().book_cost.to_string(),
        "6370"
    );
    assert!(report.dividends.is_empty());
    assert_eq!(counts(&db), [2, 0, 1, 0]);

    let audit = audit_cash_store(&db).unwrap();
    drop(db);
    let db = EncryptedDatabase::open(
        &dir.path().join("market.db"),
        Some(&DatabaseKey::from_bytes([26; 32])),
    )
    .unwrap();
    let reopened = store::load_cache(&db, &request().scope.context, &id(19650)).unwrap();
    assert_eq!(reopened, report);
    assert_eq!(audit_cash_store(&db).unwrap(), audit);
}

#[test]
fn fund_split_application_and_projection_survive_encrypted_reopen() {
    let (dir, mut db) = database();
    let mut input = inputs();
    input.instrument.kind = InstrumentKind::Etf;
    input.observations[0].kind = CorporateActionKind::FundSplit;
    input.observations[0].terms.ratio_numerator = Some("2".parse().unwrap());
    input.observations[0].terms.ratio_denominator = Some("1".parse().unwrap());
    prepare_inputs(&mut db, &input);

    let candidate = store::preview(&db, &request(), &id(19101), &details(DAY + 50))
        .unwrap()
        .1
        .expect("an exact fund split should be reviewable");
    assert!(matches!(
        &candidate.proposal,
        nanfeng_core::corporate_action_proposals::CorporateActionProposal::Proposal {
            kind: CorporateActionKind::FundSplit,
            settled_quantity_after,
            book_cost_after,
            cash_entitlement: None,
            ..
        } if settled_quantity_after.to_string() == "200" && book_cost_after.to_string() == "10010"
    ));
    store::apply(&mut db, &command(&candidate, 1), &human()).unwrap();
    let report = store::refresh(&mut db, &id(19650), &current_request()).unwrap();
    let position = report.position.as_ref().expect("fund split should replay a position");
    assert_eq!(position.settled_quantity.to_string(), "160");
    assert_eq!(position.book_cost.to_string(), "8008");
    assert!(report.dividends.is_empty());
    assert!(!report.writes_trades_or_cash);
    assert_eq!(counts(&db), [2, 0, 1, 0]);

    let audit = audit_cash_store(&db).unwrap();
    drop(db);
    let db = EncryptedDatabase::open(
        &dir.path().join("market.db"),
        Some(&DatabaseKey::from_bytes([26; 32])),
    )
    .unwrap();
    assert_eq!(
        store::load_cache(&db, &request().scope.context, &id(19650)).unwrap(),
        report
    );
    assert_eq!(audit_cash_store(&db).unwrap(), audit);
}

#[test]
fn fund_split_rejects_a_non_etf_at_the_sqlcipher_preview_seam() {
    let (_dir, mut db) = database();
    let mut input = inputs();
    input.instrument.kind = InstrumentKind::Stock;
    input.observations[0].kind = CorporateActionKind::FundSplit;
    input.observations[0].terms.ratio_numerator = Some("2".parse().unwrap());
    input.observations[0].terms.ratio_denominator = Some("1".parse().unwrap());
    prepare_inputs(&mut db, &input);

    let (report, candidate) = store::preview(&db, &request(), &id(19101), &details(DAY + 50)).unwrap();
    assert!(candidate.is_none());
    assert_eq!(report.issue.as_deref(), Some("fund_action_requires_etf"));
    assert_eq!(counts(&db), [2, 0, 0, 0]);
    assert!(audit_cash_store(&db).is_ok());
}

#[test]
fn fund_distribution_application_and_entitlement_survive_encrypted_reopen() {
    let (dir, mut db) = database();
    let mut input = inputs();
    input.instrument.kind = InstrumentKind::Etf;
    input.observations[0].kind = CorporateActionKind::FundDistribution;
    input.observations[0].terms.ratio_numerator = None;
    input.observations[0].terms.ratio_denominator = None;
    input.observations[0].terms.cash_per_unit = Some("1".parse().unwrap());
    prepare_inputs(&mut db, &input);

    let mut confirmed = details(DAY + 50);
    confirmed.payable_ms = Some(DAY + 60);
    confirmed.withholding_tax = Some("10".parse().unwrap());
    let candidate = store::preview(&db, &request(), &id(19101), &confirmed)
        .unwrap()
        .1
        .expect("an exact fund distribution should be reviewable");
    store::apply(&mut db, &command(&candidate, 1), &human()).unwrap();
    let report = store::refresh(&mut db, &id(19650), &current_request()).unwrap();
    let position = report.position.as_ref().expect("fund distribution should replay a position");
    assert_eq!(position.settled_quantity.to_string(), "60");
    assert_eq!(position.book_cost.to_string(), "6006");
    assert_eq!(report.dividends.len(), 1);
    let entitlement = &report.dividends[0];
    assert_eq!(
        (
            entitlement.gross.to_string(),
            entitlement.tax.to_string(),
            entitlement.net.to_string(),
            entitlement.due,
            entitlement.cash_booked,
        ),
        ("100".into(), "10".into(), "90".into(), true, false)
    );
    assert!(!report.writes_trades_or_cash);
    assert_eq!(counts(&db), [2, 0, 1, 0]);

    let audit = audit_cash_store(&db).unwrap();
    drop(db);
    let db = EncryptedDatabase::open(
        &dir.path().join("market.db"),
        Some(&DatabaseKey::from_bytes([26; 32])),
    )
    .unwrap();
    assert_eq!(
        store::load_cache(&db, &request().scope.context, &id(19650)).unwrap(),
        report
    );
    assert_eq!(audit_cash_store(&db).unwrap(), audit);
}

#[test]
fn fund_distribution_rejects_a_non_etf_at_the_sqlcipher_preview_seam() {
    let (_dir, mut db) = database();
    let mut input = inputs();
    input.instrument.kind = InstrumentKind::Stock;
    input.observations[0].kind = CorporateActionKind::FundDistribution;
    input.observations[0].terms.ratio_numerator = None;
    input.observations[0].terms.ratio_denominator = None;
    input.observations[0].terms.cash_per_unit = Some("1".parse().unwrap());
    prepare_inputs(&mut db, &input);

    let mut details = details(DAY + 50);
    details.payable_ms = Some(DAY + 60);
    details.withholding_tax = Some("10".parse().unwrap());
    let (report, candidate) =
        store::preview(&db, &request(), &id(19101), &details).unwrap();
    assert!(candidate.is_none());
    assert_eq!(report.issue.as_deref(), Some("fund_action_requires_etf"));
    assert_eq!(counts(&db), [2, 0, 0, 0]);
    assert!(audit_cash_store(&db).is_ok());
}

#[test]
fn adr_ratio_application_and_projection_survive_encrypted_reopen() {
    let (dir, mut db) = database();
    let mut input = inputs();
    input.instrument.kind = InstrumentKind::DepositaryReceipt;
    input.observations[0].kind = CorporateActionKind::AdrRatio;
    input.observations[0].terms.ratio_numerator = Some("1".parse().unwrap());
    input.observations[0].terms.ratio_denominator = Some("2".parse().unwrap());
    prepare_inputs(&mut db, &input);

    let candidate = store::preview(&db, &request(), &id(19101), &details(DAY + 50))
        .unwrap()
        .1
        .unwrap();
    store::apply(&mut db, &command(&candidate, 1), &human()).unwrap();
    let report = store::refresh(&mut db, &id(19650), &current_request()).unwrap();
    let position = report.position.as_ref().unwrap();
    assert_eq!(position.settled_quantity.to_string(), "10");
    assert_eq!(position.book_cost.to_string(), "2002");
    assert_eq!(position.realized_pnl.to_string(), "-5611");
    assert!(report.dividends.is_empty());
    assert_eq!(counts(&db), [2, 0, 1, 0]);

    let audit = audit_cash_store(&db).unwrap();
    drop(db);
    let db = EncryptedDatabase::open(
        &dir.path().join("market.db"),
        Some(&DatabaseKey::from_bytes([26; 32])),
    )
    .unwrap();
    assert_eq!(
        store::load_cache(&db, &request().scope.context, &id(19650)).unwrap(),
        report
    );
    assert_eq!(audit_cash_store(&db).unwrap(), audit);
}

#[test]
fn rights_entitlement_and_unchanged_cash_survive_encrypted_reopen() {
    let (dir, mut db) = database();
    let mut input = inputs();
    let action = &mut input.observations[0];
    action.kind = CorporateActionKind::Rights;
    action.terms.ratio_numerator = Some("1".parse().unwrap());
    action.terms.ratio_denominator = Some("5".parse().unwrap());
    action.terms.cash_per_unit = Some("2.5".parse().unwrap());
    action.terms.successor_instrument = Some(id(19002));
    prepare_inputs(&mut db, &input);

    let mut confirmed = details(DAY + 50);
    confirmed.exercise_deadline_ms = Some(DAY + 90);
    confirmed.successor_listing = Some(id(19003));
    confirmed.successor_listing_revision = Some(1);
    let candidate = store::preview(&db, &request(), &id(19101), &confirmed)
        .unwrap()
        .1
        .unwrap();
    store::apply(&mut db, &command(&candidate, 1), &human()).unwrap();
    let report = store::refresh(&mut db, &id(19650), &current_request()).unwrap();
    assert_eq!(report.rights_entitlements.len(), 1);
    let rights = &report.rights_entitlements[0];
    assert_eq!(rights.deliverable_instrument, id(19002));
    assert_eq!(rights.quantity.to_string(), "20");
    assert_eq!(rights.subscription_price_per_unit.to_string(), "2.5");
    assert_eq!(rights.maximum_subscription_cash.to_string(), "50");
    assert!(!rights.exercise_booked);
    assert!(!rights.cash_booked);
    assert_eq!(
        report
            .position
            .as_ref()
            .unwrap()
            .settled_quantity
            .to_string(),
        "60"
    );
    assert_eq!(
        report.position.as_ref().unwrap().book_cost.to_string(),
        "6006"
    );
    assert!(report.dividends.is_empty());
    assert!(!report.writes_trades_or_cash);
    assert_eq!(counts(&db), [2, 0, 1, 0]);

    let audit = audit_cash_store(&db).unwrap();
    drop(db);
    let db = EncryptedDatabase::open(
        &dir.path().join("market.db"),
        Some(&DatabaseKey::from_bytes([26; 32])),
    )
    .unwrap();
    assert_eq!(
        store::load_cache(&db, &request().scope.context, &id(19650)).unwrap(),
        report
    );
    assert_eq!(audit_cash_store(&db).unwrap(), audit);
}

#[test]
fn rights_abandonment_reopens_and_expiry_never_creates_cash_or_securities() {
    let (dir, mut db) = database();
    let mut input = inputs();
    let action = &mut input.observations[0];
    action.kind = CorporateActionKind::Rights;
    action.terms.ratio_numerator = Some("1".parse().unwrap());
    action.terms.ratio_denominator = Some("5".parse().unwrap());
    action.terms.cash_per_unit = Some("2.5".parse().unwrap());
    action.terms.successor_instrument = Some(id(19002));
    prepare_inputs(&mut db, &input);
    let mut details = details(DAY + 50);
    details.exercise_deadline_ms = Some(DAY + 90);
    details.successor_listing = Some(id(19003));
    details.successor_listing_revision = Some(1);
    let candidate = store::preview(&db, &request(), &id(19101), &details).unwrap().1.unwrap();
    store::apply(&mut db, &command(&candidate, 1), &human()).unwrap();

    let mut before_expiry = request();
    before_expiry.business_ms = DAY + 80;
    before_expiry.known_ms = DAY + 550;
    let rights = store::inspect(&db, &before_expiry).unwrap().rights_entitlements[0].clone();
    let abandon = AbandonRightsEntitlement {
        id: id(19660), request: before_expiry.clone(), application_id: rights.application_id.clone(),
        expected_entitlement_fingerprint: nanfeng_core::research::fingerprint(&rights),
        recorded_ms: DAY + 560, evidence: "synthetic holder declines rights".into(),
    };
    let record = store::abandon_rights_entitlement(&mut db, &abandon, &human()).unwrap();
    before_expiry.known_ms = DAY + 570;
    assert!(store::inspect(&db, &before_expiry).unwrap().rights_entitlements[0].abandoned);
    let revoke = RevokeRightsEntitlementAbandonment {
        id: id(19661), request: before_expiry.clone(), target: record.id,
        recorded_ms: DAY + 580, reason: "synthetic corrected decline".into(),
    };
    store::revoke_rights_entitlement_abandonment(&mut db, &revoke, &human()).unwrap();
    before_expiry.known_ms = DAY + 590;
    let restored = store::inspect(&db, &before_expiry).unwrap();
    assert!(!restored.rights_entitlements[0].abandoned);
    assert!(!restored.writes_trades_or_cash);
    assert_eq!(counts(&db), [2, 0, 3, 0]);
    assert!(audit_cash_store(&db).is_ok());
    drop(db);
    let db = EncryptedDatabase::open(&dir.path().join("market.db"), Some(&DatabaseKey::from_bytes([26; 32]))).unwrap();
    let mut after_expiry = before_expiry;
    after_expiry.business_ms = DAY + 91;
    after_expiry.known_ms = DAY + 600;
    let expired = store::inspect(&db, &after_expiry).unwrap();
    assert!(expired.rights_entitlements[0].expired);
    assert!(!expired.rights_entitlements[0].abandoned);
    assert!(!expired.rights_entitlements[0].cash_booked);
    assert!(!expired.rights_entitlements[0].exercise_booked);
    assert!(!expired.writes_trades_or_cash);
    assert!(audit_cash_store(&db).is_ok());
}

#[test]
fn rights_sale_binds_only_existing_positive_cash_and_reopens() {
    let (dir, mut db) = database();
    let mut input = inputs();
    let action = &mut input.observations[0];
    action.kind = CorporateActionKind::Rights;
    action.terms.ratio_numerator = Some("1".parse().unwrap());
    action.terms.ratio_denominator = Some("5".parse().unwrap());
    action.terms.cash_per_unit = Some("2.5".parse().unwrap());
    action.terms.successor_instrument = Some(id(19002));
    prepare_inputs(&mut db, &input);
    let mut details = details(DAY + 50);
    details.exercise_deadline_ms = Some(DAY + 90);
    details.successor_listing = Some(id(19003));
    details.successor_listing_revision = Some(1);
    let candidate = store::preview(&db, &request(), &id(19101), &details).unwrap().1.unwrap();
    store::apply(&mut db, &command(&candidate, 1), &human()).unwrap();
    let mut before_expiry = request();
    before_expiry.business_ms = DAY + 80;
    before_expiry.known_ms = DAY + 550;
    let rights = store::inspect(&db, &before_expiry).unwrap().rights_entitlements[0].clone();
    let root = id(19664);
    append_cash(&mut db, &CashCommand {
        context: request().scope.context.clone(), id: id(19663),
        events: vec![NewEvent {
            id: root.clone(),
            evidence: Evidence { source: "synthetic-rights-sale".into(), natural_key: "rights-sale-positive-root-1".into(), version: "v1".into(), raw: b"existing positive rights sale cash".to_vec() },
            action: CashAction::Record { fact: CashFact { amount: "10".parse().unwrap(), currency: "USD".into(), effective_ms: DAY + 80, order: 1, order_domain: "synthetic-rights-sale".into() } },
        }],
    }, || Ok(DAY + 552)).unwrap();
    let mut sale_request = before_expiry.clone();
    sale_request.known_ms = DAY + 553;
    assert!(store::sell_rights_entitlement(&mut db, &SellRightsEntitlement {
        id: id(19665), request: sale_request.clone(), application_id: rights.application_id.clone(),
        expected_entitlement_fingerprint: fingerprint(&rights), quantity: Some("10".parse().unwrap()), cash_root: root.clone(),
        recorded_ms: DAY + 560, evidence: "synthetic holder confirms rights sale against existing cash root".into(),
    }, &ProjectionActor::Automated).is_err());
    let record = store::sell_rights_entitlement(&mut db, &SellRightsEntitlement {
        id: id(19665), request: sale_request.clone(), application_id: rights.application_id.clone(),
        expected_entitlement_fingerprint: fingerprint(&rights), quantity: Some("10".parse().unwrap()), cash_root: root,
        recorded_ms: DAY + 560, evidence: "synthetic holder confirms rights sale against existing cash root".into(),
    }, &human()).unwrap();
    before_expiry.known_ms = DAY + 570;
    let sold = store::inspect(&db, &before_expiry).unwrap();
    assert!(!sold.rights_entitlements[0].sold);
    assert_eq!((sold.rights_entitlements[0].sold_quantity.as_ref().unwrap().to_string(), sold.rights_entitlements[0].quantity.to_string(), sold.rights_entitlements[0].maximum_subscription_cash.to_string()), ("10".into(), "10".into(), "25".into()));
    assert!(!sold.rights_entitlements[0].exercise_booked && !sold.rights_entitlements[0].cash_booked);
    assert!(!sold.writes_trades_or_cash);
    let abandonment = AbandonRightsEntitlement {
        id: id(19667), request: before_expiry.clone(), application_id: rights.application_id.clone(),
        expected_entitlement_fingerprint: fingerprint(&sold.rights_entitlements[0]), recorded_ms: DAY + 575,
        evidence: "synthetic holder abandons the remaining rights after a partial sale".into(),
    };
    let abandonment_record = store::abandon_rights_entitlement(&mut db, &abandonment, &human()).unwrap();
    before_expiry.known_ms = DAY + 576;
    assert!(store::revoke_rights_entitlement_sale(&mut db, &RevokeRightsEntitlementSale {
        id: id(19668), request: before_expiry.clone(), target: record.id.clone(), recorded_ms: DAY + 577,
        reason: "cannot restore sold rights while the remainder remains abandoned".into(),
    }, &human()).is_err());
    store::revoke_rights_entitlement_abandonment(&mut db, &RevokeRightsEntitlementAbandonment {
        id: id(19669), request: before_expiry.clone(), target: abandonment_record.id, recorded_ms: DAY + 578,
        reason: "synthetic abandonment correction before sale correction".into(),
    }, &human()).unwrap();
    before_expiry.known_ms = DAY + 579;
    assert!(!store::inspect(&db, &before_expiry).unwrap().rights_entitlements[0].abandoned);
    let revoke = RevokeRightsEntitlementSale { id: id(19666), request: before_expiry.clone(), target: record.id.clone(), recorded_ms: DAY + 580, reason: "synthetic sale correction".into() };
    store::revoke_rights_entitlement_sale(&mut db, &revoke, &human()).unwrap();
    before_expiry.known_ms = DAY + 590;
    let restored = store::inspect(&db, &before_expiry).unwrap();
    assert!(restored.rights_entitlements[0].sold_quantity.is_none());
    assert_eq!(counts(&db), [2, 1, 5, 0]);
    assert!(audit_cash_store(&db).is_ok());
    assert_eq!(store::load_record(&db, &before_expiry.scope.context, &id(19665)).unwrap(), record);
    assert!(store::load_record(&db, &before_expiry.scope.context, &id(19666)).is_ok());
    drop(db);
    let db = EncryptedDatabase::open(&dir.path().join("market.db"), Some(&DatabaseKey::from_bytes([26; 32]))).unwrap();
    assert_eq!(store::inspect(&db, &before_expiry).unwrap(), restored);
    assert!(audit_cash_store(&db).is_ok());
}

#[test]
fn partial_rights_sale_exercise_and_delivery_only_replay_the_remaining_entitlement() {
    let (dir, mut db) = database();
    let mut input = inputs();
    let action = &mut input.observations[0];
    action.kind = CorporateActionKind::Rights;
    action.terms.ratio_numerator = Some("1".parse().unwrap());
    action.terms.ratio_denominator = Some("5".parse().unwrap());
    action.terms.cash_per_unit = Some("2.5".parse().unwrap());
    action.terms.successor_instrument = Some(id(19997));
    prepare_inputs(&mut db, &input);
    let mut details = details(DAY + 50);
    details.exercise_deadline_ms = Some(DAY + 90);
    details.successor_listing = Some(id(19996));
    details.successor_listing_revision = Some(1);
    let candidate = store::preview(&db, &request(), &id(19101), &details).unwrap().1.unwrap();
    store::apply(&mut db, &command(&candidate, 1), &human()).unwrap();

    let mut visible = request();
    visible.business_ms = DAY + 80;
    visible.known_ms = DAY + 550;
    let rights = store::inspect(&db, &visible).unwrap().rights_entitlements[0].clone();
    let sale_root = id(19700);
    append_cash(&mut db, &CashCommand {
        context: visible.scope.context.clone(), id: id(19699),
        events: vec![NewEvent {
            id: sale_root.clone(),
            evidence: Evidence { source: "synthetic-rights-partial-flow".into(), natural_key: "rights-partial-sale-cash-root-1".into(), version: "v1".into(), raw: b"existing positive partial rights sale cash".to_vec() },
            action: CashAction::Record { fact: CashFact { amount: "10".parse().unwrap(), currency: "USD".into(), effective_ms: DAY + 80, order: 1, order_domain: "synthetic-rights-partial-flow".into() } },
        }],
    }, || Ok(DAY + 552)).unwrap();
    let mut sale_request = visible.clone();
    sale_request.known_ms = DAY + 553;
    let sale = store::sell_rights_entitlement(&mut db, &SellRightsEntitlement {
        id: id(19701), request: sale_request.clone(), application_id: rights.application_id.clone(),
        expected_entitlement_fingerprint: fingerprint(&rights), quantity: Some("10".parse().unwrap()), cash_root: sale_root,
        recorded_ms: DAY + 560, evidence: "human confirms the partial sale against existing cash".into(),
    }, &human()).unwrap();
    visible.known_ms = DAY + 570;
    let sold = store::inspect(&db, &visible).unwrap();
    assert_eq!((sold.rights_entitlements[0].quantity.to_string(), sold.rights_entitlements[0].maximum_subscription_cash.to_string()), ("10".into(), "25".into()));
    let exercise = ExerciseRightsEntitlement {
        id: id(19702), request: visible.clone(), application_id: rights.application_id.clone(),
        expected_entitlement_fingerprint: fingerprint(&sold.rights_entitlements[0]),
        recorded_ms: DAY + 571, evidence: "human confirms exercise of the remaining rights".into(),
    };
    store::exercise_rights_entitlement(&mut db, &exercise, &human()).unwrap();
    visible.known_ms = DAY + 572;
    let exercised = store::inspect(&db, &visible).unwrap().rights_entitlements[0].clone();
    let subscription_root = id(19704);
    append_cash(&mut db, &CashCommand {
        context: visible.scope.context.clone(), id: id(19703),
        events: vec![NewEvent {
            id: subscription_root.clone(),
            evidence: Evidence { source: "synthetic-rights-partial-flow".into(), natural_key: "rights-partial-subscription-cash-root-1".into(), version: "v1".into(), raw: b"existing negative remaining rights subscription cash".to_vec() },
            action: CashAction::Record { fact: CashFact {
                amount: "-25".parse().unwrap(), currency: "USD".into(), effective_ms: DAY + 80, order: 2,
                order_domain: "synthetic-rights-partial-flow".into(),
            } },
        }],
    }, || Ok(DAY + 573)).unwrap();
    store::bind_rights_exercise_cash(&mut db, &BindRightsExerciseCash {
        id: id(19705), request: visible.clone(), application_id: rights.application_id.clone(),
        expected_entitlement_fingerprint: fingerprint(&exercised), cash_root: subscription_root,
        recorded_ms: DAY + 574, evidence: "human binds existing remaining subscription cash".into(),
    }, &human()).unwrap();
    visible.known_ms = DAY + 575;
    let pending = store::inspect(&db, &visible).unwrap();
    let entitlement = pending.successor_positions[0].clone();
    assert_eq!((entitlement.quantity.to_string(), entitlement.book_cost.to_string()), ("10".into(), "25".into()));
    store::deliver_successor_position(&mut db, &DeliverSuccessorPosition {
        id: id(19706), request: visible.clone(), application_id: entitlement.application_id.clone(),
        expected_entitlement_fingerprint: fingerprint(&entitlement), recorded_ms: DAY + 576,
        evidence: "human confirms delivery of only the remaining exercised rights".into(),
    }, &human()).unwrap();
    visible.known_ms = DAY + 577;
    let delivered = store::inspect(&db, &visible).unwrap();
    assert_eq!(delivered.status, CostStatus::Ready, "{:?}", delivered.issue);
    assert!(delivered.successor_positions[0].position_booked);
    assert_eq!((delivered.successor_positions[0].quantity.to_string(), delivered.successor_positions[0].book_cost.to_string()), ("10".into(), "25".into()));
    assert!(store::revoke_rights_entitlement_sale(&mut db, &RevokeRightsEntitlementSale {
        id: id(19707), request: visible.clone(), target: sale.id,
        recorded_ms: DAY + 578, reason: "cannot restore sold rights after delivering the remainder".into(),
    }, &human()).is_err());
    let target = SuccessorPositionRequest { context: visible.scope.context.clone(), catalog: visible.scope.catalog.clone(), instrument: id(19997), listing: id(19996), listing_revision: 1, business_ms: DAY + 250, known_ms: visible.known_ms };
    let position = store::inspect_successor_position(&db, &target).unwrap().position.unwrap();
    assert_eq!((position.settled_quantity.to_string(), position.book_cost.to_string()), ("10".into(), "25".into()));
    assert!(!delivered.writes_trades_or_cash);
    assert!(audit_cash_store(&db).is_ok());
    drop(db);
    let db = EncryptedDatabase::open(&dir.path().join("market.db"), Some(&DatabaseKey::from_bytes([26; 32]))).unwrap();
    assert_eq!(store::inspect(&db, &visible).unwrap(), delivered);
    assert_eq!(store::inspect_successor_position(&db, &target).unwrap().position.unwrap(), position);
    assert!(audit_cash_store(&db).is_ok());
}

#[test]
fn rights_exercise_confirmation_reopens_and_never_writes_cash_or_securities() {
    let (dir, mut db) = database();
    let mut input = inputs();
    let action = &mut input.observations[0];
    action.kind = CorporateActionKind::Rights;
    action.terms.ratio_numerator = Some("1".parse().unwrap());
    action.terms.ratio_denominator = Some("5".parse().unwrap());
    action.terms.cash_per_unit = Some("2.5".parse().unwrap());
    action.terms.successor_instrument = Some(id(19002));
    prepare_inputs(&mut db, &input);
    let mut details = details(DAY + 50);
    details.exercise_deadline_ms = Some(DAY + 90);
    details.successor_listing = Some(id(19003));
    details.successor_listing_revision = Some(1);
    let candidate = store::preview(&db, &request(), &id(19101), &details).unwrap().1.unwrap();
    store::apply(&mut db, &command(&candidate, 1), &human()).unwrap();

    let mut before_expiry = request();
    before_expiry.business_ms = DAY + 80;
    before_expiry.known_ms = DAY + 550;
    let rights = store::inspect(&db, &before_expiry).unwrap().rights_entitlements[0].clone();
    let exercise = ExerciseRightsEntitlement {
        id: id(19670), request: before_expiry.clone(), application_id: rights.application_id.clone(),
        expected_entitlement_fingerprint: nanfeng_core::research::fingerprint(&rights),
        recorded_ms: DAY + 560, evidence: "synthetic holder confirms full rights exercise".into(),
    };
    let record = store::exercise_rights_entitlement(&mut db, &exercise, &human()).unwrap();
    before_expiry.known_ms = DAY + 570;
    let exercised = store::inspect(&db, &before_expiry).unwrap();
    assert!(exercised.rights_entitlements[0].exercise_booked);
    assert!(!exercised.rights_entitlements[0].cash_booked);
    assert!(!exercised.writes_trades_or_cash);

    let revoke = RevokeRightsEntitlementExercise {
        id: id(19671), request: before_expiry.clone(), target: record.id,
        recorded_ms: DAY + 580, reason: "synthetic holder corrected exercise confirmation".into(),
    };
    store::revoke_rights_entitlement_exercise(&mut db, &revoke, &human()).unwrap();
    before_expiry.known_ms = DAY + 590;
    assert!(!store::inspect(&db, &before_expiry).unwrap().rights_entitlements[0].exercise_booked);
    assert_eq!(counts(&db), [2, 0, 3, 0]);
    assert!(audit_cash_store(&db).is_ok());
    drop(db);
    let db = EncryptedDatabase::open(&dir.path().join("market.db"), Some(&DatabaseKey::from_bytes([26; 32]))).unwrap();
    let reopened = store::inspect(&db, &before_expiry).unwrap();
    assert!(!reopened.rights_entitlements[0].exercise_booked);
    assert!(!reopened.writes_trades_or_cash);
    assert!(audit_cash_store(&db).is_ok());
}

#[test]
fn exercised_rights_bind_only_to_an_existing_exact_negative_cash_root_and_reopen() {
    let (dir, mut db) = database();
    let mut input = inputs();
    let action = &mut input.observations[0];
    action.kind = CorporateActionKind::Rights;
    action.terms.ratio_numerator = Some("1".parse().unwrap());
    action.terms.ratio_denominator = Some("5".parse().unwrap());
    action.terms.cash_per_unit = Some("2.5".parse().unwrap());
    action.terms.successor_instrument = Some(id(19997));
    prepare_inputs(&mut db, &input);
    let mut details = details(DAY + 50);
    details.exercise_deadline_ms = Some(DAY + 90);
    details.successor_listing = Some(id(19996));
    details.successor_listing_revision = Some(1);
    let candidate = store::preview(&db, &request(), &id(19101), &details).unwrap().1.unwrap();
    store::apply(&mut db, &command(&candidate, 1), &human()).unwrap();
    let mut before_expiry = request();
    before_expiry.business_ms = DAY + 80;
    before_expiry.known_ms = DAY + 550;
    let rights = store::inspect(&db, &before_expiry).unwrap().rights_entitlements[0].clone();
    let exercise = ExerciseRightsEntitlement {
        id: id(19670), request: before_expiry.clone(), application_id: rights.application_id.clone(),
        expected_entitlement_fingerprint: nanfeng_core::research::fingerprint(&rights),
        recorded_ms: DAY + 560, evidence: "synthetic holder confirms full rights exercise".into(),
    };
    store::exercise_rights_entitlement(&mut db, &exercise, &human()).unwrap();
    let mut binding_request = before_expiry.clone();
    binding_request.known_ms = DAY + 562;
    let exercised = store::inspect(&db, &binding_request).unwrap().rights_entitlements[0].clone();
    let positive_root = id(19672);
    append_cash(&mut db, &CashCommand {
        context: request().scope.context.clone(), id: id(19671),
        events: vec![NewEvent {
            id: positive_root.clone(),
            evidence: Evidence { source: "synthetic-rights-cash".into(), natural_key: "rights-subscription-positive-cash-root-1".into(), version: "v1".into(), raw: b"incorrect positive synthetic rights subscription cash".to_vec() },
            action: CashAction::Record { fact: CashFact { amount: rights.maximum_subscription_cash, currency: "USD".into(), effective_ms: DAY + 80, order: 1, order_domain: "synthetic-rights-cash".into() } },
        }],
    }, || Ok(DAY + 562)).unwrap();
    assert!(store::bind_rights_exercise_cash(&mut db, &BindRightsExerciseCash {
        id: id(19684), request: binding_request.clone(), application_id: rights.application_id.clone(),
        expected_entitlement_fingerprint: nanfeng_core::research::fingerprint(&exercised), cash_root: positive_root,
        recorded_ms: DAY + 563, evidence: "positive cash must never bind rights exercise".into(),
    }, &human()).is_err());
    let early_root = id(19683);
    append_cash(&mut db, &CashCommand {
        context: request().scope.context.clone(), id: id(19682),
        events: vec![NewEvent {
            id: early_root.clone(),
            evidence: Evidence { source: "synthetic-rights-cash".into(), natural_key: "rights-subscription-early-cash-root-1".into(), version: "v1".into(), raw: b"early synthetic rights subscription cash".to_vec() },
            action: CashAction::Record { fact: CashFact { amount: "0".parse::<nanfeng_core::decimal::DecimalValue>().unwrap().checked_sub_exact(rights.maximum_subscription_cash).unwrap(), currency: "USD".into(), effective_ms: DAY + 79, order: 1, order_domain: "synthetic-rights-cash".into() } },
        }],
    }, || Ok(DAY + 562)).unwrap();
    assert!(store::bind_rights_exercise_cash(&mut db, &BindRightsExerciseCash {
        id: id(19685), request: binding_request.clone(), application_id: rights.application_id.clone(),
        expected_entitlement_fingerprint: nanfeng_core::research::fingerprint(&exercised), cash_root: early_root,
        recorded_ms: DAY + 563, evidence: "cash before rights exercise must never bind".into(),
    }, &human()).is_err());
    let cash_root = id(19675);
    append_cash(&mut db, &CashCommand {
        context: request().scope.context.clone(), id: id(19674),
        events: vec![NewEvent {
            id: cash_root.clone(),
            evidence: Evidence { source: "synthetic-rights-cash".into(), natural_key: "rights-subscription-cash-root-1".into(), version: "v1".into(), raw: b"confirmed synthetic rights subscription cash".to_vec() },
            action: CashAction::Record { fact: CashFact {
                amount: "0".parse::<nanfeng_core::decimal::DecimalValue>().unwrap().checked_sub_exact(rights.maximum_subscription_cash).unwrap(), currency: "USD".into(), effective_ms: DAY + 80,
                order: 3, order_domain: "synthetic-rights-cash".into(),
            } },
        }],
    }, || Ok(DAY + 562)).unwrap();
    let binding = BindRightsExerciseCash {
        id: id(19676), request: binding_request.clone(), application_id: rights.application_id.clone(),
        expected_entitlement_fingerprint: nanfeng_core::research::fingerprint(&exercised), cash_root: cash_root.clone(),
        recorded_ms: DAY + 563, evidence: "synthetic subscription cash root matched to exercised rights".into(),
    };
    let record = store::bind_rights_exercise_cash(&mut db, &binding, &human()).unwrap();
    assert_eq!(store::bind_rights_exercise_cash(&mut db, &binding, &human()).unwrap(), record);
    let mut visible = binding_request.clone();
    visible.known_ms = DAY + 570;
    let booked = store::inspect(&db, &visible).unwrap();
    assert!(booked.rights_entitlements[0].exercise_booked);
    assert!(booked.rights_entitlements[0].cash_booked);
    assert!(!booked.writes_trades_or_cash);
    assert!(audit_cash_store(&db).is_ok());
    drop(db);
    let mut db = EncryptedDatabase::open(&dir.path().join("market.db"), Some(&DatabaseKey::from_bytes([26; 32]))).unwrap();
    let reopened = store::inspect(&db, &visible).unwrap();
    assert_eq!(reopened, booked);
    let entitlement = booked.successor_positions[0].clone();
    assert!(!entitlement.position_booked);
    let delivery = DeliverSuccessorPosition {
        id: id(19690), request: visible.clone(), application_id: entitlement.application_id.clone(),
        expected_entitlement_fingerprint: nanfeng_core::research::fingerprint(&entitlement), recorded_ms: DAY + 571,
        evidence: "synthetic custodian confirms exercised rights listing delivery".into(),
    };
    store::deliver_successor_position(&mut db, &delivery, &human()).unwrap();
    visible.known_ms = DAY + 572;
    let delivered = store::inspect(&db, &visible).unwrap();
    assert!(delivered.successor_positions[0].position_booked);
    assert_eq!(delivered.successor_positions[0].quantity.to_string(), "20");
    assert_eq!(delivered.successor_positions[0].book_cost.to_string(), "50");
    let target = SuccessorPositionRequest { context: visible.scope.context.clone(), catalog: id(19000), instrument: id(19997), listing: id(19996), listing_revision: 1, business_ms: DAY + 250, known_ms: DAY + 572 };
    let source_at_target = nanfeng_core::action_application::ActionRequest {
        scope: visible.scope.clone(),
        business_ms: target.business_ms,
        known_ms: target.known_ms,
    };
    let expired_source = store::inspect(&db, &source_at_target).unwrap();
    assert_eq!(expired_source.status, CostStatus::Ready, "{:?}", expired_source.issue);
    assert!(expired_source.successor_positions[0].position_booked);
    let target_position = store::inspect_successor_position(&db, &target).unwrap().position.unwrap();
    assert_eq!(target_position.settled_quantity.to_string(), "20");
    assert_eq!(target_position.book_cost.to_string(), "50");
    let mut sale = trade(80, nanfeng_core::trade_executions::TradeSide::Sell, "20", "80", DAY + 100);
    sale.instrument = id(19997);
    sale.listing = id(19996);
    sale.listing_revision = 1;
    sale.fee = "0".parse().unwrap();
    sale.tax = "0".parse().unwrap();
    nanfeng_storage::trade_executions::save(&mut db, &sale).unwrap();
    let traded = store::inspect_successor_position(&db, &target).unwrap().position.unwrap();
    assert_eq!(traded.settled_quantity.to_string(), "0");
    assert_eq!(traded.book_cost.to_string(), "0");
    assert_eq!(traded.realized_pnl.to_string(), "1550");
    append_cash(&mut db, &CashCommand {
        context: request().scope.context.clone(), id: id(19680),
        events: vec![NewEvent {
            id: id(19681),
            evidence: Evidence { source: "synthetic-rights-cash".into(), natural_key: "rights-subscription-cash-root-reversal-1".into(), version: "v1".into(), raw: b"synthetic rights subscription cash reversal".to_vec() },
            action: CashAction::Reverse { target: cash_root.clone(), reason: "synthetic custodian correction".into() },
        }],
    }, || Ok(DAY + 570)).unwrap();
    assert!(store::inspect(&db, &visible).is_err());
    let revoke = RevokeRightsExerciseCashBinding {
        id: id(19677), request: visible.clone(), target: record.id,
        recorded_ms: DAY + 571, reason: "synthetic subscription cash binding correction".into(),
    };
    assert!(store::revoke_rights_exercise_cash_binding(&mut db, &revoke, &human()).is_err());
    visible.known_ms = DAY + 580;
    assert!(store::inspect(&db, &visible).is_err());
    assert!(audit_cash_store(&db).is_err());
}

#[test]
fn spin_off_allocation_and_parent_cost_survive_encrypted_reopen() {
    let (dir, mut db) = database();
    let mut input = inputs();
    let action = &mut input.observations[0];
    action.kind = CorporateActionKind::SpinOff;
    action.terms.ratio_numerator = Some("1".parse().unwrap());
    action.terms.ratio_denominator = Some("4".parse().unwrap());
    action.terms.successor_instrument = Some(id(19998));
    prepare_inputs(&mut db, &input);

    let mut confirmed = details(DAY + 50);
    confirmed.successor_cost_numerator = Some("1".parse().unwrap());
    confirmed.successor_cost_denominator = Some("5".parse().unwrap());
    confirmed.successor_listing = Some(id(19995));
    confirmed.successor_listing_revision = Some(1);
    let candidate = store::preview(&db, &request(), &id(19101), &confirmed)
        .unwrap()
        .1
        .unwrap();
    store::apply(&mut db, &command(&candidate, 1), &human()).unwrap();
    let report = store::refresh(&mut db, &id(19650), &current_request()).unwrap();
    assert_eq!(report.successor_positions.len(), 1);
    let child = &report.successor_positions[0];
    assert_eq!(child.instrument, id(19998));
    assert_eq!(child.listing.as_deref(), Some(id(19995).as_str()));
    assert_eq!(child.listing_revision, Some(1));
    assert_eq!(child.quantity.to_string(), "25");
    assert_eq!(child.book_cost.to_string(), "2002");
    assert_eq!(child.cost_currency, "USD");
    assert!(!child.position_booked);
    assert_eq!(
        report
            .position
            .as_ref()
            .unwrap()
            .settled_quantity
            .to_string(),
        "60"
    );
    assert_eq!(
        report.position.as_ref().unwrap().book_cost.to_string(),
        "4804.8"
    );
    assert!(report.dividends.is_empty());
    assert!(!report.writes_trades_or_cash);
    assert_eq!(counts(&db), [2, 0, 1, 0]);

    let audit = audit_cash_store(&db).unwrap();
    drop(db);
    let db = EncryptedDatabase::open(
        &dir.path().join("market.db"),
        Some(&DatabaseKey::from_bytes([26; 32])),
    )
    .unwrap();
    assert_eq!(
        store::load_cache(&db, &request().scope.context, &id(19650)).unwrap(),
        report
    );
    assert_eq!(audit_cash_store(&db).unwrap(), audit);
}

#[test]
fn multi_successor_spin_off_survives_sqlcipher_reopen_and_each_target_requires_delivery() {
    let (dir, mut db) = database();
    let mut input = inputs();
    let action = &mut input.observations[0];
    action.kind = CorporateActionKind::SpinOff;
    action.terms.ratio_numerator = None;
    action.terms.ratio_denominator = None;
    action.terms.successor_instrument = None;
    action.terms.successors = vec![
        SuccessorTerms { instrument: id(19998), ratio_numerator: "1".parse().unwrap(), ratio_denominator: "4".parse().unwrap() },
        SuccessorTerms { instrument: id(19999), ratio_numerator: "1".parse().unwrap(), ratio_denominator: "2".parse().unwrap() },
    ];
    prepare_inputs(&mut db, &input);
    let mut confirmed = details(DAY + 50);
    confirmed.successor_allocations = vec![
        SuccessorAllocation { instrument: id(19998), listing: id(19995), listing_revision: 1, cost_numerator: "1".parse().unwrap(), cost_denominator: "5".parse().unwrap() },
        SuccessorAllocation { instrument: id(19999), listing: id(19994), listing_revision: 1, cost_numerator: "3".parse().unwrap(), cost_denominator: "10".parse().unwrap() },
    ];
    let candidate = store::preview(&db, &request(), &id(19101), &confirmed)
        .unwrap()
        .1
        .expect("same-currency multi-successor candidate");
    store::apply(&mut db, &command(&candidate, 1), &human()).unwrap();
    let pending = store::refresh(&mut db, &id(19650), &current_request()).unwrap();
    assert_eq!(pending.successor_positions.len(), 2);
    assert_eq!(pending.position.as_ref().unwrap().book_cost.to_string(), "3003");
    assert!(pending.successor_positions.iter().all(|value| !value.position_booked));

    for (n, entitlement) in pending.successor_positions.iter().enumerate() {
        store::deliver_successor_position(
            &mut db,
            &DeliverSuccessorPosition {
                id: id(19680 + n as u32),
                request: current_request(),
                application_id: entitlement.application_id.clone(),
                expected_entitlement_fingerprint: fingerprint(entitlement),
                recorded_ms: DAY + 610 + n as i64,
                evidence: "human confirmed exact multi-successor custody delivery".into(),
            },
            &human(),
        )
        .unwrap();
    }
    let mut later = current_request();
    later.known_ms = DAY + 700;
    let delivered = store::inspect(&db, &later).unwrap();
    assert!(delivered.successor_positions.iter().all(|value| value.position_booked));
    for (instrument, listing, expected_quantity, expected_cost) in [
        (id(19998), id(19995), "25", "2002"),
        (id(19999), id(19994), "50", "3003"),
    ] {
        let target = SuccessorPositionRequest {
            context: later.scope.context.clone(), catalog: later.scope.catalog.clone(), instrument,
            listing, listing_revision: 1, business_ms: later.business_ms, known_ms: later.known_ms,
        };
        let view = store::inspect_successor_position(&db, &target).unwrap();
        let position = view.position.unwrap();
        assert_eq!(position.settled_quantity.to_string(), expected_quantity);
        assert_eq!(position.book_cost.to_string(), expected_cost);
    }
    assert_eq!(store::refresh(&mut db, &id(19650), &later).unwrap(), delivered);
    let audit = audit_cash_store(&db).unwrap();
    drop(db);
    let db = EncryptedDatabase::open(&dir.path().join("market.db"), Some(&DatabaseKey::from_bytes([26; 32]))).unwrap();
    assert_eq!(store::inspect(&db, &later).unwrap(), delivered);
    assert_eq!(audit_cash_store(&db).unwrap(), audit);
}

#[test]
fn multi_successor_merger_survives_sqlcipher_reopen_and_each_target_requires_delivery() {
    let (dir, mut db) = database();
    let mut input = inputs();
    input.trades.truncate(1);
    let action = &mut input.observations[0];
    action.kind = CorporateActionKind::MergerAcquisition;
    action.terms.ratio_numerator = None;
    action.terms.ratio_denominator = None;
    action.terms.successor_instrument = None;
    action.terms.successors = vec![
        SuccessorTerms { instrument: id(19997), ratio_numerator: "3".parse().unwrap(), ratio_denominator: "2".parse().unwrap() },
        SuccessorTerms { instrument: id(19998), ratio_numerator: "1".parse().unwrap(), ratio_denominator: "2".parse().unwrap() },
    ];
    prepare_inputs(&mut db, &input);
    let mut confirmed = details(DAY + 50);
    confirmed.successor_allocations = vec![
        SuccessorAllocation { instrument: id(19997), listing: id(19996), listing_revision: 1, cost_numerator: "4".parse().unwrap(), cost_denominator: "5".parse().unwrap() },
        SuccessorAllocation { instrument: id(19998), listing: id(19995), listing_revision: 1, cost_numerator: "1".parse().unwrap(), cost_denominator: "5".parse().unwrap() },
    ];
    let candidate = store::preview(&db, &request(), &id(19101), &confirmed).unwrap().1.unwrap();
    store::apply(&mut db, &command(&candidate, 1), &human()).unwrap();
    let pending = store::refresh(&mut db, &id(19650), &current_request()).unwrap();
    assert_eq!(pending.position.as_ref().unwrap().settled_quantity.to_string(), "0");
    assert_eq!(pending.position.as_ref().unwrap().book_cost.to_string(), "0");
    assert_eq!(pending.successor_positions.len(), 2);
    for (n, entitlement) in pending.successor_positions.iter().enumerate() {
        store::deliver_successor_position(&mut db, &DeliverSuccessorPosition {
            id: id(19690 + n as u32), request: current_request(), application_id: entitlement.application_id.clone(),
            expected_entitlement_fingerprint: fingerprint(entitlement), recorded_ms: DAY + 610 + n as i64,
            evidence: "human confirmed exact multi-successor merger custody delivery".into(),
        }, &human()).unwrap();
    }
    let mut later = current_request();
    later.known_ms = DAY + 700;
    let delivered = store::inspect(&db, &later).unwrap();
    assert!(delivered.successor_positions.iter().all(|value| value.position_booked));
    for (instrument, listing, expected_quantity, expected_cost) in [
        (id(19997), id(19996), "150", "8008"),
        (id(19998), id(19995), "50", "2002"),
    ] {
        let target = SuccessorPositionRequest { context: later.scope.context.clone(), catalog: later.scope.catalog.clone(), instrument, listing, listing_revision: 1, business_ms: later.business_ms, known_ms: later.known_ms };
        let position = store::inspect_successor_position(&db, &target).unwrap().position.unwrap();
        assert_eq!(position.settled_quantity.to_string(), expected_quantity);
        assert_eq!(position.book_cost.to_string(), expected_cost);
    }
    assert_eq!(store::refresh(&mut db, &id(19650), &later).unwrap(), delivered);
    let audit = audit_cash_store(&db).unwrap();
    drop(db);
    let db = EncryptedDatabase::open(&dir.path().join("market.db"), Some(&DatabaseKey::from_bytes([26; 32]))).unwrap();
    assert_eq!(store::inspect(&db, &later).unwrap(), delivered);
    assert_eq!(audit_cash_store(&db).unwrap(), audit);
}

#[test]
fn multi_successor_cash_merger_reopens_with_net_cash_binding_and_independent_deliveries() {
    let (dir, mut db) = database();
    let mut input = inputs();
    input.trades.truncate(1);
    let action = &mut input.observations[0];
    action.kind = CorporateActionKind::MergerAcquisition;
    action.terms.ratio_numerator = None;
    action.terms.ratio_denominator = None;
    action.terms.cash_per_unit = Some("1".parse().unwrap());
    action.terms.successor_instrument = None;
    action.terms.successors = vec![
        SuccessorTerms { instrument: id(19997), ratio_numerator: "3".parse().unwrap(), ratio_denominator: "2".parse().unwrap() },
        SuccessorTerms { instrument: id(19998), ratio_numerator: "1".parse().unwrap(), ratio_denominator: "2".parse().unwrap() },
    ];
    prepare_inputs(&mut db, &input);
    let mut details = details(DAY + 50);
    details.payable_ms = Some(DAY + 60);
    details.withholding_tax = Some("7".parse().unwrap());
    details.withholding_tax_jurisdiction = Some("US".into());
    details.successor_allocations = vec![
        SuccessorAllocation { instrument: id(19997), listing: id(19996), listing_revision: 1, cost_numerator: "4".parse().unwrap(), cost_denominator: "5".parse().unwrap() },
        SuccessorAllocation { instrument: id(19998), listing: id(19995), listing_revision: 1, cost_numerator: "1".parse().unwrap(), cost_denominator: "10".parse().unwrap() },
    ];
    let candidate = store::preview(&db, &request(), &id(19101), &details).unwrap().1.unwrap();
    assert_eq!(candidate.version, nanfeng_core::action_application::MULTI_SUCCESSOR_MERGER_CASH_VERSION);
    store::apply(&mut db, &command(&candidate, 1), &human()).unwrap();

    let pending = store::inspect(&db, &current_request()).unwrap();
    assert_eq!(pending.successor_positions.len(), 2);
    let receivable = pending.merger_cash_receivables[0].clone();
    assert_eq!(receivable.amount.to_string(), "93");
    assert_eq!(receivable.book_cost.to_string(), "1001");
    assert_eq!(receivable.withholding_tax_jurisdiction.as_deref(), Some("US"));
    let confirmation = ConfirmMergerCashReceivable {
        id: id(19695), request: current_request(), application_id: receivable.application_id.clone(),
        expected_entitlement_fingerprint: fingerprint(&receivable), recorded_ms: DAY + 601,
        evidence: "synthetic multi-successor cash receivable confirmation".into(),
    };
    store::confirm_merger_cash_receivable(&mut db, &confirmation, &human()).unwrap();
    let mut binding_request = current_request();
    binding_request.known_ms = DAY + 602;
    let confirmed = store::inspect(&db, &binding_request).unwrap().merger_cash_receivables[0].clone();
    let cash_root = id(19696);
    append_cash(
        &mut db,
        &CashCommand {
            context: request().scope.context.clone(), id: id(19697),
            events: vec![NewEvent {
                id: cash_root.clone(),
                evidence: Evidence { source: "synthetic-multi-successor-cash".into(), natural_key: "multi-successor-net-cash-root-1".into(), version: "v1".into(), raw: b"confirmed synthetic multi-successor net cash".to_vec() },
                action: CashAction::Record { fact: CashFact { amount: receivable.amount, currency: "USD".into(), effective_ms: DAY + 60, order: 1, order_domain: "synthetic-multi-successor-cash".into() } },
            }],
        },
        || Ok(DAY + 602),
    ).unwrap();
    store::bind_merger_cash_receivable_cash(&mut db, &BindMergerCashReceivableCash {
        id: id(19698), request: binding_request, application_id: receivable.application_id.clone(),
        expected_entitlement_fingerprint: fingerprint(&confirmed), cash_root, recorded_ms: DAY + 603,
        evidence: "synthetic exact multi-successor net cash root binding".into(),
    }, &human()).unwrap();

    let delivery_request = current_request();
    let mut delivery_records = Vec::new();
    for (n, entitlement) in pending.successor_positions.iter().enumerate() {
        delivery_records.push(store::deliver_successor_position(&mut db, &DeliverSuccessorPosition {
            id: id(19700 + n as u32), request: delivery_request.clone(), application_id: entitlement.application_id.clone(),
            expected_entitlement_fingerprint: fingerprint(entitlement), recorded_ms: DAY + 610 + n as i64,
            evidence: "human confirmed exact multi-successor cash merger delivery".into(),
        }, &human()).unwrap());
    }
    let mut later = current_request();
    later.known_ms = DAY + 700;
    let delivered = store::inspect(&db, &later).unwrap();
    assert!(delivered.successor_positions.iter().all(|value| value.position_booked));
    assert!(delivered.merger_cash_receivables[0].cash_booked);
    assert_eq!(delivered.merger_cash_receivables[0].amount.to_string(), "93");
    assert!(!delivered.writes_trades_or_cash);
    for (instrument, listing, quantity, cost) in [
        (id(19997), id(19996), "150", "8008"),
        (id(19998), id(19995), "50", "1001"),
    ] {
        let target = SuccessorPositionRequest {
            context: later.scope.context.clone(), catalog: later.scope.catalog.clone(), instrument,
            listing, listing_revision: 1, business_ms: later.business_ms, known_ms: later.known_ms,
        };
        let position = store::inspect_successor_position(&db, &target).unwrap().position.unwrap();
        assert_eq!(position.settled_quantity.to_string(), quantity);
        assert_eq!(position.book_cost.to_string(), cost);
        assert_eq!(position.realized_pnl.to_string(), "0");
    }
    let audit = audit_cash_store(&db).unwrap();
    drop(db);
    let mut db = EncryptedDatabase::open(&dir.path().join("market.db"), Some(&DatabaseKey::from_bytes([26; 32]))).unwrap();
    assert_eq!(store::inspect(&db, &later).unwrap(), delivered);
    assert_eq!(audit_cash_store(&db).unwrap(), audit);
    let revocation = RevokeSuccessorPositionDelivery {
        id: id(19710), request: later.clone(), target: delivery_records[0].id.clone(),
        recorded_ms: DAY + 710, reason: "synthetic first successor custody correction".into(),
    };
    store::revoke_successor_position_delivery(&mut db, &revocation, &human()).unwrap();
    let mut after_revoke = later.clone();
    after_revoke.known_ms = DAY + 720;
    let revoked = store::inspect(&db, &after_revoke).unwrap();
    assert!(!revoked.successor_positions[0].position_booked);
    assert!(revoked.successor_positions[1].position_booked);
    assert!(revoked.merger_cash_receivables[0].cash_booked);
    let revoked_target = SuccessorPositionRequest {
        context: after_revoke.scope.context.clone(), catalog: after_revoke.scope.catalog.clone(),
        instrument: id(19997), listing: id(19996), listing_revision: 1,
        business_ms: after_revoke.business_ms, known_ms: after_revoke.known_ms,
    };
    assert_eq!(store::inspect_successor_position(&db, &revoked_target).unwrap().status, CostStatus::Unknown);
    assert!(audit_cash_store(&db).is_ok());
}

#[test]
fn multi_successor_multi_fractional_cash_merger_reopens_with_net_cash_binding_and_independent_deliveries() {
    let (dir, mut db) = database();
    let mut input = inputs();
    input.trades.truncate(1);
    input.trades[0].quantity = "101".parse().unwrap();
    let action = &mut input.observations[0];
    action.kind = CorporateActionKind::MergerAcquisition;
    action.terms.ratio_numerator = None;
    action.terms.ratio_denominator = None;
    action.terms.cash_per_unit = Some("1".parse().unwrap());
    action.terms.cash_in_lieu_per_fractional_successor_unit = Some("8".parse().unwrap());
    action.terms.successor_instrument = None;
    action.terms.successors = vec![
        SuccessorTerms { instrument: id(19997), ratio_numerator: "1".parse().unwrap(), ratio_denominator: "2".parse().unwrap() },
        SuccessorTerms { instrument: id(19998), ratio_numerator: "1".parse().unwrap(), ratio_denominator: "2".parse().unwrap() },
    ];
    prepare_inputs(&mut db, &input);
    let mut details = details(DAY + 50);
    details.payable_ms = Some(DAY + 60);
    details.withholding_tax = Some("5".parse().unwrap());
    details.withholding_tax_jurisdiction = Some("US".into());
    details.successor_allocations = vec![
        SuccessorAllocation { instrument: id(19997), listing: id(19996), listing_revision: 1, cost_numerator: "1".parse().unwrap(), cost_denominator: "2".parse().unwrap() },
        SuccessorAllocation { instrument: id(19998), listing: id(19995), listing_revision: 1, cost_numerator: "2".parse().unwrap(), cost_denominator: "5".parse().unwrap() },
    ];
    let candidate = store::preview(&db, &request(), &id(19101), &details).unwrap().1.unwrap();
    assert_eq!(candidate.version, nanfeng_core::action_application::MULTI_SUCCESSOR_MERGER_MULTI_FRACTIONAL_CASH_TAX_VERSION);
    store::apply(&mut db, &command(&candidate, 2), &human()).unwrap();

    let pending = store::inspect(&db, &current_request()).unwrap();
    assert_eq!(pending.successor_positions.len(), 2);
    assert_eq!(pending.successor_positions[0].quantity.to_string(), "50");
    assert_eq!(pending.successor_positions[0].book_cost.to_string(), "5055");
    assert_eq!(pending.successor_positions[1].quantity.to_string(), "50");
    assert_eq!(pending.successor_positions[1].book_cost.to_string(), "4044");
    let receivable = pending.merger_cash_receivables[0].clone();
    assert_eq!(receivable.amount.to_string(), "104");
    assert_eq!(receivable.book_cost.to_string(), "1011");
    assert_eq!(receivable.withholding_tax_jurisdiction.as_deref(), Some("US"));
    store::confirm_merger_cash_receivable(&mut db, &ConfirmMergerCashReceivable {
        id: id(19720), request: current_request(), application_id: receivable.application_id.clone(),
        expected_entitlement_fingerprint: fingerprint(&receivable), recorded_ms: DAY + 601,
        evidence: "synthetic multi-successor fractional cash confirmation".into(),
    }, &human()).unwrap();
    let mut binding_request = current_request();
    binding_request.known_ms = DAY + 602;
    let confirmed = store::inspect(&db, &binding_request).unwrap().merger_cash_receivables[0].clone();
    let cash_root = id(19721);
    append_cash(
        &mut db,
        &CashCommand {
            context: request().scope.context.clone(), id: id(19722),
            events: vec![NewEvent {
                id: cash_root.clone(),
                evidence: Evidence { source: "synthetic-multi-successor-fractional-cash".into(), natural_key: "multi-successor-fractional-net-cash-root-1".into(), version: "v1".into(), raw: b"confirmed synthetic multi-successor fractional net cash".to_vec() },
                action: CashAction::Record { fact: CashFact { amount: receivable.amount, currency: "USD".into(), effective_ms: DAY + 60, order: 1, order_domain: "synthetic-multi-successor-fractional-cash".into() } },
            }],
        },
        || Ok(DAY + 602),
    ).unwrap();
    store::bind_merger_cash_receivable_cash(&mut db, &BindMergerCashReceivableCash {
        id: id(19723), request: binding_request, application_id: receivable.application_id.clone(),
        expected_entitlement_fingerprint: fingerprint(&confirmed), cash_root, recorded_ms: DAY + 603,
        evidence: "synthetic exact multi-successor fractional net cash root binding".into(),
    }, &human()).unwrap();
    let mut delivery_records = Vec::new();
    for (n, entitlement) in pending.successor_positions.iter().enumerate() {
        delivery_records.push(store::deliver_successor_position(&mut db, &DeliverSuccessorPosition {
            id: id(19724 + n as u32), request: current_request(), application_id: entitlement.application_id.clone(),
            expected_entitlement_fingerprint: fingerprint(entitlement), recorded_ms: DAY + 610 + n as i64,
            evidence: "human confirmed exact multi-successor fractional merger delivery".into(),
        }, &human()).unwrap());
    }
    let mut later = current_request();
    later.known_ms = DAY + 700;
    let delivered = store::inspect(&db, &later).unwrap();
    assert!(delivered.successor_positions.iter().all(|value| value.position_booked));
    assert!(delivered.merger_cash_receivables[0].cash_booked);
    assert!(!delivered.writes_trades_or_cash);
    for (instrument, listing, quantity, cost) in [
        (id(19997), id(19996), "50", "5055"),
        (id(19998), id(19995), "50", "4044"),
    ] {
        let target = SuccessorPositionRequest {
            context: later.scope.context.clone(), catalog: later.scope.catalog.clone(), instrument,
            listing, listing_revision: 1, business_ms: later.business_ms, known_ms: later.known_ms,
        };
        let position = store::inspect_successor_position(&db, &target).unwrap().position.unwrap();
        assert_eq!(position.settled_quantity.to_string(), quantity);
        assert_eq!(position.book_cost.to_string(), cost);
    }
    let audit = audit_cash_store(&db).unwrap();
    drop(db);
    let mut db = EncryptedDatabase::open(&dir.path().join("market.db"), Some(&DatabaseKey::from_bytes([26; 32]))).unwrap();
    assert_eq!(store::inspect(&db, &later).unwrap(), delivered);
    assert_eq!(audit_cash_store(&db).unwrap(), audit);
    store::revoke_successor_position_delivery(&mut db, &RevokeSuccessorPositionDelivery {
        id: id(19730), request: later.clone(), target: delivery_records[0].id.clone(),
        recorded_ms: DAY + 710, reason: "synthetic fractional first successor custody correction".into(),
    }, &human()).unwrap();
    let mut after_revoke = later.clone();
    after_revoke.known_ms = DAY + 720;
    let revoked = store::inspect(&db, &after_revoke).unwrap();
    assert!(!revoked.successor_positions[0].position_booked);
    assert!(revoked.successor_positions[1].position_booked);
    assert!(revoked.merger_cash_receivables[0].cash_booked);
    let revoked_target = SuccessorPositionRequest {
        context: after_revoke.scope.context.clone(), catalog: after_revoke.scope.catalog.clone(),
        instrument: id(19997), listing: id(19996), listing_revision: 1,
        business_ms: after_revoke.business_ms, known_ms: after_revoke.known_ms,
    };
    assert_eq!(store::inspect_successor_position(&db, &revoked_target).unwrap().status, CostStatus::Unknown);
    assert!(audit_cash_store(&db).is_ok());
}

#[test]
fn untaxed_multi_successor_multi_fractional_cash_merger_reopens_with_exact_cash_binding() {
    let (dir, mut db) = database();
    let mut input = inputs();
    input.trades.truncate(1);
    input.trades[0].quantity = "101".parse().unwrap();
    let action = &mut input.observations[0];
    action.kind = CorporateActionKind::MergerAcquisition;
    action.terms.ratio_numerator = None;
    action.terms.ratio_denominator = None;
    action.terms.cash_per_unit = Some("1".parse().unwrap());
    action.terms.cash_in_lieu_per_fractional_successor_unit = Some("8".parse().unwrap());
    action.terms.successor_instrument = None;
    action.terms.successors = vec![
        SuccessorTerms { instrument: id(19997), ratio_numerator: "1".parse().unwrap(), ratio_denominator: "2".parse().unwrap() },
        SuccessorTerms { instrument: id(19998), ratio_numerator: "1".parse().unwrap(), ratio_denominator: "2".parse().unwrap() },
    ];
    prepare_inputs(&mut db, &input);
    let mut details = details(DAY + 50);
    details.payable_ms = Some(DAY + 60);
    details.successor_allocations = vec![
        SuccessorAllocation { instrument: id(19997), listing: id(19996), listing_revision: 1, cost_numerator: "1".parse().unwrap(), cost_denominator: "2".parse().unwrap() },
        SuccessorAllocation { instrument: id(19998), listing: id(19995), listing_revision: 1, cost_numerator: "2".parse().unwrap(), cost_denominator: "5".parse().unwrap() },
    ];
    let candidate = store::preview(&db, &request(), &id(19101), &details).unwrap().1.unwrap();
    assert_eq!(candidate.version, nanfeng_core::action_application::MULTI_SUCCESSOR_MERGER_MULTI_FRACTIONAL_CASH_VERSION);
    assert_eq!((candidate.cash_gross.unwrap().to_string(), candidate.cash_tax.unwrap().to_string(), candidate.cash_net.unwrap().to_string()), ("109".into(), "0".into(), "109".into()));
    store::apply(&mut db, &command(&candidate, 3), &human()).unwrap();

    let pending = store::inspect(&db, &current_request()).unwrap();
    assert_eq!(pending.successor_positions.iter().map(|value| (value.quantity.to_string(), value.book_cost.to_string())).collect::<Vec<_>>(), vec![("50".into(), "5055".into()), ("50".into(), "4044".into())]);
    let receivable = pending.merger_cash_receivables[0].clone();
    assert_eq!((receivable.amount.to_string(), receivable.book_cost.to_string(), receivable.withholding_tax_jurisdiction.as_deref()), ("109".into(), "1011".into(), None));
    store::confirm_merger_cash_receivable(&mut db, &ConfirmMergerCashReceivable {
        id: id(19740), request: current_request(), application_id: receivable.application_id.clone(),
        expected_entitlement_fingerprint: fingerprint(&receivable), recorded_ms: DAY + 601,
        evidence: "synthetic untaxed multi-successor fractional cash confirmation".into(),
    }, &human()).unwrap();
    let mut binding_request = current_request();
    binding_request.known_ms = DAY + 602;
    let confirmed = store::inspect(&db, &binding_request).unwrap().merger_cash_receivables[0].clone();
    let cash_root = id(19741);
    append_cash(&mut db, &CashCommand {
        context: request().scope.context.clone(), id: id(19742), events: vec![NewEvent {
            id: cash_root.clone(), evidence: Evidence { source: "synthetic-untaxed-multi-successor-fractional-cash".into(), natural_key: "untaxed-multi-successor-fractional-net-cash-root-1".into(), version: "v1".into(), raw: b"confirmed synthetic untaxed multi-successor fractional net cash".to_vec() },
            action: CashAction::Record { fact: CashFact { amount: receivable.amount, currency: "USD".into(), effective_ms: DAY + 60, order: 1, order_domain: "synthetic-untaxed-multi-successor-fractional-cash".into() } },
        }],
    }, || Ok(DAY + 602)).unwrap();
    store::bind_merger_cash_receivable_cash(&mut db, &BindMergerCashReceivableCash {
        id: id(19743), request: binding_request, application_id: receivable.application_id.clone(),
        expected_entitlement_fingerprint: fingerprint(&confirmed), cash_root, recorded_ms: DAY + 603,
        evidence: "synthetic exact untaxed multi-successor fractional cash root binding".into(),
    }, &human()).unwrap();
    for (n, entitlement) in pending.successor_positions.iter().enumerate() {
        store::deliver_successor_position(&mut db, &DeliverSuccessorPosition {
            id: id(19744 + n as u32), request: current_request(), application_id: entitlement.application_id.clone(),
            expected_entitlement_fingerprint: fingerprint(entitlement), recorded_ms: DAY + 610 + n as i64,
            evidence: "human confirmed exact untaxed multi-successor fractional merger delivery".into(),
        }, &human()).unwrap();
    }
    let mut later = current_request();
    later.known_ms = DAY + 700;
    let delivered = store::inspect(&db, &later).unwrap();
    assert!(delivered.successor_positions.iter().all(|value| value.position_booked));
    assert!(delivered.merger_cash_receivables[0].cash_booked);
    assert_eq!(delivered.merger_cash_receivables[0].withholding_tax_jurisdiction, None);
    assert!(!delivered.writes_trades_or_cash);
    let audit = audit_cash_store(&db).unwrap();
    drop(db);
    let db = EncryptedDatabase::open(&dir.path().join("market.db"), Some(&DatabaseKey::from_bytes([26; 32]))).unwrap();
    assert_eq!(store::inspect(&db, &later).unwrap(), delivered);
    assert_eq!(audit_cash_store(&db).unwrap(), audit);
}

#[test]
fn multi_successor_merger_target_timelines_are_isolated_after_sqlcipher_reopen() {
    let (dir, mut db) = database();
    let mut input = inputs(); input.trades.truncate(1);
    let action = &mut input.observations[0];
    action.kind = CorporateActionKind::MergerAcquisition;
    action.terms.ratio_numerator = None; action.terms.ratio_denominator = None; action.terms.successor_instrument = None;
    action.terms.successors = vec![
        SuccessorTerms { instrument: id(19997), ratio_numerator: "3".parse().unwrap(), ratio_denominator: "2".parse().unwrap() },
        SuccessorTerms { instrument: id(19998), ratio_numerator: "1".parse().unwrap(), ratio_denominator: "2".parse().unwrap() },
    ];
    prepare_inputs(&mut db, &input);
    let mut confirmed = details(DAY + 50);
    confirmed.successor_allocations = vec![
        SuccessorAllocation { instrument: id(19997), listing: id(19996), listing_revision: 1, cost_numerator: "4".parse().unwrap(), cost_denominator: "5".parse().unwrap() },
        SuccessorAllocation { instrument: id(19998), listing: id(19995), listing_revision: 1, cost_numerator: "1".parse().unwrap(), cost_denominator: "5".parse().unwrap() },
    ];
    let candidate = store::preview(&db, &request(), &id(19101), &confirmed).unwrap().1.unwrap();
    store::apply(&mut db, &command(&candidate, 1), &human()).unwrap();
    let pending = store::inspect(&db, &current_request()).unwrap();
    for (n, entitlement) in pending.successor_positions.iter().enumerate() {
        store::deliver_successor_position(&mut db, &DeliverSuccessorPosition {
            id: id(19710 + n as u32), request: current_request(), application_id: entitlement.application_id.clone(),
            expected_entitlement_fingerprint: fingerprint(entitlement), recorded_ms: DAY + 610 + n as i64,
            evidence: "human confirmed isolated multi-successor custody delivery".into(),
        }, &human()).unwrap();
    }
    let mut first_trade = trade(111, nanfeng_core::trade_executions::TradeSide::Sell, "150", "80", DAY + 100);
    first_trade.instrument = id(19997); first_trade.listing = id(19996); first_trade.listing_revision = 1;
    first_trade.fee = "0".parse().unwrap(); first_trade.tax = "0".parse().unwrap();
    nanfeng_storage::trade_executions::save(&mut db, &first_trade).unwrap();
    let mut split = observation(112, CorporateActionKind::Split, DAY + 100);
    split.instrument = id(19998); split.listing = id(19995); split.listing_revision = 1;
    split.terms.ratio_numerator = Some("2".parse().unwrap()); split.terms.ratio_denominator = Some("1".parse().unwrap());
    nanfeng_storage::corporate_actions::save(&mut db, &split).unwrap();
    let mut later = current_request(); later.known_ms = DAY + 700;
    let first = SuccessorPositionRequest { context: later.scope.context.clone(), catalog: later.scope.catalog.clone(), instrument: id(19997), listing: id(19996), listing_revision: 1, business_ms: later.business_ms, known_ms: later.known_ms };
    let second = SuccessorPositionRequest { context: later.scope.context.clone(), catalog: later.scope.catalog.clone(), instrument: id(19998), listing: id(19995), listing_revision: 1, business_ms: later.business_ms, known_ms: later.known_ms };
    let first_view = store::inspect_successor_position(&db, &first).unwrap();
    assert_eq!((first_view.position.as_ref().unwrap().settled_quantity.to_string(), first_view.position.as_ref().unwrap().book_cost.to_string(), first_view.position.as_ref().unwrap().realized_pnl.to_string()), ("0".into(), "0".into(), "3992".into()));
    let before_effect = store::inspect_successor_position(&db, &second).unwrap();
    store::save_successor_position_effect(&mut db, &ApplySuccessorPositionEffect {
        id: id(19720), request: second.clone(), action_observation_id: split.id.clone(),
        effect: SuccessorPositionEffect { id: id(19721), effective_ms: DAY + 100, numerator: "2".parse().unwrap(), denominator: "1".parse().unwrap() },
        expected_delivery_fingerprint: fingerprint(&before_effect.delivered), recorded_ms: DAY + 701,
        evidence: "human confirmed isolated second-successor split".into(),
    }, &human()).unwrap();
    later.known_ms = DAY + 710;
    let mut second_after = second.clone(); second_after.known_ms = later.known_ms;
    let second_view = store::inspect_successor_position(&db, &second_after).unwrap();
    assert_eq!((second_view.position.as_ref().unwrap().settled_quantity.to_string(), second_view.position.as_ref().unwrap().book_cost.to_string(), second_view.position.as_ref().unwrap().realized_pnl.to_string()), ("100".into(), "2002".into(), "0".into()));
    let audit = audit_cash_store(&db).unwrap();
    drop(db);
    let db = EncryptedDatabase::open(&dir.path().join("market.db"), Some(&DatabaseKey::from_bytes([26; 32]))).unwrap();
    assert_eq!(store::inspect_successor_position(&db, &first).unwrap(), first_view);
    assert_eq!(store::inspect_successor_position(&db, &second_after).unwrap(), second_view);
    assert_eq!(audit_cash_store(&db).unwrap(), audit);
}

#[test]
fn stock_merger_conversion_and_parent_termination_survive_encrypted_reopen() {
    let (dir, mut db) = database();
    let mut input = inputs();
    input.trades.truncate(1);
    let action = &mut input.observations[0];
    action.kind = CorporateActionKind::MergerAcquisition;
    action.terms.ratio_numerator = Some("3".parse().unwrap());
    action.terms.ratio_denominator = Some("2".parse().unwrap());
    action.terms.successor_instrument = Some(id(19997));
    prepare_inputs(&mut db, &input);

    let mut confirmed = details(DAY + 50);
    confirmed.successor_listing = Some(id(19996));
    confirmed.successor_listing_revision = Some(1);
    let candidate = store::preview(&db, &request(), &id(19101), &confirmed)
        .unwrap()
        .1
        .unwrap();
    store::apply(&mut db, &command(&candidate, 1), &human()).unwrap();
    let report = store::refresh(&mut db, &id(19650), &current_request()).unwrap();
    assert_eq!(report.successor_positions.len(), 1);
    let child = &report.successor_positions[0];
    assert_eq!(child.instrument, id(19997));
    assert_eq!(child.listing.as_deref(), Some(id(19996).as_str()));
    assert_eq!(child.listing_revision, Some(1));
    assert_eq!(child.quantity.to_string(), "150");
    assert_eq!(child.book_cost.to_string(), "10010");
    assert_eq!(child.cost_currency, "USD");
    assert!(!child.position_booked);
    let parent = report.position.as_ref().unwrap();
    assert_eq!(parent.settled_quantity.to_string(), "0");
    assert_eq!(parent.book_cost.to_string(), "0");
    assert!(parent.average_cost.is_none());
    assert!(report.dividends.is_empty());
    assert!(!report.writes_trades_or_cash);
    assert_eq!(counts(&db), [1, 0, 1, 0]);

    let audit = audit_cash_store(&db).unwrap();
    drop(db);
    let db = EncryptedDatabase::open(
        &dir.path().join("market.db"),
        Some(&DatabaseKey::from_bytes([26; 32])),
    )
    .unwrap();
    assert_eq!(
        store::load_cache(&db, &request().scope.context, &id(19650)).unwrap(),
        report
    );
    assert_eq!(audit_cash_store(&db).unwrap(), audit);
}

#[test]
fn pure_cash_merger_receivable_survives_reopen_and_audit() {
    let (dir, mut db) = database();
    let mut input = inputs();
    input.trades.truncate(1);
    let action = &mut input.observations[0];
    action.kind = CorporateActionKind::MergerAcquisition;
    action.terms.ratio_numerator = None;
    action.terms.ratio_denominator = None;
    action.terms.cash_per_unit = Some("2".parse().unwrap());
    action.terms.successor_instrument = None;
    prepare_inputs(&mut db, &input);
    let mut details = details(DAY + 50);
    details.payable_ms = Some(DAY + 60);
    let candidate = store::preview(&db, &request(), &id(19101), &details).unwrap().1.unwrap();
    store::apply(&mut db, &command(&candidate, 1), &human()).unwrap();
    let receivable = store::inspect(&db, &current_request()).unwrap().merger_cash_receivables[0].clone();
    assert_eq!(receivable.amount.to_string(), "200");
    assert_eq!(receivable.book_cost.to_string(), "10010");
    let confirmation = ConfirmMergerCashReceivable { id: id(19645), request: current_request(), application_id: receivable.application_id.clone(), expected_entitlement_fingerprint: nanfeng_core::research::fingerprint(&receivable), recorded_ms: DAY + 601, evidence: "synthetic pure cash merger receivable confirmation".into() };
    let record = store::confirm_merger_cash_receivable(&mut db, &confirmation, &human()).unwrap();
    assert_eq!(store::confirm_merger_cash_receivable(&mut db, &confirmation, &human()).unwrap(), record);
    let mut visible = current_request(); visible.known_ms = DAY + 610;
    let confirmed = store::inspect(&db, &visible).unwrap();
    assert!(confirmed.merger_cash_receivables[0].receivable_confirmed);
    assert!(!confirmed.merger_cash_receivables[0].cash_booked);
    assert!(confirmed.successor_positions.is_empty());
    assert_eq!(store::refresh(&mut db, &id(19647), &visible).unwrap(), confirmed);
    assert!(audit_cash_store(&db).is_ok());
    drop(db);
    let mut db = EncryptedDatabase::open(&dir.path().join("market.db"), Some(&DatabaseKey::from_bytes([26; 32]))).unwrap();
    assert_eq!(store::inspect(&db, &visible).unwrap(), confirmed);
    let revoke = RevokeMergerCashReceivable { id: id(19646), request: visible.clone(), target: record.id, recorded_ms: DAY + 611, reason: "synthetic pure cash custodian correction".into() };
    store::revoke_merger_cash_receivable(&mut db, &revoke, &human()).unwrap();
    visible.known_ms = DAY + 620;
    let revoked = store::inspect(&db, &visible).unwrap();
    assert!(!revoked.merger_cash_receivables[0].receivable_confirmed);
    assert_eq!(store::refresh(&mut db, &id(19647), &visible).unwrap(), revoked);
    assert!(audit_cash_store(&db).is_ok());
}

#[test]
fn confirmed_merger_receivable_binds_only_to_an_existing_exact_cash_root_and_reopens() {
    let (dir, mut db) = database();
    let mut input = inputs();
    input.trades.truncate(1);
    let action = &mut input.observations[0];
    action.kind = CorporateActionKind::MergerAcquisition;
    action.terms.ratio_numerator = None;
    action.terms.ratio_denominator = None;
    action.terms.cash_per_unit = Some("2".parse().unwrap());
    action.terms.successor_instrument = None;
    prepare_inputs(&mut db, &input);
    let mut details = details(DAY + 50);
    details.payable_ms = Some(DAY + 60);
    details.withholding_tax = Some("15".parse().unwrap());
    details.withholding_tax_jurisdiction = Some("US".into());
    let candidate = store::preview(&db, &request(), &id(19101), &details)
        .unwrap()
        .1
        .unwrap();
    store::apply(&mut db, &command(&candidate, 1), &human()).unwrap();
    let receivable = store::inspect(&db, &current_request()).unwrap().merger_cash_receivables[0].clone();
    assert_eq!(receivable.amount.to_string(), "185");
    assert_eq!(receivable.withholding_tax_jurisdiction.as_deref(), Some("US"));
    let confirmation = ConfirmMergerCashReceivable {
        id: id(19645),
        request: current_request(),
        application_id: receivable.application_id.clone(),
        expected_entitlement_fingerprint: nanfeng_core::research::fingerprint(&receivable),
        recorded_ms: DAY + 601,
        evidence: "synthetic custodian receivable confirmation".into(),
    };
    store::confirm_merger_cash_receivable(&mut db, &confirmation, &human()).unwrap();
    let mut binding_request = current_request();
    binding_request.known_ms = DAY + 602;
    let confirmed_receivable = store::inspect(&db, &binding_request)
        .unwrap()
        .merger_cash_receivables[0]
        .clone();
    let cash_root = id(19649);
    let cash = CashCommand {
        context: request().scope.context.clone(),
        id: id(19648),
        events: vec![NewEvent {
            id: cash_root.clone(),
            evidence: Evidence {
                source: "synthetic-custodian-cash".into(),
                natural_key: "merger-cash-root-1".into(),
                version: "v1".into(),
                raw: b"confirmed synthetic merger cash".to_vec(),
            },
            action: CashAction::Record {
                fact: CashFact {
                    amount: receivable.amount,
                    currency: "USD".into(),
                    effective_ms: DAY + 60,
                    order: 1,
                    order_domain: "synthetic-custodian-cash".into(),
                },
            },
        }],
    };
    append_cash(&mut db, &cash, || Ok(DAY + 602)).unwrap();
    let binding = BindMergerCashReceivableCash {
        id: id(19650),
        request: binding_request,
        application_id: receivable.application_id.clone(),
        expected_entitlement_fingerprint: nanfeng_core::research::fingerprint(&confirmed_receivable),
        cash_root: cash_root.clone(),
        recorded_ms: DAY + 603,
        evidence: "synthetic custodian cash root matched to merger receivable".into(),
    };
    let before = counts(&db);
    let record = store::bind_merger_cash_receivable_cash(&mut db, &binding, &human()).unwrap();
    assert_eq!(store::bind_merger_cash_receivable_cash(&mut db, &binding, &human()).unwrap(), record);
    assert_eq!(counts(&db), vec![1, 1, 3, 0]);
    assert_eq!(counts(&db), before.iter().enumerate().map(|(n, value)| if n == 2 { value + 1 } else { *value }).collect::<Vec<_>>());
    let mut visible = current_request();
    visible.known_ms = DAY + 610;
    let booked = store::inspect(&db, &visible).unwrap();
    assert!(booked.merger_cash_receivables[0].receivable_confirmed);
    assert!(booked.merger_cash_receivables[0].cash_booked);
    assert!(!booked.writes_trades_or_cash);
    assert!(audit_cash_store(&db).is_ok());
    drop(db);
    let mut db = EncryptedDatabase::open(
        &dir.path().join("market.db"),
        Some(&DatabaseKey::from_bytes([26; 32])),
    )
    .unwrap();
    assert_eq!(store::inspect(&db, &visible).unwrap(), booked);
    let revoke = RevokeMergerCashReceivableCashBinding {
        id: id(19651),
        request: visible.clone(),
        target: record.id,
        recorded_ms: DAY + 611,
        reason: "synthetic custodian cash binding correction".into(),
    };
    store::revoke_merger_cash_receivable_cash_binding(&mut db, &revoke, &human()).unwrap();
    visible.known_ms = DAY + 620;
    let revoked = store::inspect(&db, &visible).unwrap();
    assert!(revoked.merger_cash_receivables[0].receivable_confirmed);
    assert!(!revoked.merger_cash_receivables[0].cash_booked);
    assert_eq!(counts(&db), vec![1, 1, 4, 0]);
    assert!(audit_cash_store(&db).is_ok());
}

#[test]
fn cash_plus_stock_merger_with_fractional_cash_in_lieu_survives_sqlcipher_reopen_and_binds_to_its_net_cash_root() {
    let (dir, mut db) = database();
    let mut input = inputs();
    input.trades.truncate(1);
    input.trades[0].quantity = "101".parse().unwrap();
    let action = &mut input.observations[0];
    action.kind = CorporateActionKind::MergerAcquisition;
    action.terms.ratio_numerator = Some("1".parse().unwrap());
    action.terms.ratio_denominator = Some("2".parse().unwrap());
    action.terms.cash_per_unit = Some("1".parse().unwrap());
    action.terms.cash_in_lieu_per_fractional_successor_unit = Some("8".parse().unwrap());
    action.terms.successor_instrument = Some(id(19997));
    prepare_inputs(&mut db, &input);
    let mut details = details(DAY + 50);
    details.payable_ms = Some(DAY + 60);
    details.successor_cost_numerator = Some("1".parse().unwrap());
    details.successor_cost_denominator = Some("2".parse().unwrap());
    details.successor_listing = Some(id(19996));
    details.successor_listing_revision = Some(1);
    details.withholding_tax = Some("5".parse().unwrap());
    details.withholding_tax_jurisdiction = Some("US".into());
    let candidate = store::preview(&db, &request(), &id(19101), &details)
        .unwrap()
        .1
        .unwrap();
    store::apply(&mut db, &command(&candidate, 1), &human()).unwrap();
    let receivable = store::inspect(&db, &current_request())
        .unwrap()
        .merger_cash_receivables[0]
        .clone();
    assert_eq!(receivable.amount.to_string(), "100");
    assert_eq!(receivable.book_cost.to_string(), "5055");
    assert_eq!(receivable.withholding_tax_jurisdiction.as_deref(), Some("US"));
    let confirmation = ConfirmMergerCashReceivable {
        id: id(19645),
        request: current_request(),
        application_id: receivable.application_id.clone(),
        expected_entitlement_fingerprint: nanfeng_core::research::fingerprint(&receivable),
        recorded_ms: DAY + 601,
        evidence: "synthetic fractional merger receivable confirmation".into(),
    };
    store::confirm_merger_cash_receivable(&mut db, &confirmation, &human()).unwrap();
    let mut binding_request = current_request();
    binding_request.known_ms = DAY + 602;
    let confirmed = store::inspect(&db, &binding_request)
        .unwrap()
        .merger_cash_receivables[0]
        .clone();
    let cash_root = id(19649);
    append_cash(
        &mut db,
        &CashCommand {
            context: request().scope.context.clone(),
            id: id(19648),
            events: vec![NewEvent {
                id: cash_root.clone(),
                evidence: Evidence {
                    source: "synthetic-fractional-cash".into(),
                    natural_key: "fractional-merger-cash-root-1".into(),
                    version: "v1".into(),
                    raw: b"confirmed synthetic fractional merger cash".to_vec(),
                },
                action: CashAction::Record {
                    fact: CashFact {
                        amount: receivable.amount,
                        currency: "USD".into(),
                        effective_ms: DAY + 60,
                        order: 1,
                        order_domain: "synthetic-fractional-cash".into(),
                    },
                },
            }],
        },
        || Ok(DAY + 602),
    )
    .unwrap();
    let binding = BindMergerCashReceivableCash {
        id: id(19650),
        request: binding_request,
        application_id: receivable.application_id.clone(),
        expected_entitlement_fingerprint: nanfeng_core::research::fingerprint(&confirmed),
        cash_root,
        recorded_ms: DAY + 603,
        evidence: "synthetic fractional cash-in-lieu root binding".into(),
    };
    store::bind_merger_cash_receivable_cash(&mut db, &binding, &human()).unwrap();
    let mut visible = current_request();
    visible.known_ms = DAY + 610;
    let booked = store::inspect(&db, &visible).unwrap();
    assert_eq!(booked.successor_positions[0].quantity.to_string(), "50");
    assert_eq!(booked.successor_positions[0].book_cost.to_string(), "5055");
    assert_eq!(booked.merger_cash_receivables[0].amount.to_string(), "100");
    assert_eq!(booked.merger_cash_receivables[0].withholding_tax_jurisdiction.as_deref(), Some("US"));
    assert!(booked.merger_cash_receivables[0].cash_booked);
    assert!(audit_cash_store(&db).is_ok());
    drop(db);
    let db = EncryptedDatabase::open(
        &dir.path().join("market.db"),
        Some(&DatabaseKey::from_bytes([26; 32])),
    )
    .unwrap();
    assert_eq!(store::inspect(&db, &visible).unwrap(), booked);
    assert!(audit_cash_store(&db).is_ok());
}

#[test]
fn legacy_fractional_merger_tax_without_jurisdiction_cannot_be_created_after_v11() {
    let (_dir, mut db) = database();
    let mut input = inputs();
    input.trades.truncate(1);
    input.trades[0].quantity = "101".parse().unwrap();
    let action = &mut input.observations[0];
    action.kind = CorporateActionKind::MergerAcquisition;
    action.terms.ratio_numerator = Some("1".parse().unwrap());
    action.terms.ratio_denominator = Some("2".parse().unwrap());
    action.terms.cash_per_unit = Some("1".parse().unwrap());
    action.terms.cash_in_lieu_per_fractional_successor_unit = Some("8".parse().unwrap());
    action.terms.successor_instrument = Some(id(19997));
    prepare_inputs(&mut db, &input);

    let mut details = details(DAY + 50);
    details.payable_ms = Some(DAY + 60);
    details.successor_cost_numerator = Some("1".parse().unwrap());
    details.successor_cost_denominator = Some("2".parse().unwrap());
    details.successor_listing = Some(id(19996));
    details.successor_listing_revision = Some(1);
    details.withholding_tax = Some("5".parse().unwrap());
    details.withholding_tax_jurisdiction = Some("US".into());
    let mut legacy = store::preview(&db, &request(), &id(19101), &details)
        .unwrap()
        .1
        .unwrap();
    legacy.version = nanfeng_core::action_application::MERGER_FRACTIONAL_CASH_VERSION.into();
    legacy.details.withholding_tax_jurisdiction = None;
    let source = fingerprint(&(
        nanfeng_core::action_application::MERGER_FRACTIONAL_CASH_VERSION,
        &legacy.request.scope,
        &legacy.observations,
        &legacy.details,
        &legacy.before,
    ));
    let nanfeng_core::corporate_action_proposals::CorporateActionProposal::Proposal {
        source_fingerprint,
        ..
    } = &mut legacy.proposal else {
        panic!("legacy fractional cash proposal required")
    };
    *source_fingerprint = source;

    let before = counts(&db);
    assert!(store::apply(&mut db, &command(&legacy, 92), &human()).is_err());
    assert_eq!(counts(&db), before);
    assert!(audit_cash_store(&db).is_ok());
}

#[test]
fn cash_plus_stock_merger_receivable_is_human_confirmed_reversible_and_survives_reopen() {
    let (dir, mut db) = database();
    let mut input = inputs();
    input.trades.truncate(1);
    let action = &mut input.observations[0];
    action.kind = CorporateActionKind::MergerAcquisition;
    action.terms.ratio_numerator = Some("3".parse().unwrap());
    action.terms.ratio_denominator = Some("2".parse().unwrap());
    action.terms.cash_per_unit = Some("1".parse().unwrap());
    action.terms.successor_instrument = Some(id(19997));
    prepare_inputs(&mut db, &input);
    let mut details = details(DAY + 50);
    details.payable_ms = Some(DAY + 60);
    details.successor_cost_numerator = Some("4".parse().unwrap());
    details.successor_cost_denominator = Some("5".parse().unwrap());
    details.successor_listing = Some(id(19996));
    details.successor_listing_revision = Some(1);
    let candidate = store::preview(&db, &request(), &id(19101), &details)
        .unwrap()
        .1
        .unwrap();
    store::apply(&mut db, &command(&candidate, 1), &human()).unwrap();
    let pending = store::inspect(&db, &current_request()).unwrap();
    assert_eq!(pending.successor_positions[0].book_cost.to_string(), "8008");
    let receivable = pending.merger_cash_receivables[0].clone();
    assert_eq!(receivable.amount.to_string(), "100");
    assert_eq!(receivable.book_cost.to_string(), "2002");
    assert!(!receivable.receivable_confirmed);
    assert!(!receivable.cash_booked);
    let confirmation = ConfirmMergerCashReceivable {
        id: id(19645),
        request: current_request(),
        application_id: receivable.application_id.clone(),
        expected_entitlement_fingerprint: nanfeng_core::research::fingerprint(&receivable),
        recorded_ms: DAY + 601,
        evidence: "synthetic custodian cash receivable confirmation".into(),
    };
    assert!(store::confirm_merger_cash_receivable(&mut db, &confirmation, &ProjectionActor::Automated).is_err());
    let record = store::confirm_merger_cash_receivable(&mut db, &confirmation, &human()).unwrap();
    assert_eq!(store::confirm_merger_cash_receivable(&mut db, &confirmation, &human()).unwrap(), record);
    let mut visible = current_request();
    visible.known_ms = DAY + 610;
    let confirmed = store::inspect(&db, &visible).unwrap();
    assert!(confirmed.merger_cash_receivables[0].receivable_confirmed);
    assert!(!confirmed.merger_cash_receivables[0].cash_booked);
    assert!(!confirmed.writes_trades_or_cash);
    assert_eq!(store::refresh(&mut db, &id(19647), &visible).unwrap(), confirmed);
    assert!(audit_cash_store(&db).is_ok());
    drop(db);
    let mut db = EncryptedDatabase::open(
        &dir.path().join("market.db"),
        Some(&DatabaseKey::from_bytes([26; 32])),
    )
    .unwrap();
    assert_eq!(store::inspect(&db, &visible).unwrap(), confirmed);
    let revocation = RevokeMergerCashReceivable {
        id: id(19646),
        request: visible.clone(),
        target: record.id,
        recorded_ms: DAY + 611,
        reason: "synthetic custodian correction".into(),
    };
    store::revoke_merger_cash_receivable(&mut db, &revocation, &human()).unwrap();
    visible.known_ms = DAY + 620;
    let revoked = store::inspect(&db, &visible).unwrap();
    assert!(!revoked.merger_cash_receivables[0].receivable_confirmed);
    assert_eq!(store::refresh(&mut db, &id(19647), &visible).unwrap(), revoked);
    assert!(audit_cash_store(&db).is_ok());
    drop(db);
    let db = EncryptedDatabase::open(
        &dir.path().join("market.db"),
        Some(&DatabaseKey::from_bytes([26; 32])),
    )
    .unwrap();
    assert_eq!(store::inspect(&db, &visible).unwrap(), revoked);
}

#[test]
fn successor_listing_must_resolve_to_the_frozen_same_currency_instrument() {
    let (_dir, mut db) = database();
    let mut input = inputs();
    input.trades.truncate(1);
    let action = &mut input.observations[0];
    action.kind = CorporateActionKind::MergerAcquisition;
    action.terms.ratio_numerator = Some("3".parse().unwrap());
    action.terms.ratio_denominator = Some("2".parse().unwrap());
    action.terms.successor_instrument = Some(id(19997));
    prepare_inputs(&mut db, &input);

    let mut details = details(DAY + 50);
    details.successor_listing = Some(id(18888));
    details.successor_listing_revision = Some(1);
    assert!(store::preview(&db, &request(), &id(19101), &details).is_err());

    details.successor_listing = Some(id(19995));
    assert!(store::preview(&db, &request(), &id(19101), &details).is_err());

    details.successor_listing = Some(id(19996));
    let candidate = store::preview(&db, &request(), &id(19101), &details)
        .unwrap()
        .1
        .expect("registered same-currency successor listing should be reviewable");
    assert_eq!(
        candidate.version,
        nanfeng_core::action_application::SUCCESSOR_IDENTITY_VERSION
    );
}

#[test]
fn successor_delivery_survives_encrypted_reopen_and_revocation_restores_pending_state() {
    let (dir, mut db) = database();
    let mut input = inputs();
    input.trades.truncate(1);
    let action = &mut input.observations[0];
    action.kind = CorporateActionKind::MergerAcquisition;
    action.terms.ratio_numerator = Some("3".parse().unwrap());
    action.terms.ratio_denominator = Some("2".parse().unwrap());
    action.terms.successor_instrument = Some(id(19997));
    prepare_inputs(&mut db, &input);

    let mut details = details(DAY + 50);
    details.successor_listing = Some(id(19996));
    details.successor_listing_revision = Some(1);
    let candidate = store::preview(&db, &request(), &id(19101), &details)
        .unwrap()
        .1
        .unwrap();
    store::apply(&mut db, &command(&candidate, 1), &human()).unwrap();
    let pending = store::inspect(&db, &current_request()).unwrap();
    let entitlement = pending.successor_positions[0].clone();
    let delivery = DeliverSuccessorPosition {
        id: id(19603),
        request: current_request(),
        application_id: entitlement.application_id.clone(),
        expected_entitlement_fingerprint: nanfeng_core::research::fingerprint(&entitlement),
        recorded_ms: DAY + 601,
        evidence: "synthetic custodian delivery confirmation".into(),
    };
    assert!(store::deliver_successor_position(&mut db, &delivery, &ProjectionActor::Automated).is_err());
    let delivered_record = store::deliver_successor_position(&mut db, &delivery, &human()).unwrap();
    assert_eq!(store::deliver_successor_position(&mut db, &delivery, &human()).unwrap(), delivered_record);
    let mut visible = current_request();
    visible.known_ms = DAY + 610;
    let delivered = store::refresh(&mut db, &id(19650), &visible).unwrap();
    assert!(delivered.successor_positions[0].position_booked);
    assert_eq!(counts(&db), [1, 0, 2, 0]);

    let target = SuccessorPositionRequest {
        context: visible.scope.context.clone(),
        catalog: id(19000),
        instrument: id(19997),
        listing: id(19996),
        listing_revision: 1,
        business_ms: DAY + 250,
        known_ms: DAY + 610,
    };
    let target_view = store::inspect_successor_position(&db, &target).unwrap();
    assert_eq!(target_view.status, CostStatus::Ready);
    let target_position = target_view.position.unwrap();
    assert_eq!(target_position.settled_quantity.to_string(), "150");
    assert_eq!(target_position.book_cost.to_string(), "10010");
    let mut sale = trade(98, nanfeng_core::trade_executions::TradeSide::Sell, "150", "80", DAY + 100);
    sale.instrument = id(19997);
    sale.listing = id(19996);
    sale.listing_revision = 1;
    sale.fee = "0".parse().unwrap();
    sale.tax = "0".parse().unwrap();
    nanfeng_storage::trade_executions::save(&mut db, &sale).unwrap();
    let target_view = store::inspect_successor_position(&db, &target).unwrap();
    let target_position = target_view.position.unwrap();
    assert_eq!(target_position.settled_quantity.to_string(), "0");
    assert_eq!(target_position.book_cost.to_string(), "0");
    assert_eq!(target_position.realized_pnl.to_string(), "1990");

    let mut reversal = sale.clone();
    reversal.id = id(19698);
    reversal.dedup_id = "synthetic-successor-sale-reversal".into();
    reversal.recorded_ms += 1;
    reversal.reverses = Some(sale.id.clone());
    nanfeng_storage::trade_executions::save(&mut db, &reversal).unwrap();
    let target_view = store::inspect_successor_position(&db, &target).unwrap();
    let target_position = target_view.position.unwrap();
    assert_eq!(target_position.settled_quantity.to_string(), "150");
    assert_eq!(target_position.book_cost.to_string(), "10010");
    assert_eq!(target_position.realized_pnl.to_string(), "0");

    let delivered_after_target_trade = store::refresh(&mut db, &id(19650), &visible).unwrap();
    let audit = audit_cash_store(&db).unwrap();
    drop(db);
    let mut db = EncryptedDatabase::open(
        &dir.path().join("market.db"),
        Some(&DatabaseKey::from_bytes([26; 32])),
    )
    .unwrap();
    assert_eq!(
        store::load_cache(&db, &request().scope.context, &id(19650)).unwrap(),
        delivered_after_target_trade
    );
    assert_eq!(audit_cash_store(&db).unwrap(), audit);

    let revocation = RevokeSuccessorPositionDelivery {
        id: id(19604),
        request: current_request(),
        target: delivered_record.id,
        recorded_ms: DAY + 602,
        reason: "synthetic custodian correction".into(),
    };
    store::revoke_successor_position_delivery(&mut db, &revocation, &human()).unwrap();
    let revoked = store::refresh(&mut db, &id(19650), &visible).unwrap();
    assert!(!revoked.successor_positions[0].position_booked);
    let target_view = store::inspect_successor_position(&db, &target).unwrap();
    assert_eq!(target_view.status, CostStatus::Unknown);
    assert!(target_view.position.is_none());
    assert_eq!(counts(&db), [3, 0, 3, 0]);
    assert!(audit_cash_store(&db).is_ok());
}

#[test]
fn partial_successor_listing_sale_and_later_buy_survive_encrypted_reopen() {
    let (dir, mut db) = database();
    let mut input = inputs();
    input.trades.truncate(1);
    input.trades[0].execution_price = "99".parse().unwrap();
    input.trades[0].fee = "0".parse().unwrap();
    let action = &mut input.observations[0];
    action.kind = CorporateActionKind::MergerAcquisition;
    action.terms.ratio_numerator = Some("3".parse().unwrap());
    action.terms.ratio_denominator = Some("2".parse().unwrap());
    action.terms.successor_instrument = Some(id(19997));
    prepare_inputs(&mut db, &input);

    let mut details = details(DAY + 50);
    details.successor_listing = Some(id(19996));
    details.successor_listing_revision = Some(1);
    let candidate = store::preview(&db, &request(), &id(19101), &details)
        .unwrap()
        .1
        .unwrap();
    store::apply(&mut db, &command(&candidate, 1), &human()).unwrap();
    let entitlement = store::inspect(&db, &current_request())
        .unwrap()
        .successor_positions[0]
        .clone();
    let delivery = DeliverSuccessorPosition {
        id: id(19609),
        request: current_request(),
        application_id: entitlement.application_id.clone(),
        expected_entitlement_fingerprint: nanfeng_core::research::fingerprint(&entitlement),
        recorded_ms: DAY + 601,
        evidence: "synthetic custodian delivery confirmation".into(),
    };
    store::deliver_successor_position(&mut db, &delivery, &human()).unwrap();
    let target = SuccessorPositionRequest {
        context: request().scope.context,
        catalog: id(19000),
        instrument: id(19997),
        listing: id(19996),
        listing_revision: 1,
        business_ms: DAY + 250,
        known_ms: DAY + 610,
    };
    let mut sale = trade(102, nanfeng_core::trade_executions::TradeSide::Sell, "60", "80", DAY + 100);
    sale.instrument = id(19997);
    sale.listing = id(19996);
    sale.listing_revision = 1;
    sale.fee = "1".parse().unwrap();
    sale.tax = "1".parse().unwrap();
    nanfeng_storage::trade_executions::save(&mut db, &sale).unwrap();
    let expected = store::inspect_successor_position(&db, &target).unwrap();
    let position = expected.position.as_ref().unwrap();
    assert_eq!(position.settled_quantity.to_string(), "90");
    assert_eq!(position.book_cost.to_string(), "5940");
    assert_eq!(position.realized_pnl.to_string(), "838");
    let mut buy = trade(103, nanfeng_core::trade_executions::TradeSide::Buy, "30", "69", DAY + 110);
    buy.instrument = id(19997);
    buy.listing = id(19996);
    buy.listing_revision = 1;
    buy.fee = "0".parse().unwrap();
    buy.tax = "0".parse().unwrap();
    nanfeng_storage::trade_executions::save(&mut db, &buy).unwrap();
    let expected = store::inspect_successor_position(&db, &target).unwrap();
    let position = expected.position.as_ref().unwrap();
    assert_eq!(position.settled_quantity.to_string(), "120");
    assert_eq!(position.book_cost.to_string(), "8010");
    assert_eq!(position.average_cost.as_ref().unwrap().to_string(), "66.75");
    assert_eq!(position.realized_pnl.to_string(), "838");
    drop(db);

    let db = EncryptedDatabase::open(
        &dir.path().join("market.db"),
        Some(&DatabaseKey::from_bytes([26; 32])),
    )
    .unwrap();
    assert_eq!(store::inspect_successor_position(&db, &target).unwrap(), expected);
}

#[test]
fn delivered_successor_target_split_is_human_confirmed_and_survives_encrypted_reopen() {
    let (dir, mut db) = database();
    let mut input = inputs(); input.trades.truncate(1);
    input.trades[0].execution_price="99".parse().unwrap(); input.trades[0].fee="0".parse().unwrap();
    let action=&mut input.observations[0]; action.kind=CorporateActionKind::MergerAcquisition; action.terms.ratio_numerator=Some("3".parse().unwrap()); action.terms.ratio_denominator=Some("2".parse().unwrap()); action.terms.successor_instrument=Some(id(19997));
    prepare_inputs(&mut db,&input);
    let mut details=details(DAY+50); details.successor_listing=Some(id(19996)); details.successor_listing_revision=Some(1);
    let candidate=store::preview(&db,&request(),&id(19101),&details).unwrap().1.unwrap();
    store::apply(&mut db,&command(&candidate,1),&human()).unwrap();
    let entitlement=store::inspect(&db,&current_request()).unwrap().successor_positions[0].clone();
    let delivery=DeliverSuccessorPosition{id:id(19611),request:current_request(),application_id:entitlement.application_id.clone(),expected_entitlement_fingerprint:nanfeng_core::research::fingerprint(&entitlement),recorded_ms:DAY+601,evidence:"synthetic custodian delivery".into()};
    store::deliver_successor_position(&mut db,&delivery,&human()).unwrap();
    let target=SuccessorPositionRequest{context:request().scope.context,catalog:id(19000),instrument:id(19997),listing:id(19996),listing_revision:1,business_ms:DAY+250,known_ms:DAY+620};
    let mut split=observation(99,CorporateActionKind::Split,DAY+100); split.instrument=id(19997); split.listing=id(19996); split.listing_revision=1; split.terms.ratio_numerator=Some("2".parse().unwrap()); split.terms.ratio_denominator=Some("1".parse().unwrap());
    nanfeng_storage::corporate_actions::save(&mut db,&split).unwrap();
    let before=store::inspect_successor_position(&db,&target).unwrap();
    let mut effect_request=target.clone(); effect_request.known_ms=DAY+610;
    let effect=ApplySuccessorPositionEffect{id:id(19612),request:effect_request,action_observation_id:split.id.clone(),effect:SuccessorPositionEffect{id:id(19613),effective_ms:DAY+100,numerator:"2".parse().unwrap(),denominator:"1".parse().unwrap()},expected_delivery_fingerprint:nanfeng_core::research::fingerprint(&before.delivered),recorded_ms:DAY+611,evidence:"synthetic reviewed target split".into()};
    assert!(store::save_successor_position_effect(&mut db,&effect,&ProjectionActor::Automated).is_err());
    store::save_successor_position_effect(&mut db,&effect,&human()).unwrap();
    let view=store::inspect_successor_position(&db,&target).unwrap();
    assert_eq!(view.position.as_ref().unwrap().settled_quantity.to_string(),"300");
    let mut sale=trade(105,nanfeng_core::trade_executions::TradeSide::Sell,"60","80",DAY+80);
    sale.instrument=id(19997); sale.listing=id(19996); sale.listing_revision=1; sale.fee="1".parse().unwrap(); sale.tax="1".parse().unwrap();
    nanfeng_storage::trade_executions::save(&mut db,&sale).unwrap();
    let mut buy=trade(106,nanfeng_core::trade_executions::TradeSide::Buy,"30","69",DAY+110);
    buy.instrument=id(19997); buy.listing=id(19996); buy.listing_revision=1;
    nanfeng_storage::trade_executions::save(&mut db,&buy).unwrap();
    let combined=store::inspect_successor_position(&db,&target).unwrap();
    let position=combined.position.as_ref().unwrap();
    assert_eq!(position.settled_quantity.to_string(),"210");
    assert_eq!(position.book_cost.to_string(),"8010");
    assert_eq!(position.average_cost.as_ref().unwrap().to_string(),"38.1428571428571429");
    assert_eq!(position.realized_pnl.to_string(),"838");
    drop(db);
    let db=EncryptedDatabase::open(&dir.path().join("market.db"),Some(&DatabaseKey::from_bytes([26;32]))).unwrap();
    assert_eq!(store::inspect_successor_position(&db,&target).unwrap(),combined);
}
