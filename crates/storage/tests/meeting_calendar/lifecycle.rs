use super::*;
#[test]
fn meeting_due_notification_cycles_follow_owner_calendar_and_handling() {
    use nanfeng_core::research::meeting_calendar as core;
    use nanfeng_storage::{business_alerts::Choice, fund_portfolio, ledger_workflow::{Input, Ledger}, research::meeting_calendar as m};
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let p = profile("11111111111111111111111111111111");
    let grant = cache.save_verified(&p,"fixture",&session(&p)).unwrap();
    let mut l = Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();
    let now=1709596800000; // March 5: independent Jan/Feb due calendar.
    let ap=l.preview_mapped(Input::Account{label:"cue".into(),opening:"100".parse().unwrap(),opening_ms:1701388800000,evidence:"isolated".into()},now,Some("CNY".into()),None).unwrap();
    let account=l.confirm(&ap.token,now).unwrap().result.account.id;
    let sp=l.prepare_fund_portfolio_scope(fund_portfolio::Draft{label:"cue".into(),cash_accounts:vec![account],groups:vec![],reason:"explicit".into()},now).unwrap();
    let scope=l.finish_fund_portfolio_scope(&sp,true,now).unwrap().unwrap();
    let draft=m::PlanDraft{label:"cue".into(),scope_id:scope.id,currency:"CNY".into(),calendar:core::Spec{frequency:core::Frequency::Monthly,start_month:"2024-01".into(),offset_minutes:0},reason:"explicit".into()};
    let pp=l.prepare_meeting_plan(draft.clone(),now).unwrap();
    let m::Fact::Plan(plan)=l.finish_meeting(&pp,true,now).unwrap().unwrap() else {panic!("plan")};
    let due=l.meeting_due_cues(now).unwrap();assert_eq!(due.len(),2);
    let c=due[0].clone();assert_eq!(c.index,0);assert_eq!(c.due_ms,1706745600000);assert_eq!(c.cycle_id,c.candidate_id);
    assert_eq!(l.meeting_due_cues(now).unwrap(),due,"ordinary polls preserve cycle identity");
    l.handle_meeting_alert(&plan.id,&c.candidate_id,c.index,Choice::Snooze,Some(now+5000),"later",now+1).unwrap();
    assert!(!l.meeting_due_cues(now+4999).unwrap().iter().any(|x|x.candidate_id==c.candidate_id));
    let wake=l.meeting_due_cues(now+5000).unwrap().into_iter().find(|x|x.candidate_id==c.candidate_id).unwrap();
    assert_ne!(wake.cycle_id,c.cycle_id);assert_eq!(wake.plan_id,c.plan_id);assert_eq!(wake.due_ms,c.due_ms);
    assert_eq!(l.meeting_due_cues(now+5001).unwrap()[0],wake,"snooze due does not create a cycle per poll");
    l.handle_meeting_alert(&plan.id,&c.candidate_id,c.index,Choice::Acknowledge,None,"",now+5002).unwrap();
    assert!(!l.meeting_due_cues(now+5003).unwrap().iter().any(|x|x.candidate_id==c.candidate_id));
    l.handle_meeting_alert(&plan.id,&c.candidate_id,c.index,Choice::Close,None,"closed",now+5004).unwrap();
    assert!(!l.meeting_due_cues(now+5005).unwrap().iter().any(|x|x.candidate_id==c.candidate_id));
    l.handle_meeting_alert(&plan.id,&c.candidate_id,c.index,Choice::Reopen,None,"explicit restore",now+5006).unwrap();
    let reopened=l.meeting_due_cues(now+5007).unwrap()[0].clone();assert_ne!(reopened.cycle_id,wake.cycle_id);
    drop(l);
    let mut l=Ledger::open_identity(&parent,keys.clone(),&grant).unwrap();assert_eq!(l.meeting_due_cues(now+5007).unwrap()[0],reopened);
    let cancel=l.prepare_meeting_plan_cancel(&plan.id,"cancel with preserved history".into(),now+5008).unwrap();
    l.finish_meeting(&cancel,true,now+5009).unwrap();assert!(l.meeting_due_cues(now+5010).unwrap().is_empty());
    let foreign=profile("22222222222222222222222222222222");
    let fg=cache.save_verified(&foreign,"fixture",&session(&foreign)).unwrap();
    let mut other=Ledger::open_identity(&parent,keys,&fg).unwrap();assert!(other.meeting_due_cues(now+5010).unwrap().is_empty());
}
#[test]
fn meeting_plan_revision_cancel_restore_and_conflicts() {
    use nanfeng_core::research::meeting_calendar as core;
    use nanfeng_storage::{
        fund_portfolio,
        ledger_workflow::{Input, Ledger},
        research::meeting_calendar as m,
    };
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(TestKeys::default());
    let parent = root.path().join("finance");
    std::fs::create_dir(&parent).unwrap();
    let mut cache = IdentityCache::open(&root.path().join("cache"), keys.clone()).unwrap();
    let profile = profile("11111111111111111111111111111111");
    let grant = cache
        .save_verified(&profile, "fixture", &session(&profile))
        .unwrap();
    let mut l = Ledger::open_identity(&parent, keys.clone(), &grant).unwrap();
    let now = 1709596800000;
    let ap = l
        .preview_mapped(
            Input::Account {
                label: "lifecycle".into(),
                opening: "100".parse().unwrap(),
                opening_ms: 1701388800000,
                evidence: "isolated".into(),
            },
            now,
            Some("CNY".into()),
            None,
        )
        .unwrap();
    let account = l.confirm(&ap.token, now).unwrap().result.account.id;
    let sp = l
        .prepare_fund_portfolio_scope(
            fund_portfolio::Draft {
                label: "calendar".into(),
                cash_accounts: vec![account],
                groups: vec![],
                reason: "explicit".into(),
            },
            now,
        )
        .unwrap();
    let scope = l
        .finish_fund_portfolio_scope(&sp, true, now)
        .unwrap()
        .unwrap();
    let draft = m::PlanDraft {
        label: "original".into(),
        scope_id: scope.id,
        currency: "CNY".into(),
        calendar: core::Spec {
            frequency: core::Frequency::Monthly,
            start_month: "2024-01".into(),
            offset_minutes: 0,
        },
        reason: "initial".into(),
    };
    let pp = l.prepare_meeting_plan(draft.clone(), now).unwrap();
    let m::Fact::Plan(first) = l.finish_meeting(&pp, true, now).unwrap().unwrap() else {
        panic!("plan")
    };
    let original = serde_json::to_vec(&first).unwrap();
    let ids: Vec<_> = l
        .meeting_view(Some(&first.id), Some(0), now)
        .unwrap()
        .selection
        .unwrap()
        .candidates
        .iter()
        .map(|c| c.id.clone())
        .collect();
    let mut revised = draft.clone();
    revised.label = "corrected timezone and start".into();
    revised.calendar.start_month = "2023-12".into();
    revised.calendar.offset_minutes = 480;
    revised.reason = "recorded correction".into();
    let p1 = l
        .prepare_meeting_plan_revision(&first.id, revised.clone(), now + 1)
        .unwrap();
    let p2 = l
        .prepare_meeting_plan_revision(&first.id, revised.clone(), now + 1)
        .unwrap();
    assert!(l.finish_meeting(&p1, false, now + 2).unwrap().is_none());
    let p1 = l
        .prepare_meeting_plan_revision(&first.id, revised.clone(), now + 2)
        .unwrap();
    let m::Fact::Plan(second) = l.finish_meeting(&p1, true, now + 3).unwrap().unwrap() else {
        panic!("plan")
    };
    assert!(l.finish_meeting(&p2, true, now + 4).is_err());
    let v = l.meeting_view(None, None, now + 4).unwrap();
    assert_eq!(v.selection.unwrap().plan_id, second.id);
    assert_eq!(
        v.plan_states
            .iter()
            .find(|s| s.plan_id == first.id)
            .unwrap()
            .status,
        "superseded"
    );
    assert_eq!(
        v.plan_states
            .iter()
            .find(|s| s.plan_id == second.id)
            .unwrap()
            .version,
        2
    );
    assert_eq!(serde_json::to_vec(&v.plans[0]).unwrap(), original);
    assert_eq!(
        l.meeting_view(Some(&first.id), Some(0), now + 4)
            .unwrap()
            .selection
            .unwrap()
            .candidates
            .iter()
            .map(|c| c.id.clone())
            .collect::<Vec<_>>(),
        ids
    );
    assert!(
        l.prepare_meeting_plan_revision(&first.id, draft.clone(), now + 5)
            .is_err()
    );
    assert!(l.prepare_meeting_plan(draft.clone(), now + 5).is_err());
    let mut usd = draft.clone();
    usd.currency = "USD".into();
    let up = l.prepare_meeting_plan(usd.clone(), now + 5).unwrap();
    let m::Fact::Plan(other) = l.finish_meeting(&up, true, now + 6).unwrap().unwrap() else {
        panic!("plan")
    };
    assert!(
        l.prepare_meeting_plan_revision(&second.id, usd, now + 7)
            .is_err()
    );
    let cp = l
        .prepare_meeting_plan_cancel(
            &second.id,
            "no longer follow current schedule".into(),
            now + 7,
        )
        .unwrap();
    assert!(l.finish_meeting(&cp, false, now + 8).unwrap().is_none());
    let cp = l
        .prepare_meeting_plan_cancel(&second.id, "cancel with history".into(), now + 8)
        .unwrap();
    l.finish_meeting(&cp, true, now + 9).unwrap();
    let v = l.meeting_view(Some(&second.id), Some(0), now + 10).unwrap();
    let state = v
        .plan_states
        .iter()
        .find(|s| s.plan_id == second.id)
        .unwrap();
    assert_eq!(state.status, "cancelled");
    let cancel_id = state.head.clone();
    assert!(
        l.prepare_meeting_plan_cancel(&cancel_id, "duplicate".into(), now + 11)
            .is_err()
    );
    let duplicate = l.prepare_meeting_plan(draft.clone(), now + 11).unwrap();
    let m::Fact::Plan(replacement) = l
        .finish_meeting(&duplicate, true, now + 12)
        .unwrap()
        .unwrap()
    else {
        panic!("plan")
    };
    assert!(
        l.prepare_meeting_plan_revision(&cancel_id, revised.clone(), now + 13)
            .is_err()
    );
    let cp = l
        .prepare_meeting_plan_cancel(
            &replacement.id,
            "allow original chain restoration".into(),
            now + 13,
        )
        .unwrap();
    l.finish_meeting(&cp, true, now + 14).unwrap();
    let rp = l
        .prepare_meeting_plan_revision(&cancel_id, revised, now + 15)
        .unwrap();
    let m::Fact::Plan(restored) = l.finish_meeting(&rp, true, now + 16).unwrap().unwrap() else {
        panic!("plan")
    };
    let v = l
        .meeting_view(Some(&restored.id), Some(0), now + 17)
        .unwrap();
    let state = v
        .plan_states
        .iter()
        .find(|s| s.plan_id == restored.id)
        .unwrap();
    assert_eq!(state.status, "active");
    assert_eq!(state.version, 4);
    assert_eq!(state.root, first.id);
    assert_eq!(serde_json::to_vec(&v.plans[0]).unwrap(), original);
    let stale = l
        .prepare_meeting_plan_cancel(&restored.id, "expired cancel".into(), now + 18)
        .unwrap();
    assert!(l.finish_meeting(&stale, true, now + 300019).is_err());
    let expected = serde_json::to_value(
        l.meeting_view(Some(&restored.id), Some(0), now + 19)
            .unwrap(),
    )
    .unwrap();
    let backup = l.backup_finance(&root.path().join("backup")).unwrap();
    let code = l.reveal_recovery(&backup.id).unwrap();
    let (pending, pv) = nanfeng_storage::financial_recovery::prepare(
        &root.path().join("recovered"),
        &grant,
        &std::fs::read(backup.package_path).unwrap(),
        &code,
        now + 20,
    )
    .unwrap();
    let (mut copy, _) = pending
        .confirm(&pv.token, &grant, keys.clone(), now + 21)
        .unwrap();
    assert_eq!(
        serde_json::to_value(
            copy.meeting_view(Some(&restored.id), Some(0), now + 19)
                .unwrap()
        )
        .unwrap(),
        expected
    );
    assert!(
        copy.prepare_meeting_plan_cancel(&restored.id, "readonly".into(), now + 22)
            .is_err()
    );
    assert!(
        copy.prepare_meeting_plan_revision(&restored.id, draft, now + 22)
            .is_err()
    );
    drop(copy);
    drop(l);
    let mut l = Ledger::open_identity(&parent, keys, &grant).unwrap();
    assert_eq!(
        serde_json::to_value(
            l.meeting_view(Some(&restored.id), Some(0), now + 19)
                .unwrap()
        )
        .unwrap(),
        expected
    );
    assert!(l.meeting_view(Some(&other.id), None, now + 19).is_ok());
}

