//! Isolated synthetic inputs through the production mobile Runtime; no cfg(test) substitutes.
use super::*;
use nanfeng_core::research::*;
use crate::ledger::Request as F;

pub(super) fn private_opportunity_preview_cancel_publish_reopen() {
    std::thread::Builder::new().stack_size(8 * 1024 * 1024).spawn(|| {
        let root = tempfile::tempdir().unwrap();
        let keys = Arc::new(Keys::default());
        let base = root.path().join("identity");
        let mut runtime = Runtime::open(base.clone(), keys.clone()).unwrap();
        let mut service = Service { mismatch: false, offline: false };
        let access = std::cell::RefCell::new(runtime.dispatch(login(), &mut service).unwrap().access_id);
        let send = |r: &mut Runtime<Keys>, s: &mut Service, operation| {
            let action=std::mem::discriminant(&operation);
            let response = r.dispatch(Request::Finance { key: profile().key(), access_id: access.borrow().clone(), operation: Box::new(operation) }, s).unwrap();
            assert!(response.error.is_none(), "{action:?}: {:?}", response.error);
            response.finance.unwrap()
        };
        let security = send(&mut runtime, &mut service, F::DefineSecurity { symbol: "SYNRESEARCH".into(), venue: "XNAS".into(), currency: "USD".into(), name: "Isolated synthetic research".into(), evidence: "Synthetic reviewed mapping".into(), from_ms: 1000, kind: nanfeng_core::securities::InstrumentKind::Stock, timezone: "America/New_York".into() }).securities.into_iter().find(|s| s.symbol == "SYNRESEARCH").expect("exact synthetic research security");
        let selection = nanfeng_storage::identity_research::Selection { catalog: security.catalog.clone(), entity: security.instrument.clone(), thesis_id: "6".repeat(32), branch: "main".into() };
        let empty = send(&mut runtime, &mut service, F::ResearchView { selection: selection.clone() });
        assert!(empty.research_view.unwrap().facts.is_empty());
        let scope = ResearchScope { owner: profile().user_id, catalog: security.catalog, entity: security.instrument };
        let original = OriginalReport { id: "7".repeat(32), scope: scope.clone(), canonical_source: SourceReference::Archive("isolated synthetic source".into()), published_ms: 1, collected_ms: 2, document: b"synthetic".to_vec(), document_sha256: bytes_hash(b"synthetic"), archive_extraction: None };
        let evidence = ResearchEvidence { id: "8".repeat(32), scope: scope.clone(), original_report_id: original.id.clone(), source: original.canonical_source.clone(), title: "Synthetic revenue statement".into(), author: "Isolated contract".into(), published_ms: 1, collected_ms: 3, applicable_from_ms: 1, applicable_to_ms: None, locator: EvidenceLocator { label: "whole source".into(), byte_start: 0, byte_end: 9 }, archive_text_reference: None, document: original.document.clone(), document_sha256: original.document_sha256.clone(), kind: EvidenceKind::PublicFact, extraction: ExtractionMethod::Manual, model: None, supersedes: None };
        let candidate: ThesisCandidate = serde_json::from_value(json!({"id":"9".repeat(32),"scope":scope,"thesis_id":selection.thesis_id,"branch":"main","base_publication":null,"title":"Human synthetic research","body":"Evidence remains a synthetic contract source.","time_horizon":"year","value_drivers":["growth"],"assumptions":["same scope"],"risks":["cost"],"invalidation_conditions":["loss"],"catalysts":["report"],"monitoring_metrics":["income"],"evidence":[{"anchor":{"evidence_id":evidence.id,"fingerprint":fingerprint(&evidence)},"stance":"support"}],"author":{"kind":"human","user_id":profile().user_id},"created_ms":4})).unwrap();
        for fact in [ResearchFact::Original(original), ResearchFact::Evidence(evidence.clone()), ResearchFact::Candidate(candidate.clone())] {
            send(&mut runtime, &mut service, F::ResearchSave { fact: Box::new(fact), authorized: true });
        }
        let prepare = || F::ResearchPrepare { candidate_id: candidate.id.clone(), reason: "Human reviewed synthetic source".into() };
        let preview = send(&mut runtime, &mut service, prepare()).research_preview.unwrap();
        assert_eq!(preview.publication.version, 1);
        send(&mut runtime, &mut service, F::ResearchFinish { token: preview.token.clone(), publish: false, confirmed: false });
        assert!(send(&mut runtime, &mut service, F::ResearchView { selection: selection.clone() }).research_view.unwrap().report.publications.is_empty());
        let preview = send(&mut runtime, &mut service, prepare()).research_preview.unwrap();
        let publication = send(&mut runtime, &mut service, F::ResearchFinish { token: preview.token.clone(), publish: true, confirmed: true }).research_publication.unwrap();
        assert_eq!(publication.frozen_candidate, candidate);

        let now:i64=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis().try_into().unwrap();
        let valuation:nanfeng_core::valuation::ValuationCandidate=serde_json::from_value(json!({"id":"b".repeat(32),"scope":scope,"valuation_id":"c".repeat(32),"base_publication":null,"thesis":{"id":publication.id,"fingerprint":fingerprint(&publication)},"financial_evidence":[{"evidence_id":evidence.id,"fingerprint":fingerprint(&evidence)}],"applicability":"normalized_positive_non_financial","applicability_reason":"synthetic","currency":"USD","monetary_unit":"units","share_unit":"units","as_of_ms":now,"forecast_start_ms":now,"forecast_end_ms":now+31536000000_i64,"created_ms":now,"valid_until_ms":now+3600000,"scenarios":[{"fcff":"8","multiple":"8"},{"fcff":"10","multiple":"10"},{"fcff":"12","multiple":"12"}],"excess_cash":"20","interest_bearing_debt":"10","basic_shares":"10","incremental_dilution":"0","ideal_margin":"0.2","attractive_margin":"0.4","assumptions":["synthetic"],"risks":["synthetic"],"author":{"kind":"human","user_id":profile().user_id},"reason":"synthetic"})).unwrap();
        send(&mut runtime,&mut service,F::ValuationCandidate{candidate:Box::new(valuation.clone()),confirmed:true});
        let preview=send(&mut runtime,&mut service,F::ValuationPrepare{candidate_id:valuation.id,reason:"reviewed".into()}).valuation_preview.unwrap();
        let published=send(&mut runtime,&mut service,F::ValuationFinish{token:preview.token,publish:true,confirmed:true}).valuation_publication.unwrap();
        let now:i64=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis().try_into().unwrap();
        let observation:nanfeng_core::valuation::OpportunityObservation=serde_json::from_value(json!({"id":"d".repeat(32),"scope":scope,"valuation":{"id":published.id,"fingerprint":fingerprint(&published)},"recorded_ms":now,"observed_ms":now,"valid_until_ms":now+3600000,"price":null,"currency":"USD","price_evidence":null,"thesis_health":"unknown","evidence_quality":"unknown","latest_financials_processed":null,"cooldown_elapsed":null,"order_budget":null,"investable_cash":null,"minimum_cash_reserve":null,"liquidity_capacity":null,"portfolio_value":null,"position_value":null,"concentration_value":null,"position_limit":null,"concentration_limit":null,"assessment_reason":"synthetic private observation","recorded_by":profile().user_id})).unwrap();
        if std::env::args().any(|a| a == "--private-summary" || a == "--private-summary-rpc") {
            summary_contract(runtime, &mut service, &access, &base, keys.clone(), &security.listing, observation);
            return;
        }
        let prepare=||F::ValuationObservationPrepare{observation:Box::new(observation.clone())};
        let selection=nanfeng_storage::identity_valuation::Selection{catalog:scope.catalog.clone(),entity:scope.entity.clone()};
        let preview=send(&mut runtime,&mut service,prepare()).valuation_observation_preview.unwrap();
        send(&mut runtime,&mut service,F::ValuationObservationFinish{token:preview.token,publish:false,confirmed:false});
        assert!(send(&mut runtime,&mut service,F::ValuationView{selection:selection.clone()}).valuation_view.unwrap().reports.is_empty());
        let deny=|r:&mut Runtime<Keys>,s:&mut Service,operation|{
            let response=r.dispatch(Request::Finance{key:profile().key(),access_id:access.borrow().clone(),operation:Box::new(operation)},s).unwrap();
            assert!(response.error.is_some());assert!(response.finance.is_none());
            let signed=r.dispatch(Request::Offline{key:profile().key()},s).unwrap();
            assert!(signed.error.is_none(),"{:?}",signed.error);*access.borrow_mut()=signed.access_id;
        };
        let preview=send(&mut runtime,&mut service,prepare()).valuation_observation_preview.unwrap();
        deny(&mut runtime,&mut service,F::ValuationObservationFinish{token:preview.token,publish:true,confirmed:false});
        let _preview=send(&mut runtime,&mut service,prepare()).valuation_observation_preview.unwrap();
        deny(&mut runtime,&mut service,F::ValuationObservationFinish{token:"wrong".into(),publish:true,confirmed:true});
        assert!(send(&mut runtime,&mut service,F::ValuationView{selection:selection.clone()}).valuation_view.unwrap().reports.is_empty());
        let preview=send(&mut runtime,&mut service,prepare()).valuation_observation_preview.unwrap();
        send(&mut runtime,&mut service,F::ValuationView{selection:selection.clone()});
        send(&mut runtime,&mut service,F::ValuationObservationFinish{token:preview.token.clone(),publish:true,confirmed:true});
        deny(&mut runtime,&mut service,F::ValuationObservationFinish{token:preview.token,publish:true,confirmed:true});
        let view=send(&mut runtime,&mut service,F::ValuationView{selection:selection.clone()}).valuation_view.unwrap();
        assert_eq!(view.reports.len(),1);assert_eq!(view.reports[0].observation,observation);
        let mut later=observation.clone();later.id="e".repeat(32);
        let preview=send(&mut runtime,&mut service,F::ValuationObservationPrepare{observation:Box::new(later)}).valuation_observation_preview.unwrap();
        runtime.lock();
        deny(&mut runtime,&mut service,F::ValuationObservationFinish{token:preview.token,publish:true,confirmed:true});
        drop(runtime);
        let mut reopened=Runtime::open(base,keys).unwrap();let access=reopened.dispatch(Request::Offline{key:profile().key()},&mut service).unwrap().access_id;
        let response=reopened.dispatch(Request::Finance{key:profile().key(),access_id:access,operation:Box::new(F::ValuationView{selection})},&mut service).unwrap();
        assert!(response.error.is_none(),"{:?}",response.error);let restored=response.finance.unwrap().valuation_view.unwrap();
        assert_eq!(restored.reports.len(),1);
        assert_eq!(restored.reports[0].observation,view.reports[0].observation);
        assert_eq!(restored.reports[0].valuation,view.reports[0].valuation);
        assert_eq!(restored.reports[0].thesis,view.reports[0].thesis);
        assert_eq!(restored.reports[0].calculation,view.reports[0].calculation);
    }).unwrap().join().unwrap();
}

