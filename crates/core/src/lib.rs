//! Pure financial domain primitives. No UI, database or provider dependencies.
pub mod accounts;
pub mod account_analysis;
pub mod broker_pdf;
pub mod broker_activity_pdf;
pub mod account_fx_split;
pub mod ai_routing;
pub mod auth;
pub mod cash_analysis;
pub mod cash_projection;
pub mod cash_reconciliation;
pub mod cash_quality;
pub mod company_financials;
pub mod cloud_privacy;
pub mod connector_capabilities;
pub mod contribution_attribution;
pub mod corporate_action_apply_authorizations;
pub mod corporate_action_proposals;
pub mod corporate_action_reviews;
pub mod corporate_actions;
pub mod decimal;
pub mod earnings_revisions;
pub mod fund_performance;
pub mod events;
pub mod file_input;
pub mod identity;
pub mod import_duplicate_review;
pub mod import_reconciliation;
pub mod import_sessions;
pub mod archive_trade_table;
pub mod integer_text;
pub mod local_ledger_view;
pub mod liabilities;
pub mod liability_cash_reconciliation;
pub mod ocr;
pub mod position_projection;
pub mod securities;
pub mod term_deposits;
pub mod market_insights;
pub mod trade_cash_effects;
pub mod trade_cash_reconciliation;
pub mod trade_executions;
pub mod trade_ledger;
pub mod xirr;

pub mod market_prices;
pub mod market_sessions;

pub mod fund_cash_effects;
pub mod fund_distribution_entitlements;
pub mod fund_orders;
pub mod fund_position_projection;
pub mod fx_rates;

pub mod fund_nav;

pub mod fund_platforms;

pub mod action_application;
pub mod ai_workflow;
pub mod broker_csv;
pub mod broker_flex_month;
pub mod broker_flex_normalize;
pub mod broker_flex_cash;
pub mod broker_cash_time;
pub mod broker_flex_positions;
pub mod broker_flex_statement;
mod certified_math;
pub mod fund_overlap;
pub mod fund_reconciliation;
pub mod fx_reporting;
pub mod import_batches;
pub mod market_intake;
pub mod portfolio_aggregation;
pub mod portfolio_projection;
pub mod portfolio_returns;
pub mod research;
pub mod strict_returns;
pub mod strict_xirr;
pub mod valuation;
pub mod watch_jobs;

pub mod holding_source;
pub mod sync_notes;

pub mod fund_settlements;
pub mod fund_settlement_source;
pub mod fund_pending_source;
pub mod fund_pending_redemption_source;

pub mod corporate_action_sources;
pub mod security_pnl;
pub mod security_attribution;
pub mod mixed_fund_factors;
pub mod distribution_endpoint_factors;

pub mod monitoring_rules;

pub mod broker_daily;

pub mod broker_flex_daily;

pub mod valuation_attribution;
