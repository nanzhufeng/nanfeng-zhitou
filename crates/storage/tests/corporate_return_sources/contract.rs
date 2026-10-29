use super::*;
#[test]
fn corporate_source_confirmations_link_events_preserve_finance_and_restore() {
    use nanfeng_core::corporate_action_sources::{Coverage, Input as SourceInput, RelationStatus};
    use nanfeng_storage::ledger_workflow::{Input, Ledger};
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let p = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&p, "fixture", &session(&p)).unwrap();
    let mut l = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let pv = l
        .preview(
            Input::Account {
                label: "Corporate source isolation".into(),
                opening: "1000".parse().unwrap(),
                opening_ms: 1,
                evidence: "fixture".into(),
            },
            100,
        )
        .unwrap();
    let account = l.confirm(&pv.token, 101).unwrap().result.account.id;
    let pv = l
        .preview(
            Input::Trade {
                account: account.clone(),
                side: nanfeng_core::trade_executions::TradeSide::Buy,
                quantity: "1".parse().unwrap(),
                price: "100".parse().unwrap(),
                fee: "0".parse().unwrap(),
                tax: "0".parse().unwrap(),
                trade_ms: 110,
                settlement_ms: 110,
                evidence: "fixture position".into(),
            },
            120,
        )
        .unwrap();
    l.confirm(&pv.token, 121).unwrap();
    let financial = serde_json::to_value(l.read(&account, 2000).unwrap()).unwrap();
    let listing = l
        .securities()
        .unwrap()
        .into_iter()
        .find(|s| s.symbol == "SYN")
        .unwrap()
        .listing;
    let raw=br#"{"events":[{"event_key":"dividend","kind":"cash_dividend","state":"pending","terms":{"ratio_numerator":null,"ratio_denominator":null,"cash_per_unit":"10","successor_instrument":null},"effective_ms":200,"order":1,"date_basis":"ex_entitlement","payment_ms":210,"cash_currency":"USD"},{"event_key":"split","kind":"split","state":"pending","terms":{"ratio_numerator":"2","ratio_denominator":"1","cash_per_unit":null,"successor_instrument":null},"effective_ms":300,"order":1,"date_basis":"corporate_effective"}]}"#.to_vec();
    let input = SourceInput {
        listing,
        source: "Synthetic official event archive".into(),
        source_namespace: "synthetic-event-registry".into(),
        version: "1".into(),
        from_ms: 100,
        to_ms: 400,
        coverage: Coverage::Complete,
        raw,
        reason: "Source only; no ledger application".into(),
    };
    let prepared = l.prepare_corporate_source(input.clone(), 1000).unwrap();
    assert_eq!(prepared.body.events.len(), 2);
    let before_cancel =
        serde_json::to_vec(&l.corporate_source_view(1001, None, 1001).unwrap()).unwrap();
    assert_eq!(
        l.corporate_source_view(1001, None, 1001).unwrap().prefix,
        [0, 0]
    );
    assert!(
        l.finish_corporate_source(&prepared, false, 1001)
            .unwrap()
            .is_none()
    );
    assert!(l.corporate_source_read(&prepared.body.context.id).is_err());
    assert_eq!(
        serde_json::to_vec(&l.corporate_source_view(1001, None, 1001).unwrap()).unwrap(),
        before_cancel
    );
    assert!(l.finish_corporate_source(&prepared, true, 301001).is_err());
    for fail_at in [1, 2, 3] {
        assert!(
            l.finish_corporate_source_with_checkpoint(&prepared, 1001, |n| if n == fail_at {
                Err("injected transaction interruption".into())
            } else {
                Ok(())
            })
            .is_err()
        );
        assert!(l.corporate_source_read(&prepared.token).is_err());
        assert_eq!(l.corporate_source_view(1001, None, 1001).unwrap().total, 0);
    }
    let mut tampered = prepared.clone();
    tampered.body.input.raw.push(b' ');
    assert!(l.finish_corporate_source(&tampered, true, 1001).is_err());
    let mut foreign = prepared.clone();
    foreign.body.context.owner = "22222222222222222222222222222222".into();
    assert!(l.finish_corporate_source(&foreign, true, 1001).is_err());
    assert_eq!(
        l.corporate_source_view(1001, None, 1001).unwrap().prefix,
        [0, 0]
    );
    let first = l
        .finish_corporate_source(&prepared, true, 1001)
        .unwrap()
        .unwrap();
    let bytes = serde_json::to_vec(&first).unwrap();
    assert_eq!(
        serde_json::to_vec(
            &l.finish_corporate_source(&prepared, true, 1002)
                .unwrap()
                .unwrap()
        )
        .unwrap(),
        bytes
    );
    let stale = l.prepare_corporate_source(input.clone(), 1003).unwrap();
    let mut empty = input.clone();
    empty.raw = br#"{"events":[]}"#.to_vec();
    empty.coverage = Coverage::Unknown;
    let ep = l.prepare_corporate_source(empty, 1004).unwrap();
    l.finish_corporate_source(&ep, true, 1005).unwrap();
    assert!(l.finish_corporate_source(&stale, true, 1006).is_err());
    let mut second = input.clone();
    second.version = "2".into();
    let p2 = l.prepare_corporate_source(second.clone(), 1100).unwrap();
    l.finish_corporate_source(&p2, true, 1101).unwrap();
    let v = l.corporate_source_view(1102, None, 1102).unwrap();
    assert_eq!(v.total, 3);
    assert!(
        v.relations
            .iter()
            .all(|r| r.status == RelationStatus::Repeated)
    );
    second.version = "3".into();
    second.raw = String::from_utf8(second.raw)
        .unwrap()
        .replace("\"10\"", "\"11\"")
        .into_bytes();
    let p3 = l.prepare_corporate_source(second, 1200).unwrap();
    l.finish_corporate_source(&p3, true, 1201).unwrap();
    let v = l.corporate_source_view(1202, None, 1202).unwrap();
    assert!(
        v.relations
            .iter()
            .any(|r| r.status == RelationStatus::Conflicting)
    );
    assert_eq!(l.corporate_source_view(1050, None, 1202).unwrap().total, 2);
    assert_eq!(
        serde_json::to_vec(&l.corporate_source_read(&first.body.context.id).unwrap()).unwrap(),
        bytes
    );
    assert_eq!(
        serde_json::to_value(l.read(&account, 2000).unwrap()).unwrap(),
        financial
    );
    let backup = l.backup_finance(&root.path().join("backup")).unwrap();
    let code = l.reveal_recovery(&backup.id).unwrap();
    let (pending, pv) = nanfeng_storage::financial_recovery::prepare(
        &root.path().join("recovered"),
        &grant,
        &std::fs::read(backup.package_path).unwrap(),
        &code,
        1300,
    )
    .unwrap();
    let (mut copy, _) = pending
        .confirm(&pv.token, &grant, keys.clone(), 1301)
        .unwrap();
    assert_eq!(
        serde_json::to_vec(&copy.corporate_source_read(&first.body.context.id).unwrap()).unwrap(),
        bytes
    );
    assert!(copy.prepare_corporate_source(input, 1302).is_err());
    assert!(copy.finish_corporate_source(&prepared, true, 1302).is_err());
    assert_eq!(
        serde_json::to_value(copy.read(&account, 2000).unwrap()).unwrap(),
        financial
    );
    drop(copy);
    drop(l);
    let mut reopened = Ledger::open_identity(&parent, keys, &grant).unwrap();
    assert_eq!(
        serde_json::to_vec(
            &reopened
                .corporate_source_read(&first.body.context.id)
                .unwrap()
        )
        .unwrap(),
        bytes
    );
}

