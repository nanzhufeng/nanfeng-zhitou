use nanfeng_core::{
    cash_projection::BusinessPoint,
    decimal::DecimalValue,
    events::{AccountContext, Action, CashFact, Evidence, Journal, NewEvent},
    liabilities::{
        project, LiabilityAction, LiabilityEvent, LiabilityFact, LiabilityHistory, LiabilityKind,
        LiabilitySpec,
    },
    liability_cash_reconciliation::{
        reconcile, BindingAction, BindingEvent, ReconciliationError, Status,
    },
};

fn id(value: u32) -> String {
    format!("{value:032x}")
}
fn context() -> AccountContext {
    AccountContext {
        owner: id(1),
        account: id(2),
        currency: "USD".into(),
    }
}
fn evidence(value: u32) -> Evidence {
    Evidence {
        source: "independent liability cash pairing".into(),
        natural_key: format!("pair-{value}"),
        version: "1".into(),
        raw: format!("synthetic pairing evidence {value}").into_bytes(),
    }
}
fn point(ms: i64, order: u32) -> BusinessPoint {
    BusinessPoint {
        effective_ms: ms,
        order,
        order_domain: "confirmed-liability-sequence".into(),
    }
}
fn liability(value: u32, kind: LiabilityKind, amount: &str, ms: i64) -> LiabilityEvent {
    LiabilityEvent {
        id: id(100 + value),
        context: context(),
        evidence: evidence(value),
        action: LiabilityAction::Record {
            fact: LiabilityFact {
                kind,
                amount: amount.parse().unwrap(),
                at: point(ms, value),
            },
        },
        recorded_ms: ms + 10,
    }
}
fn cash(value: u32, amount: &str, ms: i64) -> NewEvent {
    NewEvent {
        id: id(200 + value),
        evidence: evidence(100 + value),
        action: Action::Record {
            fact: CashFact {
                amount: amount.parse().unwrap(),
                currency: "USD".into(),
                effective_ms: ms,
                order: value,
                order_domain: "confirmed-cash-sequence".into(),
            },
        },
    }
}
fn binding(value: u32, liability_event: &str, cash_root: &str) -> BindingEvent {
    BindingEvent {
        id: id(300 + value),
        context: context(),
        evidence: evidence(200 + value),
        action: BindingAction::Pair {
            liability_event: liability_event.into(),
            cash_root: cash_root.into(),
        },
        recorded_ms: 1_000 + i64::from(value),
    }
}

#[test]
fn exact_pairs_ignore_non_cash_interest_and_surface_cash_revisions() {
    let borrow = liability(1, LiabilityKind::Borrow, "100", 100);
    let accrual = liability(2, LiabilityKind::InterestAccrual, "5", 200);
    let repay = liability(3, LiabilityKind::PrincipalRepayment, "20", 300);
    let projection = project(
        &[borrow.clone(), accrual, repay.clone()],
        &LiabilitySpec {
            context: context(),
            history: Some(LiabilityHistory {
                flat_at: point(0, 1),
                recorded_ms: 50,
                evidence: evidence(90),
            }),
            to: point(500, u32::MAX),
            known_ms: 2_000,
        },
    )
    .unwrap();
    let mut journal = Journal::new(context()).unwrap();
    let cash_in = journal.push(cash(1, "100", 100), 1, 500).unwrap();
    let cash_out = journal.push(cash(2, "-20", 300), 2, 600).unwrap();
    let bindings = vec![
        binding(1, &borrow.id, &cash_in.root),
        binding(2, &repay.id, &cash_out.root),
    ];

    let exact = reconcile(&projection, &journal, &bindings, i64::MAX, 2_000).unwrap();
    assert_eq!(exact.items.len(), 2);
    assert!(exact.items.iter().all(|item| item.status == Status::Exact));
    assert_eq!(exact.unpaired, 0);

    journal
        .push(
            NewEvent {
                id: id(203),
                evidence: evidence(303),
                action: Action::Revise {
                    target: cash_in.event.id,
                    fact: CashFact {
                        amount: "99".parse::<DecimalValue>().unwrap(),
                        currency: "USD".into(),
                        effective_ms: 100,
                        order: 1,
                        order_domain: "confirmed-cash-sequence".into(),
                    },
                    reason: "corrected bank statement".into(),
                },
            },
            3,
            700,
        )
        .unwrap();
    let changed = reconcile(&projection, &journal, &bindings, i64::MAX, 2_000).unwrap();
    assert_eq!(changed.items[0].status, Status::AmountMismatch);

    let duplicate = binding(3, &repay.id, &cash_in.root);
    assert_eq!(
        reconcile(
            &projection,
            &journal,
            &[bindings[0].clone(), duplicate],
            i64::MAX,
            2_000,
        )
        .unwrap_err(),
        ReconciliationError::DuplicatePair
    );
}
