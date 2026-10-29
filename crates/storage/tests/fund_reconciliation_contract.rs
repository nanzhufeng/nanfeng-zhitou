use nanfeng_core::fund_reconciliation::FundReconciliation;
use nanfeng_storage::{fund_orders, fund_reconciliation as store};
#[path = "../test-support/fund_reconciliation_fixture.rs"]
mod fixture;
use fixture::*;
#[test]
fn cost_comparison_is_exact_scoped_and_missing_is_not_zero() {
    use nanfeng_core::fund_reconciliation::{reconcile_cost, FundCostComparison as C};
    let (_dir, mut db) = database();
    populate(&mut db);
    let r = store::inspect(&db, &id(10)).unwrap();
    assert_eq!(reconcile_cost(&r.projection, &r.snapshot, Some("CNY")), C::Unknown { reason: "source_cost_missing".into() });
    let mut s = r.snapshot.clone();
    s.book_cost = Some("17.5".parse().unwrap());
    assert_eq!(reconcile_cost(&r.projection, &s, Some("CNY")), C::Compared {
        source_cost: "17.5".parse().unwrap(), local_cost: "20".parse().unwrap(),
        difference: "-2.5".parse().unwrap(), shares_match: true });
    s.book_cost = Some("20.000000000000000000000000001".parse().unwrap());
    let C::Compared { difference, .. } = reconcile_cost(&r.projection, &s, Some("CNY")) else { panic!("exact comparison"); };
    assert_eq!(difference.to_string(), "0.000000000000000000000000001");
    s.shares = "11".parse().unwrap();
    assert!(matches!(reconcile_cost(&r.projection, &s, Some("CNY")), C::Compared { shares_match: false, .. }));
    assert_eq!(reconcile_cost(&r.projection, &s, Some("USD")), C::Unknown { reason: "identity_currency_or_cutoff_mismatch".into() });
    s.status = nanfeng_core::fund_reconciliation::FundSnapshotStatus::Estimated;
    assert_eq!(reconcile_cost(&r.projection, &s, Some("CNY")), C::Unknown { reason: "estimated_snapshot".into() });
    s.status = nanfeng_core::fund_reconciliation::FundSnapshotStatus::Confirmed;
    s.book_cost = Some("-1".parse().unwrap());
    assert_eq!(reconcile_cost(&r.projection, &s, Some("CNY")), C::Unknown { reason: "invalid_snapshot".into() });
    s.book_cost = Some("0.1".parse().unwrap());
    let mut extreme = r.projection.clone();
    let nanfeng_core::fund_position_projection::FundPositionProjectionResult::Ready { projection } = &mut extreme else { panic!("ready fixture"); };
    projection.book_cost = "79228162514264337593543950335".parse().unwrap();
    // max - 0.1 cannot be represented without losing the fractional decimal.
    assert_eq!(reconcile_cost(&extreme, &s, Some("CNY")), C::Unknown { reason: "cost_numeric_overflow".into() });
}

#[test]
fn conflicting_source_cost_blocks_current_report_without_rewriting_legacy_snapshot() {
    let (_dir, mut db) = database();
    populate(&mut db);
    let old = serde_json::to_vec(&store::inspect(&db, &id(10)).unwrap().snapshot).unwrap();
    for (n, amount) in [(30, "17.5"), (31, "18")] {
        let mut s = snapshot(); s.id = id(n); s.source_dedup = format!("cost-{n}");
        s.book_cost = Some(amount.parse().unwrap());
        nanfeng_storage::fund_statement_snapshots::save(&mut db, &s).unwrap();
    }
    assert_eq!(store::inspect(&db, &id(30)).unwrap().result,
        FundReconciliation::Unknown { reason: "conflicting_statements".into() });
    assert_eq!(serde_json::to_vec(&store::inspect(&db, &id(10)).unwrap().snapshot).unwrap(), old);
    assert!(!String::from_utf8(old).unwrap().contains("book_cost"));
}
#[test]
fn matched_report_becomes_stale_when_a_pending_fact_changes_only_inputs() {
    let (_dir, mut db) = database();
    populate(&mut db);
    let first = store::refresh(&mut db, &id(10)).unwrap();
    assert_eq!(first.result, FundReconciliation::Matched);
    assert_eq!(store::load(&db, &id(10)).unwrap(), first);
    fund_orders::save_order(&mut db, &order(21)).unwrap();
    assert!(store::load(&db, &id(10)).is_err());
    let next = store::refresh(&mut db, &id(10)).unwrap();
    assert_eq!(next.result, FundReconciliation::Matched);
    assert_ne!(first.input_fingerprint, next.input_fingerprint);
}

