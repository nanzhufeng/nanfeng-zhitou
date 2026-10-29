#[test]
fn native_calendar_meeting_history_privacy() { calendar_readback_privacy("meeting"); }
#[test]
fn native_calendar_sell_history_privacy() { calendar_readback_privacy("sell"); }
#[test]
fn native_calendar_execution_history_privacy() { calendar_readback_privacy("link"); }

fn calendar_readback_privacy(kind: &str) {
    use crate::ledger::Request as F;
    use nanfeng_core::research::{bytes_hash, meeting_calendar as c};
    use nanfeng_storage::research::meeting_calendar as m;
    let (_temp, mut r, p) = runtime();
    r.mode = "offline".into();
    send_finance(&mut r, &p, F::Open { create: true }).unwrap();
    // Original normal partial-sale fixture uses the public decision/link/plan
    // prepare and explicit finish operations; account/trades remain Ledger fixtures.
    let (_, sale_plan) = native_total_return_plan(&mut r, &p);
    let (selection, _) = seed_published_thesis(&mut r, &p);
    let now = clock();
    let account = sale_plan.source.decision.draft.account.clone();
    let decision = sale_plan.draft.decision_id.clone();
    let offset = sale_plan.source.decision.draft.snapshot_policy.market_offset;
    let (_, _, saved) = g12_prepare_and_save_review(&mut r, &p, &account, &decision, now, offset);
    let review = serde_json::to_value(saved.investment_review_frozen.as_ref().unwrap()).unwrap();
    let scope = review["sources"]["returns"]["report"]["draft"]["query"]["summary"]["fund_scope"]["id"].as_str().unwrap();
    send_finance(&mut r, &p, F::MeetingPlanPrepare { draft: Box::new(m::PlanDraft {
        label: "Synthetic monthly sale review".into(), scope_id: scope.into(), currency: "USD".into(),
        calendar: c::Spec { frequency: c::Frequency::Monthly, start_month: "2026-01".into(), offset_minutes: 0 },
        reason: "Monthly review must retain original sale and review sources".into(),
    }) }).unwrap();
    let token = r.meeting_pending.as_ref().unwrap().token.clone();
    send_finance(&mut r, &p, F::MeetingFinish { token, publish: true, confirmed: true }).unwrap();
    r.lock();
    r.act(Request::Offline { key: p.key() }).unwrap();
    send_finance(&mut r, &p, F::Open { create: false }).unwrap();
    let mut normal = serde_json::Map::new();
    for (name, operation) in [
        ("meeting", F::MeetingView { plan_id: None, start: None }),
        ("sell", F::SellFollowupView),
        ("link", F::TypedDecisionView),
        ("review", F::InvestmentReviewView),
        ("research", F::ResearchView { selection: selection.clone() }),
    ] {
        send_finance(&mut r, &p, operation).unwrap();
        normal.insert(name.into(), serde_json::to_value(r.finance_result.as_ref().unwrap()).unwrap());
    }
    assert_eq!(normal["meeting"]["meeting_view"]["plans"].as_array().unwrap().len(), 1);
    assert_eq!(normal["sell"]["sell_followup_view"]["plans"].as_array().unwrap().len(), 1);
    drop(r.finance.take());
    let root = r.finance_root.join(p.key());
    let mut vault = nanfeng_storage::managed::ManagedVault::open(&root, r.keys.clone()).unwrap();
    let read_rows = |vault: &mut nanfeng_storage::managed::ManagedVault<Keys>| {
        vault.database().read(|cn| {
            cn.prepare("SELECT 'research',id,fact_json,fact_sha256 FROM research_facts UNION ALL SELECT 'decision',id,body,sha256 FROM investment_decisions UNION ALL SELECT 'link',id,body,sha256 FROM investment_execution_links UNION ALL SELECT 'review',id,body,sha256 FROM investment_reviews UNION ALL SELECT 'meeting',id,body,sha256 FROM meeting_calendars UNION ALL SELECT 'sell',id,body,sha256 FROM sell_followups ORDER BY 1,2")?
                .query_map([], |row| Ok((row.get::<_,String>(0)?, row.get::<_,String>(1)?, row.get::<_,Vec<u8>>(2)?, row.get::<_,String>(3)?)))?
                .collect::<Result<Vec<_>,_>>()
        }).unwrap()
    };
    let before = read_rows(&mut vault);
    assert_eq!(before.len(), 9);
    let id = "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeef";
    let private = "synthetic-private-calendar-C:/private/token-account";
    let original = before.iter().find(|row| row.0 == kind).unwrap();
    let mut bad: serde_json::Value = serde_json::from_slice(&original.2).unwrap();
    let table = match kind {
        "meeting" => { bad["value"]["id"] = id.into(); bad["value"]["draft"]["calendar"]["frequency"] = private.into(); "meeting_calendars" },
        "sell" => { bad["value"]["id"] = id.into(); bad["value"]["draft"]["body"]["reason"] = private.into(); "sell_followups" },
        "link" => { bad["id"] = id.into(); bad["preview"]["draft"]["kind"]["kind"] = private.into(); "investment_execution_links" },
        _ => unreachable!(),
    };
    let body = serde_json::to_vec(&bad).unwrap();
    let hash = bytes_hash(&body);
    vault.database().write(|tx| {
        let sql = if kind == "link" {
            format!("INSERT INTO {table}(id,owner,decision_id,body,sha256) VALUES(?1,?2,'{decision}',?3,?4)")
        } else {
            format!("INSERT INTO {table}(id,owner,root,version,body,sha256) VALUES(?1,?2,?1,1,?3,?4)")
        };
        tx.execute(&sql, (id, &p.user_id, &body, &hash))?;
        Ok(())
    }).unwrap();
    drop(vault);
    let grant = r.cache.offline(&p.key()).unwrap();
    r.finance = Some(Box::new(nanfeng_storage::ledger_workflow::Ledger::open_identity(&r.finance_root, r.keys.clone(), &grant).unwrap()));
    let direct = match kind { "meeting" => F::MeetingView { plan_id: None, start: None }, "sell" => F::SellFollowupView, _ => F::TypedDecisionView };
    let error = send_finance(&mut r, &p, direct).expect_err("damaged history must be rejected");
    let research_error = send_finance(&mut r, &p, F::ResearchView { selection: selection.clone() }).expect_err("research audit must reject damaged history");
    drop(r.finance.take());
    let mut vault = nanfeng_storage::managed::ManagedVault::open(&root, r.keys.clone()).unwrap();
    let mut after = read_rows(&mut vault);
    let pos = after.iter().position(|row| row.1 == id).unwrap();
    assert_eq!(after.remove(pos), (kind.into(), id.into(), body, hash));
    assert_eq!(after, before, "all nine original facts must retain their complete bytes and hashes");
    if std::env::var("NF_G16_CALENDAR_WIRE").as_deref() == Ok("1") {
        println!("G16_CALENDAR_FEEDBACK={}", serde_json::json!({"kind":kind,"error":error,"researchError":research_error,"normal":normal,"selection":selection,"allOriginalBytesPreserved":true,"badHistoryBytesPreserved":true}));
    }
    for feedback in [&error, &research_error] {
        assert!(!feedback.contains(private), "public {kind} read echoed private input: {feedback}");
        assert!(feedback.contains("行") && feedback.contains("列"), "location missing: {feedback}");
    }
}
