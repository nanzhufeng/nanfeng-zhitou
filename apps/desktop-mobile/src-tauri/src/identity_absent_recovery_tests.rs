#[test]
fn g14_empty_authenticated_backup_request() {
    use crate::ledger::Request as F;
    let (_temp, mut r, p) = runtime();
    r.mode = "offline".into();
    send_finance(&mut r, &p, F::Open { create:true }).unwrap();
    send_finance(&mut r, &p, F::Backup).unwrap();
    let id = r.finance_result.take().unwrap().backup.unwrap().id;
    assert_eq!(r.act(Request::Finance { key:p.key(),access_id:"stale-access".into(),operation:Box::new(F::RevealRecovery {backup_id:id.clone()}) }).unwrap_err(),"IDENTITY_MISMATCH");
    assert_eq!(r.act(Request::Finance { key:"other-owner".into(),access_id:r.access_id.clone(),operation:Box::new(F::RevealRecovery {backup_id:id.clone()}) }).unwrap_err(),"IDENTITY_MISMATCH");
    r.denied.insert(p.key());
    assert_eq!(send_finance(&mut r, &p, F::RevealRecovery {backup_id:id.clone()}).unwrap_err(),"DEVICE_REVOKED");
    r.denied.clear();
    send_finance(&mut r, &p, F::RevealRecovery { backup_id:id.clone() }).unwrap();
    assert!(r.finance_result.take().unwrap().recovery_code.is_some());
    r.lock();
    assert!(send_finance(&mut r, &p, F::RevealRecovery { backup_id:id }).is_err());
}

#[test]
fn g14_selected_backup_without_original_financial_library() {
    let (temp, mut r, p) = runtime();
    r.mode = "offline".into();
    let seed = g14_absent_seed(&mut r, &p);
    let (raw, code) = g14_absent_backup(&mut r, &p);
    let export_ui = std::env::var("NANFENG_G14_SYNTHETIC_UI").ok().as_deref() == Some("1");
    if export_ui {
        // Only this newly-created isolated synthetic root survives for UI input.
        // The package and material never enter stdout or versioned evidence.
        let fixture = temp.path().join("g14-ui-synthetic.json");
        let data = serde_json::json!({"syntheticOnly":true,"raw":raw,"recoveryCode":code.as_str()});
        std::fs::write(&fixture, serde_json::to_vec(&data).unwrap()).unwrap();
    }
    g14_absent_restore(&temp, &mut r, &p, (seed.0, raw, code, seed.1));
    if export_ui {
        r.lock();
        drop(r);
        let root = temp.keep();
        println!("G14_ABSENT_UI_ROOT={}", root.display());
    }
}