#[test]
fn differences_are_explicit_estimates_and_unready_projections_never_match() {
    use nanfeng_core::fund_reconciliation::FundSnapshotStatus;
    use nanfeng_storage::fund_statement_snapshots;
    for (shares, nav, date, status, expected) in [
        (
            "11",
            "2",
            105,
            FundSnapshotStatus::Confirmed,
            FundReconciliation::Difference {
                shares: true,
                nav: false,
                nav_date: false,
            },
        ),
        (
            "10",
            "3",
            105,
            FundSnapshotStatus::Confirmed,
            FundReconciliation::Difference {
                shares: false,
                nav: true,
                nav_date: false,
            },
        ),
        (
            "10",
            "2",
            104,
            FundSnapshotStatus::Confirmed,
            FundReconciliation::Difference {
                shares: false,
                nav: false,
                nav_date: true,
            },
        ),
        (
            "10",
            "2",
            105,
            FundSnapshotStatus::Estimated,
            FundReconciliation::Unknown {
                reason: "estimated_snapshot".into(),
            },
        ),
    ] {
        let (_dir, mut db) = database();
        fund_orders::save_order(&mut db, &order(20)).unwrap();
        fund_orders::confirm(&mut db, &confirmation(20)).unwrap();
        let mut s = snapshot();
        s.shares = shares.parse().unwrap();
        s.nav = nav.parse().unwrap();
        s.nav_date_ms = date;
        s.status = status;
        fund_statement_snapshots::save(&mut db, &s).unwrap();
        let facts_before = fund_orders::list(&db).unwrap();
        assert_eq!(store::refresh(&mut db, &s.id).unwrap().result, expected);
        assert_eq!(store::load(&db, &s.id).unwrap().result, expected);
        assert_eq!(fund_orders::list(&db).unwrap(), facts_before);
        assert_eq!(fund_statement_snapshots::load(&db, &s.id).unwrap(), s);
    }
    let (_dir, mut db) = database();
    fund_statement_snapshots::save(&mut db, &snapshot()).unwrap();
    assert!(matches!(
        store::refresh(&mut db, &id(10)).unwrap().result,
        FundReconciliation::Unknown { .. }
    ));
    let mut redeem = order(20);
    redeem.kind = nanfeng_core::fund_orders::FundOrderKind::Redeem;
    fund_orders::save_order(&mut db, &redeem).unwrap();
    fund_orders::confirm(&mut db, &confirmation(20)).unwrap();
    let blocked = store::refresh(&mut db, &id(10)).unwrap();
    assert!(matches!(
        blocked.projection,
        nanfeng_core::fund_position_projection::FundPositionProjectionResult::Blocked { .. }
    ));
    assert!(matches!(blocked.result, FundReconciliation::Unknown { .. }));
}
#[test]
fn scope_currency_and_cutoff_cannot_be_mixed() {
    use nanfeng_core::{fund_position_projection::project, fund_reconciliation::reconcile};
    let s = snapshot();
    let p = project(
        &[order(20)],
        &[confirmation(20)],
        &s.owner,
        &s.account,
        &s.catalog,
        &s.fund,
        s.as_of_ms,
    );
    for mut other in [
        s.clone(),
        s.clone(),
        s.clone(),
        s.clone(),
        s.clone(),
        s.clone(),
    ]
    .into_iter()
    .enumerate()
    {
        match other.0 {
            0 => other.1.owner = id(99),
            1 => other.1.account = id(99),
            2 => other.1.catalog = id(99),
            3 => other.1.fund = id(99),
            4 => other.1.currency = "USD".into(),
            _ => other.1.as_of_ms = 201,
        }
        assert!(matches!(
            reconcile(&p, &other.1, Some("CNY")),
            FundReconciliation::Unknown { .. }
        ));
    }
    assert!(matches!(
        reconcile(&p, &s, None),
        FundReconciliation::Unknown { .. }
    ));
    let (_dir, mut db) = database();
    populate(&mut db);
    let mut mixed = order(21);
    mixed.currency = "USD".into();
    fund_orders::save_order(&mut db, &mixed).unwrap();
    assert!(matches!(
        store::refresh(&mut db, &s.id).unwrap().result,
        FundReconciliation::Unknown { .. }
    ));
}
#[test]
fn conflicting_confirmed_statements_invalidate_cached_match() {
    let (_dir, mut db) = database();
    populate(&mut db);
    store::refresh(&mut db, &id(10)).unwrap();
    let mut conflict = snapshot();
    conflict.id = id(11);
    conflict.source_dedup = "line-2".into();
    conflict.shares = "12".parse().unwrap();
    nanfeng_storage::fund_statement_snapshots::save(&mut db, &conflict).unwrap();
    assert!(store::load(&db, &id(10)).is_err());
    for statement in [id(10), id(11)] {
        assert_eq!(
            store::refresh(&mut db, &statement).unwrap().result,
            FundReconciliation::Unknown {
                reason: "conflicting_statements".into()
            }
        );
    }
}
#[test]
fn recomputed_hash_cannot_hide_tampered_result_inputs_version_or_encoding() {
    use sha2::{Digest, Sha256};
    for kind in 0..6 {
        let (_dir, mut db) = database();
        populate(&mut db);
        let report = store::refresh(&mut db, &id(10)).unwrap();
        let mut forged = serde_json::to_value(&report).unwrap();
        match kind {
            0 => forged["result"] = serde_json::json!({"unknown":{"reason":"forged"}}),
            1 => forged["input_fingerprint"] = serde_json::json!("0".repeat(64)),
            2 => forged["version"] = serde_json::json!("future-version"),
            3 => forged["snapshot"]["account"] = serde_json::json!(id(99)),
            _ => {}
        }
        let b = if kind == 4 {
            serde_json::to_vec_pretty(&report).unwrap()
        } else if kind == 5 {
            serde_json::to_vec(&report).unwrap()
        } else {
            serde_json::to_vec(
                &serde_json::from_value::<store::FundReconciliationReport>(forged).unwrap(),
            )
            .unwrap()
        };
        let hash = if kind == 5 {
            "0".repeat(64)
        } else {
            format!("{:x}", Sha256::digest(&b))
        };
        db.write(|tx| {
            tx.execute(
                "UPDATE fund_reconciliation_cache SET report_json=?1,report_sha256=?2",
                rusqlite::params![b, hash],
            )
        })
        .unwrap();
        assert!(store::load(&db, &id(10)).is_err(), "tamper {kind}");
        assert_eq!(store::refresh(&mut db, &id(10)).unwrap(), report);
    }
}
#[test]
fn profile_or_snapshot_evidence_changes_invalidate_even_identical_comparison() {
    use sha2::{Digest, Sha256};
    for profile_change in [true, false] {
        let (_dir, mut db) = database();
        populate(&mut db);
        let old = store::refresh(&mut db, &id(10)).unwrap();
        if profile_change {
            let mut p = profile();
            p.consent_version = "v2".into();
            let b = serde_json::to_vec(&p).unwrap();
            let h = format!("{:x}", Sha256::digest(&b));
            db.write(|tx| {
                tx.execute_batch("DROP TRIGGER fund_platform_profiles_no_update")?;
                tx.execute(
                    "UPDATE fund_platform_profiles SET profile_json=?1,profile_sha256=?2",
                    rusqlite::params![b, h],
                )
            })
            .unwrap();
        } else {
            let mut s = snapshot();
            s.evidence_fingerprint = "d".repeat(64);
            let b = serde_json::to_vec(&s).unwrap();
            let h = format!("{:x}", Sha256::digest(&b));
            db.write(|tx| {
                tx.execute_batch("DROP TRIGGER fund_statement_snapshots_no_update")?;
                tx.execute(
                    "UPDATE fund_statement_snapshots SET snapshot_json=?1,snapshot_sha256=?2",
                    rusqlite::params![b, h],
                )
            })
            .unwrap();
        }
        assert!(store::load(&db, &id(10)).is_err());
        let refreshed = store::refresh(&mut db, &id(10)).unwrap();
        assert_eq!(refreshed.result, old.result);
        assert_ne!(refreshed.input_fingerprint, old.input_fingerprint);
    }
}
#[test]
fn refresh_writes_exactly_one_cache_row_and_no_facts() {
    let (_dir, mut db) = database();
    populate(&mut db);
    let before: i64 = db
        .read(|cn| cn.query_row("SELECT total_changes()", [], |r| r.get(0)))
        .unwrap();
    store::refresh(&mut db, &id(10)).unwrap();
    let after: i64 = db
        .read(|cn| cn.query_row("SELECT total_changes()", [], |r| r.get(0)))
        .unwrap();
    assert_eq!(after - before, 1);
    let reads_before = after;
    store::load(&db, &id(10)).unwrap();
    let after: i64 = db
        .read(|cn| cn.query_row("SELECT total_changes()", [], |r| r.get(0)))
        .unwrap();
    assert_eq!(after, reads_before);
}

