use nanfeng_core::{cash_projection::*, events::*};
fn id(n: u32) -> String {
    format!("{n:032x}")
}
fn evidence(n: u32) -> Evidence {
    Evidence {
        source: "synthetic-cash".into(),
        natural_key: id(n),
        version: "1".into(),
        raw: vec![0, 255, 16, 128],
    }
}
fn context() -> AccountContext {
    AccountContext {
        owner: id(1),
        account: id(2),
        currency: "USD".into(),
    }
}
fn point(time: i64, order: u32) -> BusinessPoint {
    BusinessPoint {
        effective_ms: time,
        order,
        order_domain: "confirmed".into(),
    }
}
fn event(n: u32, amount: &str, time: i64, order: u32) -> NewEvent {
    NewEvent {
        id: id(n),
        evidence: evidence(n),
        action: Action::Record {
            fact: CashFact {
                amount: amount.parse().unwrap(),
                currency: "USD".into(),
                effective_ms: time,
                order,
                order_domain: "confirmed".into(),
            },
        },
    }
}
#[test]
fn explicit_opening_and_business_order_replay_exact_cash_at_known_revision() {
    let mut journal = Journal::new(context()).unwrap();
    journal
        .push(event(10, "0.12345678", 100, 2), 1, 300)
        .unwrap();
    journal.push(event(11, "2", 100, 1), 2, 200).unwrap();
    let spec = CashBalanceSpec {
        context: context(),
        known_seq: 2,
        from: point(0, 0),
        to: point(200, 0),
        opening: Some(OpeningCash {
            amount: "9007199254740993".parse().unwrap(),
            evidence: evidence(90),
        }),
    };
    let result = project_cash(&journal, &spec).unwrap();
    assert_eq!(result.closing.to_string(), "9007199254740995.12345678");
    assert_eq!(
        result
            .steps
            .iter()
            .map(|s| s.event_id.clone())
            .collect::<Vec<_>>(),
        vec![id(11), id(10)]
    );
    let mut correction = event(12, "0.00000001", 100, 2);
    let fact = correction.action.fact().unwrap().clone();
    correction.action = Action::Revise {
        target: id(10),
        fact,
        reason: "synthetic correction".into(),
    };
    journal.push(correction, 3, 100).unwrap();
    assert_eq!(project_cash(&journal, &spec).unwrap(), result);
    let mut revised = spec.clone();
    revised.known_seq = 3;
    assert_eq!(
        project_cash(&journal, &revised)
            .unwrap()
            .closing
            .to_string(),
        "9007199254740995.00000001"
    );
    journal
        .push(
            NewEvent {
                id: id(13),
                evidence: evidence(13),
                action: Action::Reverse {
                    target: id(11),
                    reason: "cancel mistaken fixture".into(),
                },
            },
            4,
            400,
        )
        .unwrap();
    revised.known_seq = 4;
    assert_eq!(
        project_cash(&journal, &revised)
            .unwrap()
            .closing
            .to_string(),
        "9007199254740993.00000001"
    );
}
#[test]
fn unknown_opening_future_knowledge_and_ambiguous_clock_are_not_zero_balances() {
    let mut journal = Journal::new(context()).unwrap();
    journal.push(event(10, "-2", 100, 1), 1, 300).unwrap();
    let mut spec = CashBalanceSpec {
        context: context(),
        known_seq: 1,
        from: point(0, 0),
        to: point(200, 0),
        opening: Some(OpeningCash {
            amount: "1".parse().unwrap(),
            evidence: evidence(90),
        }),
    };
    assert_eq!(
        project_cash(&journal, &spec).unwrap().closing.to_string(),
        "-1"
    );
    spec.known_seq = 2;
    assert!(matches!(
        project_cash(&journal, &spec),
        Err(CashCalculationError::FutureKnowledge)
    ));
    spec.known_seq = 1;
    spec.to = point(100, 1);
    spec.to.order_domain = "different clock".into();
    assert!(project_cash(&journal, &spec).is_err());
    spec.to = point(200, 0);
    spec.opening = None;
    assert!(matches!(
        project_cash(&journal, &spec),
        Err(CashCalculationError::MissingOpening)
    ));
}
#[test]
fn decimal_overflow_or_scale_loss_is_rejected_instead_of_rounded_money() {
    use nanfeng_core::decimal::DecimalValue;
    let maximum: DecimalValue = "79228162514264337593543950335".parse().unwrap();
    assert!(maximum.checked_add_exact("1".parse().unwrap()).is_err());
    assert!(
        maximum
            .checked_add_exact("0.0000000000000000000000000001".parse().unwrap())
            .is_err()
    );
    assert_eq!(maximum.checked_sub_exact(maximum).unwrap().to_string(), "0");
    assert_eq!(
        "0.1"
            .parse::<DecimalValue>()
            .unwrap()
            .checked_add_exact("0.2".parse().unwrap())
            .unwrap()
            .to_string(),
        "0.3"
    );
    let carry: Vec<DecimalValue> = ["79228162514264337593543950334", "0.1", "0.9"]
        .iter()
        .map(|s| s.parse().unwrap())
        .collect();
    assert_eq!(DecimalValue::checked_sum_exact(&carry).unwrap(), maximum);
    let borrow: Vec<DecimalValue> = ["-79228162514264337593543950334", "-0.1", "-0.9"]
        .iter()
        .map(|s| s.parse().unwrap())
        .collect();
    assert_eq!(
        DecimalValue::checked_sum_exact(&borrow)
            .unwrap()
            .to_string(),
        "-79228162514264337593543950335"
    );
    assert!(DecimalValue::checked_sum_exact(&[maximum, maximum]).is_err());
}
