use super::*;
use nanfeng_core::archive_trade_table as table;

fn send(r: &mut Runtime<Keys>, service: &mut Service, access: &str, operation: F) -> crate::identity_protocol::Response {
    r.dispatch(Request::Finance { key: profile().key(), access_id: access.into(), operation: Box::new(operation) }, service).unwrap()
}
fn accept(response: crate::identity_protocol::Response) -> Box<crate::ledger::Response> {
    assert!(response.error.is_none(), "{:?}", response.error);
    response.finance.unwrap()
}
fn resume(r: &mut Runtime<Keys>, service: &mut Service) -> String {
    let response = r.dispatch(Request::Offline { key: profile().key() }, service).unwrap();
    assert!(response.error.is_none(), "{:?}", response.error); response.access_id
}

#[test]
fn reviewed_archive_table_preview_confirm_duplicate_conflict_and_reopen() {
    std::thread::Builder::new().stack_size(8 * 1024 * 1024).spawn(|| {
        let root = tempfile::tempdir().unwrap(); let base = root.path().join("identity");
        let keys = Arc::new(Keys::default());
        let mut r = Runtime::open(base.clone(), keys.clone()).unwrap();
        let mut service = Service { mismatch: false, offline: false };
        let mut access = r.dispatch(login(), &mut service).unwrap().access_id;
        let security = accept(send(&mut r, &mut service, &access, F::DefineSecurity { symbol: "SYNTABLE".into(), venue: "XNAS".into(), currency: "USD".into(), name: "合成交易表".into(), evidence: "Synthetic mapping".into(), from_ms: 1000, kind: nanfeng_core::securities::InstrumentKind::Stock, timezone: "America/New_York".into() })).securities.remove(0);
        let scope = ResearchScope { owner: profile().user_id, catalog: security.catalog, entity: security.instrument };
        let document = b"R1 SYNTABLE XNAS USD buy 2 12.5 0.1 0 2026-10-01T00:00:00Z 2026-10-02T00:00:00Z synthetic 25".to_vec();
        let original = OriginalReport { id: "7".repeat(32), scope: scope.clone(), canonical_source: SourceReference::Archive("本人合成文字成交表".into()), published_ms: 1, collected_ms: 2, document_sha256: bytes_hash(&document), document, archive_extraction: None };
        accept(send(&mut r, &mut service, &access, F::ResearchSave { fact: Box::new(ResearchFact::Original(original.clone())), authorized: true }));
        let template = table::Template { source_id: "synthetic-reviewed-table".into(), institution: "本人声明；非真实机构".into(), version: "v1".into(), columns: table::FIELDS.map(str::to_owned).to_vec(), lines: vec![1], spans: vec![], row_ranges: vec![], missing_fields: vec![], manual_evidence: vec![], omitted_text: vec![] };
        let preview = accept(send(&mut r, &mut service, &access, F::ArchiveTradeTablePreview { original_id: original.id.clone(), template: template.clone(), corrections: vec![] })).archive_trade_table_preview.unwrap();
        assert_eq!(preview.rows.len(), 1); assert!(preview.rows[0].issues.is_empty());
        assert_eq!(preview.original_sha256, original.document_sha256);
        let confirmation = table::Confirmation { original_id: original.id.clone(), original_sha256: original.document_sha256.clone(), scope: scope.clone(), template: template.clone(), corrections: vec![], expected_preview: preview.fingerprint.clone(), checked: table::FIELDS.map(|field| format!("1:{field}")).to_vec() };
        let absent = accept(send(&mut r, &mut service, &access, F::ArchiveTradeTableReceipt { confirmation: confirmation.clone() }));
        assert_eq!(absent.archive_trade_table_absent, Some(true)); assert!(absent.file.is_none());
        let rule = accept(send(&mut r, &mut service, &access, F::ArchiveMappingTemplateSave { original_id: original.id.clone(), template: template.clone(), corrections: vec![], expected_preview: preview.fingerprint.clone() })).archive_mapping_template.unwrap();
        assert_eq!(accept(send(&mut r, &mut service, &access, F::ArchiveMappingTemplates)).archive_mapping_templates.unwrap().len(), 1);
        let mut incomplete = confirmation.clone(); incomplete.checked.pop();
        assert!(send(&mut r, &mut service, &access, F::ArchiveTradeTableConfirm { confirmation: incomplete }).error.is_some());
        access = resume(&mut r, &mut service);
        assert!(accept(send(&mut r, &mut service, &access, F::ArchiveTradeTableReceipt { confirmation: confirmation.clone() })).file.is_none());
        let file = accept(send(&mut r, &mut service, &access, F::ArchiveTradeTableConfirm { confirmation: confirmation.clone() })).file.unwrap();
        assert_eq!(file.archive_mapping_template, Some(rule));
        let audit = file.archive_table_confirmation.as_ref().unwrap();
        assert_eq!(audit.confirmed_by, profile().user_id); assert_eq!(audit.preview_fingerprint, preview.fingerprint);
        let duplicate = accept(send(&mut r, &mut service, &access, F::ArchiveTradeTableConfirm { confirmation: confirmation.clone() })).file.unwrap();
        assert_eq!(duplicate.id, file.id);
        let mut conflict = confirmation.clone(); conflict.expected_preview = "0".repeat(64);
        assert!(send(&mut r, &mut service, &access, F::ArchiveTradeTableConfirm { confirmation: conflict }).error.is_some());
        access = resume(&mut r, &mut service);
        for field in ["owner", "entity", "original_sha256"] {
            let mut foreign = confirmation.clone();
            match field {
                "owner" => foreign.scope.owner = "f".repeat(32),
                "entity" => foreign.scope.entity = "e".repeat(32),
                _ => foreign.original_sha256 = "0".repeat(64),
            }
            assert!(send(&mut r, &mut service, &access, F::ArchiveTradeTableConfirm { confirmation: foreign }).error.is_some(), "{field}");
            access = resume(&mut r, &mut service);
        }
        let receipt = accept(send(&mut r, &mut service, &access, F::ArchiveTradeTableReceipt { confirmation: confirmation.clone() }));
        assert_eq!(serde_json::to_value(receipt.file.unwrap()).unwrap(), serde_json::to_value(&file).unwrap());
        // Preparing a source is not permission to import transactions or create accounts.
        assert!(accept(send(&mut r, &mut service, &access, F::FileReceipt { file_id: file.id.clone() })).receipt.is_none());
        assert!(accept(send(&mut r, &mut service, &access, F::Accounts)).accounts.is_empty());
        drop(r); service.offline = true;
        let mut reopened = Runtime::open(base, keys).unwrap(); access = resume(&mut reopened, &mut service);
        assert_eq!(serde_json::to_value(accept(send(&mut reopened, &mut service, &access, F::ArchiveTradeTableReceipt { confirmation })).file.unwrap()).unwrap(), serde_json::to_value(&file).unwrap());
        let selection = nanfeng_storage::identity_research::Selection { catalog: scope.catalog, entity: scope.entity, thesis_id: "6".repeat(32), branch: "main".into() };
        let facts = accept(send(&mut reopened, &mut service, &access, F::ResearchView { selection })).research_view.unwrap().facts;
        assert_eq!(facts, vec![ResearchFact::Original(original)]);
    }).unwrap().join().unwrap();
}

