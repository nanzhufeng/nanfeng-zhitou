use super::*;
use nanfeng_core::market_insights::{Draft, InsightStatus, OriginalLinkDraft, ReviewDraft};
use nanfeng_core::research::{OriginalReport, ResearchFact, ResearchScope, SourceReference, bytes_hash};
use nanfeng_storage::ledger_workflow::Ledger;

#[test]
fn manual_market_insight_is_identity_bound_idempotent_and_survives_reopen() {
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let alice = profile("11111111111111111111111111111111");
    let bob = profile("22222222222222222222222222222222");
    let grant = cache.save_verified(&alice, "fixture", &session(&alice)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let draft = Draft {
        id: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into(),
        title: "Synthetic earnings signal".into(),
        source_url: "https://example.test/investor-relations".into(),
        published_ms: Some(10),
        observed_ms: 20,
        viewpoint: "Revenue growth may slow".into(),
        confidence_pct: Some(40),
        catalog: None,
        instrument: None,
        theme: Some("synthetic sector".into()),
        supporting: "Synthetic revenue table".into(),
        opposing: "Synthetic backlog remains strong".into(),
        potential_impact: "Review thesis assumptions only after checking the source".into(),
    };
    let saved = ledger.record_market_insight(draft.clone(), 30).unwrap();
    assert_eq!(saved.status, InsightStatus::Observing);
    assert_eq!(ledger.record_market_insight(draft.clone(), 31).unwrap(), saved,
        "retrying the same stable ID must not create a second candidate");
    assert_eq!(ledger.market_insights().unwrap(), vec![saved.clone()]);
    assert!(ledger.record_market_insight(Draft { title: "changed".into(), ..draft.clone() }, 32).is_err(),
        "same ID with different content is a conflict");
    assert!(ledger.record_market_insight(Draft { source_url: "javascript:alert(1)".into(), ..draft }, 33).is_err());
    drop(ledger);

    let grant = cache.save_verified(&alice, "fixture-reopen", &session(&alice)).unwrap();
    let mut reopened = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    assert_eq!(reopened.market_insights().unwrap(), vec![saved]);
    let grant = cache.save_verified(&bob, "fixture-bob", &session(&bob)).unwrap();
    let mut other = Ledger::open_identity(&parent, keys, &grant).unwrap();
    assert!(other.market_insights().unwrap().is_empty());
}

#[test]
fn manual_market_insight_review_is_append_only_and_restart_safe() {
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let alice = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&alice, "fixture", &session(&alice)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let saved = ledger.record_market_insight(Draft {
        id: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into(),
        title: "Synthetic demand change".into(),
        source_url: "https://example.test/filing".into(),
        published_ms: Some(10), observed_ms: 20,
        viewpoint: "Demand may weaken".into(), confidence_pct: Some(40),
        catalog: None, instrument: None, theme: Some("test".into()),
        supporting: "A single unverified table".into(), opposing: "No confirmed order decline".into(),
        potential_impact: "Recheck the old thesis".into(),
    }, 30).unwrap();
    let review = ReviewDraft {
        id: "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb".into(),
        insight_id: saved.draft.id.clone(), expected_status: InsightStatus::Observing,
        status: InsightStatus::Verifying,
        reason: "Need the original filing and a contrary source".into(),
    };
    let first = ledger.review_market_insight(review.clone(), 40).unwrap();
    assert_eq!(first.draft.status, InsightStatus::Verifying);
    assert_eq!(ledger.review_market_insight(review.clone(), 41).unwrap(), first);
    assert_eq!(ledger.market_insights().unwrap()[0].status, InsightStatus::Verifying);
    assert_eq!(ledger.market_insight_reviews().unwrap(), vec![first.clone()]);
    assert!(ledger.review_market_insight(ReviewDraft { id: "cccccccccccccccccccccccccccccccc".into(), ..review.clone() }, 42).is_err(), "stale review must not overwrite current status");
    assert!(ledger.review_market_insight(ReviewDraft { reason: "changed".into(), ..review.clone() }, 43).is_err(), "same revision ID with different content is a conflict");
    assert!(ledger.review_market_insight(ReviewDraft { id: "dddddddddddddddddddddddddddddddd".into(), expected_status: InsightStatus::Verifying, status: InsightStatus::Strengthened, reason: " ".into(), ..review }, 44).is_err(), "a review requires a useful reason");
    drop(ledger);
    let grant = cache.save_verified(&alice, "fixture-reopen", &session(&alice)).unwrap();
    let mut reopened = Ledger::open_identity(&parent, keys, &grant).unwrap();
    assert_eq!(reopened.market_insights().unwrap()[0].status, InsightStatus::Verifying);
    assert_eq!(reopened.market_insight_reviews().unwrap(), vec![first]);
}

#[test]
fn human_market_insight_links_only_to_matching_saved_original_and_survives_reopen() {
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let alice = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&alice, "fixture", &session(&alice)).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let security = ledger.securities().unwrap().remove(0);
    let source = "https://example.test/filing";
    let insight = ledger.record_market_insight(Draft {
        id: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into(), title: "Synthetic filing lead".into(),
        source_url: source.into(), published_ms: Some(10), observed_ms: 20,
        viewpoint: "Check original filing".into(), confidence_pct: None,
        catalog: Some(security.catalog.clone()), instrument: Some(security.instrument.clone()),
        theme: None, supporting: String::new(), opposing: String::new(), potential_impact: String::new(),
    }, 30).unwrap();
    let document = b"human-provided synthetic original".to_vec();
    let mut original = OriginalReport {
        archive_extraction: None,
        id: "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb".into(),
        scope: ResearchScope { owner: alice.user_id.clone(), catalog: security.catalog.clone(), entity: security.instrument.clone() },
        canonical_source: SourceReference::Url(source.into()), published_ms: 10, collected_ms: 40,
        document_sha256: bytes_hash(&document), document,
    };
    ledger.research_save(&ResearchFact::Original(original.clone()), true, 50).unwrap();
    let draft = OriginalLinkDraft { id: "cccccccccccccccccccccccccccccccc".into(), insight_id: insight.draft.id.clone(), original_id: original.id.clone() };
    let linked = ledger.link_market_insight_original(draft.clone(), 55).unwrap();
    assert_eq!(ledger.link_market_insight_original(draft.clone(), 56).unwrap(), linked);
    assert_eq!(ledger.market_insight_original_links().unwrap(), vec![linked.clone()]);
    assert_eq!(ledger.market_insights().unwrap()[0].status, InsightStatus::Observing, "linking an original is not verification");
    assert!(ledger.link_market_insight_original(OriginalLinkDraft { id: "dddddddddddddddddddddddddddddddd".into(), original_id: "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee".into(), ..draft.clone() }, 57).is_err());
    assert!(ledger.link_market_insight_original(OriginalLinkDraft { original_id: "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee".into(), ..draft.clone() }, 58).is_err(), "same link ID cannot be changed");
    original.id = "ffffffffffffffffffffffffffffffff".into();
    original.canonical_source = SourceReference::Url("https://example.test/other".into());
    original.document = b"a different synthetic original".to_vec();
    original.document_sha256 = bytes_hash(&original.document);
    ledger.research_save(&ResearchFact::Original(original.clone()), true, 60).unwrap();
    assert!(ledger.link_market_insight_original(OriginalLinkDraft { id: "11111111111111111111111111111111".into(), original_id: original.id, ..draft }, 61).is_err(), "another URL must not silently become the lead's original");
    drop(ledger);
    let grant = cache.save_verified(&alice, "reopen", &session(&alice)).unwrap();
    let mut reopened = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    assert_eq!(reopened.market_insight_original_links().unwrap(), vec![linked]);
    let bob = profile("22222222222222222222222222222222");
    let grant = cache.save_verified(&bob, "other", &session(&bob)).unwrap();
    let mut other = Ledger::open_identity(&parent, keys, &grant).unwrap();
    assert!(other.market_insight_original_links().unwrap().is_empty());
}