fn summary_contract(mut owned_runtime: Runtime<Keys>, service: &mut Service,
    access: &std::cell::RefCell<String>, base: &std::path::Path, keys: Arc<Keys>,
    listing: &str, mut observation: nanfeng_core::valuation::OpportunityObservation) {
    use nanfeng_core::market_intake::{SourceContract, DataKind, Permission, Coverage};
    use nanfeng_storage::ledger_workflow::Input;
    let runtime = &mut owned_runtime;
    let clock = || -> i64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis().try_into().unwrap() };
    let send = |r: &mut Runtime<Keys>, s: &mut Service, operation| {
        let name = std::mem::discriminant(&operation);
        let response = r.dispatch(Request::Finance { key: profile().key(), access_id: access.borrow().clone(), operation: Box::new(operation) }, s).unwrap();
        assert!(response.error.is_none(), "{name:?}: {:?}", response.error);
        response.finance.unwrap()
    };
    let reopen = |r: &mut Runtime<Keys>, s: &mut Service| {
        let reply = r.dispatch(Request::Offline { key: profile().key() }, s).unwrap();
        assert!(reply.error.is_none(), "{:?}", reply.error); *access.borrow_mut() = reply.access_id;
    };
    let deny = |r: &mut Runtime<Keys>, s: &mut Service, operation| {
        let reply = r.dispatch(Request::Finance { key: profile().key(), access_id: access.borrow().clone(), operation: Box::new(operation) }, s).unwrap();
        let error = reply.error.expect("invalid operation must fail");
        assert_ne!(error, "ANDROID_OPERATION_UNAVAILABLE", "must reach domain validation");
        assert!(reply.finance.is_none()); reopen(r, s); error
    };
    let started = clock();
    let account_preview = send(runtime, service, F::Preview { input: Input::Account {
        label: "Synthetic private summary".into(), opening: "1000".parse().unwrap(), opening_ms: started - 1000,
        evidence: "Isolated synthetic source only".into() }, currency: Some("USD".into()), listing: None }).preview.unwrap();
    let account = send(runtime, service, F::Confirm { token: account_preview.token }).snapshot.unwrap().account.id;
    let trade_preview = send(runtime, service, F::Preview { input: Input::Trade {
        account: account.clone(), side: nanfeng_core::trade_executions::TradeSide::Buy,
        quantity: "2".parse().unwrap(), price: "10".parse().unwrap(), fee: "0".parse().unwrap(), tax: "0".parse().unwrap(),
        trade_ms: started - 500, settlement_ms: started - 500, evidence: "Isolated synthetic position".into()
    }, currency: None, listing: Some(listing.into()) }).preview.unwrap();
    send(runtime, service, F::Confirm { token: trade_preview.token });
    let at = clock();
    let (date, offset) = nanfeng_core::market_sessions::iana_market_date_at(at, "America/New_York").unwrap();
    let source = SourceContract { name: "Synthetic summary contract".into(), version: "1".into(),
        kind: DataKind::Quote, permission: Permission::LocalUseDeclared, allows_cache: true,
        allows_display: true, coverage: Coverage::Complete, from_ms: at - 10_000, to_ms: at + 60_000, delay_ms: Some(0) };
    for kind in [DataKind::Quote, DataKind::Session] {
        let raw = if kind == DataKind::Quote { json!({"kind":"quote","effective_ms":at,"price":"10","status":"derived_estimate","interval":"tick"}) }
            else { json!({"kind":"session","effective_ms":at,"status":"trading"}) };
        let mut source = source.clone(); source.kind = kind;
        let result = send(runtime, service, F::MarketFile { listing: listing.into(), offset, market_date: date.clone(), source, raw: serde_json::to_vec(&raw).unwrap() });
        let record = result.market_record.unwrap();
        assert!(record.issues.is_empty(), "issues={:?}, request={:?}", record.issues, record.request);
    }
    if std::env::args().any(|a| a == "--private-summary-rpc") {
        use std::io::{BufRead, Write};
        println!("{}", json!({"ready":true,"scope":observation.scope,"valuation":observation.valuation,"account":account,"at":at,"offset":offset}));
        std::io::stdout().flush().unwrap();
        for line in std::io::stdin().lock().lines() {
            let value: serde_json::Value = serde_json::from_str(&line.unwrap()).unwrap();
            let reply = if value.get("control").and_then(|v|v.as_str()) == Some("reopen") {
                owned_runtime.lock(); drop(owned_runtime);
                owned_runtime = Runtime::open(base.to_path_buf(), keys.clone()).unwrap();
                let signed=owned_runtime.dispatch(Request::Offline{key:profile().key()},service).unwrap();
                *access.borrow_mut()=signed.access_id;
                json!({"reopened":true})
            } else if value.get("control").and_then(|v|v.as_str()) == Some("private_draft") {
                let operation=serde_json::from_value(value["operation"].clone()).unwrap();
                let response=owned_runtime.dispatch(Request::PrivateTaskDraft{key:profile().key(),access_id:access.borrow().clone(),operation:Box::new(operation)},service).unwrap();
                serde_json::to_value(response).unwrap()
            } else if value.get("control").and_then(|v|v.as_str()) == Some("private_draft_refs") {
                let response=owned_runtime.dispatch(Request::PrivateTaskDraftRefs{key:profile().key(),access_id:access.borrow().clone()},service).unwrap();
                serde_json::to_value(response).unwrap()
            } else {
                let operation:F=serde_json::from_value(value).unwrap();
                let response=owned_runtime.dispatch(Request::Finance{key:profile().key(),access_id:access.borrow().clone(),operation:Box::new(operation)},service).unwrap();
                serde_json::to_value(response).unwrap()
            };
            println!("{}",reply);std::io::stdout().flush().unwrap();
        }
        return;
    }
    let result = send(runtime, service, F::SummaryRead { query: nanfeng_storage::financial_summary::Query {
        currency: "USD".into(), at_ms: at, known_ms: clock(), market_offset: offset, market_max_age: 60_000,
        fx_max_age: 60_000, valuation_policy: nanfeng_storage::financial_summary::ValuationPolicy::TradeSessionInstantV6, fund_scope: None } });
    let net_fingerprint = result.summary_net_worth_preview.unwrap().fingerprint;
    let report = result.summary.unwrap();
    assert_eq!(report.total.unwrap().to_string(), "1000");
    deny(runtime, service, F::SummaryFreeze { query: report.query.clone(), expected: report.fingerprint.clone(), expected_net_worth: None, confirmed: false });
    deny(runtime, service, F::SummaryFreeze { query: report.query.clone(), expected: "wrong".into(), expected_net_worth: None, confirmed: true });
    assert!(send(runtime, service, F::SummaryHistory).summary_history.unwrap().is_empty());
    deny(runtime, service, F::SummaryFreeze { query: report.query.clone(), expected: report.fingerprint.clone(), expected_net_worth: Some("wrong".into()), confirmed: true });
    let frozen = send(runtime, service, F::SummaryFreeze { query: report.query.clone(), expected: report.fingerprint.clone(), expected_net_worth: Some(net_fingerprint.clone()), confirmed: true }).summary_frozen.unwrap();
    let frozen_bytes = serde_json::to_vec(&frozen).unwrap();
    let selection = nanfeng_storage::identity_valuation::Selection { catalog: observation.scope.catalog.clone(), entity: observation.scope.entity.clone() };
    observation.recorded_ms = clock(); observation.observed_ms = at; observation.valid_until_ms = at + 3_600_000;
    let mappings = vec![nanfeng_storage::identity_valuation::ConcentrationMapping { catalog: selection.catalog.clone(), entity: selection.entity.clone(), category: "Synthetic sector".into() }];
    let prepare = |concentration: bool| if concentration {
        F::ValuationObservationFromSummaryConcentrationPrepare { observation: Box::new(observation.clone()), summary_id: frozen.id.clone(), mappings: mappings.clone() }
    } else { F::ValuationObservationFromSummaryPrepare { observation: Box::new(observation.clone()), summary_id: frozen.id.clone() } };
    let source_read = || F::ValuationPortfolioSource { summary_id: frozen.id.clone(), selection: selection.clone() };
    let inventory_read = || F::ValuationConcentrationInventory { summary_id: frozen.id.clone(), selection: selection.clone() };
    // All four same-input routing failures are reported before the assertion.
    let mut errors = vec![];
    for (name, operation) in [("source", source_read()), ("inventory", inventory_read()), ("summary_prepare", prepare(false)), ("concentration_prepare", prepare(true))] {
        let response = runtime.dispatch(Request::Finance { key: profile().key(), access_id: access.borrow().clone(), operation: Box::new(operation) }, service).unwrap();
        if let Some(error) = response.error { errors.push(format!("{name}: {error}")); reopen(runtime, service); }
        else if let Some(preview) = response.finance.unwrap().valuation_observation_preview {
            send(runtime, service, F::ValuationObservationFinish { token: preview.token, publish: false, confirmed: false });
        }
    }
    assert!(errors.is_empty(), "four source routes: {errors:?}");
    let source = send(runtime, service, source_read()).valuation_portfolio_source.unwrap();
    assert_eq!(source.summary_id, frozen.id); assert_eq!(source.summary_fingerprint, report.fingerprint);
    assert_eq!(source.investable_cash.to_string(), "980"); assert_eq!(source.portfolio_value.to_string(), "1000"); assert_eq!(source.position_value.to_string(), "20");
    let inventory = send(runtime, service, inventory_read()).valuation_concentration_inventory.unwrap();
    assert_eq!(inventory.positions.len(), 1); assert_eq!(inventory.summary_id, frozen.id);
    for concentrated in [false, true] {
        let preview = send(runtime, service, prepare(concentrated)).valuation_observation_preview.unwrap();
        let derived = preview.observation.portfolio_source.as_ref().unwrap();
        assert_eq!(derived.summary_id, frozen.id); assert_eq!(derived.position_value.to_string(), "20");
        assert_eq!(derived.concentration_source.is_some(), concentrated);
        send(runtime, service, source_read()); send(runtime, service, inventory_read());
        send(runtime, service, F::SummaryHistory);
        send(runtime, service, F::ValuationObservationFinish { token: preview.token, publish: false, confirmed: false });
        assert!(send(runtime, service, F::ValuationView { selection: selection.clone() }).valuation_view.unwrap().reports.is_empty());
    }
    deny(runtime, service, F::ValuationPortfolioSource { summary_id: "missing".into(), selection: selection.clone() });
    let bad_access = runtime.dispatch(Request::Finance { key: profile().key(), access_id: "wrong-access".into(), operation: Box::new(source_read()) }, service).unwrap();
    assert!(bad_access.error.is_some() && bad_access.finance.is_none()); reopen(runtime, service);
    let mut unknown_selection = selection.clone(); unknown_selection.entity = "f".repeat(32);
    deny(runtime, service, F::ValuationPortfolioSource { summary_id: frozen.id.clone(), selection: unknown_selection });
    let mut foreign = observation.clone(); foreign.scope.owner = "foreign-owner".into();
    deny(runtime, service, F::ValuationObservationFromSummaryPrepare { observation: Box::new(foreign), summary_id: frozen.id.clone() });
    deny(runtime, service, F::ValuationObservationFromSummaryConcentrationPrepare { observation: Box::new(observation.clone()), summary_id: frozen.id.clone(), mappings: vec![] });
    let mut injected = observation.clone(); injected.portfolio_source = Some((*source).clone());
    deny(runtime, service, F::ValuationObservationFromSummaryPrepare { observation: Box::new(injected), summary_id: frozen.id.clone() });
    let preview = send(runtime, service, prepare(false)).valuation_observation_preview.unwrap();
    deny(runtime, service, F::ValuationObservationFinish { token: preview.token, publish: true, confirmed: false });
    let _preview = send(runtime, service, prepare(true)).valuation_observation_preview.unwrap();
    deny(runtime, service, F::ValuationObservationFinish { token: "wrong".into(), publish: true, confirmed: true });
    let preview = send(runtime, service, prepare(true)).valuation_observation_preview.unwrap();
    runtime.lock();
    deny(runtime, service, F::ValuationObservationFinish { token: preview.token, publish: true, confirmed: true });
    let preview = send(runtime, service, prepare(true)).valuation_observation_preview.unwrap();
    let expected_observation = preview.observation.clone();
    send(runtime, service, source_read()); send(runtime, service, inventory_read());
    send(runtime, service, F::ValuationObservationFinish { token: preview.token.clone(), publish: true, confirmed: true });
    deny(runtime, service, F::ValuationObservationFinish { token: preview.token, publish: true, confirmed: true });
    let view = send(runtime, service, F::ValuationView { selection: selection.clone() }).valuation_view.unwrap();
    assert_eq!(view.reports.len(), 1); assert_eq!(view.reports[0].observation, expected_observation);
    runtime.lock();
    drop(owned_runtime);
    let mut cold = Runtime::open(base.to_path_buf(), keys).unwrap(); reopen(&mut cold, service);
    let restored = send(&mut cold, service, F::ValuationView { selection: selection.clone() }).valuation_view.unwrap();
    assert_eq!(restored.reports.len(), 1); assert_eq!(restored.reports[0].observation, expected_observation);
    assert_eq!(restored.reports[0].valuation, view.reports[0].valuation);
    assert_eq!(restored.reports[0].thesis, view.reports[0].thesis);
    assert_eq!(restored.reports[0].calculation, view.reports[0].calculation);
    assert_eq!(serde_json::to_vec(&send(&mut cold, service, F::SummaryHistory).summary_history.unwrap()[0]).unwrap(), frozen_bytes);
    assert_eq!(*send(&mut cold, service, source_read()).valuation_portfolio_source.unwrap(), *source);
    let backup = send(&mut cold, service, F::Backup).backup.unwrap();
    let raw = std::fs::read(&backup.package_path).unwrap();
    let code = send(&mut cold, service, F::RevealRecovery { backup_id: backup.id }).recovery_code.unwrap();
    let recovery = send(&mut cold, service, F::RecoveryPrepare { raw, recovery_code: code }).recovery_preview.unwrap();
    let recovered = send(&mut cold, service, F::RecoveryConfirm { token: recovery.token });
    assert!(recovered.readonly);
    let workspace = recovered.recovery_workspaces[0].id.clone();
    assert_eq!(*send(&mut cold, service, source_read()).valuation_portfolio_source.unwrap(), *source);
    assert_eq!(serde_json::to_value(send(&mut cold, service, inventory_read()).valuation_concentration_inventory.unwrap()).unwrap(), serde_json::to_value(&inventory).unwrap());
    let mut next_observation = observation.clone(); next_observation.id = "e".repeat(32);
    for operation in [
        F::ValuationObservationFromSummaryPrepare { observation: Box::new(next_observation.clone()), summary_id: frozen.id.clone() },
        F::ValuationObservationFromSummaryConcentrationPrepare { observation: Box::new(next_observation), summary_id: frozen.id.clone(), mappings: mappings.clone() },
        F::SummaryFreeze { query: report.query.clone(), expected: report.fingerprint.clone(), expected_net_worth: Some(net_fingerprint), confirmed: true },
    ] {
        send(&mut cold, service, F::RecoveryOpen { workspace: Some(workspace.clone()) });
        let error = deny(&mut cold, service, operation);
        assert!(error.contains("只读"), "readonly boundary must be the rejection reason: {error}");
    }
    send(&mut cold, service, F::RecoveryOpen { workspace: None });
    assert_eq!(send(&mut cold, service, F::ValuationView { selection: selection.clone() }).valuation_view.unwrap().reports.len(), 1);
    assert_eq!(serde_json::to_vec(&send(&mut cold, service, F::SummaryHistory).summary_history.unwrap()[0]).unwrap(), frozen_bytes);
    println!("Five frozen-summary routes, exact 980/1000/20 source, concentration, cancel, rejected owner/source/mapping/confirmation/token/net-worth fingerprint, lock, duplicate, cold immutable read and readonly recovery passed");
}
