use super::*;
#[test]
fn investment_review_exact_old_sources_append_recovery_and_guards() {
    use identity_research_fixture as rf;
    use identity_valuation_fixture as vf;
    use nanfeng_core::{research::*, valuation::VersionAnchor};
    use nanfeng_storage::{
        financial_summary as s,
        ledger_workflow::{Input, Ledger},
        portfolio_returns::scoped as ret,
        research::reviews as r,
    };
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let p = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&p, "fixture", &session(&p)).unwrap();
    let mut l = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let sec = l.securities().unwrap().remove(0);
    let scope = ResearchScope {
        owner: p.user_id.clone(),
        catalog: sec.catalog,
        entity: sec.instrument,
    };
    let mut original = rf::original();
    original.scope = scope.clone();
    let original_id = original.id.clone();
    l.research_save(&ResearchFact::Original(original), true, 20)
        .unwrap();
    let mut e = rf::evidence(20);
    e.scope = scope.clone();
    e.source = SourceReference::Archive("synthetic".into());
    l.research_save(&ResearchFact::Evidence(e.clone()), true, 30)
        .unwrap();
    let mut c = rf::candidate(&e);
    c.scope = scope.clone();
    c.author = ResearchActor::Human {
        user_id: p.user_id.clone(),
    };
    l.research_save(&ResearchFact::Candidate(c.clone()), true, 40)
        .unwrap();
    let pp = l.research_prepare(&c.id, "human", 50).unwrap();
    let thesis = l.research_publish(&pp, true, 51).unwrap();
    let decision = l
        .research_decision(
            &thesis.id,
            DecisionStage::Decision,
            "original decision",
            "no actual trade inferred",
            true,
            55,
        )
        .unwrap();
    let mut vc = vf::candidate();
    vc.scope = scope;
    vc.author = ResearchActor::Human {
        user_id: p.user_id.clone(),
    };
    vc.thesis = VersionAnchor {
        id: thesis.id.clone(),
        fingerprint: fingerprint(&thesis),
    };
    vc.financial_evidence = vec![rf::anchor(&e)];
    l.valuation_candidate(&vc, true, 60).unwrap();
    let vp = l.valuation_prepare(&vc.id, "human", 70).unwrap();
    let valuation = l.valuation_publish(&vp, true, 71).unwrap();
    let ap = l
        .preview_mapped(
            Input::Account {
                label: "review account".into(),
                opening: "100".parse().unwrap(),
                opening_ms: 1,
                evidence: "synthetic".into(),
            },
            80,
            Some("CNY".into()),
            None,
        )
        .unwrap();
    let account = l.confirm(&ap.token, 81).unwrap().result.account.id;
    let sp = l
        .prepare_fund_portfolio_scope(
            nanfeng_storage::fund_portfolio::Draft {
                label: "review cash scope".into(),
                cash_accounts: vec![account],
                groups: vec![],
                reason: "explicit owned scope".into(),
            },
            82,
        )
        .unwrap();
    let scope = l
        .finish_fund_portfolio_scope(&sp, true, 83)
        .unwrap()
        .unwrap();
    let rd = ret::Draft {
        query: ret::Query {
            from_ms: 10,
            summary: s::Query {
                currency: "CNY".into(),
                at_ms: 100,
                known_ms: 110,
                market_offset: 0,
                market_max_age: 1000,
                fx_max_age: 1000,
                valuation_policy: s::ValuationPolicy::FundAssetsV3,
                fund_scope: Some(s::FundScopeQuery {
                    id: scope.id,
                    nav_max_age_ms: 1000,
                }),
            },
        },
        choices: vec![],
        points: vec![],
        reviewed: true,
        approximate_requested: false,
        reason: "owned frozen result".into(),
    };
    let rp = l.prepare_portfolio_return(rd.clone(), 120).unwrap();
    let first = l.finish_portfolio_return(&rp, true, 121).unwrap().unwrap();
    for n in 0..21 {
        let rp = l.prepare_portfolio_return(rd.clone(), 122 + n).unwrap();
        l.finish_portfolio_return(&rp, true, 122 + n).unwrap();
    }
    assert!(
        !l.portfolio_return_history()
            .unwrap()
            .iter()
            .any(|f| f.id == first.id)
    );
    assert_eq!(
        serde_json::to_value(l.portfolio_return_by_id(&first.id).unwrap()).unwrap(),
        serde_json::to_value(&first).unwrap()
    );
    let body = reviews::Body {
        title: "Explicit period review".into(),
        original_judgment: "Use original publication".into(),
        observed_result: "Read frozen result".into(),
        discipline_and_risks: "No actual execution linkage".into(),
        alternative_explanation: "Price alone not proof".into(),
        data_gaps: "Attribution/exposure/opportunities not covered".into(),
        revision_reason: "human first review".into(),
        actions: vec![reviews::Action {
            id: rf::id(9999),
            text: "Verify source disclosure".into(),
            due_ms: 500,
            state: reviews::State::Planned,
            outcome: String::new(),
        }],
    };
    let draft = r::Draft {
        decision_ids: vec![],
        parent: None,
        return_id: first.id.clone(),
        research_ids: vec![thesis.id.clone(), decision.id.clone()],
        valuation_ids: vec![valuation.id.clone()],
        body,
    };
    let preview = l.prepare_investment_review(draft.clone(), 150).unwrap();
    // New clients may send an empty typed-reference selection; old persisted bytes stay exact.
    let legacy = serde_json::to_vec(&draft).unwrap();
    let mut upgraded = serde_json::to_value(&draft).unwrap();
    upgraded["decision_ids"] = serde_json::json!([]);
    let upgraded: r::Draft = serde_json::from_value(upgraded).unwrap();
    assert_eq!(serde_json::to_vec(&upgraded).unwrap(), legacy);
    assert_eq!(
        serde_json::to_vec(&l.prepare_investment_review(upgraded, 150).unwrap().sources).unwrap(),
        serde_json::to_vec(&preview.sources).unwrap()
    );
    assert!(l.finish_investment_review(&preview, true, 300151).is_err());
    let mut invalid = preview.clone();
    invalid.prepared_ms = -1;
    assert!(l.finish_investment_review(&invalid, true, 150).is_err());
    invalid = preview.clone();
    invalid.owner = rf::id(8888);
    assert!(l.finish_investment_review(&invalid, true, 151).is_err());
    invalid = preview.clone();
    invalid.sources.returns.report.fingerprint = "tampered".into();
    assert!(l.finish_investment_review(&invalid, true, 151).is_err());
    for ids in [
        vec![original_id],
        vec![thesis.id.clone(), thesis.id.clone()],
        vec![rf::id(9998)],
    ] {
        let mut bad = draft.clone();
        bad.research_ids = ids;
        assert!(l.prepare_investment_review(bad, 150).is_err());
    }
    let mut bad = draft.clone();
    bad.valuation_ids = vec![vc.id];
    assert!(l.prepare_investment_review(bad, 150).is_err());
    assert!(l.prepare_investment_review(draft.clone(), 70).is_err());
    assert!(
        l.finish_investment_review(&preview, false, 151)
            .unwrap()
            .is_none()
    );
    assert!(l.investment_review_view().unwrap().history.is_empty());
    let v1 = l
        .finish_investment_review(&preview, true, 151)
        .unwrap()
        .unwrap();
    let action_id = &v1.draft.body.actions[0].id;
    assert!(l.review_due_cues(499).unwrap().is_empty());
    let due = l.review_due_cues(600).unwrap();
    assert_eq!(due.len(), 1);
    assert_eq!((&due[0].review_id, &due[0].action_id, due[0].due_ms, &due[0].cycle_id), (&v1.id, action_id, 500, action_id));
    assert_eq!(l.review_due_cues(600).unwrap(), due);
    assert!(l.review_alert_view().unwrap().is_empty());
    assert!(l.handle_review_alert(&v1.id, action_id, nanfeng_storage::business_alerts::Choice::Acknowledge, None, "", 499).is_err());
    let acknowledged = l.handle_review_alert(&v1.id, action_id, nanfeng_storage::business_alerts::Choice::Acknowledge, None, "", 600).unwrap();
    assert_eq!(acknowledged.review_id, v1.id);
    assert_eq!(acknowledged.owner, p.user_id);
    assert_eq!(l.review_alert_view().unwrap(), vec![acknowledged.clone()]);
    assert!(l.review_due_cues(600).unwrap().is_empty());
    let snoozed = l.handle_review_alert(&v1.id, action_id, nanfeng_storage::business_alerts::Choice::Snooze, Some(700), "下周核对原文", 601).unwrap();
    assert_eq!(snoozed.snoozed_until_ms, Some(700));
    assert_eq!(l.review_alert_view().unwrap().last(), Some(&snoozed));
    assert!(l.review_due_cues(699).unwrap().is_empty());
    assert_eq!(l.review_due_cues(700).unwrap()[0].cycle_id, snoozed.id);
    assert!(l.handle_review_alert(&v1.id, action_id, nanfeng_storage::business_alerts::Choice::Close, None, "", 602).is_err());
    let closed = l.handle_review_alert(&v1.id, action_id, nanfeng_storage::business_alerts::Choice::Close, None, "已另行核验", 602).unwrap();
    assert_eq!(l.review_alert_view().unwrap().last(), Some(&closed));
    assert!(l.review_due_cues(700).unwrap().is_empty());
    let reopened = l.handle_review_alert(&v1.id, action_id, nanfeng_storage::business_alerts::Choice::Reopen, None, "", 603).unwrap();
    assert_eq!(l.review_alert_view().unwrap().last(), Some(&reopened));
    assert_eq!(l.review_due_cues(603).unwrap()[0].cycle_id, reopened.id);
    l.handle_review_alert(&v1.id, action_id, nanfeng_storage::business_alerts::Choice::Close, None, "误恢复，继续关闭", 604).unwrap();
    let original_bytes = serde_json::to_vec(&v1).unwrap();
    let mut d2 = draft.clone();
    d2.parent = Some(v1.id.clone());
    d2.body.actions[0].state = reviews::State::Completed;
    d2.body.actions[0].outcome = "Verified original report; original goal preserved".into();
    d2.body.revision_reason = "human action result".into();
    let p2 = l.prepare_investment_review(d2.clone(), 160).unwrap();
    let stale = l.prepare_investment_review(d2, 160).unwrap();
    let v2 = l.finish_investment_review(&p2, true, 161).unwrap().unwrap();
    assert_eq!(v2.version, 2);
    assert!(l.review_due_cues(700).unwrap().is_empty(), "completed latest revision retires old planned action");
    assert!(l.handle_review_alert(&v1.id, action_id, nanfeng_storage::business_alerts::Choice::Reopen, None, "", 603).is_err());
    assert!(l.finish_investment_review(&stale, true, 162).is_err());
    assert_eq!(
        serde_json::to_vec(&l.investment_review_view().unwrap().history[0]).unwrap(),
        original_bytes
    );
    let mut zero = draft.clone();
    zero.body.title = "Independent zero due boundary".into();
    zero.body.actions[0].id = rf::id(9997);
    zero.body.actions[0].due_ms = 0;
    let zero_preview = l.prepare_investment_review(zero, 162).unwrap();
    let zero_review = l.finish_investment_review(&zero_preview, true, 163).unwrap().unwrap();
    let zero_due = l.review_due_cues(0).unwrap();
    assert_eq!(zero_due.len(), 1, "zero is a valid due timestamp, never filtered by decision's positive-date rule");
    assert_eq!(zero_due[0].review_id, zero_review.id);
    assert_eq!(zero_due[0].cycle_id, zero_review.draft.body.actions[0].id);
    assert_eq!(zero_due[0].due_ms, 0);
    l.handle_review_alert(&zero_review.id, &zero_due[0].action_id, nanfeng_storage::business_alerts::Choice::Close, None, "boundary verified", 605).unwrap();
    assert!(l.review_due_cues(700).unwrap().is_empty());
    let expected = serde_json::to_value(l.investment_review_view().unwrap()).unwrap();
    let backup = l.backup_finance(&root.path().join("backup")).unwrap();
    let code = l.reveal_recovery(&backup.id).unwrap();
    let (pending, pv) = nanfeng_storage::financial_recovery::prepare(
        &root.path().join("recovered"),
        &grant,
        &std::fs::read(backup.package_path).unwrap(),
        &code,
        170,
    )
    .unwrap();
    let (mut copy, _) = pending
        .confirm(&pv.token, &grant, keys.clone(), 171)
        .unwrap();
    assert_eq!(
        serde_json::to_value(copy.investment_review_view().unwrap()).unwrap(),
        expected
    );
    assert_eq!(copy.review_alert_view().unwrap(), l.review_alert_view().unwrap());
    assert!(copy.review_due_cues(700).unwrap().is_empty(), "backup recovery preserves suppression");
    assert!(copy.prepare_investment_review(draft.clone(), 180).is_err());
    assert!(copy.finish_investment_review(&preview, true, 180).is_err());
    drop(copy);
    drop(l);
    // Older immutable rows explicitly serialized the later-optional empty decision list.
    // Its exact hash must remain valid and the row must still be readable.
    let mut vault =
        nanfeng_storage::managed::ManagedVault::open(&parent.join(p.key()), keys.clone()).unwrap();
    vault
        .database()
        .write(|tx| {
            tx.execute_batch("DROP TRIGGER investment_reviews_no_update;")?;
            let body: Vec<u8> = tx.query_row(
                "SELECT body FROM investment_reviews WHERE id=?1",
                [&v1.id],
                |r| r.get(0),
            )?;
            let mut legacy: serde_json::Value = serde_json::from_slice(&body).unwrap();
            legacy["sources"]
                .as_object_mut()
                .unwrap()
                .insert("decisions".into(), serde_json::Value::Array(vec![]));
            legacy["draft"]
                .as_object_mut()
                .unwrap()
                .insert("decision_ids".into(), serde_json::Value::Array(vec![]));
            let body = serde_json::to_vec(&legacy).unwrap();
            tx.execute(
                "UPDATE investment_reviews SET body=?1,sha256=?2 WHERE id=?3",
                rusqlite::params![body, nanfeng_core::research::bytes_hash(&body), &v1.id],
            )?;
            Ok(())
        })
        .unwrap();
    drop(vault);
    let mut l = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    assert_eq!(
        serde_json::to_value(l.investment_review_view().unwrap()).unwrap(),
        expected
    );
    // Damaged exact source must fail the owner audit even when outside the recent list.
    drop(l);
    let mut vault =
        nanfeng_storage::managed::ManagedVault::open(&parent.join(p.key()), keys.clone()).unwrap();
    vault.database().write(|tx|tx.execute_batch("DROP TRIGGER identity_returns_no_update; UPDATE identity_portfolio_return_reports SET sha256='corrupt' WHERE rowid=1;")).unwrap();
    drop(vault);
    match Ledger::open_identity(&parent, keys, &grant) {
        Err(_) => {}
        Ok(mut l) => assert!(l.investment_review_view().is_err()),
    }
}
