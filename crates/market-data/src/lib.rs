//! Source-specific reference observations. No quotes, trading or ledger writes.
use nanfeng_core::decimal::DecimalValue;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const ECB_URL: &str = "https://www.ecb.europa.eu/stats/eurofxref/eurofxref-daily.xml";
pub const MAX_XML_BYTES: usize = 65_536;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReferenceRate {
    pub value: DecimalValue,
    pub source_text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReferenceObservation {
    pub schema_version: u32,
    pub source_id: String,
    pub source_url: String,
    pub usage: String,
    pub quote_convention: String,
    pub base: String,
    pub provider_date: String,
    pub published_at: Option<String>,
    pub fetched_at: String,
    pub raw_sha256: String,
    pub rates: BTreeMap<String, ReferenceRate>,
}

mod ecb;
pub use ecb::parse_ecb;
pub mod repository;
