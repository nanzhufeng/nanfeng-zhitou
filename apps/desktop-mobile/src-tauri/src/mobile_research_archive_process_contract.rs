//! Real shared Runtime + SQLCipher, synthetic identity/key service only.
use super::*;
use std::{path::Path, process::Command};

const CHILD: &str = "mobile_identity::contract::research_contract::archive_process::archive_process_child";
const RAW: &[u8] = include_bytes!("../../../../tests/fixtures/research-archive/reviewed-document.docx");
const EXTRACTED: &str = include_str!("../../../../tests/fixtures/research-archive/reviewed-document-extraction.json");

fn send(runtime: &mut Runtime<Keys>, service: &mut Service, access: &str, operation: F) -> crate::identity_protocol::Response {
    runtime.dispatch(Request::Finance { key: profile().key(), access_id: access.into(), operation: Box::new(operation) }, service).unwrap()
}
fn save(runtime: &mut Runtime<Keys>, service: &mut Service, access: &str, fact: ResearchFact, authorized: bool) -> crate::identity_protocol::Response {
    send(runtime, service, access, F::ResearchSave { fact: Box::new(fact), authorized })
}
fn offline(runtime: &mut Runtime<Keys>, service: &mut Service) -> String {
    let response = runtime.dispatch(Request::Offline { key: profile().key() }, service).unwrap();
    assert!(response.error.is_none(), "{:?}", response.error);
    response.access_id
}
fn view(runtime: &mut Runtime<Keys>, service: &mut Service, access: &str, selection: &nanfeng_storage::identity_research::Selection) -> Value {
    let response = send(runtime, service, access, F::ResearchView { selection: selection.clone() });
    assert!(response.error.is_none(), "{:?}", response.error);
    serde_json::to_value(response.finance.unwrap().research_view.unwrap()).unwrap()
}
fn originals(scope: &ResearchScope) -> Vec<ResearchFact> {
    let extraction: ArchiveExtraction = serde_json::from_str(EXTRACTED).unwrap();
    let original = OriginalReport { id: "7".repeat(32), scope: scope.clone(), canonical_source: SourceReference::Archive("合成DOCX原件；非真实财务资料".into()), published_ms: 1, collected_ms: 2, document: RAW.into(), document_sha256: bytes_hash(RAW), archive_extraction: Some(extraction.clone()) };
    let position = extraction.paragraphs[1].clone();
    let evidence = ResearchEvidence { id: "8".repeat(32), scope: scope.clone(), original_report_id: original.id.clone(), source: original.canonical_source.clone(), title: "合成成本反证".into(), author: "测试作者".into(), published_ms: 1, collected_ms: 3, applicable_from_ms: 1, applicable_to_ms: None, locator: EvidenceLocator { label: "第二段".into(), byte_start: position.byte_start, byte_end: position.byte_end }, archive_text_reference: Some(ArchiveTextReference { original_sha256: original.document_sha256.clone(), parser_version: extraction.parser_version.clone(), format: extraction.format.clone(), positions: vec![position] }), document: extraction.text.as_bytes().into(), document_sha256: extraction.text_sha256.clone(), kind: EvidenceKind::PublicFact, extraction: ExtractionMethod::Manual, model: None, supersedes: None };
    let text = OriginalReport { id: "9".repeat(32), scope: scope.clone(), canonical_source: SourceReference::Archive("合成文本原件".into()), published_ms: 1, collected_ms: 4, document: "逐字保留：中文与 USD 120。".as_bytes().into(), document_sha256: bytes_hash("逐字保留：中文与 USD 120。".as_bytes()), archive_extraction: None };
    vec![ResearchFact::Original(original), ResearchFact::Evidence(evidence), ResearchFact::Original(text)]
}

