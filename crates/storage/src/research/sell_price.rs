use nanfeng_core::{
    market_intake::MarketSnapshot, research::sell_price::Analysis, trade_executions::TradeExecution,
};
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Selection {
    pub asset_end_id: String,
    pub benchmark_start_id: String,
    pub benchmark_end_id: String,
    pub spec: nanfeng_core::research::sell_price::Spec,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Bundle {
    pub selection: Selection,
    pub trade: TradeExecution,
    pub quotes: Box<[MarketSnapshot; 3]>,
    pub calculation: Analysis,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Observation {
    pub plan_id: String,
    pub plan_status: String,
    pub anchor_active: bool,
    pub interim: bool,
    pub source: Box<Bundle>,
}
pub(super) fn capture(
    db: &crate::vault::EncryptedDatabase,
    owner: &str,
    plan: &super::Plan,
    selection: &Selection,
    now: i64,
) -> Result<Box<Bundle>, String> {
    use nanfeng_core::research::sell_price::{Point, Sale};
    if selection.spec.known_ms > now || plan.created_ms > selection.spec.known_ms {
        return Err("价格观察知识截止无效".into());
    }
    let trade = super::anchor(&plan.source, &plan.draft.trade_id)?.clone();
    trade.validate().map_err(|e| e.to_string())?;
    if trade.owner != owner
        || trade.recorded_ms > selection.spec.known_ms
        || trade.side != nanfeng_core::trade_executions::TradeSide::Sell
        || trade.reverses.is_some()
    {
        return Err("价格观察缺少原规范卖出".into());
    }
    let quotes = Box::new([
        crate::market_quote::load_owned_snapshot(db, owner, &selection.asset_end_id)?,
        crate::market_quote::load_owned_snapshot(db, owner, &selection.benchmark_start_id)?,
        crate::market_quote::load_owned_snapshot(db, owner, &selection.benchmark_end_id)?,
    ]);
    let points = quotes.each_ref().map(|s| {
        let q = &s.command.query;
        Point {
            snapshot_id: s.command.id.clone(),
            catalog: q.catalog.clone(),
            instrument: s.view.instrument.id.clone(),
            listing: q.listing.clone(),
            revision: q.listing_revision,
            currency: q.currency.clone(),
            price: s.view.value,
            effective_ms: s.view.effective_ms,
            target_ms: q.target_ms,
            known_ms: q.known_at_ms,
            confirmed_ms: s.command.confirmed_ms,
            max_age_ms: q.max_age_ms,
            offset: q.utc_offset_minutes,
            quality: s.view.quality.clone(),
            blocked: s.view.blocked,
        }
    });
    let sale = Sale {
        trade_id: trade.id.clone(),
        catalog: trade.catalog.clone(),
        instrument: trade.instrument.clone(),
        listing: trade.listing.clone(),
        revision: trade.listing_revision,
        currency: trade.currency.clone(),
        price: trade.execution_price,
        trade_ms: trade.trade_ms,
    };
    let calculation = nanfeng_core::research::sell_price::analyze(&sale, &points, &selection.spec)?;
    Ok(Box::new(Bundle {
        selection: selection.clone(),
        trade,
        quotes,
        calculation,
    }))
}
impl<K: crate::credentials::KeyRepository> crate::ledger_workflow::Ledger<K> {
    pub fn sell_price_observe(
        &mut self,
        plan_id: &str,
        selection: Selection,
        now: i64,
    ) -> Result<Observation, String> {
        super::clock(now, now)?;
        let (plans, _, cancellations) = super::history(self.vault.database(), &self.owner)?;
        let p = plans
            .iter()
            .find(|p| p.id == plan_id)
            .ok_or("卖后计划不存在")?;
        let current = super::execution::capture(
            self.vault.database(),
            &self.owner,
            &p.draft.decision_id,
            now,
            None,
            0,
            now,
            &[],
        )?;
        let source = capture(self.vault.database(), &self.owner, p, &selection, now)?;
        Ok(Observation {
            plan_id: plan_id.into(),
            plan_status: super::state(&plans, &cancellations, plan_id)?.status,
            anchor_active: current
                .execution
                .current_trade_ids
                .contains(&p.draft.trade_id),
            interim: true,
            source,
        })
    }
}
