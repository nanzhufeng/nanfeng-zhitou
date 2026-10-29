#[path = "../test-support/identity_fixture.rs"]
mod shared_identity_fixture;
use shared_identity_fixture::{TestKeys,profile,session};
use nanfeng_storage::identity_workspace::IdentityCache;
use std::sync::Arc;
#[path = "modules/broker_month_trade_review_contract.rs"]
mod trade_review;