#[inline(never)]
fn g14_absent_seed(r: &mut Runtime<Keys>, p: &Profile) -> (std::path::PathBuf, Vec<Box<crate::ledger::Response>>) {
    use crate::ledger::Request as F;
    use nanfeng_core::research::{sell_followup as c, sell_total_return::ComparisonOutcome};
    use nanfeng_storage::research::sell_followup as sf;
    let send = |r: &mut Runtime<Keys>, operation| send_finance(r, &p, operation);
    send(r, F::Open { create: true }).unwrap();
    let original_location = std::path::PathBuf::from(r.finance_location());
    let (plan_id, plan) = native_total_return_plan(r, &p);
    let mut selection = native_total_return_selection(r.finance.as_mut().unwrap(), &plan);
    selection.benchmark = Some(native_total_return_benchmark_selection(r.finance.as_mut().unwrap(), &plan));
    selection.known_ms = plan.dues[0].due_ms + 120;
    let draft = Box::new(sf::ReportDraft {
        price: None, total_return: Some(selection), plan_id, months: 1, parent: None, review_id: None,
        body: c::ReportBody {
            reason_assessment: "Synthetic original cash need".into(),
            information_vs_outcome: "Later price does not judge the original decision".into(),
            short_term_volatility: "One month has limited coverage".into(),
            rule_review: "Retrospective canonical sale association".into(),
            absolute_performance_gap: "Declared synthetic source events only".into(),
            benchmark_performance_gap: "Frozen same-currency endpoints".into(),
            data_gaps: "No real source authenticity asserted".into(),
            revision_reason: "Human confirmed synthetic report".into(),
        },
    });
    send(r, F::SellReportPrepare { draft }).unwrap();
    let token = r.sell_followup_pending.as_ref().unwrap().token.clone();
    send(r, F::SellFollowupFinish { token, publish: true, confirmed: true }).unwrap();
    send(r, F::Accounts).unwrap();
    let accounts = r.finance_result.take().unwrap();
    send(r, F::TypedDecisionView).unwrap();
    let decisions = r.finance_result.take().unwrap();
    send(r, F::SellFollowupView).unwrap();
    let history = r.finance_result.take().unwrap();
    let original_view = history.sell_followup_view.as_ref().unwrap();
    assert_eq!(original_view.plans.len(), 1);
    assert_eq!(original_view.reports.len(), 1);
    let total = original_view.reports[0].sources.total_return.as_ref().unwrap();
    let ComparisonOutcome::Exact { rate_difference, relative_wealth_ratio, .. } = &total.comparison.as_ref().unwrap().result else { panic!("Expected exact frozen comparison") };
    assert_eq!((rate_difference.numerator.as_str(),rate_difference.denominator.as_str()),("1","10"));
    assert_eq!((relative_wealth_ratio.numerator.as_str(),relative_wealth_ratio.denominator.as_str()),("11","10"));
    (original_location, vec![accounts,decisions,history])
}

#[inline(never)]
fn g14_absent_backup(r: &mut Runtime<Keys>, p: &Profile) -> (Vec<u8>, zeroize::Zeroizing<String>) {
    use crate::ledger::Request as F;
    let send = |r: &mut Runtime<Keys>, operation| send_finance(r, p, operation);
    send(r, F::Backup).unwrap();
    let backup = r.finance_result.take().unwrap().backup.unwrap();
    let raw = std::fs::read(&backup.package_path).unwrap();
    send(r, F::RevealRecovery { backup_id: backup.id }).unwrap();
    let recovery_code = zeroize::Zeroizing::new(r.finance_result.take().unwrap().recovery_code.take().unwrap());
    (raw, recovery_code)
}

