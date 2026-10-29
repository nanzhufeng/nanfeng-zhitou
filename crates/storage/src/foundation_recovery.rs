//! Exact recovery receipts. `terminal` is issued only after the original preview is fenced.
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Query {
    Quote { id: String },
    Security { token: String, listing: String, revision: u32, proof: String },
    Liability { id: String, account: String, history: bool },
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Record {
    Quote { snapshot: Box<nanfeng_core::market_intake::MarketSnapshot> },
    Security { security: crate::ledger_workflow::SecurityInfo, publication_fingerprint: String },
    Liability { event: nanfeng_core::liabilities::LiabilityEvent },
    LiabilityHistory { event: nanfeng_core::liabilities::LiabilityHistoryEvent },
}

#[derive(Serialize)]
pub struct Receipt {
    pub query: Query,
    pub owner: String,
    pub terminal: bool,
    pub record: Option<Record>,
}
