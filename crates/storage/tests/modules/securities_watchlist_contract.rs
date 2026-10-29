use super::{profile, session, Arc, IdentityCache, TestKeys};
use nanfeng_storage::ledger_workflow::Ledger;

#[test]
fn securities_watchlist_identity_reopen_conflict_and_idempotence() {
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let owner = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&owner, "synthetic", &session(&owner)).unwrap();
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let securities = ledger.securities().unwrap();
    let s = &securities[0];
    assert!(ledger.watchlist_view().unwrap().entries.is_empty());
    assert!(ledger.watchlist_set(0, &s.catalog, "foreign-listing", true, 1).is_err());
    let first = ledger.watchlist_set(0, &s.catalog, &s.listing, true, 2).unwrap();
    assert_eq!(first.entries.len(), 1);
    assert_eq!(first.entries[0].security.as_ref().unwrap().listing, s.listing);
    assert_eq!(ledger.watchlist_set(first.revision, &s.catalog, &s.listing, true, 3).unwrap().revision, first.revision);
    assert!(ledger.watchlist_set(0, &s.catalog, &s.listing, false, 4).is_err());
    let packages = root.path().join("backups");
    let backup = ledger.backup_finance(&packages).unwrap();
    let code = ledger.reveal_recovery(&backup.id).unwrap();
    let raw = std::fs::read(&backup.package_path).unwrap();
    let (pending, preview) = nanfeng_storage::financial_recovery::prepare(&root.path().join("recovered"), &grant, &raw, &code, 4).unwrap();
    let (mut restored_ledger, _) = pending.confirm(&preview.token, &grant, keys.clone(), 4).unwrap();
    assert_eq!(restored_ledger.watchlist_view().unwrap().entries.len(), 1);
    assert!(restored_ledger.watchlist_set(first.revision, &s.catalog, &s.listing, false, 4).is_err());
    drop(ledger);
    let mut ledger = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    assert_eq!(ledger.watchlist_view().unwrap().entries.len(), 1);
    let other = profile("22222222222222222222222222222222");
    let other_grant = cache.save_verified(&other, "synthetic-other", &session(&other)).unwrap();
    let mut other_ledger = Ledger::open_identity(&parent, keys.clone(), &other_grant).unwrap();
    assert!(other_ledger.watchlist_view().unwrap().entries.is_empty());
    let removed = ledger.watchlist_set(first.revision, &s.catalog, &s.listing, false, 5).unwrap();
    assert!(removed.entries.is_empty());
    assert!(removed.revision > first.revision);
    drop(ledger);
    let mut ledger = Ledger::open_identity(&parent, keys, &grant).unwrap();
    assert!(ledger.watchlist_view().unwrap().entries.is_empty());
    assert_eq!(ledger.watchlist_view().unwrap().revision, removed.revision);
}