#[test]
fn meeting_m35_to_m36_preserves_all_columns_and_immutable_guards() {
    use nanfeng_storage::{
        research::meeting_calendar as m,
        vault::{DatabaseKey, EncryptedDatabase, Migration},
    };
    let root = tempfile::tempdir().unwrap();
    let key = DatabaseKey::from_bytes([91; 32]);
    let mut db = EncryptedDatabase::create(&root.path().join("migration.db"), Some(&key)).unwrap();
    let mut catalog: Vec<_> = (1..35)
        .map(|version| Migration {
            version,
            name: "isolated prior placeholder",
            sql: "",
        })
        .collect();
    catalog.push(Migration {
        version: 35,
        name: "identity calendar meeting associations",
        sql: m::SCHEMA,
    });
    db.migrate(&catalog).unwrap();
    db.write(|tx|{tx.execute("INSERT INTO meeting_calendars(rowid,id,owner,root,version,schedule_key,body,sha256) VALUES(7,'p','owner','p',0,'key',?1,'hash-p'),(19,'a','owner','candidate',1,NULL,?2,'hash-a')",rusqlite::params![vec![0u8,13,10,255],b"original opaque archive".to_vec()])?;Ok(())}).unwrap();
    fn rows(
        db: &EncryptedDatabase,
    ) -> Vec<(
        i64,
        String,
        String,
        String,
        u32,
        Option<String>,
        Vec<u8>,
        String,
    )> {
        db.read(|cn|cn.prepare("SELECT rowid,id,owner,root,version,schedule_key,body,sha256 FROM meeting_calendars ORDER BY rowid")?.query_map([],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?,r.get(6)?,r.get(7)?)))?.collect()).unwrap()
    }
    let before = rows(&db);
    catalog.push(Migration {
        version: 36,
        name: "identity calendar plan lifecycle",
        sql: m::LIFECYCLE_SCHEMA,
    });
    db.migrate(&catalog).unwrap();
    assert_eq!(rows(&db), before);
    db.write(|tx| {
        tx.execute(
            "INSERT INTO meeting_calendars VALUES('next','owner','p',1,'key',X'01','new-hash')",
            [],
        )?;
        Ok(())
    })
    .unwrap();
    for sql in [
        "UPDATE meeting_calendars SET sha256='changed' WHERE id='p'",
        "DELETE FROM meeting_calendars WHERE id='p'",
        "INSERT OR REPLACE INTO meeting_calendars VALUES('p','owner','p',0,'key',X'01','bad')",
        "INSERT INTO meeting_calendars VALUES('duplicate','owner','p',1,NULL,X'01','bad')",
    ] {
        assert!(
            db.write(|tx| {
                tx.execute(sql, [])?;
                Ok(())
            })
            .is_err()
        );
    }
    assert_eq!(&rows(&db)[..2], before.as_slice());
    drop(db);
    let db = EncryptedDatabase::open(&root.path().join("migration.db"), Some(&key)).unwrap();
    assert_eq!(&rows(&db)[..2], before.as_slice());
}
