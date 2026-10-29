fn g17_inbox_wire(r: &Runtime<Keys>, stage: &str) {
    if std::env::var("NF_G17_INBOX_WIRE").as_deref() == Ok("1") {
        println!("G17_INBOX_WIRE_{stage}={}", serde_json::to_string(r.finance_result.as_ref().unwrap()).unwrap());
    }
}

#[test]
fn native_watch_inbox_actual_source_handling_reopen_readonly() {
    use nanfeng_core::{ai_workflow::CostStatus, research::ResearchFact, watch_jobs::*};
    use nanfeng_storage::identity_watch::Command as C;
    let (_temp, mut r, p, jid, _) = seeded_watch_runtime(1);
    let send = |r: &mut Runtime<Keys>, operation| r.act(Request::Finance {
        key: p.key(), access_id: r.access_id.clone(), operation: Box::new(operation),
    });
    let act = |r: &mut Runtime<Keys>, command: C| {
        send(r, crate::ledger::Request::WatchPrepare { command: Box::new(command) }).unwrap();
        let token = r.watch_pending.as_ref().unwrap().token.clone();
        send(r, crate::ledger::Request::WatchConfirm { token, publish: true, confirmed: true }).unwrap();
    };
    act(&mut r, C::Calendar { job_id: jid.clone(), status: nanfeng_core::market_sessions::MarketSessionStatus::Trading });
    let cycle = |r: &mut Runtime<Keys>| {
        std::thread::sleep(std::time::Duration::from_millis(2));
        act(r, C::Open { job_id: jid.clone() });
        let run_id = r.finance_result.as_ref().unwrap().watch_view.as_ref().unwrap().reports[0].runs.last().unwrap().run.id.clone();
        act(r, C::Begin { job_id: jid.clone(), run_id });
        let attempt_id = r.finance_result.as_ref().unwrap().watch_view.as_ref().unwrap().reports[0].runs.last().unwrap().attempts.last().unwrap().id.clone();
        act(r, C::Finish { job_id: jid.clone(), attempt_id, runtime: RuntimeState::Ready,
            cost: CostStatus::Reported("0".parse().unwrap()), retry_after_ms: None,
            reason: "本人推进本地确定性观察，未执行网络、模型或账务写入".into() });
    };
    cycle(&mut r);
    let initialized = r.finance.as_mut().unwrap().watch_view().unwrap();
    assert_eq!(initialized.reports[0].runs[0].outcome, Some(RunOutcome::Initialized));
    assert!(initialized.reports[0].notifications.is_empty());
    cycle(&mut r);
    assert_eq!(r.finance.as_mut().unwrap().watch_view().unwrap().reports[0].runs[1].outcome, Some(RunOutcome::Unchanged));
    let mut changed = r.finance.as_mut().unwrap().research_view(&nanfeng_storage::identity_research::Selection {
        catalog: initialized.reports[0].job.scope.catalog.clone(), entity: initialized.reports[0].job.scope.entity.clone(),
        thesis_id: "66666666666666666666666666666666".into(), branch: "main".into(),
    }, clock()).unwrap().facts.into_iter().find_map(|f| match f { ResearchFact::Evidence(e) => Some(e), _ => None }).unwrap();
    changed.supersedes = Some(changed.id.clone());
    changed.id = "abababababababababababababababab".into();
    changed.collected_ms = clock();
    changed.title = "本人新归档的合成证据；不代表外部来源已验证".into();
    send(&mut r, crate::ledger::Request::ResearchSave { fact: Box::new(ResearchFact::Evidence(changed.clone())), authorized: true }).unwrap();
    g17_inbox_wire(&r, "source_saved");
    cycle(&mut r);
    send(&mut r, crate::ledger::Request::WatchView).unwrap();
    g17_inbox_wire(&r, "unread");
    let view = r.finance.as_mut().unwrap().watch_view().unwrap();
    let report = &view.reports[0];
    assert_eq!(report.runs[2].outcome, Some(RunOutcome::Changed));
    assert_eq!(report.notifications.len(), 1);
    assert!(!report.network_allowed && !report.ai_dispatch_allowed && !report.financial_write_allowed);
    let notice = report.notifications[0].clone();
    assert_eq!(notice.job_id, jid);
    assert!(notice.local_inbox_only);
    assert_eq!(notice.run_id, report.runs[2].run.id);
    assert_eq!(notice.source_fingerprint, report.runs[2].run.source_fingerprint);
    let original_facts = serde_json::to_vec(&view.facts).unwrap();
    let handle = |kind, until, reason: &str| C::HandleNotification { job_id: jid.clone(), notification_id: notice.id.clone(),
        handling_kind: kind, snoozed_until_ms: until, reason: reason.into() };
    send(&mut r, crate::ledger::Request::WatchPrepare { command: Box::new(handle(NotificationHandlingKind::Acknowledge, None, "")) }).unwrap();
    let token = r.watch_pending.as_ref().unwrap().token.clone();
    assert!(send(&mut r, crate::ledger::Request::WatchConfirm { token, publish: true, confirmed: false }).is_err());
    assert!(r.finance.as_mut().unwrap().watch_view().unwrap().handling.is_empty());
    send(&mut r, crate::ledger::Request::WatchPrepare { command: Box::new(handle(NotificationHandlingKind::Acknowledge, None, "")) }).unwrap();
    g17_inbox_wire(&r, "ack_preview");
    let token = r.watch_pending.as_ref().unwrap().token.clone();
    send(&mut r, crate::ledger::Request::WatchConfirm { token, publish: true, confirmed: true }).unwrap();
    g17_inbox_wire(&r, "acknowledged");
    std::thread::sleep(std::time::Duration::from_millis(2));
    let until = clock() + 1100;
    send(&mut r, crate::ledger::Request::WatchPrepare { command: Box::new(handle(NotificationHandlingKind::Snooze, Some(until), "")) }).unwrap();
    g17_inbox_wire(&r, "snooze_preview");
    let token = r.watch_pending.as_ref().unwrap().token.clone();
    send(&mut r, crate::ledger::Request::WatchConfirm { token, publish: true, confirmed: true }).unwrap();
    g17_inbox_wire(&r, "snoozed");
    assert_eq!(notification_handling_state(&r.finance.as_mut().unwrap().watch_view().unwrap().handling, &notice.id, clock()), NotificationHandlingState::Snoozed);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
    while clock() < until {
        assert!(std::time::Instant::now() < deadline, "延后到期墙钟未在有界期限内推进");
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    send(&mut r, crate::ledger::Request::WatchView).unwrap();
    g17_inbox_wire(&r, "expired");
    assert_eq!(notification_handling_state(&r.finance.as_mut().unwrap().watch_view().unwrap().handling, &notice.id, clock()), NotificationHandlingState::Unread);
    send(&mut r, crate::ledger::Request::WatchPrepare { command: Box::new(handle(NotificationHandlingKind::Close, None, "本人核对原冻结来源后关闭；不改写金融事实")) }).unwrap();
    g17_inbox_wire(&r, "close_preview");
    let token = r.watch_pending.as_ref().unwrap().token.clone();
    send(&mut r, crate::ledger::Request::WatchConfirm { token, publish: true, confirmed: true }).unwrap();
    g17_inbox_wire(&r, "closed");
    let final_view = r.finance.as_mut().unwrap().watch_view().unwrap();
    assert_eq!(serde_json::to_vec(&final_view.facts).unwrap(), original_facts);
    assert_eq!(final_view.handling.len(), 3);
    assert_eq!(final_view.reports[0].notifications[0], notice);
    assert_eq!(notification_handling_state(&final_view.handling, &notice.id, clock()), NotificationHandlingState::Closed);
    assert!(send(&mut r, crate::ledger::Request::WatchPrepare { command: Box::new(handle(NotificationHandlingKind::Acknowledge, None, "")) }).is_err());
    let bytes = serde_json::to_vec(&final_view).unwrap();
    r.lock(); assert!(send(&mut r, crate::ledger::Request::WatchView).is_err());
    r.act(Request::Offline { key: p.key() }).unwrap();
    send(&mut r, crate::ledger::Request::WatchView).unwrap(); g17_inbox_wire(&r, "reopened");
    assert_eq!(serde_json::to_vec(&r.finance.as_mut().unwrap().watch_view().unwrap()).unwrap(), bytes);
    let (raw, code) = g14_absent_backup(&mut r, &p);
    send(&mut r, crate::ledger::Request::RecoveryPrepare { raw, recovery_code: code.to_string() }).unwrap();
    let token = r.finance_result.as_ref().unwrap().recovery_preview.as_ref().unwrap().token.clone();
    send(&mut r, crate::ledger::Request::RecoveryConfirm { token }).unwrap();
    let workspace = r.finance_workspace.clone().unwrap();
    send(&mut r, crate::ledger::Request::WatchView).unwrap(); g17_inbox_wire(&r, "readonly");
    assert!(r.finance_result.as_ref().unwrap().readonly);
    assert_eq!(serde_json::to_vec(&r.finance.as_mut().unwrap().watch_view().unwrap()).unwrap(), bytes);
    assert!(send(&mut r, crate::ledger::Request::WatchPrepare { command: Box::new(handle(NotificationHandlingKind::Snooze, Some(clock()+10000), "")) }).unwrap_err().contains("只读"));
    assert!(send(&mut r, crate::ledger::Request::WatchConfirm { token: "denied".into(), publish: true, confirmed: true }).unwrap_err().contains("只读"));
    r.lock(); assert!(send(&mut r, crate::ledger::Request::WatchView).is_err());
    r.act(Request::Offline { key: p.key() }).unwrap();
    send(&mut r, crate::ledger::Request::RecoveryList).unwrap();
    send(&mut r, crate::ledger::Request::RecoveryOpen { workspace: Some(workspace) }).unwrap();
    send(&mut r, crate::ledger::Request::WatchView).unwrap(); g17_inbox_wire(&r, "readonly_reopened");
    assert!(r.finance_result.as_ref().unwrap().readonly);
    assert_eq!(serde_json::to_vec(&r.finance.as_mut().unwrap().watch_view().unwrap()).unwrap(), bytes);
}