#[test]
fn corporate_source_read_audits_orphans_raw_and_outer_owner_in_isolated_databases() {
    use nanfeng_core::corporate_action_sources::{Coverage, Input};
    use nanfeng_storage::{ledger_workflow::Ledger, managed::ManagedVault};
    for case in ["missing-source", "raw-tamper", "outer-owner"] {
        let root = tempfile::tempdir().unwrap();
        let keys = Arc::new(TestKeys::default());
        let parent = root.path().join("finance");
        std::fs::create_dir(&parent).unwrap();
        let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
        let p = profile("11111111111111111111111111111111");
        let grant = cache.save_verified(&p, "fixture", &session(&p)).unwrap();
        let mut l = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
        let listing = l
            .securities()
            .unwrap()
            .into_iter()
            .find(|s| s.symbol == "SYN")
            .unwrap()
            .listing;
        let raw=br#"{"events":[{"event_key":"split","kind":"split","state":"pending","terms":{"ratio_numerator":"2","ratio_denominator":"1","cash_per_unit":null,"successor_instrument":null},"effective_ms":300,"order":1,"date_basis":"corporate_effective"}]}"#.to_vec();
        let input = Input {
            listing,
            source: "Isolated corruption fixture".into(),
            source_namespace: "corruption-test".into(),
            version: "1".into(),
            from_ms: 100,
            to_ms: 400,
            coverage: Coverage::Complete,
            raw,
            reason: "Test source binding".into(),
        };
        let preview = l.prepare_corporate_source(input, 1000).unwrap();
        let frozen = l
            .finish_corporate_source(&preview, true, 1001)
            .unwrap()
            .unwrap();
        let other = profile("22222222222222222222222222222222");
        let other_grant = cache
            .save_verified(&other, "other", &session(&other))
            .unwrap();
        let mut other_ledger = Ledger::open_identity(&parent, keys.clone(), &other_grant).unwrap();
        assert!(
            other_ledger
                .corporate_source_read(&frozen.body.context.id)
                .is_err()
        );
        drop(other_ledger);
        drop(l);
        let mut vault = ManagedVault::open(&parent.join(p.key()), keys.clone()).unwrap();
        vault.database().write(|cn|{match case {
   "missing-source"=>{cn.execute_batch("DROP TRIGGER corporate_return_sources_no_delete; DELETE FROM corporate_return_sources;")?;},
   "raw-tamper"=>{cn.execute_batch("DROP TRIGGER corporate_action_observations_no_update; UPDATE corporate_action_observations SET raw=X'00';")?;},
   "outer-owner"=>{cn.execute_batch("DROP TRIGGER corporate_return_sources_no_update; UPDATE corporate_return_sources SET owner='22222222222222222222222222222222';")?;},
   _=>unreachable!()
  }Ok(())}).unwrap();
        drop(vault);
        // Corruption is committed only to this disposable synthetic fixture. Every public audited read must fail.
        let mut l = Ledger::open_identity(&parent, keys, &grant).unwrap();
        assert!(
            l.corporate_source_read(&frozen.body.context.id).is_err(),
            "{case}"
        );
        assert!(l.corporate_source_view(1100, None, 1100).is_err(), "{case}");
        let backup = l
            .backup_finance(&root.path().join("invalid-backup"))
            .unwrap();
        let code = l.reveal_recovery(&backup.id).unwrap();
        assert!(
            nanfeng_storage::financial_recovery::prepare(
                &root.path().join("rejected-recovery"),
                &grant,
                &std::fs::read(backup.package_path).unwrap(),
                &code,
                1100
            )
            .is_err(),
            "{case}"
        );
    }
}
