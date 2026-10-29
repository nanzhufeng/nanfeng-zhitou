use nanfeng_core::{
    cash_projection::BusinessPoint,
    events::{AccountContext, Evidence},
    liabilities::{
        resolve_history, LiabilityHistory, LiabilityHistoryAction, LiabilityHistoryEvent,
        ProjectionError,
    },
};

const DAY: i64 = 86_400_000;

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
        source: "independent zero liability history".into(),
        natural_key: format!("history-{value}"),
        version: "1".into(),
        raw: format!("synthetic zero liability evidence {value}").into_bytes(),
    }
}

fn history(day: i64, recorded_ms: i64, value: u32) -> LiabilityHistory {
    LiabilityHistory {
        flat_at: BusinessPoint {
            effective_ms: day * DAY,
            order: 1,
            order_domain: "confirmed-liability-history".into(),
        },
        recorded_ms,
        evidence: evidence(value),
    }
}

fn declare(value: u32, day: i64, recorded_ms: i64) -> LiabilityHistoryEvent {
    LiabilityHistoryEvent {
        id: id(100 + value),
        context: context(),
        evidence: evidence(100 + value),
        action: LiabilityHistoryAction::Declare {
            history: history(day, recorded_ms, value),
        },
        recorded_ms,
    }
}

#[test]
fn zero_history_is_append_only_revisable_and_knowledge_time_aware() {
    let first = declare(1, 1, 10 * DAY);
    let revised = LiabilityHistoryEvent {
        id: id(102),
        context: context(),
        evidence: evidence(102),
        action: LiabilityHistoryAction::Revise {
            target: first.id.clone(),
            history: history(2, 20 * DAY, 2),
            reason: "new statement closes one more historical day".into(),
        },
        recorded_ms: 20 * DAY,
    };
    let withdrawn = LiabilityHistoryEvent {
        id: id(103),
        context: context(),
        evidence: evidence(103),
        action: LiabilityHistoryAction::Withdraw {
            target: revised.id.clone(),
            reason: "statement was issued for the wrong account".into(),
        },
        recorded_ms: 30 * DAY,
    };

    assert_eq!(
        resolve_history(&[first.clone(), revised.clone()], &context(), 15 * DAY)
            .unwrap()
            .unwrap()
            .flat_at
            .effective_ms,
        DAY
    );
    assert_eq!(
        resolve_history(&[first.clone(), revised.clone()], &context(), 25 * DAY)
            .unwrap()
            .unwrap()
            .flat_at
            .effective_ms,
        2 * DAY
    );
    assert_eq!(
        resolve_history(
            &[first.clone(), revised.clone(), withdrawn],
            &context(),
            35 * DAY
        )
        .unwrap(),
        None
    );

    let invalid_branch = LiabilityHistoryEvent {
        id: id(104),
        context: context(),
        evidence: evidence(104),
        action: LiabilityHistoryAction::Revise {
            target: first.id.clone(),
            history: history(3, 21 * DAY, 3),
            reason: "invalid stale branch".into(),
        },
        recorded_ms: 21 * DAY,
    };
    assert_eq!(
        resolve_history(&[first, revised, invalid_branch], &context(), 25 * DAY).unwrap_err(),
        ProjectionError::InvalidHistoryTarget
    );
}
