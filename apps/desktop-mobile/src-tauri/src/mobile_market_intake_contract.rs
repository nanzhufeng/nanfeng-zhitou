use super::*;
#[path = "mobile_market_intake_assertions.rs"]
mod assertions;
#[test]
fn mobile_market_intake_original_raw_to_terminal_preserves_finance_and_readonly_owner() {
    assertions::mobile_market_intake_original_raw_to_terminal_preserves_finance_and_readonly_owner();
}