#[inline(never)]
fn g14_absent_restore(temp: &tempfile::TempDir, mut r: &mut Runtime<Keys>, p: &Profile, seed: (std::path::PathBuf, Vec<u8>, zeroize::Zeroizing<String>, Vec<Box<crate::ledger::Response>>)) {
    use crate::ledger::Request as F;
    let (original_location, raw, recovery_code, mut responses) = seed;
    let history = responses.pop().unwrap();
    let decisions = responses.pop().unwrap();
    let accounts = responses.pop().unwrap();
    let facts = history.sell_followup_view.as_ref().unwrap();
    let history_bytes = serde_json::to_vec(&(&facts.plans,&facts.reports)).unwrap();
    let decisions_bytes = serde_json::to_vec(&decisions.typed_decision_view.as_ref().unwrap().decisions).unwrap();
    let send = |r: &mut Runtime<Keys>, operation| send_finance(r, &p, operation);
    assert!(original_location.starts_with(temp.path()));
    // Release every finance/controller handle, then move only this new TempDir's
    // original library aside. The identity cache and selected encrypted package remain.
    r.lock();
    let held = temp.path().join("original-financial-library-held");
    assert!(!held.exists());
    std::fs::rename(&original_location, &held).unwrap();
    assert!(!original_location.exists());
    r.act(Request::Offline { key: p.key() }).unwrap();
    assert!(send(&mut r, F::Open { create: false }).is_err(), "Missing original must not be silently created");
    assert!(!original_location.exists());
    send(&mut r, F::RecoveryPrepare { raw: raw.clone(), recovery_code: recovery_code.to_string() }).unwrap();
    let preview = r.finance_result.take().unwrap();
    let target = preview.recovery_preview.as_ref().unwrap().target.clone();
    let token = preview.recovery_preview.as_ref().unwrap().token.clone();
    assert!(std::path::Path::new(&target).starts_with(temp.path()));
    assert_ne!(std::path::Path::new(&target), original_location);
    send(&mut r, F::RecoveryConfirm { token }).unwrap();
    let confirmed = r.finance_result.take().unwrap();
    assert!(confirmed.unlocked && confirmed.readonly);
    assert_eq!(confirmed.location, target);
    let workspace = r.finance_workspace.clone().unwrap();
    send(&mut r, F::SellFollowupView).unwrap();
    let restored_history = r.finance_result.take().unwrap();
    let facts = restored_history.sell_followup_view.as_ref().unwrap();
    assert!(serde_json::to_vec(&(&facts.plans,&facts.reports)).unwrap()==history_bytes, "Restored frozen plans/reports differ");
    send(&mut r, F::TypedDecisionView).unwrap();
    let restored_decisions = r.finance_result.take().unwrap();
    assert!(serde_json::to_vec(&restored_decisions.typed_decision_view.as_ref().unwrap().decisions).unwrap()==decisions_bytes, "Restored frozen decisions differ");
    assert!(send(&mut r, F::Backup).unwrap_err().contains("只读"));
    assert!(send(&mut r, F::RevealRecovery {backup_id:"synthetic-missing-id".into()}).unwrap_err().contains("只读"));
    assert!(send(&mut r, F::SellFollowupFinish { token: "synthetic-no-token".into(), publish:true, confirmed:true }).unwrap_err().contains("只读"));
    r.lock();
    assert!(send(&mut r, F::SellFollowupView).is_err());
    r.act(Request::Offline { key: p.key() }).unwrap();
    send(&mut r, F::RecoveryList).unwrap();
    let listed = r.finance_result.take().unwrap();
    assert!(listed.recovery_workspaces.iter().any(|w|w.id==workspace && w.location==target));
    send(&mut r, F::RecoveryOpen { workspace:Some(workspace.clone()) }).unwrap();
    let reopened = r.finance_result.take().unwrap();
    assert!(reopened.unlocked && reopened.readonly);
    assert_eq!(reopened.location,target);
    send(&mut r, F::SellFollowupView).unwrap();
    let reopened_history = r.finance_result.take().unwrap();
    let facts = reopened_history.sell_followup_view.as_ref().unwrap();
    assert!(serde_json::to_vec(&(&facts.plans,&facts.reports)).unwrap()==history_bytes, "Reopened frozen plans/reports differ");
    send(&mut r, F::TypedDecisionView).unwrap();
    let reopened_decisions = r.finance_result.take().unwrap();
    assert!(serde_json::to_vec(&reopened_decisions.typed_decision_view.as_ref().unwrap().decisions).unwrap()==decisions_bytes, "Reopened frozen decisions differ");
    assert!(!original_location.exists());
    let wire = [("accounts",&accounts),("decisions",&decisions),("history",&history),("preview",&preview),("confirmed",&confirmed),("restoredHistory",&restored_history),("restoredDecisions",&restored_decisions),("listed",&listed),("reopened",&reopened),("reopenedHistory",&reopened_history),("reopenedDecisions",&reopened_decisions)]
        .into_iter().map(|(k,v)|(k,serde_json::to_string(v).unwrap())).collect::<std::collections::BTreeMap<_,_>>();
    // Neither backup bytes nor recovery material are emitted.
    println!("G14_ABSENT_NATIVE={}",serde_json::json!({"wire":wire,"workspace":workspace,"originalAbsent":true,"restoredBytesPreserved":true,"readonlyWritesRejected":true,"syntheticOnly":true}));
}
