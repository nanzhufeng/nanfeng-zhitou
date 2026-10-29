use nanfeng_core::{
    cash_projection::BusinessPoint,
    events::{AccountContext, Evidence},
    liabilities::{
        project, LiabilityAction, LiabilityEvent, LiabilityFact, LiabilityHistory, LiabilityKind,
        LiabilitySpec, ProjectionError,
    },
};

const DAY: i64 = 86_400_000;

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

fn evidence(n: u32) -> Evidence {
    Evidence {
        source: "independent liability golden".into(),
        natural_key: format!("liability-{n}"),
        version: "1".into(),
        raw: format!("synthetic liability evidence {n}").into_bytes(),
    }
}

fn fact(n: u32, kind: LiabilityKind, amount: &str, day: i64, order: u32) -> LiabilityEvent {
    LiabilityEvent {
        id: id(100 + n),
        context: context(),
        evidence: evidence(n),
        action: LiabilityAction::Record {
            fact: LiabilityFact {
                kind,
                amount: amount.parse().unwrap(),
                at: BusinessPoint {
                    effective_ms: day * DAY,
                    order,
                    order_domain: "confirmed-liability-sequence".into(),
                },
            },
        },
        recorded_ms: day * DAY + 100,
    }
}

fn reversal(n: u32, target: &LiabilityEvent, recorded_ms: i64) -> LiabilityEvent {
    LiabilityEvent {
        id: id(100 + n),
        context: context(),
        evidence: evidence(n),
        action: LiabilityAction::Reverse {
            target: target.id.clone(),
            reason: "late corrected liability evidence".into(),
        },
        recorded_ms,
    }
}

fn spec(known_ms: i64) -> LiabilitySpec {
    LiabilitySpec {
        context: context(),
        history: Some(LiabilityHistory {
            flat_at: BusinessPoint {
                effective_ms: 0,
                order: 0,
                order_domain: "confirmed-liability-sequence".into(),
            },
            recorded_ms: 50,
            evidence: evidence(90),
        }),
        to: BusinessPoint {
            effective_ms: 60 * DAY,
            order: u32::MAX,
            order_domain: "confirmed-liability-sequence".into(),
        },
        known_ms,
    }
}

#[test]
fn principal_interest_and_cash_effect_use_independent_exact_goldens() {
    let events = vec![
        fact(1, LiabilityKind::Borrow, "1000", 1, 1),
        fact(2, LiabilityKind::InterestAccrual, "30", 30, 1),
        fact(3, LiabilityKind::InterestPayment, "10", 40, 1),
        fact(4, LiabilityKind::PrincipalRepayment, "250", 50, 1),
    ];
    let report = project(&events, &spec(70 * DAY)).unwrap();

    assert_eq!(report.outstanding_principal.to_string(), "750");
    assert_eq!(report.accrued_interest.to_string(), "20");
    assert_eq!(report.interest_expense.to_string(), "30");
    assert_eq!(report.cash_effect.to_string(), "740");
    assert_eq!(report.steps.len(), 4);
    assert_eq!(report.steps[0].cash_effect.to_string(), "1000");
    assert_eq!(report.steps[1].cash_effect.to_string(), "0");
    assert_eq!(report.steps[2].cash_effect.to_string(), "-10");
    assert_eq!(report.steps[3].cash_effect.to_string(), "-250");
}

#[test]
fn late_reversal_changes_current_knowledge_but_not_the_old_prefix() {
    let original = fact(2, LiabilityKind::InterestAccrual, "30", 30, 1);
    let mut replacement = fact(4, LiabilityKind::InterestAccrual, "25", 30, 1);
    replacement.recorded_ms = 45 * DAY + 2;
    let events = vec![
        fact(1, LiabilityKind::Borrow, "1000", 1, 1),
        original.clone(),
        reversal(3, &original, 45 * DAY + 1),
        replacement,
    ];

    let old = project(&events, &spec(40 * DAY)).unwrap();
    let current = project(&events, &spec(70 * DAY)).unwrap();
    assert_eq!(old.accrued_interest.to_string(), "30");
    assert_eq!(current.accrued_interest.to_string(), "25");
    assert_eq!(
        old.steps
            .iter()
            .map(|step| step.event_id.clone())
            .collect::<Vec<_>>(),
        vec![id(101), id(102)]
    );
    assert_eq!(
        current
            .steps
            .iter()
            .map(|step| step.event_id.clone())
            .collect::<Vec<_>>(),
        vec![id(101), id(104)]
    );
}

#[test]
fn missing_history_overpayment_and_ambiguous_order_fail_closed() {
    let borrow = fact(1, LiabilityKind::Borrow, "100", 1, 1);

    let mut missing = spec(70 * DAY);
    missing.history = None;
    assert_eq!(
        project(std::slice::from_ref(&borrow), &missing).unwrap_err(),
        ProjectionError::MissingHistory
    );

    let repay = fact(2, LiabilityKind::PrincipalRepayment, "101", 2, 1);
    assert_eq!(
        project(&[borrow.clone(), repay], &spec(70 * DAY)).unwrap_err(),
        ProjectionError::PrincipalUnderflow
    );

    let interest_payment = fact(3, LiabilityKind::InterestPayment, "1", 2, 1);
    assert_eq!(
        project(&[borrow.clone(), interest_payment], &spec(70 * DAY)).unwrap_err(),
        ProjectionError::InterestUnderflow
    );

    let mut ambiguous = fact(4, LiabilityKind::InterestAccrual, "1", 1, 2);
    if let LiabilityAction::Record { fact } = &mut ambiguous.action {
        fact.at.order_domain = "unreconciled-source-sequence".into();
    }
    assert_eq!(
        project(&[borrow, ambiguous], &spec(70 * DAY)).unwrap_err(),
        ProjectionError::AmbiguousOrder
    );
}
