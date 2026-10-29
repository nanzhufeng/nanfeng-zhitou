#![allow(dead_code)]
#[path = "fx_reporting_fixture.rs"]
mod fx;
pub use fx::{DAY, id};
use nanfeng_core::{
    accounts::{Account, AccountState, Currency},
    cash_analysis::{CashAnalysisSpec, ValuationPoint, ValuationRole},
    cash_projection::{BusinessPoint, CashBalanceSpec, OpeningCash},
    events::{AccountContext, Evidence, Journal},
    fx_reporting::{
        self, CashFacts, FxInputs, FxReport, FxReportInputs, FxReportRequest, ReturnReference,
    },
    market_intake::{self, MarketActor, WireObservation},
    market_sessions,
    portfolio_aggregation::*,
    portfolio_projection::{self, ProjectionActor, ProjectionSnapshot},
    strict_returns::{self, CapitalRegime, StrictReturnSpec},
};
pub const FROM: i64 = 4 * DAY;
pub const END: i64 = 369 * DAY + 250;
pub const KNOWN: i64 = 369 * DAY + 1000;
pub fn evidence(n: u32) -> Evidence {
    Evidence {
        source: "synthetic-account-portfolio".into(),
        natural_key: id(n),
        version: "v1".into(),
        raw: format!("synthetic account evidence {n}").into_bytes(),
    }
}
pub fn point(at: i64) -> BusinessPoint {
    BusinessPoint {
        effective_ms: at,
        order: 0,
        order_domain: "confirmed".into(),
    }
}
pub fn book(n: u32) -> nanfeng_core::securities::IdentitySnapshot {
    fx::book(400000 + 100000 * n, if n == 0 { "USD" } else { "EUR" })
}
pub fn context(n: u32) -> AccountContext {
    AccountContext {
        owner: id(15000),
        account: id(416001 + 100000 * n),
        currency: if n == 0 { "USD" } else { "EUR" }.into(),
    }
}
pub fn holding(n: u32) -> ProjectionSnapshot {
    let offset = 400000 + 100000 * n;
    let c = context(n);
    let mut p = fx::holding(offset, &c.currency);
    let shift = 368 * DAY;
    let q = &mut p.command.request;
    q.business_ms += shift;
    q.known_ms += shift;
    let h = q.history.as_mut().unwrap();
    h.flat_at_ms += shift;
    h.no_actions_through_ms += shift;
    h.recorded_ms += shift;
    let mut i = p.report.inputs;
    for t in &mut i.trades {
        t.trade_ms += shift;
        t.settlement_ms += shift;
        t.recorded_ms += shift;
    }
    let mut m = i.market.take().unwrap();
    let mut records = vec![];
    for old in m.view.records {
        let mut r = old.request;
        r.received_ms += shift;
        r.market_date = market_sessions::market_date_at(r.received_ms, 0).unwrap();
        r.source.from_ms += shift;
        r.source.to_ms += shift;
        let mut w: WireObservation = serde_json::from_slice(&old.raw).unwrap();
        match &mut w {
            WireObservation::Quote { effective_ms, .. }
            | WireObservation::Session { effective_ms, .. } => *effective_ms += shift,
            _ => unreachable!(),
        };
        records.push(market_intake::ingest(&r, &serde_json::to_vec(&w).unwrap()).unwrap());
    }
    m.command.query.target_ms += shift;
    m.command.query.known_at_ms += shift;
    m.command.query.market_date =
        market_sessions::market_date_at(m.command.query.target_ms, 0).unwrap();
    m.command.confirmed_ms += shift;
    m.command.expected_fingerprint = market_intake::preview(&records, &book(n), &m.command.query)
        .unwrap()
        .input_fingerprint;
    i.market = Some(
        market_intake::confirm(
            &records,
            &book(n),
            &m.command,
            &MarketActor::Human { user_id: id(15000) },
        )
        .unwrap(),
    );
    p.command.confirmed_ms += shift;
    p.command.expected_fingerprint = portfolio_projection::replay(&p.command.request, &i)
        .unwrap()
        .input_fingerprint;
    portfolio_projection::confirm(
        &i,
        &p.command,
        &ProjectionActor::Human { user_id: id(15000) },
    )
    .unwrap()
}
pub fn fx() -> FxInputs {
    let mut rates = vec![];
    let mut contexts = vec![];
    for (n, at, value) in [(31301, FROM, "1"), (31302, 369 * DAY + 200, "0.9")] {
        let r = fx::rate(n, at, value);
        contexts.push(fx::context(&r, n + 10));
        rates.push(r);
    }
    FxInputs { rates, contexts }
}
pub fn cash(n: u32) -> CashBalanceSpec {
    CashBalanceSpec {
        context: context(n),
        known_seq: 0,
        from: point(FROM),
        to: point(END),
        opening: Some(OpeningCash {
            amount: if n == 0 { "100" } else { "500" }.parse().unwrap(),
            evidence: evidence(31100 + n),
        }),
    }
}
pub fn returns(n: u32) -> strict_returns::StrictReturnReport {
    let c = context(n);
    let b = cash(n);
    let spec = StrictReturnSpec {
        analysis: CashAnalysisSpec {
            id: id(31201 + n),
            recorded_ms: 369 * DAY + 800,
            balance: b,
            flows: vec![],
            valuations: [
                (
                    ValuationRole::Opening,
                    FROM,
                    if n == 0 { "1800" } else { "2000" },
                ),
                (
                    ValuationRole::Closing,
                    END,
                    if n == 0 { "1975" } else { "2375" },
                ),
            ]
            .into_iter()
            .enumerate()
            .map(|(x, (role, at, value))| ValuationPoint {
                id: id(31210 + 10 * n + x as u32),
                role,
                at: point(at),
                value: value.parse().unwrap(),
                confirmed: true,
                recorded_ms: 369 * DAY + 800,
                evidence: evidence(31210 + 10 * n + x as u32),
            })
            .collect(),
        },
        capital_regime: CapitalRegime::LongOnlyUnlevered,
        valuation_currency: c.currency.clone(),
        report_currency: c.currency.clone(),
        fees_taxes_in_values_confirmed: true,
    };
    strict_returns::analyze(&Journal::new(c).unwrap(), &spec).unwrap()
}
pub fn account_report(n: u32) -> FxReport {
    let h = holding(n);
    let r = returns(n);
    let q = FxReportRequest {
        owner: id(15000),
        report_currency: "EUR".into(),
        at_ms: END,
        known_ms: KNOWN,
        max_fx_age_ms: 1000,
        holding_snapshots: vec![h.command.id.clone()],
        action_market_value_bindings: vec![],
        cash: vec![cash(n)],
        returns: vec![ReturnReference {
            context: context(n),
            report_id: r.spec.analysis.id.clone(),
        }],
        paths: vec![],
    };
    fx_reporting::report(
        &q,
        &FxReportInputs {
            holdings: vec![h],
            action_market_values: vec![],
            cash: vec![CashFacts {
                spec: cash(n),
                records: vec![],
            }],
            returns: vec![r],
            fx: fx(),
        },
    )
    .unwrap()
}
pub fn member(n: u32) -> MemberSelection {
    MemberSelection {
        context: context(n),
        fx_snapshot_id: id(31001 + n),
        holdings_complete: true,
        evidence: "Human reviewed complete synthetic account holdings, cash and return scope"
            .into(),
    }
}
pub fn request() -> AggregateRequest {
    AggregateRequest {
        owner: id(15000),
        report_currency: "EUR".into(),
        from_ms: FROM,
        at_ms: END,
        known_ms: KNOWN,
        max_fx_age_ms: 1000,
        members: vec![member(0), member(1)],
        boundary: TransferBoundary::NoInternalTransfers {
            evidence: "synthetic account set has no cross-account transfers".into(),
        },
    }
}
pub fn inputs() -> AggregateInputs {
    AggregateInputs {
        fx: fx(),
        members: (0..2)
            .map(|n| AccountInput {
                selection: member(n),
                account: Some(Account {
                    owner: id(15000),
                    id: context(n).account,
                    currency: context(n).currency.clone(),
                    state: AccountState::Active,
                    revision: 2,
                    currency_revision: 2,
                    changed_ms: 100,
                }),
                currency: Some(Currency {
                    owner: id(15000),
                    code: context(n).currency,
                    minor_unit: 2,
                    enabled: true,
                    revision: 2,
                    changed_ms: 100,
                }),
                snapshot: Some(AccountSnapshot {
                    id: id(31001 + n),
                    confirmed_ms: KNOWN + 1,
                    report: account_report(n),
                }),
                source_issues: vec![],
            })
            .collect(),
    }
}
