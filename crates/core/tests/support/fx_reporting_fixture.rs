#![allow(dead_code)]
#[path = "action_application_fixture.rs"]
mod action_fixture;
#[path = "portfolio_projection_fixture.rs"]
mod portfolio;
#[path = "strict_returns_fixture.rs"]
mod returns;
use nanfeng_core::{
    action_application,
    cash_projection::{BusinessPoint, CashBalanceSpec, OpeningCash},
    events::{AccountContext, Action, Journal},
    fx_rates::{FxRateObservation, FxStatus},
    fx_reporting::*,
    market_intake::{self, ConfirmMarket, MarketActor},
    market_sessions::{self, MarketSessionStatus},
    portfolio_projection::{self, ProjectionActor, ProjectionSnapshot, SaveProjection},
    securities::IdentitySnapshot,
    strict_returns,
};
pub use portfolio::{DAY, id};
fn shifted(v: &str, offset: u32) -> String {
    id(u32::from_str_radix(v, 16).unwrap() + offset)
}
pub fn book(offset: u32, currency: &str) -> IdentitySnapshot {
    let mut b = portfolio::book();
    b.catalog.id = shifted(&b.catalog.id, offset);
    b.catalog.label = format!("synthetic FX {currency} identity");
    for e in &mut b.evidence {
        e.id = shifted(&e.id, offset);
        e.catalog = b.catalog.id.clone();
    }
    for i in &mut b.instruments {
        i.id = shifted(&i.id, offset);
        i.catalog = b.catalog.id.clone();
        i.evidence = shifted(&i.evidence, offset);
    }
    for l in &mut b.listing_versions {
        l.id = shifted(&l.id, offset);
        l.catalog = b.catalog.id.clone();
        l.instrument = shifted(&l.instrument, offset);
        l.evidence = shifted(&l.evidence, offset);
        l.currency = currency.into();
    }
    b
}
pub fn holding(offset: u32, currency: &str) -> ProjectionSnapshot {
    let b = book(offset, currency);
    let mut q = portfolio::request();
    q.context.account = shifted(&q.context.account, offset);
    q.context.currency = currency.into();
    q.catalog = b.catalog.id.clone();
    q.instrument = b.instruments[0].id.clone();
    q.listing = b.listing_versions[0].id.clone();
    q.report_currency = currency.into();
    q.market_snapshot_id = Some(id(15200 + offset));
    let mut i = portfolio::inputs();
    i.instrument = b.instruments[0].clone();
    i.listing = b.listing_versions[0].clone();
    i.fx.clear();
    for t in &mut i.trades {
        t.id = shifted(&t.id, offset);
        t.account = q.context.account.clone();
        t.catalog = q.catalog.clone();
        t.instrument = q.instrument.clone();
        t.listing = q.listing.clone();
        t.currency = currency.into();
    }
    let mut m = i.market.take().unwrap();
    let mut records = vec![];
    for old in &m.view.records {
        let mut r = old.request.clone();
        r.id = shifted(&r.id, offset);
        r.catalog = q.catalog.clone();
        r.instrument = q.instrument.clone();
        r.listing = q.listing.clone();
        r.currency = currency.into();
        let mut wire: market_intake::WireObservation = serde_json::from_slice(&old.raw).unwrap();
        if let market_intake::WireObservation::Quote { status, .. } = &mut wire {
            *status = nanfeng_core::market_prices::PriceStatus::OfficialRealtime;
            r.source.delay_ms = Some(0);
        }
        records.push(market_intake::ingest(&r, &serde_json::to_vec(&wire).unwrap()).unwrap());
    }
    m.command.query.catalog = q.catalog.clone();
    m.command.query.listing = q.listing.clone();
    m.command.query.currency = currency.into();
    let view = market_intake::preview(&records, &b, &m.command.query).unwrap();
    let cmd = ConfirmMarket {
        id: id(15200 + offset),
        query: m.command.query,
        expected_fingerprint: view.input_fingerprint,
        confirmed_by: id(15000),
        confirmed_ms: DAY + 400,
        quote_action_basis: Default::default(),
        reason: "synthetic reviewed local market snapshot".into(),
    };
    i.market = Some(
        market_intake::confirm(
            &records,
            &b,
            &cmd,
            &MarketActor::Human { user_id: id(15000) },
        )
        .unwrap(),
    );
    let r = portfolio_projection::replay(&q, &i).unwrap();
    let c = SaveProjection {
        id: id(16200 + offset),
        request: q,
        expected_fingerprint: r.input_fingerprint,
        confirmed_by: id(15000),
        confirmed_ms: DAY + 600,
        reason: "synthetic native holding for FX report".into(),
    };
    portfolio_projection::confirm(&i, &c, &ProjectionActor::Human { user_id: id(15000) }).unwrap()
}
pub fn fx() -> FxInputs {
    let mut r = rate(22001, DAY + 200, "0.9");
    r.recorded_ms = DAY + 700;
    let c = context(&r, 22002);
    FxInputs {
        rates: vec![r],
        contexts: vec![c],
    }
}
pub fn rate(n: u32, at: i64, value: &str) -> FxRateObservation {
    edge_rate(n, "USD", "EUR", at, value)
}
pub fn edge_rate(n: u32, base: &str, quote: &str, at: i64, value: &str) -> FxRateObservation {
    FxRateObservation {
        id: id(n),
        base_currency: base.into(),
        quote_currency: quote.into(),
        rate: Some(value.parse().unwrap()),
        effective_ms: at,
        recorded_ms: at + 1,
        source: "synthetic direct FX".into(),
        semantic_version: "v1".into(),
        status: FxStatus::Official,
    }
}
pub fn context(r: &FxRateObservation, n: u32) -> FxContext {
    FxContext {
        id: id(n),
        owner: id(15000),
        observation_id: r.id.clone(),
        timezone: "Etc/UTC".into(),
        utc_offset_minutes: 0,
        market_date: market_sessions::market_date_at(r.effective_ms, 0).unwrap(),
        session: MarketSessionStatus::Trading,
        source: r.source.clone(),
        evidence: "synthetic confirmed source and UTC trading calendar".into(),
        confirmed_by: id(15000),
        recorded_ms: r.recorded_ms + 1,
    }
}
pub fn cash(n: u32, currency: &str, amount: &str) -> CashFacts {
    CashFacts {
        spec: CashBalanceSpec {
            context: AccountContext {
                owner: id(15000),
                account: id(n),
                currency: currency.into(),
            },
            known_seq: 0,
            from: BusinessPoint {
                effective_ms: DAY,
                order: 0,
                order_domain: "confirmed".into(),
            },
            to: BusinessPoint {
                effective_ms: DAY + 250,
                order: 0,
                order_domain: "confirmed".into(),
            },
            opening: Some(OpeningCash {
                amount: amount.parse().unwrap(),
                evidence: returns::evidence(n),
            }),
        },
        records: vec![],
    }
}
pub fn inputs() -> FxReportInputs {
    FxReportInputs {
        fx: fx(),
        holdings: vec![holding(200000, "USD"), holding(300000, "EUR")],
        action_market_values: vec![],
        cash: vec![cash(22301, "USD", "100"), cash(22302, "EUR", "500")],
        returns: vec![],
    }
}
pub fn action_market_value_inputs() -> FxReportInputs {
    action_market_value_inputs_with_contract(
        DAY + 250,
        market_intake::QuoteActionBasis::PostCorporateActions,
    )
}
pub fn action_market_value_inputs_with_market_target(market_target_ms: i64) -> FxReportInputs {
    action_market_value_inputs_with_contract(
        market_target_ms,
        market_intake::QuoteActionBasis::PostCorporateActions,
    )
}
pub fn action_market_value_inputs_with_quote_action_basis(
    quote_action_basis: market_intake::QuoteActionBasis,
) -> FxReportInputs {
    action_market_value_inputs_with_contract(DAY + 250, quote_action_basis)
}
fn action_market_value_inputs_with_contract(
    market_target_ms: i64,
    quote_action_basis: market_intake::QuoteActionBasis,
) -> FxReportInputs {
    let (action_inputs, action_request) = action_fixture::applied();
    let action_report = action_application::replay(&action_request, &action_inputs).unwrap();
    let binding = ActionMarketValueBinding {
        action_snapshot_id: id(19500),
        market_snapshot_id: id(19600),
    };
    let book = action_fixture::book();
    let template = portfolio::inputs().market.unwrap();
    let mut records = vec![];
    for old in &template.view.records {
        let mut request = old.request.clone();
        request.id = id(19610 + records.len() as u32);
        request.owner = action_request.scope.context.owner.clone();
        request.catalog = action_request.scope.catalog.clone();
        request.instrument = action_request.scope.instrument.clone();
        request.listing = action_request.scope.listing.clone();
        request.listing_revision = action_request.scope.listing_revision;
        request.currency = action_request.scope.context.currency.clone();
        let mut raw = old.raw.clone();
        let mut wire: market_intake::WireObservation = serde_json::from_slice(&raw).unwrap();
        if let market_intake::WireObservation::Quote { status, .. } = &mut wire {
            *status = nanfeng_core::market_prices::PriceStatus::OfficialRealtime;
            request.source.delay_ms = Some(0);
            raw = serde_json::to_vec(&wire).unwrap();
        }
        records.push(market_intake::ingest(&request, &raw).unwrap());
    }
    let mut query = template.command.query.clone();
    query.owner = action_request.scope.context.owner.clone();
    query.catalog = action_request.scope.catalog.clone();
    query.listing = action_request.scope.listing.clone();
    query.listing_revision = action_request.scope.listing_revision;
    query.currency = action_request.scope.context.currency.clone();
    query.target_ms = market_target_ms;
    query.known_at_ms = action_request.known_ms;
    let view = market_intake::preview(&records, &book, &query).unwrap();
    let market_command = ConfirmMarket {
        id: binding.market_snapshot_id.clone(),
        query,
        expected_fingerprint: view.input_fingerprint,
        confirmed_by: action_request.scope.context.owner.clone(),
        confirmed_ms: DAY + 700,
        quote_action_basis,
        reason: "synthetic confirmed post-action market source".into(),
    };
    let market_snapshot = market_intake::confirm(
        &records,
        &book,
        &market_command,
        &MarketActor::Human { user_id: id(15000) },
    )
    .unwrap();
    FxReportInputs {
        fx: fx(),
        holdings: vec![],
        action_market_values: vec![ActionMarketValueInput {
            binding,
            action_snapshot: ActionSnapshotSource {
                id: id(19500),
                request: action_request,
                expected_fingerprint: action_report.input_fingerprint.clone(),
                confirmed_ms: DAY + 700,
                reason: "synthetic confirmed action projection".into(),
                report: action_report,
            },
            market_snapshot,
        }],
        cash: vec![],
        returns: vec![],
    }
}
pub fn action_market_value_request() -> FxReportRequest {
    let binding = action_market_value_inputs().action_market_values[0]
        .binding
        .clone();
    FxReportRequest {
        owner: id(15000),
        report_currency: "EUR".into(),
        at_ms: DAY + 250,
        known_ms: DAY + 1000,
        max_fx_age_ms: 1000,
        holding_snapshots: vec![],
        action_market_value_bindings: vec![binding],
        cash: vec![],
        returns: vec![],
        paths: vec![],
    }
}
pub fn path_fx() -> FxInputs {
    let mut fx = FxInputs {
        rates: vec![],
        contexts: vec![],
    };
    for (n, base, quote, value) in [(22101, "USD", "GBP", "0.8"), (22102, "GBP", "EUR", "1.125")] {
        let mut rate = edge_rate(n, base, quote, DAY + 200, value);
        rate.recorded_ms = DAY + 700;
        let mut context = context(&rate, n + 10);
        context.timezone = "Asia/Shanghai".into();
        context.utc_offset_minutes = 480;
        context.market_date =
            market_sessions::market_date_at(rate.effective_ms, context.utc_offset_minutes).unwrap();
        context.evidence = "Human confirmed one synthetic multi-hop FX leg".into();
        fx.rates.push(rate);
        fx.contexts.push(context);
    }
    fx
}
pub fn path_inputs() -> FxReportInputs {
    let mut inputs = inputs();
    inputs.fx = path_fx();
    inputs
}
pub fn request() -> FxReportRequest {
    let i = inputs();
    FxReportRequest {
        owner: id(15000),
        report_currency: "EUR".into(),
        at_ms: DAY + 250,
        known_ms: DAY + 1000,
        max_fx_age_ms: 1000,
        holding_snapshots: i.holdings.iter().map(|p| p.command.id.clone()).collect(),
        action_market_value_bindings: vec![],
        cash: i.cash.iter().map(|c| c.spec.clone()).collect(),
        returns: vec![],
        paths: vec![],
    }
}
pub fn path_request() -> FxReportRequest {
    let mut request = request();
    request.paths = vec![ExplicitFxPath {
        currencies: vec!["USD".into(), "GBP".into(), "EUR".into()],
    }];
    request
}
pub fn return_source() -> strict_returns::StrictReturnReport {
    let (old, mut s) = returns::fixture();
    let shift = 4 * DAY;
    s.analysis.id = id(22401);
    s.analysis.balance.context.owner = id(15000);
    s.analysis.balance.context.account = id(22400);
    s.analysis.balance.from.effective_ms += shift;
    s.analysis.balance.to.effective_ms += shift;
    s.analysis.recorded_ms += shift;
    for v in &mut s.analysis.valuations {
        v.at.effective_ms += shift;
        v.recorded_ms += shift;
        match &mut v.role {
            nanfeng_core::cash_analysis::ValuationRole::BeforeFlow { event_id }
            | nanfeng_core::cash_analysis::ValuationRole::AfterFlow { event_id } => {
                *event_id = shifted(event_id, 1000000)
            }
            _ => {}
        }
    }
    for f in &mut s.analysis.flows {
        f.event_id = shifted(&f.event_id, 1000000);
    }
    let mut j = Journal::new(s.analysis.balance.context.clone()).unwrap();
    for r in old.records() {
        let mut e = r.event.clone();
        e.id = shifted(&e.id, 1000000);
        e.evidence.source = "synthetic-fx-return".into();
        e.evidence.natural_key = e.id.clone();
        if let Action::Record { fact } = &mut e.action {
            fact.effective_ms += shift;
        }
        j.push(e, r.seq, r.recorded_ms + shift).unwrap();
    }
    strict_returns::analyze(&j, &s).unwrap()
}
pub fn return_inputs() -> FxReportInputs {
    let mut fx = FxInputs {
        rates: vec![],
        contexts: vec![],
    };
    for (n, day, value) in [(22501, 4, "1"), (22502, 369, "2"), (22503, 734, "4")] {
        let r = rate(n, day * DAY, value);
        fx.contexts.push(context(&r, n + 10));
        fx.rates.push(r);
    }
    FxReportInputs {
        fx,
        holdings: vec![],
        action_market_values: vec![],
        cash: vec![],
        returns: vec![return_source()],
    }
}
pub fn return_request() -> FxReportRequest {
    let r = return_source();
    FxReportRequest {
        owner: id(15000),
        report_currency: "EUR".into(),
        at_ms: 734 * DAY,
        known_ms: 734 * DAY + 1000,
        max_fx_age_ms: 1000,
        holding_snapshots: vec![],
        action_market_value_bindings: vec![],
        cash: vec![],
        returns: vec![ReturnReference {
            context: r.spec.analysis.balance.context.clone(),
            report_id: r.spec.analysis.id,
        }],
        paths: vec![],
    }
}