fn child(root: &Path, phase: &str) {
    assert_eq!(std::fs::read_to_string(root.join("synthetic-only")).unwrap(), "research-archive-contract");
    let keys = Arc::new(Keys::default());
    if phase != "write" { *keys.0.lock().unwrap() = serde_json::from_slice(&std::fs::read(root.join("fixture-keys.json")).unwrap()).unwrap(); }
    let mut runtime = Runtime::open(root.join("identity"), keys.clone()).unwrap();
    let mut service = Service { mismatch: false, offline: phase != "write" };
    let signed = runtime.dispatch(if phase == "write" { login() } else { Request::Offline { key: profile().key() } }, &mut service).unwrap();
    assert!(signed.error.is_none(), "{:?}", signed.error);
    let mut access = signed.access_id;
    let selection = if phase == "write" {
        let response = send(&mut runtime, &mut service, &access, F::DefineSecurity { symbol: "SYNARCHIVE".into(), venue: "XNAS".into(), currency: "USD".into(), name: "合成原件持久化".into(), evidence: "Synthetic mapping".into(), from_ms: 1000, kind: nanfeng_core::securities::InstrumentKind::Stock, timezone: "America/New_York".into() });
        assert!(response.error.is_none(), "{:?}", response.error);
        let security = response.finance.unwrap().securities.remove(0);
        let selection = nanfeng_storage::identity_research::Selection { catalog: security.catalog, entity: security.instrument, thesis_id: "6".repeat(32), branch: "main".into() };
        std::fs::write(root.join("selection.json"), serde_json::to_vec(&json!({"catalog":selection.catalog,"entity":selection.entity,"thesis_id":selection.thesis_id,"branch":selection.branch})).unwrap()).unwrap();
        std::fs::write(root.join("old-access.txt"), &access).unwrap();
        selection
    } else { serde_json::from_slice(&std::fs::read(root.join("selection.json")).unwrap()).unwrap() };
    let scope = ResearchScope { owner: profile().user_id, catalog: selection.catalog.clone(), entity: selection.entity.clone() };
    let facts = originals(&scope);
    if phase == "write" {
        let empty = view(&mut runtime, &mut service, &access, &selection);
        assert!(empty["facts"].as_array().unwrap().is_empty());
        assert!(save(&mut runtime, &mut service, &access, facts[0].clone(), false).error.is_some());
        access = offline(&mut runtime, &mut service);
        assert_eq!(view(&mut runtime, &mut service, &access, &selection)["facts"], empty["facts"]);
        for fact in &facts {
            let response = save(&mut runtime, &mut service, &access, fact.clone(), true);
            assert!(response.error.is_none(), "{:?}", response.error);
        }
        let before = view(&mut runtime, &mut service, &access, &selection);
        for fact in &facts { assert!(save(&mut runtime, &mut service, &access, fact.clone(), true).error.is_none()); }
        let mut changed = match &facts[0] { ResearchFact::Original(v) => v.clone(), _ => unreachable!() };
        changed.document[0] ^= 1;
        assert!(save(&mut runtime, &mut service, &access, ResearchFact::Original(changed), true).error.is_some());
        access = offline(&mut runtime, &mut service);
        let mut evidence = match &facts[1] { ResearchFact::Evidence(v) => v.clone(), _ => unreachable!() };
        evidence.id = "a".repeat(32);
        evidence.archive_text_reference.as_mut().unwrap().original_sha256 = "0".repeat(64);
        assert!(save(&mut runtime, &mut service, &access, ResearchFact::Evidence(evidence), true).error.is_some());
        access = offline(&mut runtime, &mut service);
        assert_eq!(view(&mut runtime, &mut service, &access, &selection)["facts"], before["facts"]);
        std::fs::write(root.join("expected.json"), serde_json::to_vec(&before).unwrap()).unwrap();
        std::fs::write(root.join("fixture-keys.json"), serde_json::to_vec(&*keys.0.lock().unwrap()).unwrap()).unwrap();
    } else {
        let old = std::fs::read_to_string(root.join("old-access.txt")).unwrap();
        assert_ne!(access, old);
        let denied = send(&mut runtime, &mut service, &old, F::ResearchView { selection: selection.clone() });
        assert!(denied.error.is_some()); assert!(denied.finance.is_none());
        access = offline(&mut runtime, &mut service);
        let restored = view(&mut runtime, &mut service, &access, &selection);
        let before: Value = serde_json::from_slice(&std::fs::read(root.join("expected.json")).unwrap()).unwrap();
        assert_eq!(restored["facts"], before["facts"]);
        assert_eq!(restored["evidence_fingerprints"], before["evidence_fingerprints"]);
        let loaded: Vec<ResearchFact> = serde_json::from_value(restored["facts"].clone()).unwrap();
        assert_eq!(loaded.len(), facts.len());
        for fact in facts { assert!(loaded.contains(&fact)); }
        let response = send(&mut runtime, &mut service, &access, F::Accounts);
        assert!(response.finance.unwrap().accounts.is_empty());
        std::fs::write(root.join("read-complete"), "offline process restored original bytes, SHA, paragraphs and evidence").unwrap();
    }
}

#[test]
fn archive_process_child() {
    let Ok(root) = std::env::var("NANFENG_SYNTHETIC_ARCHIVE_ROOT") else { return; };
    let phase = std::env::var("NANFENG_SYNTHETIC_ARCHIVE_PHASE").unwrap();
    std::thread::Builder::new().stack_size(8 * 1024 * 1024).spawn(move || child(Path::new(&root), &phase)).unwrap().join().unwrap();
}

#[test]
fn reviewed_docx_originals_and_evidence_survive_separate_offline_process() {
    let root = tempfile::tempdir().unwrap();
    std::fs::write(root.path().join("synthetic-only"), "research-archive-contract").unwrap();
    for phase in ["write", "read"] {
        let output = Command::new(std::env::current_exe().unwrap()).args(["--exact", CHILD, "--nocapture"])
            .env("NANFENG_SYNTHETIC_ARCHIVE_ROOT", root.path()).env("NANFENG_SYNTHETIC_ARCHIVE_PHASE", phase).output().unwrap();
        assert!(output.status.success(), "{phase}: {}\n{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
    }
    assert!(root.path().join("read-complete").exists());
    fn encrypted(path: &Path, count: &mut usize) {
        for entry in std::fs::read_dir(path).unwrap() {
            let p = entry.unwrap().path();
            if p.is_dir() { encrypted(&p, count); }
            else if p.extension().is_some_and(|ext| ext == "db") {
                let raw = std::fs::read(&p).unwrap();
                assert!(raw.len() >= 16); assert_ne!(&raw[..16], b"SQLite format 3\0");
                assert!(!raw.windows(RAW.len()).any(|bytes| bytes == RAW));
                *count += 1;
            }
        }
    }
    let mut count = 0; encrypted(&root.path().join("identity"), &mut count); assert!(count >= 2);
}
