use super::*;
#[test]
fn meetings_exact_boundaries_sources_versions_and_recovery() {
    meetings_with_history_scale(0);
}
#[test]
fn meetings_scaled_sources_preserve_archive_and_recovery() {
    meetings_with_history_scale(24);
}
fn meetings_with_history_scale(extra: usize) {
    meetings_with_policy(extra, nanfeng_storage::financial_summary::ValuationPolicy::FundAssetsV3);
}
#[test]
fn meetings_independent_entitlement_returns_archive_and_recovery() {
    meetings_with_policy(0, nanfeng_storage::financial_summary::ValuationPolicy::FundEntitlementsV4);
}
fn meetings_with_policy(extra: usize, policy: nanfeng_storage::financial_summary::ValuationPolicy) {
    use nanfeng_core::research::{meeting_calendar as core, reviews as body};
    use nanfeng_storage::{
        financial_summary as sum, fund_portfolio,
        ledger_workflow::{Input, Ledger},
        portfolio_returns::scoped as ret,
        research::{meeting_calendar as meeting, reviews},
    };
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let p = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&p, "fixture", &session(&p)).unwrap();
    let mut l = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let now = 1709596800000; // 2024-03-05, both Jan and Feb ended.
    let ap = l
        .preview_mapped(
            Input::Account {
                label: "boundary CNY".into(),
                opening: "100".parse().unwrap(),
                opening_ms: 1701388800000,
                evidence: "isolated December opening".into(),
            },
            now,
            Some("CNY".into()),
            None,
        )
        .unwrap();
    let account = l.confirm(&ap.token, now).unwrap().result.account.id;
    let mut cash = vec![];
    for (at, amount) in [(1704067200000, "10"), (1706745600000, "20")] {
        let p = l
            .preview(
                Input::Cash {
                    account: account.clone(),
                    amount: amount.parse().unwrap(),
                    effective_ms: at,
                    order: 1,
                    evidence: "exact first-millisecond boundary".into(),
                },
                now,
            )
            .unwrap();
        l.confirm(&p.token, now).unwrap();
        cash.push(p.token)
    }
    let sp = l
        .prepare_fund_portfolio_scope(
            fund_portfolio::Draft {
                label: "calendar scope".into(),
                cash_accounts: vec![account.clone()],
                groups: vec![],
                reason: "explicit boundary".into(),
            },
            now,
        )
        .unwrap();
    let scope = l
        .finish_fund_portfolio_scope(&sp, true, now)
        .unwrap()
        .unwrap();
    let spec = core::Spec {
        frequency: core::Frequency::Monthly,
        start_month: "2024-01".into(),
        offset_minutes: 0,
    };
    let jan = core::period(&spec, 0).unwrap();
    let feb = core::period(&spec, 1).unwrap();
    assert_eq!(jan.to_ms, feb.from_ms);
    let query = |from, to, currency: &str, scope_id: &str| ret::Query {
        from_ms: from,
        summary: sum::Query {
            currency: currency.into(),
            at_ms: to,
            known_ms: now,
            market_offset: 0,
            market_max_age: 1000,
            fx_max_age: 1000,
            valuation_policy: policy,
            fund_scope: Some(sum::FundScopeQuery {
                id: scope_id.into(),
                nav_max_age_ms: 1000,
            }),
        },
    };
    let jq = query(jan.from_ms, jan.to_ms, "CNY", &scope.id);
    let fq = query(feb.from_ms, feb.to_ms, "CNY", &scope.id);
    let js = l.portfolio_return_sources(&jq).unwrap();
    let fs = l.portfolio_return_sources(&fq).unwrap();
    assert_eq!(
        js.flows.iter().map(|f| f.id.clone()).collect::<Vec<_>>(),
        vec![cash[0].clone()]
    );
    assert_eq!(
        fs.flows.iter().map(|f| f.id.clone()).collect::<Vec<_>>(),
        vec![cash[1].clone()]
    );
    let mut frozen = vec![];
    for q in [
        jq.clone(),
        fq,
        query(jan.from_ms, feb.to_ms, "CNY", &scope.id),
        query(jan.calendar_start_ms, jan.to_ms, "CNY", &scope.id),
        query(jan.from_ms, jan.to_ms, "USD", &scope.id),
    ] {
        let sources = l.portfolio_return_sources(&q).unwrap();
        let draft = ret::Draft {
            query: q,
            choices: sources
                .flows
                .iter()
                .map(|f| ret::Choice {
                    id: f.id.clone(),
                    kind: ret::Kind::External,
                    reason: "canonical external deposit".into(),
                })
                .collect(),
            points: vec![],
            reviewed: true,
            approximate_requested: false,
            reason: "boundary report".into(),
        };
        let p = l.prepare_portfolio_return(draft, now).unwrap();
        frozen.push(l.finish_portfolio_return(&p, true, now).unwrap().unwrap());
    }
    assert_eq!(
        frozen[0].report.result.external_total.unwrap().to_string(),
        "10"
    );
    assert_eq!(
        frozen[1].report.result.external_total.unwrap().to_string(),
        "20"
    );
    assert_eq!(
        frozen[2].report.result.external_total.unwrap().to_string(),
        "30"
    );
    for f in &frozen[..3] {
        assert_eq!(f.report.result.money_pnl.unwrap().to_string(), "0")
    }
    let body = body::Body {
        title: "Calendar review".into(),
        original_judgment: "Source-owned boundary events".into(),
        observed_result: "External deposits are not profit".into(),
        discipline_and_risks: "No attribution invented".into(),
        alternative_explanation: "Scope matters".into(),
        data_gaps: "No security attribution".into(),
        revision_reason: "First review".into(),
        actions: vec![body::Action {
            id: "11111111111111111111111111111119".into(),
            text: "Check next month".into(),
            due_ms: now + 86400000,
            state: body::State::Planned,
            outcome: String::new(),
        }],
    };
    let mut reviews = vec![];
    for f in &frozen {
        let p = l
            .prepare_investment_review(
                reviews::Draft {
                    parent: None,
                    return_id: f.id.clone(),
                    research_ids: vec![],
                    valuation_ids: vec![],
                    decision_ids: vec![],
                    body: body.clone(),
                },
                now,
            )
            .unwrap();
        reviews.push(l.finish_investment_review(&p, true, now).unwrap().unwrap())
    }
    let pd = meeting::PlanDraft {
        label: "Monthly CNY meeting".into(),
        scope_id: scope.id.clone(),
        currency: "CNY".into(),
        calendar: spec,
        reason: "Historical catch-up, no past notification claimed".into(),
    };
    let pp = l.prepare_meeting_plan(pd.clone(), now).unwrap();
    assert!(l.finish_meeting(&pp, false, now).unwrap().is_none());
    assert!(l.finish_meeting(&pp, true, now + 300001).is_err());
    let meeting::Fact::Plan(plan) = l.finish_meeting(&pp, true, now).unwrap().unwrap() else {
        panic!("plan")
    };
    assert_eq!(plan.preview_token.as_deref(), Some(pp.token.as_str()));
    let mut legacy_plan = serde_json::to_value(&plan).unwrap();
    legacy_plan.as_object_mut().unwrap().remove("preview_token");
    let decoded: meeting::Plan = serde_json::from_value(legacy_plan.clone()).unwrap();
    assert_eq!(decoded.preview_token, None);
    assert_eq!(serde_json::to_value(decoded).unwrap(), legacy_plan);
    assert!(l.prepare_meeting_plan(pd.clone(), now).is_err());
    let v = l.meeting_view(Some(&plan.id), None, now).unwrap();
    let page = v.selection.unwrap();
    assert_eq!((page.total, page.due, page.start), (3, 2, 0));
    assert!(page.candidates[0].backfilled);
    let original_candidate = page.candidates[0].id.clone();
    use nanfeng_storage::business_alerts::Choice;
    assert!(l.handle_meeting_alert(&plan.id, &page.candidates[2].id, 2, Choice::Acknowledge, None, "", now).is_err());
    assert!(l.handle_meeting_alert(&plan.id, &original_candidate, 1, Choice::Acknowledge, None, "", now).is_err());
    let acknowledged = l.handle_meeting_alert(&plan.id, &original_candidate, 0, Choice::Acknowledge, None, "", now).unwrap();
    assert_eq!(acknowledged.candidate_id, original_candidate);
    assert_eq!(l.meeting_alert_view().unwrap(), vec![acknowledged]);
    let draft = meeting::ArchiveDraft {
        plan_id: plan.id.clone(),
        index: 0,
        parent: None,
        review_id: reviews[0].id.clone(),
        summary: "Human monthly archive; open data gaps retained".into(),
    };
    for bad_id in [
        &reviews[1].id,
        &reviews[3].id,
        &reviews[4].id,
        "11111111111111111111111111111100",
    ] {
        let mut bad = draft.clone();
        bad.review_id = bad_id.to_string();
        assert!(l.prepare_meeting_archive(bad, now).is_err())
    }
    let mut early = draft.clone();
    early.index = 2;
    assert!(l.prepare_meeting_archive(early, now).is_err());
    // Another exact scope ID with identical accounts is still a different frozen contract.
    let sp = l
        .prepare_fund_portfolio_scope(
            fund_portfolio::Draft {
                label: "other exact scope".into(),
                cash_accounts: vec![account.clone()],
                groups: vec![],
                reason: "different immutable scope".into(),
            },
            now,
        )
        .unwrap();
    let other = l
        .finish_fund_portfolio_scope(&sp, true, now)
        .unwrap()
        .unwrap();
    let mut other_plan = pd.clone();
    other_plan.scope_id = other.id;
    let pp = l.prepare_meeting_plan(other_plan, now).unwrap();
    let meeting::Fact::Plan(other) = l.finish_meeting(&pp, true, now).unwrap().unwrap() else {
        panic!("plan")
    };
    let mut bad = draft.clone();
    bad.plan_id = other.id;
    assert!(l.prepare_meeting_archive(bad, now).is_err());
    let ap = l.prepare_meeting_archive(draft.clone(), now).unwrap();
    let mut foreign = ap.clone();
    foreign.owner = "22222222222222222222222222222222".into();
    assert!(l.finish_meeting(&foreign, true, now).is_err());
    // A later financial event must not replace the already frozen review's source prefix.
    let late = l
        .preview(
            Input::Cash {
                account: account.clone(),
                amount: "1".parse().unwrap(),
                effective_ms: jan.calendar_start_ms + 1000,
                order: 1,
                evidence: "later known fact outside frozen prefix".into(),
            },
            now + 1,
        )
        .unwrap();
    l.confirm(&late.token, now + 2).unwrap();
    let meeting::Fact::Archive(first) = l.finish_meeting(&ap, true, now + 3).unwrap().unwrap()
    else {
        panic!("archive")
    };
    assert_eq!(first.preview_token.as_deref(), Some(ap.token.as_str()));
    assert!(l.meeting_view(Some(&plan.id), None, now + 3).unwrap().archives.iter().any(|x| x.preview_token.as_deref()==Some(ap.token.as_str())));
    assert_eq!(first.candidate_id, original_candidate);
    assert!(l.handle_meeting_alert(&plan.id, &original_candidate, 0, Choice::Close, None, "已归档", now + 4).is_err());
    assert_eq!(
        serde_json::to_vec(&first.review).unwrap(),
        serde_json::to_vec(&reviews[0]).unwrap()
    );
    let first_bytes = serde_json::to_vec(&first).unwrap();
    assert!(l.finish_meeting(&ap, true, now + 4).is_err());
    assert_eq!(
        l.meeting_view(Some(&plan.id), None, now + 4)
            .unwrap()
            .selection
            .unwrap()
            .start,
        1
    );
    assert_eq!(
        l.meeting_view(Some(&plan.id), Some(0), now + 4)
            .unwrap()
            .selection
            .unwrap()
            .candidates[0]
            .status,
        "archived"
    );
    let mut revised_review = reviews[0].draft.clone();
    revised_review.parent = Some(reviews[0].id.clone());
    revised_review.body.revision_reason = "Clarify original explanation".into();
    let rp = l
        .prepare_investment_review(revised_review, now + 4)
        .unwrap();
    let revised = l
        .finish_investment_review(&rp, true, now + 5)
        .unwrap()
        .unwrap();
    let mut revision = draft.clone();
    revision.parent = Some(first.id.clone());
    revision.review_id = revised.id;
    revision.summary = "Append corrected explanation, keep original archive".into();
    let p1 = l
        .prepare_meeting_archive(revision.clone(), now + 6)
        .unwrap();
    let p2 = l
        .prepare_meeting_archive(revision.clone(), now + 6)
        .unwrap();
    let meeting::Fact::Archive(second) = l.finish_meeting(&p1, true, now + 7).unwrap().unwrap()
    else {
        panic!("archive")
    };
    assert_eq!(second.version, 2);
    assert!(l.finish_meeting(&p2, true, now + 8).is_err());
    let cp = l
        .prepare_meeting_plan_cancel(
            &plan.id,
            "stop initial archives, retain history".into(),
            now + 8,
        )
        .unwrap();
    let meeting::Fact::Cancelled(cancelled) =
        l.finish_meeting(&cp, true, now + 8).unwrap().unwrap()
    else {
        panic!("cancel")
    };
    assert_eq!(cancelled.preview_token.as_deref(), Some(cp.token.as_str()));
    assert!(
        l.prepare_meeting_archive(draft.clone(), now + 8)
            .unwrap_err()
            .contains("历史或已撤销")
    );
    let mut next_plan = pd.clone();
    next_plan.label = "new plan version".into();
    next_plan.reason = "restore without rewriting archived period".into();
    let rp = l
        .prepare_meeting_plan_revision(&cancelled.id, next_plan, now + 8)
        .unwrap();
    l.finish_meeting(&rp, true, now + 8).unwrap();
    let mut historic = revision.clone();
    historic.parent = Some(second.id.clone());
    historic.summary = "Correct historical archive after plan superseded".into();
    let hp = l.prepare_meeting_archive(historic, now + 8).unwrap();
    let meeting::Fact::Archive(third) = l.finish_meeting(&hp, true, now + 8).unwrap().unwrap()
    else {
        panic!("history correction")
    };
    assert_eq!(third.version, 3);

    // Use the public write path, never inject unaudited rows for a faster fixture.
    // Each new independent review references a distinct immutable return report.
    for index in 0..=extra {
        if index > 0 {
            let rp = l
                .prepare_portfolio_return(frozen[0].report.draft.clone(), now + 8)
                .unwrap();
            let rf = l
                .finish_portfolio_return(&rp, true, now + 8)
                .unwrap()
                .unwrap();
            let mut rd = reviews[0].draft.clone();
            rd.parent = None;
            rd.return_id = rf.id;
            rd.body.title = format!("Scale review {index}");
            let p = l.prepare_investment_review(rd, now + 8).unwrap();
            l.finish_investment_review(&p, true, now + 8)
                .unwrap()
                .unwrap();
        }
        if extra > 0 && [0, 8, 24].contains(&index) {
            let started = std::time::Instant::now();
            let view = l.meeting_view(Some(&plan.id), Some(0), now + 9).unwrap();
            eprintln!(
                "MEETING_SCALE extra={index} elapsed_us={}",
                started.elapsed().as_micros()
            );
            assert_eq!(view.archives.len(), 3);
            assert_eq!(serde_json::to_vec(&view.archives[0]).unwrap(), first_bytes);
        }
    }

    let expected =
        serde_json::to_value(l.meeting_view(Some(&plan.id), Some(0), now + 9).unwrap()).unwrap();
    assert_eq!(
        serde_json::to_vec(&l.meeting_view(None, None, now + 9).unwrap().archives[0]).unwrap(),
        first_bytes
    );
    let backup = l.backup_finance(&root.path().join("backup")).unwrap();
    let code = l.reveal_recovery(&backup.id).unwrap();
    let (pending, pv) = nanfeng_storage::financial_recovery::prepare(
        &root.path().join("recovered"),
        &grant,
        &std::fs::read(backup.package_path).unwrap(),
        &code,
        now + 10,
    )
    .unwrap();
    let (mut copy, _) = pending
        .confirm(&pv.token, &grant, keys.clone(), now + 11)
        .unwrap();
    assert_eq!(
        serde_json::to_value(copy.meeting_view(Some(&plan.id), Some(0), now + 9).unwrap()).unwrap(),
        expected
    );
    assert_eq!(copy.meeting_alert_view().unwrap(), l.meeting_alert_view().unwrap());
    assert!(copy.prepare_meeting_plan(pd, now + 12).is_err());
    assert!(copy.prepare_meeting_archive(revision, now + 12).is_err());
    assert!(copy.finish_meeting(&p1, true, now + 12).is_err());
    drop(copy);
    drop(l);
    let mut l = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    assert_eq!(
        serde_json::to_value(l.meeting_view(Some(&plan.id), Some(0), now + 9).unwrap()).unwrap(),
        expected
    );
    if extra > 0 {
        assert_eq!(l.investment_review_view().unwrap().history.len(), 6 + extra);
        drop(l);
        // Valid encoding and hash are insufficient: an unreferenced source must
        // still be replayed on a later read, not hidden by selected-ID reuse.
        let mut damaged = frozen[0].clone();
        damaged.id = "11111111111111111111111111111137".into();
        damaged.report.result.money_pnl = Some("999".parse().unwrap());
        let body = serde_json::to_vec(&damaged).unwrap();
        let mut vault =
            nanfeng_storage::managed::ManagedVault::open(&parent.join(p.key()), keys.clone())
                .unwrap();
        vault.database().write(|tx| {
            tx.execute("INSERT INTO identity_portfolio_return_reports(id,owner,body,sha256) VALUES(?1,?2,?3,?4)",
                rusqlite::params![damaged.id, damaged.owner, body, nanfeng_core::research::bytes_hash(&body)])?;
            Ok(())
        }).unwrap();
        drop(vault);
        match Ledger::open_identity(&parent, keys, &grant) {
            Err(error) => assert!(error.to_string().contains("收益冻结来源重放不一致")),
            Ok(mut reopened) => {
                let error = reopened
                    .meeting_view(Some(&plan.id), Some(0), now + 9)
                    .unwrap_err();
                assert!(error.contains("收益冻结来源重放不一致"), "{error}");
            }
        }
    }
}
