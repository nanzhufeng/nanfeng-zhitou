//! M1 public mobile seam; isolated synthetic owners only, never running App data.
use super::*;
use crate::ledger::Request as F;
use nanfeng_core::research::*;

// Optional real owner scope is copied into an isolated Host mock only. This
// neither authenticates the App nor creates a server account or credential.
fn profile() -> Profile {
    match std::env::var_os("NANFENG_M1_SYNTHETIC_PROFILE") {
        Some(path) => serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap(),
        None => super::profile(),
    }
}
struct Service { mismatch: bool, offline: bool }
impl Transport for Service {
    fn post(&mut self, path: &str, _body: Value, token: Option<&str>) -> Result<Value, String> {
        if self.offline { return Err("NETWORK_UNAVAILABLE".into()); }
        if path == "/logout" { return Ok(json!({})); }
        assert!(["/login", "/session"].contains(&path));
        if path == "/session" { assert_eq!(token, Some("isolated-secret")); }
        let mut p = profile();
        if self.mismatch { p.user_id = "4".repeat(32); }
        let mut value = serde_json::to_value(p).unwrap();
        if path == "/login" { value["token"] = json!("isolated-secret"); }
        Ok(value)
    }
}

fn research_content(view: Box<nanfeng_storage::identity_research::View>) -> Value {
    let mut value = serde_json::to_value(view).unwrap();
    // These two fields derive only from the current read cutoff (research.rs).
    // Preserve every owner, fact, evidence, candidate, publication and array entry.
    assert!(value["report"]["request"].as_object_mut().unwrap().remove("as_of_ms").is_some());
    assert!(value["report"].as_object_mut().unwrap().remove("input_fingerprint").is_some());
    value
}
fn active_finance(runtime: &mut Runtime<Keys>, operation: F) -> Box<crate::ledger::Response> {
    let mut service = Service { mismatch: false, offline: false };
    let boot = runtime.dispatch(Request::Boot, &mut service).unwrap();
    assert_eq!(boot.profile.unwrap().key(), profile().key());
    let response = runtime.dispatch(Request::Finance { key: profile().key(), access_id: boot.access_id,
        operation: Box::new(operation) }, &mut service).unwrap();
    assert!(response.error.is_none(), "{:?}", response.error);
    response.finance.unwrap()
}

#[test]
fn source_contract_runs_on_existing_android_worker_stack() {
    // The untouched default-Host contract also overflows against exact f249
    // source (m1-native-stackbaseline). This exercises the production Android
    // worker boundary, not a global stack increase or a default-Host fix.
    std::thread::Builder::new().name("android-source-contract".into()).stack_size(8*1024*1024)
        .spawn(super::reviewed_file_builds_positions_once_and_holding_source_only_compares)
        .unwrap().join().unwrap();
}

