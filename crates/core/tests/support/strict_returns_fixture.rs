#![allow(dead_code)]
use nanfeng_core::{cash_analysis::*, cash_projection::*, events::*, strict_returns::*};
pub const DAY: i64 = 86_400_000;
pub fn id(n: u32) -> String {
    format!("{n:032x}")
}
pub fn evidence(n: u32) -> Evidence {
    Evidence {
        source: "synthetic-strict-return".into(),
        natural_key: id(n),
        version: "v1".into(),
        raw: format!("synthetic {n}").into_bytes(),
    }
}
pub fn point(day: i64, order: u32) -> BusinessPoint {
    BusinessPoint {
        effective_ms: day * DAY,
        order,
        order_domain: "confirmed".into(),
    }
}
pub fn context() -> AccountContext {
    AccountContext {
        owner: id(17000),
        account: id(17001),
        currency: "USD".into(),
    }
}
pub fn event(n: u32, day: i64, amount: &str) -> NewEvent {
    let p = point(day, 1);
    NewEvent {
        id: id(n),
        evidence: evidence(n),
        action: Action::Record {
            fact: CashFact {
                amount: amount.parse().unwrap(),
                currency: "USD".into(),
                effective_ms: p.effective_ms,
                order: p.order,
                order_domain: p.order_domain,
            },
        },
    }
}
pub fn fixture() -> (Journal, StrictReturnSpec) {
    let mut j = Journal::new(context()).unwrap();
    for (n, day, a) in [
        (17100, 364, "100"),
        (17101, 365, "1000"),
        (17102, 730, "210"),
    ] {
        let seq = j.records().len() as i64 + 1;
        j.push(event(n, day, a), seq, day * DAY + 10).unwrap();
    }
    let recorded = 730 * DAY + 20;
    let values = [
        (17200, ValuationRole::Opening, point(0, 0), "1000"),
        (
            17201,
            ValuationRole::BeforeFlow {
                event_id: id(17101),
            },
            point(365, 1),
            "1100",
        ),
        (
            17202,
            ValuationRole::AfterFlow {
                event_id: id(17101),
            },
            point(365, 1),
            "2100",
        ),
        (17203, ValuationRole::Closing, point(730, 2), "2310"),
    ]
    .into_iter()
    .map(|(n, role, at, v)| ValuationPoint {
        id: id(n),
        role,
        at,
        value: v.parse().unwrap(),
        confirmed: true,
        recorded_ms: recorded,
        evidence: evidence(n),
    })
    .collect();
    (
        j,
        StrictReturnSpec {
            analysis: CashAnalysisSpec {
                id: id(17300),
                recorded_ms: recorded,
                balance: CashBalanceSpec {
                    context: context(),
                    known_seq: 3,
                    from: point(0, 0),
                    to: point(730, 2),
                    opening: Some(OpeningCash {
                        amount: "1000".parse().unwrap(),
                        evidence: evidence(17299),
                    }),
                },
                flows: [
                    (17100, FlowKind::Internal),
                    (17101, FlowKind::External),
                    (17102, FlowKind::Internal),
                ]
                .into_iter()
                .map(|(n, kind)| FlowExplanation {
                    event_id: id(n),
                    kind,
                    evidence: evidence(n + 100),
                })
                .collect(),
                valuations: values,
            },
            capital_regime: CapitalRegime::LongOnlyUnlevered,
            valuation_currency: "USD".into(),
            report_currency: "USD".into(),
            fees_taxes_in_values_confirmed: true,
        },
    )
}
