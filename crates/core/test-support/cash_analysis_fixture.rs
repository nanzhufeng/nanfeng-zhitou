// Synthetic algebraic golden sample shared by core and storage contracts.
use nanfeng_core::{cash_analysis::*, cash_projection::*, events::*};
fn id(n: u32) -> String {
    format!("{n:032x}")
}
fn source(n: u32) -> Evidence {
    Evidence {
        source: "synthetic-analysis".into(),
        natural_key: id(n),
        version: "1".into(),
        raw: vec![0, 255],
    }
}
fn point(day: i64, order: u32) -> BusinessPoint {
    BusinessPoint {
        effective_ms: day * 86_400_000,
        order,
        order_domain: "confirmed".into(),
    }
}
pub fn fixture() -> (Journal, CashAnalysisSpec) {
    let context = AccountContext {
        owner: id(1),
        account: id(2),
        currency: "USD".into(),
    };
    let mut journal = Journal::new(context.clone()).unwrap();
    for (n, day, amount) in [(10, 364, "100"), (11, 365, "1000"), (12, 730, "210")] {
        let p = point(day, 1);
        journal
            .push(
                NewEvent {
                    id: id(n),
                    evidence: source(n),
                    action: Action::Record {
                        fact: CashFact {
                            amount: amount.parse().unwrap(),
                            currency: "USD".into(),
                            effective_ms: p.effective_ms,
                            order: p.order,
                            order_domain: p.order_domain,
                        },
                    },
                },
                i64::from(n - 9),
                i64::from(100 - n),
            )
            .unwrap();
    }
    let spec = CashAnalysisSpec {
        id: id(90),
        recorded_ms: 100,
        balance: CashBalanceSpec {
            context,
            known_seq: 3,
            from: point(0, 0),
            to: point(730, 2),
            opening: Some(OpeningCash {
                amount: "1000".parse().unwrap(),
                evidence: source(80),
            }),
        },
        flows: vec![
            FlowExplanation {
                event_id: id(10),
                kind: FlowKind::Internal,
                evidence: source(50),
            },
            FlowExplanation {
                event_id: id(11),
                kind: FlowKind::External,
                evidence: source(51),
            },
            FlowExplanation {
                event_id: id(12),
                kind: FlowKind::Internal,
                evidence: source(52),
            },
        ],
        valuations: vec![
            ValuationPoint {
                id: id(60),
                role: ValuationRole::Opening,
                at: point(0, 0),
                value: "1000".parse().unwrap(),
                confirmed: true,
                recorded_ms: 100,
                evidence: source(60),
            },
            ValuationPoint {
                id: id(61),
                role: ValuationRole::BeforeFlow { event_id: id(11) },
                at: point(365, 1),
                value: "1100".parse().unwrap(),
                confirmed: true,
                recorded_ms: 100,
                evidence: source(61),
            },
            ValuationPoint {
                id: id(62),
                role: ValuationRole::AfterFlow { event_id: id(11) },
                at: point(365, 1),
                value: "2100".parse().unwrap(),
                confirmed: true,
                recorded_ms: 100,
                evidence: source(62),
            },
            ValuationPoint {
                id: id(63),
                role: ValuationRole::Closing,
                at: point(730, 2),
                value: "2310".parse().unwrap(),
                confirmed: true,
                recorded_ms: 100,
                evidence: source(63),
            },
        ],
    };
    (journal, spec)
}