#[test]
fn historical_reconciliation_cache_routes_its_own_version() {
    use sha2::{Digest, Sha256};
    for ready in [false, true] {
        let (_dir, mut db) = database();
        if ready {
            populate(&mut db)
        } else {
            nanfeng_storage::fund_statement_snapshots::save(&mut db, &snapshot()).unwrap();
        }
        let old =
            store::inspect_version(&db, &id(10), store::LEGACY_RECONCILIATION_VERSION).unwrap();
        let bytes = serde_json::to_vec(&old).unwrap();
        let hash = format!("{:x}", Sha256::digest(&bytes));
        db.write(|tx| {
            tx.execute(
                "INSERT INTO fund_reconciliation_cache VALUES(?1,?2,?3)",
                rusqlite::params![id(10), bytes, hash],
            )?;
            Ok(())
        })
        .unwrap();
        assert_eq!(store::load(&db, &id(10)).unwrap(), old);
        assert_eq!(serde_json::to_vec(&old).unwrap(), bytes);
        let current = store::inspect(&db, &id(10)).unwrap();
        assert_eq!(current.version, store::RECONCILIATION_VERSION);
        assert_eq!(
            current.projection.version(),
            nanfeng_core::fund_position_projection::FUND_POSITION_VERSION
        );
        assert_ne!(current.input_fingerprint, old.input_fingerprint);
        assert!(store::inspect_version(&db, &id(10), "future").is_err());
        let mut bad = old;
        bad.version = "future".into();
        let bytes = serde_json::to_vec(&bad).unwrap();
        let hash = format!("{:x}", Sha256::digest(&bytes));
        db.write(|tx| {
            tx.execute(
                "UPDATE fund_reconciliation_cache SET report_json=?1,report_sha256=?2",
                rusqlite::params![bytes, hash],
            )?;
            Ok(())
        })
        .unwrap();
        assert!(store::load(&db, &id(10)).is_err());
    }
}
