use nanfeng_core::events::*;
fn id(n: u32) -> String {
    format!("{n:032x}")
}
fn context() -> AccountContext {
    AccountContext {
        owner: id(1),
        account: id(2),
        currency: "USD".into(),
    }
}
fn event(n: u32) -> NewEvent {
    NewEvent {
        id: id(n),
        evidence: Evidence {
            source: "fixture".into(),
            natural_key: format!("{n}"),
            version: "1".into(),
            raw: vec![0, 255],
        },
        action: Action::Record {
            fact: CashFact {
                amount: "0.00000001".parse().unwrap(),
                currency: "USD".into(),
                effective_ms: 100,
                order: n,
                order_domain: "reviewed".into(),
            },
        },
    }
}
#[test]
fn pure_state_machine_rejects_invalid_changes_without_mutating_history() {
    let mut j = Journal::new(context()).unwrap();
    j.push(event(10), 1, 200).unwrap();
    let before = j.records().to_vec();
    let mut wrong = event(11);
    wrong.action = Action::Reverse {
        target: id(99),
        reason: "cancel".into(),
    };
    assert_eq!(j.push(wrong, 2, 200), Err(EventError::InvalidTarget));
    assert_eq!(j.push(event(10), 2, 200), Err(EventError::Duplicate));
    assert_eq!(j.push(event(12), 1, 200), Err(EventError::Corrupt));
    let mut wrong = event(13);
    if let Action::Record { fact } = &mut wrong.action {
        fact.order_domain = "unrelated".into();
    }
    assert_eq!(j.push(wrong, 2, 200), Err(EventError::AmbiguousOrder));
    assert_eq!(j.records(), before);
    j.push(event(14), 2, 199).unwrap();
    assert_eq!(j.active_at(1).unwrap().len(), 1);
    let mut tampered = j.records().to_vec();
    tampered[1].root = id(99);
    assert!(Journal::from_records(context(), tampered).is_err());
}
#[test]
fn boundary_preserves_decimal_and_requires_text_time_and_explicit_order() {
    let e = event(10);
    let mut json = serde_json::to_value(&e).unwrap();
    assert_eq!(json["action"]["fact"]["amount"], "0.00000001");
    assert_eq!(json["action"]["fact"]["effective_ms"], "100");
    json["action"]["fact"]["effective_ms"] = 100.into();
    assert!(serde_json::from_value::<NewEvent>(json).is_err());
    let mut j = Journal::new(context()).unwrap();
    let mut zero = e.clone();
    if let Action::Record { fact } = &mut zero.action {
        fact.order = 0;
    }
    assert_eq!(j.push(zero, 1, 200), Err(EventError::Invalid));
    let mut wrong = e;
    if let Action::Record { fact } = &mut wrong.action {
        fact.currency = "EUR".into();
    }
    assert_eq!(j.push(wrong, 1, 200), Err(EventError::Invalid));
}
