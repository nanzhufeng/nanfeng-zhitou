#[test]
fn securities_watchlist_native_access_privacy_and_readonly_contract() {
    std::thread::Builder::new().name("securities-watchlist-contract".into()).stack_size(32 * 1024 * 1024)
        .spawn(securities_watchlist_native_contract).unwrap().join().unwrap();
}
fn securities_watchlist_native_contract() {
    let (_temp, mut r, p) = runtime();
    r.mode = "offline".into();
    let send = |r: &mut Runtime<Keys>, operation| r.act(Request::Finance {
        key: p.key(), access_id: r.access_id.clone(), operation: Box::new(operation),
    });
    let s = r.finance.as_mut().unwrap().securities().unwrap().remove(0);
    assert!(r.act(Request::Finance { key: p.key(), access_id: "stale-access".into(), operation: Box::new(crate::ledger::Request::WatchlistView) }).is_err());
    send(&mut r, crate::ledger::Request::WatchlistView).unwrap();
    assert!(r.finance_result.as_ref().unwrap().watchlist_view.as_ref().unwrap().entries.is_empty());
    send(&mut r, crate::ledger::Request::WatchlistSet { expected_revision: 0, catalog: s.catalog.clone(), listing: s.listing.clone(), followed: true }).unwrap();
    let revision = r.finance_result.as_ref().unwrap().watchlist_view.as_ref().unwrap().revision;
    assert_eq!(r.finance_result.as_ref().unwrap().watchlist_view.as_ref().unwrap().entries.len(), 1);
    r.finance_workspace = Some("isolated-readonly-marker".into());
    send(&mut r, crate::ledger::Request::WatchlistView).unwrap();
    assert!(send(&mut r, crate::ledger::Request::WatchlistSet { expected_revision: revision, catalog: s.catalog.clone(), listing: s.listing.clone(), followed: false }).is_err());
    r.finance_workspace = None;
    let preferences = r.workspace.as_mut().unwrap().read_preferences().unwrap();
    r.workspace.as_mut().unwrap().save_preferences(preferences.revision, &preferences.feature_review, true, preferences.report_currency.as_deref(), preferences.ai_execution_enabled).unwrap();
    assert!(send(&mut r, crate::ledger::Request::WatchlistView).is_err());
    assert!(send(&mut r, crate::ledger::Request::WatchlistSet { expected_revision: revision, catalog: s.catalog, listing: s.listing, followed: false }).is_err());
    assert_eq!(r.finance.as_mut().unwrap().watchlist_view().unwrap().entries.len(), 1);
}
