use super::{IdentityCache, TestKeys, profile, session};
use nanfeng_core::research::{ResearchFact, ResearchScope};
use nanfeng_storage::{
    identity_research::Selection, ledger_workflow::Ledger, research::questions::Draft,
};
use std::{fs, sync::Arc};

#[test]
fn identity_research_question_reopens_with_exact_source_and_rejects_ambiguous_writes() {
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let owner = profile("11111111111111111111111111111111");
    let grant = cache
        .save_verified(&owner, "fixture", &session(&owner))
        .unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let security = ledger.securities().unwrap().remove(0);
    let scope = ResearchScope {
        owner: owner.user_id.clone(),
        catalog: security.catalog,
        entity: security.instrument,
    };
    let mut original = super::identity_research_fixture::original();
    original.scope = scope.clone();
    ledger
        .research_save(&ResearchFact::Original(original.clone()), true, 40)
        .unwrap();
    let draft = Draft {
        id: "abababababababababababababababab".into(),
        scope: scope.clone(),
        body: "成本上升是否侵蚀收入增长？".into(),
        source_fact_id: Some(original.id.clone()),
        created_ms: 41,
    };
    assert!(ledger.research_question_save(&draft, false, 41).is_err());
    let mut wrong = draft.clone();
    wrong.source_fact_id = Some("cccccccccccccccccccccccccccccccc".into());
    assert!(ledger.research_question_save(&wrong, true, 41).is_err());
    let saved = ledger.research_question_save(&draft, true, 41).unwrap();
    assert_eq!(
        ledger.research_question_save(&draft, true, 41).unwrap(),
        saved
    );
    let mut changed = draft.clone();
    changed.body = "另一个问题".into();
    assert!(ledger.research_question_save(&changed, true, 42).is_err());
    let selection = Selection {
        catalog: scope.catalog.clone(),
        entity: scope.entity.clone(),
        thesis_id: "00000000000000000000000000000000".into(),
        branch: "main".into(),
    };
    assert_eq!(
        ledger.research_view(&selection, 42).unwrap().questions,
        vec![saved.clone()]
    );
    let revision = nanfeng_storage::research::questions::Revision {
        id: "dddddddddddddddddddddddddddddddd".into(), scope: scope.clone(), question_id: saved.id.clone(), previous_id: saved.id.clone(),
        body: "修订后的现金回收问题".into(), answer: "本期证据仍不足".into(), action: "下一季核对".into(),
        action_status: nanfeng_storage::research::questions::ActionStatus::Planned, reason: "澄清研究范围".into(), created_ms: 42,
    };
    assert!(ledger.research_question_revision_save(&revision, false, 42).is_err());
    assert_eq!(ledger.research_question_revision_save(&revision, true, 42).unwrap(), revision);
    assert_eq!(ledger.research_question_revision_save(&revision, true, 42).unwrap(), revision);
    let mut saved = saved; saved.revisions.push(revision);
    drop(ledger);
    let grant = cache
        .save_verified(&owner, "reopen", &session(&owner))
        .unwrap();
    let mut reopened = Ledger::open_identity(&parent, keys, &grant).unwrap();
    let view = reopened.research_view(&selection, 43).unwrap();
    assert_eq!(view.questions, vec![saved]);
    assert_eq!(view.facts.len(), 1);
    assert!(view.report.publications.is_empty());
}
