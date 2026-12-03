//! Non-financial preferences owned by an authenticated, encrypted private workspace.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FeatureReviewChoice {
    Keep,
    AdjustEntry,
    Defer,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkspacePreferences {
    pub revision: u64,
    pub feature_review: BTreeMap<String, FeatureReviewChoice>,
    pub hide_financial_data: bool,
    pub report_currency: Option<String>,
    pub ai_execution_enabled: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct StoredPreferencesV2 {
    pub version: u8,
    pub feature_review: BTreeMap<String, FeatureReviewChoice>,
    pub hide_financial_data: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct StoredPreferencesV3 {
    pub version: u8,
    pub feature_review: BTreeMap<String, FeatureReviewChoice>,
    pub hide_financial_data: bool,
    pub report_currency: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct StoredPreferencesV4 {
    pub version: u8,
    pub feature_review: BTreeMap<String, FeatureReviewChoice>,
    pub hide_financial_data: bool,
    pub report_currency: Option<String>,
    pub ai_execution_enabled: bool,
}

pub(crate) fn decode(value: &str, revision: u64) -> Result<WorkspacePreferences, String> {
    let raw: serde_json::Value = serde_json::from_str(value).map_err(|error| error.to_string())?;
    let (feature_review, hide_financial_data, report_currency, ai_execution_enabled) = if raw.get("version").is_some() {
        match raw.get("version").and_then(|v| v.as_u64()) {
            Some(2) => {
                let stored: StoredPreferencesV2 = serde_json::from_value(raw).map_err(|error| error.to_string())?;
                (stored.feature_review, stored.hide_financial_data, None, false)
            }
            Some(3) => {
                let stored: StoredPreferencesV3 = serde_json::from_value(raw).map_err(|error| error.to_string())?;
                (stored.feature_review, stored.hide_financial_data, stored.report_currency, false)
            }
            Some(4) => {
                let stored: StoredPreferencesV4 = serde_json::from_value(raw).map_err(|error| error.to_string())?;
                (stored.feature_review, stored.hide_financial_data, stored.report_currency, stored.ai_execution_enabled)
            }
            _ => return Err("设置版本高于当前软件支持范围，请更新后再读取。".into()),
        }
    } else {
        // Existing encrypted workspaces stored only the feature-review map.
        let choices = serde_json::from_value(raw).map_err(|error| error.to_string())?;
        (choices, false, None, false)
    };
    validate(&feature_review)?;
    validate_report_currency(report_currency.as_deref())?;
    Ok(WorkspacePreferences { revision, feature_review, hide_financial_data, report_currency, ai_execution_enabled })
}

pub(crate) fn validate_report_currency(currency: Option<&str>) -> Result<(), String> {
    if currency.is_some_and(|value| value.len() != 3 || !value.bytes().all(|c| c.is_ascii_uppercase())) {
        return Err("报告币须为三个大写英文字母；设置未保存。".into());
    }
    Ok(())
}

pub(crate) fn validate(choices: &BTreeMap<String, FeatureReviewChoice>) -> Result<(), String> {
    const FEATURES: &[&str] = &[
        // Keep this persistence boundary in exact sync with the existing UI catalog.
        // The public workspace contract roundtrips every offered ID; unknown IDs still fail.
        "android_local_diagnostics", "mobile_ordinary_decision", "mobile_research_evidence_publication",
        "system_asset_access", "android_identity_read", "mobile_fold_navigation",
        "asset_visualization_separation", "pdf_extraction_diagnostics", "identity_service_startup_privacy",
        "identity_cache_feedback_privacy", "identity_ipc_failure_diagnostics",
        "fund_execution_history_feedback_privacy", "summary_history_feedback_privacy",
        "dividend_history_feedback_privacy", "account_cash_history_feedback_privacy",
        "independent_template_history_feedback_privacy", "research_worker_failure_recovery",
        "archive_history_feedback_privacy", "calendar_history_feedback_privacy",
        "journal_history_feedback_privacy", "research_history_feedback_privacy",
        "broker_history_feedback_privacy", "ledger_uncertain_confirmation_receipt",
        "holding_source_report_provenance", "portfolio_independent_distribution",
        "portfolio_cross_date_reinvestment", "settings_draft_guard", "feature_review_save_receipt",
        "portfolio_fund_reinvestment_actual_costs", "portfolio_fund_reinvestment_factors",
        "portfolio_fund_capital_factors", "portfolio_mixed_fund_factors", "portfolio_net_worth_freeze",
        "portfolio_xirr_single_sign", "fund_actual_settlement_source", "fund_pending_redemption_source",
        "fund_account_cash", "fund_source_cost", "fund_history", "fund_original_upload",
        "fund_manual_original", "fund_confirmed_holdings", "archive_mapping_templates",
        "archive_trade_table", "research_pdf_rectification", "research_image_rectification",
        "research_pdf_crop", "research_image_crop", "research_pdf_orientation", "research_image_orientation",
        "research_pdf_scan", "research_image_ocr", "ai_connection_test", "ai_service_settings",
        "credential_failure_feedback", "market_draft_protection", "mixed_frozen_money_contribution",
        "valuation_frozen_sources", "security_cash_attribution", "corporate_dividend_receipt",
        "local_watch_scheduler", "fund_parse_feedback_privacy", "database_health", "fund_pending_source",
        "mobile_ordinary_valuation_publication",
        "accounts_import", "ibkr_activity_inventory", "funds", "term_deposits", "portfolio_returns", "research", "valuation",
        "opportunities", "journal", "market", "alerts", "ai", "sync",
        "backup_recovery", "identity_runtime", "about", "privacy", "workspace_exit_guard", "engineering",
        "securities_watchlist", "watchlist_quick_edit", "holdings_cumulative_total", "extended_market_quotes",
        "workspace_ui", "settings_information_architecture", "app_header_skin",
        "mobile_private_m1", "mobile_fold_configuration", "mobile_private_task_checkpoint",
        "approved_asset_research_navigation", "fund_screenshot_calibration", "asset_market_revaluation",
        "asset_metrics_collapse", "asset_platform_visibility", "asset_auto_lock_duration",
        "ibkr_manual_activity_pdf", "ibkr_month_parsed_source", "ibkr_token_private_store",
        "ibkr_standard_source_audit", "pil_security_source_attribution", "market_volatility_history",
        "ordinary_ai_history", "ordinary_estimate_capture", "ordinary_cash_capture",
        "ordinary_review_meeting", "mobile_ordinary_watch_location",
    ];
    if choices.keys().any(|key| !FEATURES.contains(&key.as_str())) {
        return Err("功能审阅包含当前版本不认识的功能，请更新软件后再保存。".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn current_activity_and_term_deposit_review_choices_can_be_saved() {
        let choices = BTreeMap::from([
            ("ibkr_activity_inventory".into(), FeatureReviewChoice::Keep),
            ("term_deposits".into(), FeatureReviewChoice::AdjustEntry),
            ("workspace_exit_guard".into(), FeatureReviewChoice::Keep),
        ]);
        assert!(validate(&choices).is_ok());
    }

    #[test]
    fn legacy_feature_choices_stay_readable_and_default_to_visible() {
        let result = decode(r#"{"funds":"keep"}"#, 7).unwrap();
        assert_eq!(result.revision, 7);
        assert_eq!(result.feature_review.get("funds"), Some(&FeatureReviewChoice::Keep));
        assert!(!result.hide_financial_data);
        assert_eq!(result.report_currency, None);
        assert!(!result.ai_execution_enabled);
    }

    #[test]
    fn future_privacy_format_fails_closed_instead_of_silently_resetting() {
        let error = decode(r#"{"version":5,"feature_review":{},"hide_financial_data":true,"report_currency":"USD","ai_execution_enabled":true}"#, 8).unwrap_err();
        assert!(error.contains("更新"));
    }

    #[test]
    fn previous_privacy_format_keeps_its_choice_without_report_currency() {
        let value = decode(r#"{"version":2,"feature_review":{},"hide_financial_data":true}"#, 9).unwrap();
        assert!(value.hide_financial_data);
        assert_eq!(value.report_currency, None);
        assert!(!value.ai_execution_enabled);
    }

    #[test]
    fn malformed_report_currency_is_not_silently_replaced() {
        let error = decode(r#"{"version":3,"feature_review":{},"hide_financial_data":false,"report_currency":"usd"}"#, 10).unwrap_err();
        assert!(error.contains("报告币"));
    }

    #[test]
    fn legacy_ai_permission_defaults_off_and_v4_preserves_explicit_choice() {
        let old = decode(r#"{"version":3,"feature_review":{},"hide_financial_data":false,"report_currency":"USD"}"#, 2).unwrap();
        assert!(!old.ai_execution_enabled);
        let enabled = decode(r#"{"version":4,"feature_review":{},"hide_financial_data":false,"report_currency":"USD","ai_execution_enabled":true}"#, 3).unwrap();
        assert!(enabled.ai_execution_enabled);
        assert_eq!(enabled.report_currency.as_deref(), Some("USD"));
        assert!(decode(r#"{"version":4,"feature_review":{},"hide_financial_data":false,"report_currency":null}"#, 4).is_err(), "missing AI permission must not become implicit consent");
    }
}
