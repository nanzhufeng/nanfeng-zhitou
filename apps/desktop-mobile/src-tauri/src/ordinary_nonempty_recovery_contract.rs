//! Isolated, explicitly synthetic source corpus. Never writes to a running App owner.
use super::{Runtime, Request};
use crate::ledger::Request as Operation;
use nanfeng_storage::{ordinary_research::{Store, Security}, identity_research::Selection,
    ordinary_backup as backup, research::questions::Draft};
use serde_json::{Value, json};
use std::{path::Path, io::Write};

fn views(runtime: &mut Runtime, root: &Path, security: &Security, selection: &Selection) -> Value {
    let read = |runtime: &mut Runtime, security: Option<Security>, operation| {
        runtime.dispatch(root, Request { namespace: "guest".into(), security, operation }, 700000).unwrap()
    };
    json!({
        "research": read(runtime, Some(security.clone()), Operation::ResearchView { selection: selection.clone() }),
        "valuation": read(runtime, Some(security.clone()), Operation::ValuationView {
            selection: nanfeng_storage::identity_valuation::Selection { catalog: selection.catalog.clone(), entity: selection.entity.clone() }
        }),
        "decisions": read(runtime, None, Operation::TypedDecisionView),
        "watch": read(runtime, None, Operation::WatchView),
    })
}

pub(super) fn verify_complete_source(source: &Path, security: &Security, selection: &Selection) {
    let mut source_store = Store::open(source, "guest", security).unwrap();
    let question = Draft {
        id: "bc".repeat(16), scope: source_store.scope.clone(),
        body: "ISOLATED SYNTHETIC RECOVERY: does cost growth exceed revenue growth?".into(),
        source_fact_id: Some("7".repeat(32)), created_ms: 690000,
    };
    source_store.research_question_save(&question, true, 690000).unwrap();
    drop(source_store);
    let before = views(&mut Runtime::default(), source, security, selection);
    assert_eq!(before["research"]["research_view"]["questions"], json!([question.clone()]));
    assert_eq!(before["watch"]["watch_view"]["handling"].as_array().unwrap().len(), 1);
    assert_eq!(before["watch"]["watch_view"]["reports"].as_array().unwrap().len(), 1);
    assert_eq!(before["decisions"]["typed_decision_view"]["decisions"].as_array().unwrap().len(), 1);
    let watchlist = backup::Watchlist { version: 1, revision: 1, entries: vec![backup::WatchEntry {
        id: security.id.clone(), symbol: security.symbol.clone(), name: security.name.clone(),
        venue: security.venue.clone(), currency: security.currency.clone(), kind: security.kind.clone(), changed_ms: 690000,
    }] };
    let isolated = tempfile::tempdir().unwrap();
    let parent = isolated.path();
    let artifact = backup::export(source, "guest", &watchlist, &parent.join("packages"), &"ce".repeat(16), 700000).unwrap();
    assert_eq!(artifact.summary.questions, 1);
    assert_eq!(artifact.summary.handling, 1);
    assert_eq!(artifact.summary.decisions, 1);
    assert!(artifact.summary.research_facts >= 7 && artifact.summary.valuation_facts >= 4 && artifact.summary.watch_facts >= 6);
    let raw = std::fs::read(&artifact.package_path).unwrap();
    let mut runtime = Runtime::default();
    let call = |runtime: &mut Runtime, request, now| runtime.backup(parent, request, now).unwrap();
    let preview = call(&mut runtime, crate::ordinary_backup::Request::Prepare { namespace: "guest".into(), raw: raw.clone() }, 700001);
    assert_eq!(preview["preview"]["summary"], serde_json::to_value(&artifact.summary).unwrap());
    call(&mut runtime, crate::ordinary_backup::Request::Cancel { namespace: "guest".into() }, 700002);
    assert_eq!(call(&mut runtime, crate::ordinary_backup::Request::List { namespace: "guest".into() }, 700002)["workspaces"], json!([]));
    let preview = call(&mut runtime, crate::ordinary_backup::Request::Prepare { namespace: "guest".into(), raw: raw.clone() }, 700003);
    let token = preview["preview"]["token"].as_str().unwrap().to_owned();
    let opened = call(&mut runtime, crate::ordinary_backup::Request::Confirm { namespace: "guest".into(), token: token.clone(), confirmed: true }, 700004);
    assert_eq!(opened["readonly"], true);
    let after = views(&mut runtime, &parent.join("ordinary-research"), security, selection);
    assert_eq!(after, before, "Every public read model must preserve nonempty questions, handling, frozen decisions and exact original evidence");
    let denied = runtime.dispatch(&parent.join("ordinary-research"), Request { namespace: "guest".into(), security: Some(security.clone()), operation: Operation::ResearchQuestionSave { draft: question.clone(), authorized: true } }, 700005).unwrap_err();
    assert!(denied.contains("只读"));
    assert_eq!(views(&mut runtime, &parent.join("ordinary-research"), security, selection), before);
    drop(runtime);
    let mut cold = Runtime::default();
    call(&mut cold, crate::ordinary_backup::Request::Open { namespace: "guest".into(), workspace: Some(token) }, 700006);
    assert_eq!(views(&mut cold, &parent.join("ordinary-research"), security, selection), before);
    call(&mut cold, crate::ordinary_backup::Request::Open { namespace: "guest".into(), workspace: None }, 700007);
    assert_eq!(views(&mut Runtime::default(), source, security, selection), before);
    assert_eq!(std::fs::read(&artifact.package_path).unwrap(), raw);
    // Explicit output opt-in for the same public fixture's normal phone OPEN/review.
    // A new artifact is created; no current phone database or old incident package is used.
    if let Some(destination) = std::env::var_os("NANFENG_NONEMPTY_ORDINARY_RECOVERY_OUTPUT") {
        let destination = std::path::PathBuf::from(destination);
        let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(&destination).unwrap();
        file.write_all(&raw).unwrap(); file.sync_all().unwrap();
        let receipt = json!({"syntheticOnly": true, "namespace": "guest", "security": security,
            "selection": selection, "packageBytes": raw.len(), "packageSha256": artifact.sha256,
            "summary": artifact.summary, "exactBefore": before, "exactRestored": after,
            "cancelPublishedZero": true, "readonlyWriterRejected": true, "coldReopenExact": true,
            "currentAppDataModified": false, "phoneValidated": false});
        let mut metadata = std::fs::OpenOptions::new().write(true).create_new(true).open(destination.with_extension("receipt.json")).unwrap();
        metadata.write_all(&serde_json::to_vec_pretty(&receipt).unwrap()).unwrap(); metadata.sync_all().unwrap();
    }
}