#[test]
fn source_to_private_valuation_and_decision_uses_original_owners() {
    // Same bounded worker stack as the existing Android production worker.
    std::thread::Builder::new().name("mobile-m1".into()).stack_size(8*1024*1024)
        .spawn(|| {
            let root = tempfile::tempdir().unwrap();
            let keys = Arc::new(Keys::default());
            let base = root.path().join("identity");
            let mut runtime = Runtime::open(base.clone(), keys.clone()).unwrap();
            let mut service = Service { mismatch: false, offline: false };
            let access = runtime.dispatch(login(), &mut service).unwrap().access_id;
            let send = active_finance;
            let security = send(&mut runtime, F::DefineSecurity {
                symbol: "SYNM1".into(), venue: "XNAS".into(), currency: "USD".into(),
                name: "M1 isolated synthetic source".into(), evidence: "Synthetic human-reviewed mapping".into(),
                kind: nanfeng_core::securities::InstrumentKind::Stock,
                timezone: "America/New_York".into(), from_ms: 1000,
            }).securities.into_iter().find(|s| s.symbol == "SYNM1").unwrap();
            let candidate = send(&mut runtime, F::Preview {
                input: nanfeng_storage::ledger_workflow::Input::Account {
                    label: "M1 isolated USD source account".into(), opening: "1000".parse().unwrap(),
                    opening_ms: 1000, evidence: "SYNTHETIC independent opening balance, not a real account".into(),
                }, currency: Some("USD".into()), listing: None,
            });
            let account = send(&mut runtime, F::Confirm { token: candidate.preview.unwrap().token }).snapshot.unwrap().account;
            let raw = format!("Trades,Header,{}\nTrades,Data,U_SYN,SYNM1,XNAS,USD,buy,2,100,1,0,2026-01-01T10:00:00Z,2026-01-02T10:00:00Z,SYNTHETIC M1 original source not real financial facts\n", nanfeng_core::broker_csv::HEADER.join(",")).into_bytes();
            let file = send(&mut runtime, F::FileArchive {
                name: "synthetic-m1-trades.csv".into(), raw: raw.clone(), policy: crate::broker_adapter::Policy {
                    date_format: "rfc3339".into(), offset_minutes: 0, negative_commission: false, settlement_clock: "00:00:00".into(),
                },
            }).file.unwrap();
            assert_eq!(file.raw_sha256, bytes_hash(&raw));
            let prepare = || F::FilePrepare { file_id: file.id.clone(), mappings: vec![nanfeng_storage::financial_files::Mapping {
                group: file.groups[0].id.clone(), account: account.id.clone(), listing: security.listing.clone(),
            }] };
            let cancelled = send(&mut runtime, prepare()).file_review.unwrap();
            send(&mut runtime, F::FileCancel { review_id: cancelled.id });
            assert!(send(&mut runtime, F::Read { account: account.id.clone() }).snapshot.unwrap().trades.is_empty());
            let review = send(&mut runtime, prepare()).file_review.unwrap();
            let confirm = json!({"action":"file_confirm","review_id":review.id,"decisions":review.groups.iter().map(|g|
                json!({"batch_id":g.batch_id,"decisions":g.preview.rows.iter().map(|row|json!({"candidate_id":row.row.id,"choice":"import","reason":"Human confirmed isolated synthetic source"})).collect::<Vec<_>>()})
            ).collect::<Vec<_>>()});
            let receipt = send(&mut runtime, serde_json::from_value(confirm.clone()).unwrap()).file_receipt.unwrap();
            assert_eq!(receipt.file_id, file.id);
            send(&mut runtime, serde_json::from_value(confirm).unwrap());
            let snapshot = send(&mut runtime, F::Read { account: account.id.clone() }).snapshot.unwrap();
            assert_eq!(snapshot.trades.len(), 1);
            assert_eq!(snapshot.view.cash.to_string(), "799");
            assert_eq!(snapshot.view.positions[0].settled_quantity.to_string(), "2");
            assert_eq!(snapshot.view.positions[0].book_cost.to_string(), "201");
            assert_eq!(snapshot.trade_source_locations[&snapshot.trades[0].id].file_id, file.id);
            let source = send(&mut runtime, F::HoldingArchive {
                name: "synthetic-m1-holdings.csv".into(),
                raw: b"ClientAccountID,CurrencyPrimary,AssetClass,Symbol,Conid,ReportDate,Quantity,CostBasisMoney,LevelOfDetail\nU_SYN,USD,STK,SYNM1,123,20260106,3,301,SUMMARY\n".to_vec(),
                cutoff_ms: 1767657600000, offset_minutes: 0,
            }).holding_source.unwrap();
            let reconciliation = send(&mut runtime, serde_json::from_value(json!({"action":"holding_compare","request":{
                "file_id":source.id,"scopes":[{"source_account":"U_SYN","account":account.id,"complete":true}],
                "mappings":[{"line":source.document.rows[0].line,"listing":security.listing}],"basis":"trade_date",
                "cost_compatible":false,"evidence":"Human reviewed synthetic scope; unexplained difference remains"}})).unwrap()).holding_report.unwrap();
            assert_eq!(reconciliation.rows[0].quantity.difference.unwrap().to_string(), "-1");
            assert_eq!(send(&mut runtime, F::Read { account: account.id.clone() }).snapshot.unwrap().view.cash.to_string(), "799");
            let selection = nanfeng_storage::identity_research::Selection {
                catalog: security.catalog.clone(), entity: security.instrument.clone(), thesis_id: "6".repeat(32), branch: "main".into(),
            };
            let scope = ResearchScope { owner: profile().user_id, catalog: security.catalog.clone(), entity: security.instrument.clone() };
            let document = b"SYNTHETIC M1 original revenue and cost source, not real company evidence".to_vec();
            let original = OriginalReport {
                id: "7".repeat(32), scope: scope.clone(), canonical_source: SourceReference::Archive("synthetic-m1-company-source".into()),
                published_ms: 1, collected_ms: 2, document: document.clone(), document_sha256: bytes_hash(&document), archive_extraction: None,
            };
            let evidence = ResearchEvidence {
                id: "8".repeat(32), scope: scope.clone(), original_report_id: original.id.clone(), source: original.canonical_source.clone(),
                title: "Synthetic M1 revenue statement".into(), author: "Isolated contract".into(), published_ms: 1, collected_ms: 3,
                applicable_from_ms: 1, applicable_to_ms: None,
                locator: EvidenceLocator { label: "complete synthetic original".into(), byte_start: 0, byte_end: document.len().try_into().unwrap() },
                archive_text_reference: None, document: document.clone(), document_sha256: original.document_sha256.clone(),
                kind: EvidenceKind::PublicFact, extraction: ExtractionMethod::Manual, model: None, supersedes: None,
            };
            let candidate: ThesisCandidate = serde_json::from_value(json!({"id":"9".repeat(32),"scope":scope,"thesis_id":selection.thesis_id,"branch":"main","base_publication":null,"title":"M1 human synthetic research","body":"Unexplained holding difference remains; source is synthetic.","time_horizon":"year","value_drivers":["growth"],"assumptions":["same scope"],"risks":["cost","unexplained holding difference"],"invalidation_conditions":["loss"],"catalysts":["report"],"monitoring_metrics":["income"],"evidence":[{"anchor":{"evidence_id":evidence.id,"fingerprint":fingerprint(&evidence)},"stance":"support"}],"author":{"kind":"human","user_id":profile().user_id},"created_ms":4})).unwrap();
            for fact in [ResearchFact::Original(original.clone()), ResearchFact::Evidence(evidence.clone()), ResearchFact::Candidate(candidate.clone())] {
                send(&mut runtime, F::ResearchSave { fact: Box::new(fact), authorized: true });
            }
            let publication_preview = send(&mut runtime, F::ResearchPrepare { candidate_id: candidate.id.clone(), reason: "Human reviewed synthetic source".into() }).research_preview.unwrap();
            let thesis = send(&mut runtime, F::ResearchFinish { token: publication_preview.token, publish: true, confirmed: true }).research_publication.unwrap();
            let now: i64 = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis().try_into().unwrap();
            let valuation: nanfeng_core::valuation::ValuationCandidate = serde_json::from_value(json!({"id":"ba".repeat(16),"scope":scope,"valuation_id":"bb".repeat(16),"base_publication":null,"thesis":{"id":thesis.id,"fingerprint":fingerprint(&thesis)},"financial_evidence":[{"evidence_id":evidence.id,"fingerprint":fingerprint(&evidence)}],"applicability":"normalized_positive_non_financial","applicability_reason":"Synthetic M1","currency":"USD","monetary_unit":"units","share_unit":"units","as_of_ms":now,"forecast_start_ms":now,"forecast_end_ms":now+31536000000_i64,"created_ms":now,"valid_until_ms":now+3600000,"scenarios":[{"fcff":"8","multiple":"8"},{"fcff":"10","multiple":"10"},{"fcff":"12","multiple":"12"}],"excess_cash":"20","interest_bearing_debt":"10","basic_shares":"10","incremental_dilution":"0","ideal_margin":"0.2","attractive_margin":"0.4","assumptions":["synthetic"],"risks":["unexplained holdings difference"],"author":{"kind":"human","user_id":profile().user_id},"reason":"Synthetic human valuation input"})).unwrap();
            send(&mut runtime, F::ValuationCandidate { candidate: Box::new(valuation.clone()), confirmed: true });
            let valuation_prepare = || F::ValuationPrepare { candidate_id: valuation.id.clone(), reason: "Human reviewed transparent calculation".into() };
            let invalidated = send(&mut runtime, valuation_prepare()).valuation_preview.unwrap();
            send(&mut runtime, F::FundCancel);
            let rejected = runtime.dispatch(Request::Finance { key: profile().key(), access_id: access.clone(),
                operation: Box::new(F::ValuationFinish { token: invalidated.token, publish: true, confirmed: true }) }, &mut service).unwrap();
            assert_eq!(rejected.error.as_deref(), Some("请重新预览人工估值发布"));
            assert!(rejected.finance.is_none());
            let access = runtime.dispatch(Request::Offline { key: profile().key() }, &mut service).unwrap().access_id;
            let cancelled = send(&mut runtime, valuation_prepare()).valuation_preview.unwrap();
            let cancel = send(&mut runtime, F::ValuationFinish { token: cancelled.token.clone(), publish: false, confirmed: false });
            assert!(cancel.valuation_publication.is_none());
            assert_eq!(cancel.valuation_cancelled_token.as_deref(), Some(cancelled.token.as_str()));
            let retry = send(&mut runtime, F::ValuationFinish { token: cancelled.token.clone(), publish: false, confirmed: false });
            assert!(retry.valuation_publication.is_none());
            assert_eq!(retry.valuation_cancelled_token.as_deref(), Some(cancelled.token.as_str()));
            let preview = send(&mut runtime, valuation_prepare()).valuation_preview.unwrap();
            let published = send(&mut runtime, F::ValuationFinish { token: preview.token, publish: true, confirmed: true }).valuation_publication.unwrap();
            super::ai_contract::frozen_mobile_roundtrip(&mut runtime,&published.id);
            let view = send(&mut runtime, F::ValuationView {
                selection: nanfeng_storage::identity_valuation::Selection {
                    catalog: security.catalog.clone(), entity: security.instrument.clone(),
                },
            });
            assert!(!view.valuation_view.unwrap().facts.is_empty());
            assert!(send(&mut runtime, F::TypedDecisionView).typed_decision_view.unwrap().decisions.is_empty());
            let body = serde_json::from_value(json!({"currency":"USD","listing":security.listing,"listing_revision":security.revision,"title":"M1 synthetic human decision","stage":"decision","action":"buy","planned_price":"10","planned_quantity":"2","planned_amount":"20","target_weight":null,"missing_values":"No verified market quote or portfolio target; holding difference remains","reason":"Human reviewed original synthetic research and program valuation","assumptions":"growth","risks":"unexplained holdings difference","invalidation":"decline","alternatives":"wait","opportunity_cost":"cash","validation_ms":(now/86400000+1)*86400000,"validation_metric":"next report","confidence":60,"revision_reason":"human first record"})).unwrap();
            let draft = nanfeng_storage::research::decisions::Draft {
                parent: None, opportunity_id: None, account: account.id.clone(), catalog: security.catalog.clone(),
                instrument: security.instrument.clone(), decision_ms: None, research_ids: vec![thesis.id.clone()], valuation_ids: vec![published.id.clone()],
                snapshot_policy: nanfeng_storage::research::decisions::SnapshotPolicy { market_offset: 0, market_max_age: 86400000, fx_max_age: 86400000 }, body,
            };
            let decision_prepare = || F::TypedDecisionPrepare { draft: Box::new(draft.clone()) };
            let preview = send(&mut runtime, decision_prepare()).typed_decision_preview.unwrap();
            assert!(send(&mut runtime, F::TypedDecisionFinish { token: preview.token, publish: false, confirmed: false }).typed_decision_frozen.is_none());
            let preview = send(&mut runtime, decision_prepare()).typed_decision_preview.unwrap();
            let decision = send(&mut runtime, F::TypedDecisionFinish { token: preview.token, publish: true, confirmed: true }).typed_decision_frozen.unwrap();
            assert_eq!(decision.draft.research_ids, vec![thesis.id.clone()]);
            assert_eq!(decision.draft.valuation_ids, vec![published.id.clone()]);
            assert_eq!(decision.sources.research.len(), 1);
            let frozen = serde_json::to_value(&decision).unwrap();
            assert_eq!(send(&mut runtime, F::Read { account: account.id.clone() }).snapshot.unwrap().trades.len(), 1);
            let before_research = research_content(send(&mut runtime, F::ResearchView { selection: selection.clone() }).research_view.unwrap());
            let before_valuation = serde_json::to_value(send(&mut runtime, F::ValuationView { selection: nanfeng_storage::identity_valuation::Selection { catalog: security.catalog.clone(), entity: security.instrument.clone() } }).valuation_view.unwrap()).unwrap();
            let backup = send(&mut runtime, F::Backup).backup.unwrap();
            let package = std::fs::read(&backup.package_path).unwrap();
            let material = send(&mut runtime, F::RevealRecovery { backup_id: backup.id }).recovery_code.unwrap();
            if let Some(output) = std::env::var_os("NANFENG_M1_SYNTHETIC_EXPORT") {
                use std::io::Write;
                let output = std::path::PathBuf::from(output);
                let custody = std::path::PathBuf::from(std::env::var_os("NANFENG_M1_SYNTHETIC_CUSTODY").expect("Separate private custody required"));
                let mut packet_file = std::fs::OpenOptions::new().write(true).create_new(true).open(&output).unwrap();
                packet_file.write_all(&package).unwrap();packet_file.sync_all().unwrap();
                let private = json!({"material":material,"scope":profile(),"account":account,"security":security,"selection":selection,
                    "sourceFile":file.id,"holdingSource":source.id,"reconciliation":reconciliation,"researchContent":before_research,
                    "valuation":before_valuation,"decision":frozen,"sourceSha256":bytes_hash(&raw),"packageSha256":bytes_hash(&package),
                    "syntheticOnly":true,"actualAppOrServerIdentityGranted":false,"currentAppDataModified":false});
                let mut secret = std::fs::OpenOptions::new().write(true).create_new(true).open(custody).unwrap();
                secret.write_all(&serde_json::to_vec(&private).unwrap()).unwrap();secret.sync_all().unwrap();
            }
            send(&mut runtime, F::RecoveryPrepare { raw: package.clone(), recovery_code: material.clone() }).recovery_preview.unwrap();
            send(&mut runtime, F::RecoveryCancel);
            assert!(send(&mut runtime, F::RecoveryList).recovery_workspaces.is_empty());
            let preview = send(&mut runtime, F::RecoveryPrepare { raw: package.clone(), recovery_code: material }).recovery_preview.unwrap();
            let restored = send(&mut runtime, F::RecoveryConfirm { token: preview.token.clone() });
            assert!(restored.readonly);
            assert_eq!(serde_json::to_value(send(&mut runtime, F::TypedDecisionView).typed_decision_view.unwrap().decisions[0].clone()).unwrap(), frozen);
            assert_eq!(research_content(send(&mut runtime, F::ResearchView { selection: selection.clone() }).research_view.unwrap()), before_research);
            assert_eq!(serde_json::to_value(send(&mut runtime, F::ValuationView { selection: nanfeng_storage::identity_valuation::Selection { catalog: security.catalog.clone(), entity: security.instrument.clone() } }).valuation_view.unwrap()).unwrap(), before_valuation);
            let denied = runtime.dispatch(Request::Finance { key: profile().key(), access_id: access.clone(), operation: Box::new(decision_prepare()) }, &mut service).unwrap();
            assert!(denied.error.is_some() && denied.finance.is_none());
            assert!(denied.error.as_ref().unwrap().contains("只读"));
            drop(runtime);
            let mut runtime = Runtime::open(base, keys).unwrap();
            let access = runtime.dispatch(Request::Offline { key: profile().key() }, &mut service).unwrap().access_id;
            let cold = |runtime: &mut Runtime<Keys>, operation| {
                let r = runtime.dispatch(Request::Finance { key: profile().key(), access_id: access.clone(), operation: Box::new(operation) }, &mut Service { mismatch: false, offline: true }).unwrap();
                assert!(r.error.is_none(), "{:?}", r.error);r.finance.unwrap()
            };
            assert!(cold(&mut runtime, F::RecoveryOpen { workspace: Some(preview.token) }).readonly);
            assert_eq!(serde_json::to_value(cold(&mut runtime, F::TypedDecisionView).typed_decision_view.unwrap().decisions[0].clone()).unwrap(), frozen);
            assert!(!cold(&mut runtime, F::RecoveryOpen { workspace: None }).readonly);
            assert_eq!(cold(&mut runtime, F::Read { account: account.id.clone() }).snapshot.unwrap().view.cash.to_string(), "799");
            assert_eq!(std::fs::read(&backup.package_path).unwrap(), package);
            // A competing review, explicit rejection and identity lock must not
            // resurrect a valid pending writer or append a second frozen decision.
            let preview = active_finance(&mut runtime, decision_prepare()).typed_decision_preview.unwrap();
            let rejected = runtime.dispatch(Request::Finance { key: profile().key(), access_id: access.clone(),
                operation: Box::new(F::TypedDecisionFinish { token: preview.token, publish: true, confirmed: false }) }, &mut service).unwrap();
            assert!(rejected.error.is_some() && rejected.finance.is_none());
            assert_eq!(rejected.error.as_deref(), Some("决定预览标识或复选确认无效"));
            let access = runtime.dispatch(Request::Offline { key: profile().key() }, &mut service).unwrap().access_id;
            let preview = active_finance(&mut runtime, decision_prepare()).typed_decision_preview.unwrap();
            runtime.lock();
            let rejected = runtime.dispatch(Request::Finance { key: profile().key(), access_id: access.clone(),
                operation: Box::new(F::TypedDecisionFinish { token: preview.token, publish: true, confirmed: true }) }, &mut service).unwrap();
            assert!(rejected.error.is_some() && rejected.finance.is_none());
            runtime.dispatch(Request::Offline { key: profile().key() }, &mut service).unwrap();
            let decisions = active_finance(&mut runtime, F::TypedDecisionView).typed_decision_view.unwrap();
            assert_eq!(decisions.decisions.len(), 1);
            assert_eq!(serde_json::to_value(&decisions.decisions[0]).unwrap(), frozen);
            assert_eq!(active_finance(&mut runtime, F::Read { account: account.id }).snapshot.unwrap().trades.len(), 1);
        }).unwrap().join().unwrap();
}
