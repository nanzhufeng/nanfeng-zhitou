//! Frozen total-return sources for sell reports; never applies corporate actions to a ledger.
use nanfeng_core::{
    market_intake::{MarketSnapshot, QuoteActionBasis},
    research::{
        sell_price::{Point, Sale},
        sell_total_return as core,
    },
    trade_executions::TradeExecution,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reinvestment {
    pub economic_key: String,
    pub quote_id: String,
    pub order: u32,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BenchmarkSelection {
    pub corporate_source_id: String,
    pub start_quote_id: String,
    pub end_quote_id: String,
    pub mode: core::Mode,
    pub reinvestments: Vec<Reinvestment>,
    pub fx_choices: Vec<core::FxChoice>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Selection {
    pub corporate_source_id: String,
    pub end_quote_id: String,
    pub known_ms: i64,
    pub report_currency: String,
    pub mode: core::Mode,
    pub reinvestments: Vec<Reinvestment>,
    pub fx_choices: Vec<core::FxChoice>,
    pub max_fx_age_ms: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub benchmark: Option<BenchmarkSelection>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bundle {
    pub selection: Selection,
    pub sale: TradeExecution,
    pub corporate: Box<core::Source>,
    pub end_quote: MarketSnapshot,
    pub fx_prefix: [i64; 2],
    pub calculation: core::Analysis,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub benchmark: Option<Box<BenchmarkBundle>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub comparison: Option<core::Comparison>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BenchmarkBundle {
    pub selection: BenchmarkSelection,
    pub start_quote: MarketSnapshot,
    pub end_quote: MarketSnapshot,
    pub corporate: Box<core::Source>,
    pub calculation: core::Analysis,
}
fn point(snapshot: &MarketSnapshot) -> Point {
    let q = &snapshot.command.query;
    Point {
        snapshot_id: snapshot.command.id.clone(),
        catalog: q.catalog.clone(),
        instrument: snapshot.view.instrument.id.clone(),
        listing: q.listing.clone(),
        revision: q.listing_revision,
        currency: q.currency.clone(),
        price: snapshot.view.value,
        effective_ms: snapshot.view.effective_ms,
        target_ms: q.target_ms,
        known_ms: q.known_at_ms,
        confirmed_ms: snapshot.command.confirmed_ms,
        max_age_ms: q.max_age_ms,
        offset: q.utc_offset_minutes,
        quality: snapshot.view.quality.clone(),
        blocked: snapshot.view.blocked,
    }
}
fn sale(trade: &TradeExecution) -> Sale {
    Sale {
        trade_id: trade.id.clone(),
        catalog: trade.catalog.clone(),
        instrument: trade.instrument.clone(),
        listing: trade.listing.clone(),
        revision: trade.listing_revision,
        currency: trade.currency.clone(),
        price: trade.execution_price,
        trade_ms: trade.trade_ms,
    }
}
fn reinvestments(
    db: &crate::vault::EncryptedDatabase,
    owner: &str,
    choices: &[Reinvestment],
) -> Result<Vec<core::Reinvestment>, String> {
    choices
        .iter()
        .map(|choice| {
            let quote = crate::market_quote::load_owned_snapshot(db, owner, &choice.quote_id)?;
            if quote.command.quote_action_basis != QuoteActionBasis::PostCorporateActions {
                return Err("再投资报价未确认公司行动后口径".into());
            }
            Ok(core::Reinvestment {
                economic_key: choice.economic_key.clone(),
                quote: point(&quote),
                order: choice.order,
            })
        })
        .collect()
}
fn post_action_quote(
    db: &crate::vault::EncryptedDatabase,
    owner: &str,
    id: &str,
    role: &str,
) -> Result<MarketSnapshot, String> {
    let quote = crate::market_quote::load_owned_snapshot(db, owner, id)?;
    if quote.command.quote_action_basis != QuoteActionBasis::PostCorporateActions {
        return Err(format!("{role}报价未确认公司行动后口径"));
    }
    Ok(quote)
}
fn build(
    db: &crate::vault::EncryptedDatabase,
    owner: &str,
    plan: &super::Plan,
    selection: &Selection,
    known_ms: i64,
    fx_prefix: Option<[i64; 2]>,
) -> Result<Box<Bundle>, String> {
    if selection.known_ms < 0 || selection.known_ms > known_ms {
        return Err("总收益知识截止无效".into());
    }
    let trade = super::anchor(&plan.source, &plan.draft.trade_id)?.clone();
    if trade.owner != owner || trade.recorded_ms > known_ms {
        return Err("总收益卖出来源不属于当前知识截止".into());
    }
    let end_quote = post_action_quote(db, owner, &selection.end_quote_id, "期末")?;
    let corporate = Box::new(crate::corporate_return_sources::total_return_source(
        db,
        owner,
        &selection.corporate_source_id,
        known_ms,
    )?);
    let asset_reinvestments = reinvestments(db, owner, &selection.reinvestments)?;
    let (fx, prefix) = match fx_prefix {
        Some(prefix) => (
            crate::fx_reporting::total_return_inputs_at(db, owner, prefix)?,
            prefix,
        ),
        None => crate::fx_reporting::total_return_inputs(db, owner)?,
    };
    let request = core::Request {
        owner: owner.into(),
        start: core::Anchor::Sale {
            value: sale(&trade),
            recorded_ms: trade.recorded_ms,
        },
        end: point(&end_quote),
        known_ms,
        report_currency: selection.report_currency.clone(),
        mode: selection.mode.clone(),
        endpoint_prices_after_actions: true,
        source: (*corporate).clone(),
        reinvestments: asset_reinvestments,
        fx: Box::new(fx),
        fx_choices: selection.fx_choices.clone(),
        max_fx_age_ms: selection.max_fx_age_ms,
    };
    let calculation = core::analyze(&request)?;
    let (benchmark, comparison) = match &selection.benchmark {
        None => (None, None),
        Some(choice) => {
            let start_quote = post_action_quote(db, owner, &choice.start_quote_id, "基准期初")?;
            let benchmark_end_quote =
                post_action_quote(db, owner, &choice.end_quote_id, "基准期末")?;
            let benchmark_corporate =
                Box::new(crate::corporate_return_sources::total_return_source(
                    db,
                    owner,
                    &choice.corporate_source_id,
                    known_ms,
                )?);
            let benchmark_reinvestments = reinvestments(db, owner, &choice.reinvestments)?;
            let benchmark_fx = crate::fx_reporting::total_return_inputs_at(db, owner, prefix)?;
            let benchmark_request = core::Request {
                owner: owner.into(),
                start: core::Anchor::Quote {
                    value: point(&start_quote),
                },
                end: point(&benchmark_end_quote),
                known_ms,
                report_currency: selection.report_currency.clone(),
                mode: choice.mode.clone(),
                endpoint_prices_after_actions: true,
                source: (*benchmark_corporate).clone(),
                reinvestments: benchmark_reinvestments,
                fx: Box::new(benchmark_fx),
                fx_choices: choice.fx_choices.clone(),
                max_fx_age_ms: selection.max_fx_age_ms,
            };
            let benchmark_calculation = core::analyze(&benchmark_request)?;
            let comparison = core::compare(
                &request,
                &calculation,
                &benchmark_request,
                &benchmark_calculation,
            );
            (
                Some(Box::new(BenchmarkBundle {
                    selection: choice.clone(),
                    start_quote,
                    end_quote: benchmark_end_quote,
                    corporate: benchmark_corporate,
                    calculation: benchmark_calculation,
                })),
                Some(comparison),
            )
        }
    };
    Ok(Box::new(Bundle {
        selection: selection.clone(),
        sale: trade,
        corporate,
        end_quote,
        fx_prefix: prefix,
        calculation,
        benchmark,
        comparison,
    }))
}
pub(super) fn capture(
    db: &crate::vault::EncryptedDatabase,
    owner: &str,
    plan: &super::Plan,
    selection: &Selection,
    known_ms: i64,
) -> Result<Box<Bundle>, String> {
    build(db, owner, plan, selection, known_ms, None)
}
pub(super) fn replay(
    db: &crate::vault::EncryptedDatabase,
    owner: &str,
    plan: &super::Plan,
    selection: &Selection,
    frozen: &Bundle,
    known_ms: i64,
) -> Result<Box<Bundle>, String> {
    if serde_json::to_vec(selection).map_err(|e| e.to_string())?
        != serde_json::to_vec(&frozen.selection).map_err(|e| e.to_string())?
    {
        return Err("总收益选择已变化".into());
    }
    let current = build(db, owner, plan, selection, known_ms, Some(frozen.fx_prefix))?;
    if serde_json::to_vec(&current).map_err(|e| e.to_string())?
        != serde_json::to_vec(frozen).map_err(|e| e.to_string())?
    {
        return Err("总收益冻结来源重放不一致".into());
    }
    Ok(current)
}
