#![allow(dead_code)]
#[path = "fx_reporting_fixture.rs"]
mod fx;
pub use fx::{DAY, id};
use nanfeng_core::{
    accounts::{Account, AccountState, Currency},
    cash_analysis::{CashAnalysisSpec, FlowExplanation, FlowKind, ValuationPoint, ValuationRole},
    cash_projection::{BusinessPoint, CashBalanceSpec, OpeningCash},
    events::{AccountContext, Action, CashFact, Evidence, Journal, NewEvent},
    fx_reporting::{self, CashFacts, FxInputs, FxReportInputs, FxReportRequest, ReturnReference},
    portfolio_aggregation::*,
    portfolio_projection::{self, ProjectionActor, ProjectionSnapshot},
    portfolio_returns::*,
    strict_returns::{self, CapitalRegime, StrictReturnSpec},
};
pub const FROM: i64 = 4 * DAY;
pub const MID: i64 = 369 * DAY + 100;
pub const LATE: i64 = MID + DAY;
pub const END: i64 = 734 * DAY + 250;
pub const KNOWN: i64 = 734 * DAY + 1000;
pub fn book(n: u32) -> nanfeng_core::securities::IdentitySnapshot {
    fx::book(600000 + n * 100000, &context(n).currency)
}
pub fn point(at: i64, order: u32) -> BusinessPoint {
    BusinessPoint {
        effective_ms: at,
        order,
        order_domain: "confirmed".into(),
    }
}
pub fn evidence(n: u32) -> Evidence {
    Evidence {
        source: "synthetic-portfolio-return".into(),
        natural_key: id(n),
        version: "v1".into(),
        raw: format!("Human reviewed synthetic evidence {n}").into_bytes(),
    }
}
pub fn context(n: u32) -> AccountContext {
    AccountContext {
        owner: id(15000),
        account: id(616001 + n * 100000),
        currency: if n == 0 { "USD" } else { "EUR" }.into(),
    }
}
pub fn fee_tax_context(n: u32) -> AccountContext {
    let mut value = context(n);
    if n == 1 {
        value.currency = "USD".into();
    }
    value
}
fn replace_text(value: &mut serde_json::Value, from: &str, to: &str) {
    match value {
        serde_json::Value::String(text) if text == from => *text = to.into(),
        serde_json::Value::Array(values) => {
            for value in values {
                replace_text(value, from, to);
            }
        }
        serde_json::Value::Object(values) => {
            for value in values.values_mut() {
                replace_text(value, from, to);
            }
        }
        _ => {}
    }
}
fn replace_json<T: serde::Serialize + serde::de::DeserializeOwned>(
    value: T,
    from: &str,
    to: &str,
) -> T {
    let mut json = serde_json::to_value(value).unwrap();
    replace_text(&mut json, from, to);
    serde_json::from_value(json).unwrap()
}
pub fn holding(n: u32) -> ProjectionSnapshot {
    let mut p = fx::holding(600000 + n * 100000, &context(n).currency);
    let q = &mut p.command.request;
    q.market_snapshot_id = None;
    q.business_ms = END;
    q.known_ms = KNOWN - 500;
    let h = q.history.as_mut().unwrap();
    h.flat_at_ms = FROM;
    h.no_actions_through_ms = END;
    h.recorded_ms = KNOWN - 500;
    let mut i = p.report.inputs;
    i.trades.clear();
    i.actions.clear();
    i.fx.clear();
    i.market = None;
    p.command.confirmed_ms = KNOWN - 400;
    p.command.expected_fingerprint = portfolio_projection::replay(q, &i)
        .unwrap()
        .input_fingerprint;
    portfolio_projection::confirm(
        &i,
        &p.command,
        &ProjectionActor::Human { user_id: id(15000) },
    )
    .unwrap()
}
fn fee_tax_holding(n: u32) -> ProjectionSnapshot {
    if n == 0 {
        return holding(n);
    }
    let mut snapshot = replace_json(holding(n), "EUR", "USD");
    snapshot.command.expected_fingerprint =
        portfolio_projection::replay(&snapshot.command.request, &snapshot.report.inputs)
            .unwrap()
            .input_fingerprint;
    portfolio_projection::confirm(
        &snapshot.report.inputs,
        &snapshot.command,
        &ProjectionActor::Human { user_id: id(15000) },
    )
    .unwrap()
}
pub fn fx(uniform: bool) -> FxInputs {
    let mut rates = vec![];
    let mut contexts = vec![];
    for (n, at, value) in [
        (51201, FROM, "1"),
        (51202, MID, if uniform { "1" } else { "0.9" }),
        (51203, 734 * DAY + 100, "1"),
    ] {
        let mut r = fx::rate(n, at, value);
        r.recorded_ms = if at < 734 * DAY {
            369 * DAY + 2000
        } else {
            734 * DAY + 700
        };
        contexts.push(fx::context(&r, n + 10));
        rates.push(r);
    }
    FxInputs { rates, contexts }
}
pub fn cross_day_fx() -> FxInputs {
    let mut inputs = fx(false);
    let rate = fx::rate(51204, LATE, "0.9");
    inputs.contexts.push(fx::context(&rate, 51214));
    inputs.rates.push(rate);
    inputs
}
pub type EventRow = (u32, i64, u32, String, FlowKind);
pub type ValueRow = (ValuationRole, BusinessPoint, String);
pub fn rows(n: u32, polynomial: Option<(i64, i64)>) -> (String, Vec<EventRow>, Vec<ValueRow>) {
    let before = |e| ValuationRole::BeforeFlow { event_id: id(e) };
    let after = |e| ValuationRole::AfterFlow { event_id: id(e) };
    if let Some((w, d)) = polynomial {
        let mut events = vec![];
        let mut values = vec![(ValuationRole::Opening, point(FROM, 0), "100".into())];
        if n == 0 {
            events = vec![
                (51500, MID - 1, 1, (w + 10).to_string(), FlowKind::Internal),
                (51501, MID, 1, (-(w + 10)).to_string(), FlowKind::External),
                (51502, 734 * DAY + 100, 1, d.to_string(), FlowKind::External),
                (
                    51503,
                    END - 1,
                    1,
                    (-(d + 21)).to_string(),
                    FlowKind::Internal,
                ),
            ];
            values.extend([
                (before(51501), point(MID, 1), (110 + w).to_string()),
                (after(51501), point(MID, 1), "100".into()),
                (before(51502), point(734 * DAY + 100, 1), "100".into()),
                (
                    after(51502),
                    point(734 * DAY + 100, 1),
                    (100 + d).to_string(),
                ),
            ]);
        }
        if n == 1 {
            events.push((51601, MID, 2, "10".into(), FlowKind::External));
            events.push((51602, END - 1, 1, "11".into(), FlowKind::Internal));
            values.extend([
                (before(51601), point(MID, 2), "100".into()),
                (after(51601), point(MID, 2), "110".into()),
            ]);
        }
        values.push((
            ValuationRole::Closing,
            point(END, 0),
            if n == 0 { "79" } else { "121" }.into(),
        ));
        return ("100".into(), events, values);
    }
    if n == 0 {
        (
            "1000".into(),
            vec![
                (51500, MID - 1, 1, "100".into(), FlowKind::Internal),
                (51501, MID, 1, "-100".into(), FlowKind::External),
                (51502, MID, 3, "1000".into(), FlowKind::External),
                (51503, END - 1, 1, "200".into(), FlowKind::Internal),
            ],
            vec![
                (ValuationRole::Opening, point(FROM, 0), "1000".into()),
                (before(51501), point(MID, 1), "1100".into()),
                (after(51501), point(MID, 1), "1000".into()),
                (before(51502), point(MID, 3), "1000".into()),
                (after(51502), point(MID, 3), "2000".into()),
                (ValuationRole::Closing, point(END, 0), "2200".into()),
            ],
        )
    } else {
        (
            "2000".into(),
            vec![
                (51600, MID - 1, 1, "200".into(), FlowKind::Internal),
                (51601, MID, 1, "90".into(), FlowKind::External),
                (51602, END - 1, 1, "130".into(), FlowKind::Internal),
            ],
            vec![
                (ValuationRole::Opening, point(FROM, 0), "2000".into()),
                (before(51601), point(MID, 1), "2200".into()),
                (after(51601), point(MID, 1), "2290".into()),
                (ValuationRole::Closing, point(END, 0), "2420".into()),
            ],
        )
    }
}
pub fn native(n: u32, polynomial: Option<(i64, i64)>) -> (Journal, StrictReturnSpec) {
    let (opening, events, values) = rows(n, polynomial);
    let mut journal = Journal::new(context(n)).unwrap();
    let mut flows = vec![];
    for (event_id, at, order, amount, kind) in events {
        journal
            .push(
                NewEvent {
                    id: id(event_id),
                    evidence: evidence(event_id),
                    action: Action::Record {
                        fact: CashFact {
                            amount: amount.parse().unwrap(),
                            currency: context(n).currency,
                            effective_ms: at,
                            order,
                            order_domain: "confirmed".into(),
                        },
                    },
                },
                journal.records().len() as i64 + 1,
                at + 1,
            )
            .unwrap();
        flows.push(FlowExplanation {
            event_id: id(event_id),
            kind,
            evidence: evidence(event_id + 1000),
        });
    }
    let spec = StrictReturnSpec {
        analysis: CashAnalysisSpec {
            id: id(51101 + n),
            recorded_ms: KNOWN - 200,
            balance: CashBalanceSpec {
                context: context(n),
                known_seq: journal.records().len() as i64,
                from: point(FROM, 0),
                to: point(END, 0),
                opening: Some(OpeningCash {
                    amount: opening.parse().unwrap(),
                    evidence: evidence(51700 + n),
                }),
            },
            flows,
            valuations: values
                .into_iter()
                .enumerate()
                .map(|(x, (role, at, value))| ValuationPoint {
                    id: id(51800 + n * 10 + x as u32),
                    role,
                    at,
                    value: value.parse().unwrap(),
                    confirmed: true,
                    recorded_ms: KNOWN - 200,
                    evidence: evidence(51800 + n * 10 + x as u32),
                })
                .collect(),
        },
        capital_regime: CapitalRegime::LongOnlyUnlevered,
        valuation_currency: context(n).currency.clone(),
        report_currency: context(n).currency,
        fees_taxes_in_values_confirmed: true,
    };
    (journal, spec)
}
pub fn fee_tax_native(n: u32) -> (Journal, StrictReturnSpec) {
    let (source, mut spec) = native(n, None);
    if n != 0 {
        return (source, spec);
    }
    let mut journal = Journal::new(context(n)).unwrap();
    for record in source.records() {
        let mut event = record.event.clone();
        if event.id == id(51501) {
            let Action::Record { fact } = &mut event.action else {
                panic!()
            };
            fact.amount = "-105".parse().unwrap();
        }
        journal.push(event, record.seq, record.recorded_ms).unwrap();
    }
    for value in &mut spec.analysis.valuations {
        let after_fee = value.role == ValuationRole::Closing
            || matches!(&value.role, ValuationRole::AfterFlow { event_id } if event_id == &id(51501))
            || matches!(&value.role, ValuationRole::BeforeFlow { event_id } if event_id == &id(51502))
            || matches!(&value.role, ValuationRole::AfterFlow { event_id } if event_id == &id(51502));
        if after_fee {
            value.value = value.value.checked_sub_exact("5".parse().unwrap()).unwrap();
        }
    }
    (journal, spec)
}
pub fn fee_tax_credit_native() -> (Journal, StrictReturnSpec) {
    let (source, mut spec) = native(1, None);
    let mut context = context(1);
    context.currency = "USD".into();
    let mut journal = Journal::new(context.clone()).unwrap();
    for record in source.records() {
        let mut event = record.event.clone();
        let Action::Record { fact } = &mut event.action else {
            panic!()
        };
        fact.currency = "USD".into();
        if event.id == id(51601) {
            fact.amount = "100".parse().unwrap();
        }
        journal.push(event, record.seq, record.recorded_ms).unwrap();
    }
    spec.analysis.balance.context = context;
    spec.valuation_currency = "USD".into();
    spec.report_currency = "USD".into();
    for value in &mut spec.analysis.valuations {
        if value.role == ValuationRole::Closing
            || matches!(&value.role, ValuationRole::AfterFlow { event_id } if event_id == &id(51601))
        {
            value.value = value
                .value
                .checked_add_exact("10".parse().unwrap())
                .unwrap();
        }
    }
    (journal, spec)
}
pub fn cross_day_native(n: u32) -> (Journal, StrictReturnSpec) {
    let (source, mut spec) = native(n, None);
    if n != 1 {
        return (source, spec);
    }
    let mut journal = Journal::new(context(n)).unwrap();
    for record in source.records() {
        let mut event = record.event.clone();
        let mut recorded_ms = record.recorded_ms;
        if event.id == id(51601) {
            let Action::Record { fact } = &mut event.action else {
                panic!()
            };
            fact.effective_ms = LATE;
            recorded_ms = LATE + 1;
        }
        journal.push(event, record.seq, recorded_ms).unwrap();
    }
    for value in &mut spec.analysis.valuations {
        if matches!(
            &value.role,
            ValuationRole::BeforeFlow { event_id } | ValuationRole::AfterFlow { event_id }
                if event_id == &id(51601)
        ) {
            value.at.effective_ms = LATE;
        }
    }
    (journal, spec)
}
pub fn member(n: u32) -> MemberSelection {
    MemberSelection {
        context: context(n),
        fx_snapshot_id: id(51001 + n),
        holdings_complete: true,
        evidence: "Human reviewed complete synthetic cash-only account".into(),
    }
}
pub fn aggregate_request(polynomial: bool) -> AggregateRequest {
    AggregateRequest {
        owner: id(15000),
        report_currency: "EUR".into(),
        from_ms: FROM,
        at_ms: END,
        known_ms: KNOWN,
        max_fx_age_ms: 1000,
        members: vec![member(0), member(1)],
        boundary: if polynomial {
            TransferBoundary::NoInternalTransfers {
                evidence: "Human confirmed external cash flows only".into(),
            }
        } else {
            TransferBoundary::Unknown
        },
    }
}
pub fn accounts(polynomial: Option<(i64, i64)>) -> AggregateInputs {
    let inputs = (0..2)
        .map(|n| {
            let h = holding(n);
            let (journal, spec) = native(n, polynomial);
            let r = strict_returns::analyze(&journal, &spec).unwrap();
            let q = FxReportRequest {
                owner: id(15000),
                report_currency: "EUR".into(),
                at_ms: END,
                known_ms: KNOWN,
                max_fx_age_ms: 1000,
                holding_snapshots: vec![h.command.id.clone()],
                action_market_value_bindings: vec![],
                cash: vec![spec.analysis.balance.clone()],
                returns: vec![ReturnReference {
                    context: context(n),
                    report_id: spec.analysis.id,
                }],
                paths: vec![],
            };
            let report = fx_reporting::report(
                &q,
                &FxReportInputs {
                    holdings: vec![h],
                    action_market_values: vec![],
                    cash: vec![CashFacts {
                        spec: spec.analysis.balance,
                        records: journal.records().to_vec(),
                    }],
                    returns: vec![r],
                    fx: fx(polynomial.is_some()),
                },
            )
            .unwrap();
            AccountInput {
                selection: member(n),
                account: Some(Account {
                    owner: id(15000),
                    id: context(n).account,
                    currency: context(n).currency,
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
                    id: id(51001 + n),
                    confirmed_ms: KNOWN + 1,
                    report,
                }),
                source_issues: vec![],
            }
        })
        .collect();
    AggregateInputs {
        members: inputs,
        fx: fx(polynomial.is_some()),
    }
}
pub fn fee_tax_accounts() -> AggregateInputs {
    let inputs = (0..2)
        .map(|n| {
            let context = fee_tax_context(n);
            let h = fee_tax_holding(n);
            let (journal, spec) = if n == 0 {
                fee_tax_native(n)
            } else {
                fee_tax_credit_native()
            };
            let r = strict_returns::analyze(&journal, &spec).unwrap();
            let q = FxReportRequest {
                owner: id(15000),
                report_currency: "EUR".into(),
                at_ms: END,
                known_ms: KNOWN,
                max_fx_age_ms: 1000,
                holding_snapshots: vec![h.command.id.clone()],
                action_market_value_bindings: vec![],
                cash: vec![spec.analysis.balance.clone()],
                returns: vec![ReturnReference {
                    context: context.clone(),
                    report_id: spec.analysis.id,
                }],
                paths: vec![],
            };
            let report = fx_reporting::report(
                &q,
                &FxReportInputs {
                    holdings: vec![h],
                    action_market_values: vec![],
                    cash: vec![CashFacts {
                        spec: spec.analysis.balance,
                        records: journal.records().to_vec(),
                    }],
                    returns: vec![r],
                    fx: fx(false),
                },
            )
            .unwrap();
            AccountInput {
                selection: MemberSelection {
                    context: context.clone(),
                    fx_snapshot_id: id(51001 + n),
                    holdings_complete: true,
                    evidence: "Human reviewed complete synthetic cash-only account".into(),
                },
                account: Some(Account {
                    owner: id(15000),
                    id: context.account.clone(),
                    currency: context.currency.clone(),
                    state: AccountState::Active,
                    revision: 2,
                    currency_revision: 2,
                    changed_ms: 100,
                }),
                currency: Some(Currency {
                    owner: id(15000),
                    code: context.currency.clone(),
                    minor_unit: 2,
                    enabled: true,
                    revision: 2,
                    changed_ms: 100,
                }),
                snapshot: Some(AccountSnapshot {
                    id: id(51001 + n),
                    confirmed_ms: KNOWN + 1,
                    report,
                }),
                source_issues: vec![],
            }
        })
        .collect();
    AggregateInputs {
        members: inputs,
        fx: fx(false),
    }
}
pub fn cross_currency_fee_tax_accounts() -> AggregateInputs {
    let inputs = (0..2)
        .map(|n| {
            let context = if n == 0 {
                fee_tax_context(n)
            } else {
                context(n)
            };
            let h = if n == 0 {
                fee_tax_holding(n)
            } else {
                holding(n)
            };
            let (journal, spec) = if n == 0 {
                fee_tax_native(n)
            } else {
                native(n, None)
            };
            let r = strict_returns::analyze(&journal, &spec).unwrap();
            let q = FxReportRequest {
                owner: id(15000),
                report_currency: "EUR".into(),
                at_ms: END,
                known_ms: KNOWN,
                max_fx_age_ms: 1000,
                holding_snapshots: vec![h.command.id.clone()],
                action_market_value_bindings: vec![],
                cash: vec![spec.analysis.balance.clone()],
                returns: vec![ReturnReference {
                    context: context.clone(),
                    report_id: spec.analysis.id,
                }],
                paths: vec![],
            };
            let report = fx_reporting::report(
                &q,
                &FxReportInputs {
                    holdings: vec![h],
                    action_market_values: vec![],
                    cash: vec![CashFacts {
                        spec: spec.analysis.balance,
                        records: journal.records().to_vec(),
                    }],
                    returns: vec![r],
                    fx: fx(false),
                },
            )
            .unwrap();
            AccountInput {
                selection: MemberSelection {
                    context: context.clone(),
                    fx_snapshot_id: id(51001 + n),
                    holdings_complete: true,
                    evidence: "Human reviewed complete synthetic cash-only account".into(),
                },
                account: Some(Account {
                    owner: id(15000),
                    id: context.account.clone(),
                    currency: context.currency.clone(),
                    state: AccountState::Active,
                    revision: 2,
                    currency_revision: 2,
                    changed_ms: 100,
                }),
                currency: Some(Currency {
                    owner: id(15000),
                    code: context.currency.clone(),
                    minor_unit: 2,
                    enabled: true,
                    revision: 2,
                    changed_ms: 100,
                }),
                snapshot: Some(AccountSnapshot {
                    id: id(51001 + n),
                    confirmed_ms: KNOWN + 1,
                    report,
                }),
                source_issues: vec![],
            }
        })
        .collect();
    AggregateInputs {
        members: inputs,
        fx: fx(false),
    }
}
pub fn cross_day_accounts() -> AggregateInputs {
    let inputs = (0..2)
        .map(|n| {
            let h = holding(n);
            let (journal, spec) = cross_day_native(n);
            let r = strict_returns::analyze(&journal, &spec).unwrap();
            let q = FxReportRequest {
                owner: id(15000),
                report_currency: "EUR".into(),
                at_ms: END,
                known_ms: KNOWN,
                max_fx_age_ms: 1000,
                holding_snapshots: vec![h.command.id.clone()],
                action_market_value_bindings: vec![],
                cash: vec![spec.analysis.balance.clone()],
                returns: vec![ReturnReference {
                    context: context(n),
                    report_id: spec.analysis.id,
                }],
                paths: vec![],
            };
            let report = fx_reporting::report(
                &q,
                &FxReportInputs {
                    holdings: vec![h],
                    action_market_values: vec![],
                    cash: vec![CashFacts {
                        spec: spec.analysis.balance,
                        records: journal.records().to_vec(),
                    }],
                    returns: vec![r],
                    fx: cross_day_fx(),
                },
            )
            .unwrap();
            AccountInput {
                selection: member(n),
                account: Some(Account {
                    owner: id(15000),
                    id: context(n).account,
                    currency: context(n).currency,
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
                    id: id(51001 + n),
                    confirmed_ms: KNOWN + 1,
                    report,
                }),
                source_issues: vec![],
            }
        })
        .collect();
    AggregateInputs {
        members: inputs,
        fx: cross_day_fx(),
    }
}
pub fn reference(n: u32, event_id: u32) -> FlowRef {
    let c = context(n);
    FlowRef {
        owner: c.owner,
        account: c.account,
        currency: c.currency,
        event_id: id(event_id),
    }
}
pub fn pair() -> PairRequest {
    PairRequest {
        portfolio: aggregate_request(false),
        debit: reference(0, 51501),
        credit: reference(1, 51601),
        settled: true,
        zero_fees_confirmed: true,
        fee_tax_legs: Some(
            transfer_fee_tax_legs(
                "USD",
                "100".parse().unwrap(),
                "0".parse().unwrap(),
                "0".parse().unwrap(),
            )
            .unwrap(),
        ),
        transit: None,
        evidence: "Human paired settled USD 100 debit and EUR 90 credit at direct FX 0.9".into(),
    }
}
pub fn fee_tax_pair() -> PairRequest {
    let mut portfolio = aggregate_request(false);
    portfolio.members[1].context = fee_tax_context(1);
    PairRequest {
        portfolio,
        debit: reference(0, 51501),
        credit: FlowRef {
            owner: id(15000),
            account: fee_tax_context(1).account,
            currency: "USD".into(),
            event_id: id(51601),
        },
        settled: true,
        zero_fees_confirmed: false,
        fee_tax_legs: Some(
            transfer_fee_tax_legs(
                "USD",
                "100".parse().unwrap(),
                "2".parse().unwrap(),
                "3".parse().unwrap(),
            )
            .unwrap(),
        ),
        transit: None,
        evidence: "Human paired settled USD 100 principal with explicit USD 2 fee and USD 3 tax"
            .into(),
    }
}
pub fn cross_day_pair() -> PairRequest {
    let points = cross_day_grid()
        .into_iter()
        .filter(|g| g.at.effective_ms >= MID && g.at.effective_ms <= LATE)
        .enumerate()
        .map(|(n, g)| {
            let zero = matches!(
                g.role,
                ValuationRole::BeforeFlow { ref event_id } if event_id == &id(51501)
            ) || matches!(
                g.role,
                ValuationRole::AfterFlow { ref event_id } if event_id == &id(51601)
            );
            TransitPoint {
                id: id(51360 + n as u32),
                role: g.role,
                at: g.at,
                native_amount: if zero { "0" } else { "100" }.parse().unwrap(),
                report_amount: if zero { "0" } else { "90" }.parse().unwrap(),
                confirmed_by: id(15000),
                recorded_ms: KNOWN - 100,
                evidence: evidence(51360 + n as u32),
            }
        })
        .collect();
    PairRequest {
        portfolio: aggregate_request(false),
        debit: reference(0, 51501),
        credit: reference(1, 51601),
        settled: true,
        zero_fees_confirmed: true,
        fee_tax_legs: Some(
            transfer_fee_tax_legs(
                "USD",
                "100".parse().unwrap(),
                "0".parse().unwrap(),
                "0".parse().unwrap(),
            )
            .unwrap(),
        ),
        transit: Some(TransitAsset {
            id: id(51350),
            currency: "USD".into(),
            zero_taxes_confirmed: true,
            evidence: "Human confirmed one explicit in-transit USD asset with no fee or tax".into(),
            points,
        }),
        evidence: "Human paired settled cross-day USD 100 debit and EUR 90 credit at direct FX 0.9"
            .into(),
    }
}
pub fn command(i: &AggregateInputs) -> ConfirmTransfer {
    let pair = pair();
    ConfirmTransfer {
        id: id(51300),
        expected_fingerprint: preview_transfer(i, &pair).unwrap().input_fingerprint,
        pair,
        confirmed_ms: KNOWN + 2,
        reason: "Human reviewed both legs and settlement evidence".into(),
    }
}
pub fn cross_day_command(i: &AggregateInputs) -> ConfirmTransfer {
    let pair = cross_day_pair();
    ConfirmTransfer {
        id: id(51300),
        expected_fingerprint: preview_transfer(i, &pair).unwrap().input_fingerprint,
        pair,
        confirmed_ms: KNOWN + 2,
        reason: "Human reviewed both cross-day legs and every in-transit grid value".into(),
    }
}
pub fn grid(polynomial: Option<(i64, i64)>) -> Vec<GridPoint> {
    let mut values: Vec<(ValuationRole, BusinessPoint, [String; 2])> = vec![];
    let before = |e| ValuationRole::BeforeFlow { event_id: id(e) };
    let after = |e| ValuationRole::AfterFlow { event_id: id(e) };
    if let Some((w, d)) = polynomial {
        values.extend([
            (
                ValuationRole::Opening,
                point(FROM, 0),
                ["100".into(), "100".into()],
            ),
            (
                before(51501),
                point(MID, 1),
                [(110 + w).to_string(), "100".into()],
            ),
            (after(51501), point(MID, 1), ["100".into(), "100".into()]),
            (before(51601), point(MID, 2), ["100".into(), "100".into()]),
            (after(51601), point(MID, 2), ["100".into(), "110".into()]),
            (
                before(51502),
                point(734 * DAY + 100, 1),
                ["100".into(), "110".into()],
            ),
            (
                after(51502),
                point(734 * DAY + 100, 1),
                [(100 + d).to_string(), "110".into()],
            ),
            (
                ValuationRole::Closing,
                point(END, 0),
                ["79".into(), "121".into()],
            ),
        ]);
    } else {
        values.extend([
            (
                ValuationRole::Opening,
                point(FROM, 0),
                ["1000".into(), "2000".into()],
            ),
            (before(51501), point(MID, 1), ["1100".into(), "2200".into()]),
            (after(51501), point(MID, 1), ["1000".into(), "2290".into()]),
            (before(51502), point(MID, 3), ["1000".into(), "2290".into()]),
            (after(51502), point(MID, 3), ["2000".into(), "2290".into()]),
            (
                ValuationRole::Closing,
                point(END, 0),
                ["2200".into(), "2420".into()],
            ),
        ]);
    }
    values
        .into_iter()
        .enumerate()
        .map(|(x, (role, at, vs))| GridPoint {
            id: id(51900 + x as u32),
            role,
            at,
            values: vs
                .into_iter()
                .enumerate()
                .map(|(n, value)| AccountValue {
                    context: context(n as u32),
                    value: value.parse().unwrap(),
                    recorded_ms: KNOWN - 200,
                    confirmed_by: id(15000),
                    evidence: evidence(51920 + 10 * x as u32 + n as u32),
                })
                .collect(),
        })
        .collect()
}
pub fn fee_tax_grid() -> Vec<GridPoint> {
    let mut out = grid(None);
    for point in &mut out {
        for value in &mut point.values {
            if value.context.account == context(1).account {
                value.context = fee_tax_context(1);
            }
        }
        let values = match &point.role {
            ValuationRole::AfterFlow { event_id } if event_id == &id(51501) => {
                Some(["995", "2300"])
            }
            ValuationRole::BeforeFlow { event_id } if event_id == &id(51502) => {
                Some(["995", "2300"])
            }
            ValuationRole::AfterFlow { event_id } if event_id == &id(51502) => {
                Some(["1995", "2300"])
            }
            ValuationRole::Closing => Some(["2195", "2430"]),
            _ => None,
        };
        if let Some(values) = values {
            for (value, amount) in point.values.iter_mut().zip(values) {
                value.value = amount.parse().unwrap();
            }
        }
    }
    out
}
pub fn cross_day_grid() -> Vec<GridPoint> {
    let before = |e| ValuationRole::BeforeFlow { event_id: id(e) };
    let after = |e| ValuationRole::AfterFlow { event_id: id(e) };
    [
        (ValuationRole::Opening, point(FROM, 0), ["1000", "2000"]),
        (before(51501), point(MID, 1), ["1100", "2200"]),
        (after(51501), point(MID, 1), ["1000", "2200"]),
        (before(51502), point(MID, 3), ["1000", "2200"]),
        (after(51502), point(MID, 3), ["2000", "2200"]),
        (before(51601), point(LATE, 1), ["2000", "2200"]),
        (after(51601), point(LATE, 1), ["2000", "2290"]),
        (ValuationRole::Closing, point(END, 0), ["2200", "2420"]),
    ]
    .into_iter()
    .enumerate()
    .map(|(x, (role, at, values))| GridPoint {
        id: id(52000 + x as u32),
        role,
        at,
        values: values
            .into_iter()
            .enumerate()
            .map(|(n, value)| AccountValue {
                context: context(n as u32),
                value: value.parse().unwrap(),
                recorded_ms: KNOWN - 200,
                confirmed_by: id(15000),
                evidence: evidence(52020 + 10 * x as u32 + n as u32),
            })
            .collect(),
    })
    .collect()
}
pub fn fixture(polynomial: Option<(i64, i64)>) -> (PortfolioReturnRequest, PortfolioReturnInputs) {
    let accounts = accounts(polynomial);
    let mut approvals = vec![];
    let mut flows = vec![];
    if polynomial.is_none() {
        approvals.push(
            confirm_transfer(
                &accounts,
                &command(&accounts),
                &ProjectionActor::Human { user_id: id(15000) },
            )
            .unwrap(),
        );
        for (n, e) in [(0, 51501), (1, 51601)] {
            flows.push(FlowDisposition {
                reference: reference(n, e),
                kind: BoundaryKind::Internal {
                    approval_id: id(51300),
                },
            });
        }
    } else {
        flows.push(FlowDisposition {
            reference: reference(0, 51501),
            kind: BoundaryKind::External,
        });
        flows.push(FlowDisposition {
            reference: reference(1, 51601),
            kind: BoundaryKind::External,
        });
    }
    flows.push(FlowDisposition {
        reference: reference(0, 51502),
        kind: BoundaryKind::External,
    });
    (
        PortfolioReturnRequest {
            portfolio: aggregate_request(polynomial.is_some()),
            flows,
            approval_ids: approvals.iter().map(|a| a.command.id.clone()).collect(),
            grid: grid(polynomial),
            boundary_evidence:
                "Human classified every active cash flow in the explicit two-account scope".into(),
        },
        PortfolioReturnInputs {
            accounts,
            approvals,
            revisions: vec![],
        },
    )
}
pub fn fee_tax_fixture() -> (PortfolioReturnRequest, PortfolioReturnInputs) {
    let accounts = fee_tax_accounts();
    let pair = fee_tax_pair();
    let command = ConfirmTransfer {
        id: id(51300),
        expected_fingerprint: preview_transfer(&accounts, &pair)
            .unwrap()
            .input_fingerprint,
        pair,
        confirmed_ms: KNOWN + 2,
        reason: "Human reviewed the settled principal and explicit fee and tax legs".into(),
    };
    let approval = confirm_transfer(
        &accounts,
        &command,
        &ProjectionActor::Human { user_id: id(15000) },
    )
    .unwrap();
    let q = PortfolioReturnRequest {
        portfolio: command.pair.portfolio.clone(),
        flows: vec![
            FlowDisposition {
                reference: command.pair.debit.clone(),
                kind: BoundaryKind::Internal {
                    approval_id: command.id.clone(),
                },
            },
            FlowDisposition {
                reference: command.pair.credit.clone(),
                kind: BoundaryKind::Internal {
                    approval_id: command.id.clone(),
                },
            },
            FlowDisposition {
                reference: reference(0, 51502),
                kind: BoundaryKind::External,
            },
        ],
        approval_ids: vec![command.id],
        grid: fee_tax_grid(),
        boundary_evidence:
            "Human classified principal internally and the separate later cash event externally"
                .into(),
    };
    (
        q,
        PortfolioReturnInputs {
            accounts,
            approvals: vec![approval],
            revisions: vec![],
        },
    )
}
pub fn fee_tax_request() -> PortfolioReturnRequest {
    fee_tax_fixture().0
}
pub fn cross_day_fixture() -> (PortfolioReturnRequest, PortfolioReturnInputs) {
    let accounts = cross_day_accounts();
    let approval = confirm_transfer(
        &accounts,
        &cross_day_command(&accounts),
        &ProjectionActor::Human { user_id: id(15000) },
    )
    .unwrap();
    let flows = [
        (
            reference(0, 51501),
            BoundaryKind::Internal {
                approval_id: id(51300),
            },
        ),
        (
            reference(1, 51601),
            BoundaryKind::Internal {
                approval_id: id(51300),
            },
        ),
        (reference(0, 51502), BoundaryKind::External),
    ]
    .into_iter()
    .map(|(reference, kind)| FlowDisposition { reference, kind })
    .collect();
    (
        PortfolioReturnRequest {
            portfolio: aggregate_request(false),
            flows,
            approval_ids: vec![id(51300)],
            grid: cross_day_grid(),
            boundary_evidence:
                "Human classified both cross-day transfer legs and the active external flow".into(),
        },
        PortfolioReturnInputs {
            accounts,
            approvals: vec![approval],
            revisions: vec![],
        },
    )
}
