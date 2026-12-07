//! Encrypted local persistence, independent from the application shell.
mod migration_checksum_compat;
pub mod vault;
pub mod broker_months;
pub mod broker_holding_days;
pub mod broker_pdf_archives;
pub mod broker_activity_sources;
pub mod broker_economic_events;

pub mod accounts;
pub mod ai_routing;
pub mod cash_analysis;
pub mod ordinary_cash_quality;
pub mod ordinary_company_financials;
pub mod fund_performance;
pub mod cash_recovery;
pub mod cloud_privacy;
pub mod connector_capabilities;
pub mod corporate_action_apply_authorizations;
pub mod corporate_action_proposals;
pub mod corporate_action_reviews;
pub mod corporate_actions;
pub mod credentials;
pub mod declared_cash_balances;
pub mod events;
pub mod identity_access;
pub mod identity_workspace;
pub mod private_task_drafts;
pub mod workspace_preferences;
pub mod configuration_backup;
pub mod ai_service_settings;
pub mod import_duplicate_reviews;
pub mod import_reconciliation;
pub mod import_sessions;
pub mod managed;
pub mod position_projection;
pub mod recovery;
pub mod securities;
pub mod security_revision;
pub mod foundation_recovery;
pub mod trade_cash_bindings;
pub mod trade_cash_effects;
pub mod trade_executions;
pub mod trade_ledger;
pub mod term_deposits;
pub mod market_insights;
pub mod market_tools;

pub mod market_prices;
pub mod market_sessions;

pub mod fund_cash_effects;
pub mod fund_account_originals;
pub mod fund_account_cash;
pub mod fund_pending_source;
pub mod fund_distribution_entitlements;
pub mod fund_pending_redemption_source;
pub mod fund_settlement_source;
pub mod fund_orders;
pub mod fund_position_projection;
pub mod fx_rates;

pub mod fund_nav;

pub mod fund_platform_profiles;

pub mod fund_statement_snapshots;

pub mod fund_reconciliation;

pub mod fund_overlap;
pub mod identity_fund_overlap;

pub mod action_application;
pub mod ai_workflow;
pub mod engineering_ledger;
pub mod financial_files;
pub mod fx_reporting;
pub mod import_batches;
pub mod ledger_workflow;
pub mod liabilities;
pub mod liability_cash_bindings;
pub mod market_intake;
pub mod portfolio_aggregation;
pub mod portfolio_projection;
pub mod portfolio_returns;
pub mod research;
pub mod ordinary_research;
pub mod ordinary_overview;
pub mod ordinary_estimates;
pub mod ordinary_market;
pub mod ordinary_backup;
pub mod business_alerts;
pub mod strict_returns;
pub mod valuation;
pub mod watch_jobs;

pub mod holding_checks;

pub mod financial_recovery;

pub mod active_finance;

pub mod financial_terminal;

pub mod market_review;

pub mod financial_summary;

pub mod identity_funds;
mod parser_feedback;

pub mod identity_fund_orders;

pub mod identity_research;

pub mod identity_valuation;
pub mod ordinary_valuation;

pub mod identity_ai;
pub mod ai_provider_workflow;
pub mod provider_credentials;
pub mod broker_credentials;
pub mod broker_secret_bindings;

pub mod identity_watch;
pub mod identity_watchlist;

pub mod sync_notes;

pub mod fund_settlements;

pub mod fund_accounts;
pub mod fund_institutions;

pub mod fund_portfolio;

pub mod market_quote;

pub mod corporate_return_sources;
pub mod dividend_cash_receipts;
pub mod broker_dividend_receipts;
mod broker_dividend_corrections;
mod broker_dividend_legs;
pub mod corporate_application_workflow;
pub mod corporate_successor_delivery_workflow;
pub mod archive_mapping_templates;

pub mod ordinary_watch;

pub mod broker_position_comparison;
pub mod broker_nav_comparison;
pub mod broker_corporate_sources;

pub mod monitoring_rules;

pub mod ordinary_ai;
pub mod broker_auto;

pub mod broker_asset_snapshots;

#[cfg(test)]
extern crate self as nanfeng_storage;

pub mod fund_display_bootstrap;

pub mod ibkr_screenshot;
pub mod account_analysis;

pub mod broker_daily_sources;

pub mod broker_flex_daily_sources;

pub mod ordinary_attribution;
