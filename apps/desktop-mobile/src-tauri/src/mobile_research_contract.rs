use super::*;
use nanfeng_core::research::*;
use crate::ledger::Request as F;
#[path = "mobile_research_archive_process_contract.rs"]
mod archive_process;
#[path = "mobile_research_table_contract.rs"]
mod archive_table;

#[test]
fn research_original_candidate_cancel_publish_and_reopen_use_existing_owner() {
    std::thread::Builder::new().stack_size(8 * 1024 * 1024).spawn(|| {
        let root = tempfile::tempdir().unwrap();
        let keys = Arc::new(Keys::default());
        let base = root.path().join("identity");
        let mut runtime = Runtime::open(base.clone(), keys.clone()).unwrap();
        let mut service = Service { mismatch: false, offline: false };
        let access = runtime.dispatch(login(), &mut service).unwrap().access_id;
        let send = |r: &mut Runtime<Keys>, s: &mut Service, operation| {
            let response = r.dispatch(Request::Finance { key: profile().key(), access_id: access.clone(), operation: Box::new(operation) }, s).unwrap();
            assert!(response.error.is_none(), "{:?}", response.error);
            response.finance.unwrap()
        };
        let security = send(&mut runtime, &mut service, F::DefineSecurity { symbol: "SYNRESEARCH".into(), venue: "XNAS".into(), currency: "USD".into(), name: "Isolated synthetic research".into(), evidence: "Synthetic reviewed mapping".into(), from_ms: 1000, kind: nanfeng_core::securities::InstrumentKind::Stock, timezone: "America/New_York".into() }).securities.remove(0);
        let selection = nanfeng_storage::identity_research::Selection { catalog: security.catalog.clone(), entity: security.instrument.clone(), thesis_id: "6".repeat(32), branch: "main".into() };
        let empty = send(&mut runtime, &mut service, F::ResearchView { selection: selection.clone() });
        assert!(empty.research_view.unwrap().facts.is_empty());
        let scope = ResearchScope { owner: profile().user_id, catalog: security.catalog, entity: security.instrument };
        let original = OriginalReport { id: "7".repeat(32), scope: scope.clone(), canonical_source: SourceReference::Archive("isolated synthetic source".into()), published_ms: 1, collected_ms: 2, document: b"synthetic".to_vec(), document_sha256: bytes_hash(b"synthetic"), archive_extraction: None };
        let evidence = ResearchEvidence { id: "8".repeat(32), scope: scope.clone(), original_report_id: original.id.clone(), source: original.canonical_source.clone(), title: "Synthetic revenue statement".into(), author: "Isolated contract".into(), published_ms: 1, collected_ms: 3, applicable_from_ms: 1, applicable_to_ms: None, locator: EvidenceLocator { label: "whole source".into(), byte_start: 0, byte_end: 9 }, archive_text_reference: None, document: original.document.clone(), document_sha256: original.document_sha256.clone(), kind: EvidenceKind::PublicFact, extraction: ExtractionMethod::Manual, model: None, supersedes: None };
        let candidate: ThesisCandidate = serde_json::from_value(json!({"id":"9".repeat(32),"scope":scope,"thesis_id":selection.thesis_id,"branch":"main","base_publication":null,"title":"Human synthetic research","body":"Evidence remains a synthetic contract source.","time_horizon":"year","value_drivers":["growth"],"assumptions":["same scope"],"risks":["cost"],"invalidation_conditions":["loss"],"catalysts":["report"],"monitoring_metrics":["income"],"evidence":[{"anchor":{"evidence_id":evidence.id,"fingerprint":fingerprint(&evidence)},"stance":"support"}],"author":{"kind":"human","user_id":profile().user_id},"created_ms":4})).unwrap();
        for fact in [ResearchFact::Original(original), ResearchFact::Evidence(evidence), ResearchFact::Candidate(candidate.clone())] {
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
        let view = send(&mut runtime, &mut service, F::ResearchView { selection: selection.clone() }).research_view.unwrap();
        assert_eq!(view.report.publications, vec![(*publication).clone()]);
        assert!(send(&mut runtime, &mut service, F::Accounts).accounts.is_empty());
        runtime.lock();
        let denied = runtime.dispatch(Request::Finance { key: profile().key(), access_id: access.clone(), operation: Box::new(F::ResearchView { selection: selection.clone() }) }, &mut service).unwrap();
        assert!(denied.error.is_some()); assert!(denied.finance.is_none());
        drop(runtime);
        let mut reopened = Runtime::open(base, keys).unwrap();
        let signed = reopened.dispatch(Request::Offline { key: profile().key() }, &mut service).unwrap();
        let restored = reopened.dispatch(Request::Finance { key: profile().key(), access_id: signed.access_id, operation: Box::new(F::ResearchView { selection }) }, &mut service).unwrap();
        assert!(restored.error.is_none(), "{:?}", restored.error);
        let restored = restored.finance.unwrap().research_view.unwrap();
        assert_eq!(restored.facts, view.facts);
        assert_eq!(restored.report.publications, view.report.publications);
        let replay = reopened.dispatch(Request::Finance { key: profile().key(), access_id: reopened.access_id.clone(), operation: Box::new(F::ResearchFinish { token: preview.token.clone(), publish: true, confirmed: true }) }, &mut service).unwrap();
        assert!(replay.error.as_ref().is_some_and(|error|error.contains("重新预览")));
        assert!(replay.finance.is_none());
    }).unwrap().join().unwrap();
}

#[test]
fn research_does_not_accept_foreign_original() {
    std::thread::Builder::new().stack_size(8 * 1024 * 1024).spawn(|| {
        let root=tempfile::tempdir().unwrap();
        let mut runtime=Runtime::open(root.path().join("identity"),Arc::new(Keys::default())).unwrap();
        let mut service=Service{mismatch:false,offline:false};
        let signed=runtime.dispatch(login(),&mut service).unwrap();
        let fact=ResearchFact::Original(OriginalReport { id:"7".repeat(32),scope:ResearchScope {owner:"4".repeat(32),catalog:"5".repeat(32),entity:"6".repeat(32)},canonical_source:SourceReference::Archive("synthetic".into()),published_ms:1,collected_ms:2,document:b"synthetic".to_vec(),document_sha256:bytes_hash(b"synthetic"),archive_extraction:None });
        let rejected=runtime.dispatch(Request::Finance{key:profile().key(),access_id:signed.access_id,operation:Box::new(F::ResearchSave{fact:Box::new(fact),authorized:true})},&mut service).unwrap();
        assert!(rejected.error.as_ref().is_some_and(|error|error.contains("当前身份明确授权")));
        assert!(rejected.finance.is_none());
        assert!(runtime.finance.is_none());
        assert!(runtime.research_pending.is_none());
    }).unwrap().join().unwrap();
}
