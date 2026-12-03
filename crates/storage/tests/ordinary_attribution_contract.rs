use nanfeng_core::{research::*, valuation_attribution::*};
use nanfeng_storage::ordinary_research::{Security, Store};
#[test]
fn immutable_original_bound_snapshots_reopen_without_backfilling_knowledge() {
    let root = tempfile::tempdir().unwrap();
    let security = Security {
        id: "US:TEST:USD:stock".into(),
        symbol: "TEST".into(),
        name: "Fixture".into(),
        venue: "US".into(),
        currency: "USD".into(),
        kind: "stock".into(),
    };
    let mut store = Store::open(root.path(), "guest", &security).unwrap();
    assert!(store.attribution_snapshots().unwrap().is_empty());
    let document = b"SYNTHETIC price=100 EPS=5".to_vec();
    let hash = bytes_hash(&document);
    let original = OriginalReport {
        id: "3".repeat(32),
        scope: store.scope.clone(),
        canonical_source: SourceReference::Archive("fixture.txt".into()),
        published_ms: 100,
        collected_ms: 101,
        document,
        document_sha256: hash.clone(),
        archive_extraction: None,
    };
    store
        .save(&ResearchFact::Original(original), true, 101)
        .unwrap();
    let mut point = Snapshot {
        id: "1".repeat(32),
        observed_ms: 100,
        published_ms: 100,
        recorded_ms: 200,
        price: "100".parse().unwrap(),
        eps: "5".parse().unwrap(),
        currency: "USD".into(),
        basis: "fixed_fy".into(),
        fiscal_target: "FY2027".into(),
        adjustment: "split-v1".into(),
        provider: "fixture".into(),
        methodology: "GAAP diluted".into(),
        source: "3".repeat(32),
        source_hash: hash,
        correction_of: None,
    };
    assert!(store.attribution_save(&point, false, 200).is_err());
    let mut bad = point.clone();
    bad.source_hash = "b".repeat(64);
    assert!(store.attribution_save(&bad, true, 200).is_err());
    store.attribution_save(&point, true, 200).unwrap();
    point.recorded_ms = 201;
    store.attribution_save(&point, true, 201).unwrap();
    point.price = "99".parse().unwrap();
    assert!(store.attribution_save(&point, true, 201).is_err());
    drop(store);
    let store = Store::open_readonly(root.path(), "guest", &security).unwrap();
    let points = store.attribution_snapshots().unwrap();
    assert_eq!(points.len(), 1);
    assert_eq!(points[0].recorded_ms, 200);
    let q = Query {
        baseline: "1".repeat(32),
        current: "2".repeat(32),
        known_ms: 199,
        near_zero: "0.001".parse().unwrap(),
    };
    assert!(calculate(&points, &q).unwrap().baseline.is_none());
}
#[test]
fn ordinary_backup_includes_attribution_table_and_restores_readonly() {
    use nanfeng_storage::ordinary_backup;
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("source");
    let security = Security {
        id: "US:TEST:USD:stock".into(),
        symbol: "TEST".into(),
        name: "Fixture".into(),
        venue: "US".into(),
        currency: "USD".into(),
        kind: "stock".into(),
    };
    let mut store = Store::open(&source, "guest", &security).unwrap();
    let document = b"SYNTHETIC snapshot".to_vec();
    let hash = bytes_hash(&document);
    store
        .save(
            &ResearchFact::Original(OriginalReport {
                id: "3".repeat(32),
                scope: store.scope.clone(),
                canonical_source: SourceReference::Archive("fixture.txt".into()),
                published_ms: 100,
                collected_ms: 101,
                document,
                document_sha256: hash.clone(),
                archive_extraction: None,
            }),
            true,
            101,
        )
        .unwrap();
    let point = Snapshot {
        id: "1".repeat(32),
        observed_ms: 100,
        published_ms: 100,
        recorded_ms: 200,
        price: "100".parse().unwrap(),
        eps: "5".parse().unwrap(),
        currency: "USD".into(),
        basis: "ttm".into(),
        fiscal_target: "TTM 2026-09".into(),
        adjustment: "split-v1".into(),
        provider: "fixture".into(),
        methodology: "GAAP diluted".into(),
        source: "3".repeat(32),
        source_hash: hash,
        correction_of: None,
    };
    store.attribution_save(&point, true, 200).unwrap();
    drop(store);
    let watch = ordinary_backup::Watchlist {
        version: 1,
        revision: 0,
        entries: vec![],
    };
    let export = ordinary_backup::export(
        &source,
        "guest",
        &watch,
        &root.path().join("packages"),
        &"4".repeat(32),
        300,
    )
    .unwrap();
    assert_eq!(
        export.summary.table_rows["ordinary_attribution_snapshots"],
        1
    );
    let bytes = std::fs::read(export.package_path).unwrap();
    let parent = root.path().join("restored");
    let (pending, preview) = ordinary_backup::prepare(&parent, "guest", &bytes, 301).unwrap();
    let restored = pending.confirm(&preview.token, "guest").unwrap();
    let mut store = Store::open_readonly(
        &std::fs::read_dir(&parent)
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path()
            .join(&restored.id),
        "guest",
        &security,
    )
    .unwrap();
    assert_eq!(store.attribution_snapshots().unwrap(), vec![point.clone()]);
    assert!(store.attribution_save(&point, true, 302).is_err());
}