// Explicit test-only JSON-line adapter for exercising production UI against the
// source-shared mobile Runtime and real SQLCipher. Identity/keys remain synthetic.
#[test]
#[ignore = "interactive fixture; launched only by archive-table runtime UI acceptance"]
fn archive_table_ui_driver() {
    std::thread::Builder::new().stack_size(8 * 1024 * 1024).spawn(|| {
        use std::io::{BufRead, Write};
        fn emit(value: serde_json::Value) {
            println!("ARCHIVE_UI {}", value);
            std::io::stdout().flush().unwrap();
        }
        let root = tempfile::tempdir().unwrap(); let base = root.path().join("identity");
        let keys = Arc::new(Keys::default());
        let mut r = Runtime::open(base.clone(), keys.clone()).unwrap();
        let mut service = Service { mismatch: false, offline: false };
        let mut access = r.dispatch(login(), &mut service).unwrap().access_id;
        let security = accept(send(&mut r, &mut service, &access, F::DefineSecurity { symbol: "SYNTABLE".into(), venue: "XNAS".into(), currency: "USD".into(), name: "合成交易表".into(), evidence: "Synthetic mapping".into(), from_ms: 1000, kind: nanfeng_core::securities::InstrumentKind::Stock, timezone: "America/New_York".into() })).securities.remove(0);
        let scope = ResearchScope { owner: profile().user_id, catalog: security.catalog.clone(), entity: security.instrument.clone() };
        let document = b"R1 SYNTABLE XNAS USD buy 2 12.5 0.1 0 2026-10-01T00:00:00Z 2026-10-02T00:00:00Z synthetic 25".to_vec();
        let original = OriginalReport { id: "7".repeat(32), scope: scope.clone(), canonical_source: SourceReference::Archive("本人合成文字成交表".into()), published_ms: 1, collected_ms: 2, document_sha256: bytes_hash(&document), document, archive_extraction: None };
        accept(send(&mut r, &mut service, &access, F::ResearchSave { fact: Box::new(ResearchFact::Original(original.clone())), authorized: true }));

        emit(serde_json::json!({"ready": {"scope": scope, "original": original, "security": security}}));
        for line in std::io::stdin().lock().lines() {
            let value: serde_json::Value = serde_json::from_str(&line.unwrap()).unwrap();
            let id = value["id"].clone();
            if value["control"] == "reopen" {
                drop(r); service.offline = true;
                r = Runtime::open(base.clone(), keys.clone()).unwrap();
                access = resume(&mut r, &mut service);
                emit(serde_json::json!({"id":id,"result":{"reopened":true}}));
                continue;
            }
            let operation: F = serde_json::from_value(value["operation"].clone()).unwrap();
            let response = send(&mut r, &mut service, &access, operation);
            if let Some(error) = response.error {
                // The adapter reports the real rejection; an explicit test control
                // must restore the session before another UI request is accepted.
                emit(serde_json::json!({"id":id,"error":error}));
            } else {
                emit(serde_json::json!({"id":id,"result":response.finance.unwrap()}));
            }
        }
    }).unwrap().join().unwrap();
}
