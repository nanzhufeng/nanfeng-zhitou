use nanfeng_core::research::reviews::*;
#[test]
fn ended_history_does_not_exhaust_future_action_capacity() {
    let mut prior = body();
    prior.actions = (0..32)
        .map(|n| {
            let mut a = prior.actions[0].clone();
            a.id = format!("{n:032x}");
            a
        })
        .collect();
    assert!(validate(&prior, None).is_ok());
    let mut next = prior.clone();
    next.actions[0].state = State::Completed;
    next.actions[0].outcome = "Reviewed original evidence".into();
    let mut added = prior.actions[0].clone();
    added.id = format!("{:032x}", 32);
    next.actions.push(added);
    assert_eq!(next.actions.len(), 33);
    assert!(validate(&next, Some(&prior)).is_ok());
    next.actions[0] = prior.actions[0].clone();
    assert!(validate(&next, Some(&prior)).is_err());
}
#[test]
fn deletion_duplicate_id_and_terminal_rewrite_are_rejected() {
    let original = body();
    let mut x = original.clone();
    x.actions.clear();
    assert!(validate(&x, Some(&original)).is_err());
    x = original.clone();
    x.actions.push(x.actions[0].clone());
    assert!(validate(&x, None).is_err());
    x = original.clone();
    x.actions[0].state = State::Abandoned;
    x.actions[0].outcome = "Evidence unavailable; keep original target".into();
    assert!(validate(&x, Some(&original)).is_ok());
    let mut y = x.clone();
    y.actions[0].outcome = "overwrite".into();
    assert!(validate(&y, Some(&x)).is_err());
}
fn body() -> Body {
    Body {
        title: "Two-year investment review".into(),
        original_judgment: "Compare original thesis without hindsight".into(),
        observed_result: "Use frozen31, not transfers as gain".into(),
        discipline_and_risks: "Assess stated position discipline".into(),
        alternative_explanation: "Price alone does not prove judgment".into(),
        data_gaps: "Contribution and execution linkage unavailable".into(),
        actions: vec![Action {
            id: "11111111111111111111111111111111".into(),
            text: "Check original risk against next report".into(),
            due_ms: 200,
            state: State::Planned,
            outcome: String::new(),
        }],
        revision_reason: "initial human review".into(),
    }
}
#[test]
fn action_completion_keeps_original_target_and_requires_outcome() {
    let original = body();
    assert!(validate(&original, None).is_ok());
    let mut updated = original.clone();
    updated.actions[0].state = State::Completed;
    assert!(validate(&updated, Some(&original)).is_err());
    updated.actions[0].outcome = "Inspected the stated metric in original evidence".into();
    assert!(validate(&updated, Some(&original)).is_ok());
    updated.actions[0].due_ms = 201;
    assert!(validate(&updated, Some(&original)).is_err());
    assert_eq!(original.actions[0].state, State::Planned);
}
