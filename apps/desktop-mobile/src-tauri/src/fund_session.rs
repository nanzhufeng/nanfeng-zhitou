//! Shared authenticated fund-session coordination; Ledger owns every financial rule.
use nanfeng_storage::{credentials::KeyRepository, ledger_workflow::Ledger};
fn current<K: KeyRepository>(ledger: &mut Ledger<K>, now: i64) -> Result<Box<crate::ledger::Response>, String> {
    let mut response=crate::ledger::execute(ledger, crate::ledger::Request::Accounts, now)?;
    response.files=ledger.recent_files()?;
    Ok(Box::new(response))
}
pub(crate) fn file<K: KeyRepository>(
        ledger: &mut Ledger<K>, file_pending: &mut Option<(crate::ledger::FundPreview, i64)>, result: &mut Option<Box<crate::ledger::Response>>,
        operation: &crate::ledger::Request,
        now: i64,
    ) -> Result<bool, String> {
        match operation {
            crate::ledger::Request::FundPrepare { file_id } => {
                let file = ledger.fund_file_by_id(file_id)?
                    .item
                    .ok_or("基金文件不在当前身份审阅范围")?
                    .file;
                if !file.issues.is_empty() {
                    return Err("基金文件解析失败，不能确认".into());
                }
                let preview = crate::ledger::FundPreview {
                    token: nanfeng_storage::credentials::KeyId::generate()
                        .map_err(|error| error.to_string())?
                        .to_string(),
                    file,
                };
                (*file_pending) = Some((preview.clone(), now));
                let mut response = current(ledger, now)?;
                response.fund_preview = Some(preview);
                *result = Some(response);
                Ok(true)
            }
            crate::ledger::Request::FundConfirm { token, confirmed } => {
                let (preview, created) =
                    (*file_pending).take().ok_or("请先重新预览基金原始资料")?;
                if !confirmed || preview.token != *token || now < created || now - created > 300_000
                {
                    return Err("基金确认预览无效或未明确确认".into());
                }
                let receipt = ledger.confirm_fund(
                    &preview.file.id,
                    &preview.file.raw_sha256,
                    true,
                    now,
                )?;
                let mut response = current(ledger, now)?;
                response.fund_receipt = Some(receipt);
                response.fund_view = Some(ledger.fund_view()?);
                *result = Some(response);
                Ok(true)
            }
            _ => Ok(false),
        }
    }
pub(crate) fn order<K: KeyRepository>(
        ledger: &mut Ledger<K>, order_pending: &mut Option<nanfeng_storage::identity_fund_orders::Preview>, result: &mut Option<Box<crate::ledger::Response>>,
        operation: &crate::ledger::Request,
        now: i64,
    ) -> Result<bool, String> {
        let preview = match operation {
            crate::ledger::Request::FundOrderPrepare { draft } => Some(
                ledger
                    .prepare_fund_order(draft.clone(), now)?,
            ),
            crate::ledger::Request::FundTerminationPrepare { draft } => Some(
                ledger
                    .prepare_fund_termination(draft.clone(), now)?,
            ),
            crate::ledger::Request::FundConfirmationPrepare { file_id } => Some(
                ledger
                    .prepare_fund_confirmation(file_id, now)?,
            ),
            crate::ledger::Request::FundOrderFinish {
                token,
                publish,
                confirmed,
            } => {
                let preview = (*order_pending)
                    .take()
                    .ok_or("请重新预览本地候选或独立确认资料")?;
                if preview.id() != token || (*publish && !*confirmed) {
                    return Err("基金预览标识或明确确认无效".into());
                }
                ledger
                    .finish_fund_order_preview(&preview, *publish, now)?;
                let mut response = current(ledger, now)?;
                response.fund_orders_view =
                    Some(ledger.fund_order_view(now)?);
                response.fund_view = Some(ledger.fund_view()?);
                *result = Some(response);
                return Ok(true);
            }
            _ => return Ok(false),
        };
        let preview = preview.expect("fund order prepare branch sets a preview");
        (*order_pending) = Some(preview.clone());
        let mut response = current(ledger, now)?;
        response.fund_order_preview = Some(preview);
        *result = Some(response);
        Ok(true)
    }
pub(crate) fn settlement<K: KeyRepository>(
        ledger: &mut Ledger<K>, order_pending: &mut Option<nanfeng_storage::identity_fund_orders::Preview>, settlement_pending: &mut Option<Box<nanfeng_storage::fund_settlements::Preview>>, result: &mut Option<Box<crate::ledger::Response>>,
        operation: &crate::ledger::Request,
        now: i64,
    ) -> Result<(), String> {
        use crate::ledger::Request as F;
        match operation {
            F::FundSettlementPrepare { draft } => {
                (*order_pending) = None;
                (*settlement_pending) = None;
                let preview = ledger
                    .prepare_fund_settlement(draft.clone(), now)?;
                (*settlement_pending) = Some(Box::new(preview.clone()));
                let mut response = current(ledger, now)?;
                response.fund_settlement_preview = Some(Box::new(preview));
                *result = Some(response);
            }
            F::FundSettlementFinish {
                token,
                publish,
                confirmed,
            } => {
                let preview = (*settlement_pending)
                    .take()
                    .ok_or("请重新预览基金现金衔接")?;
                if preview.id != *token || (*publish && !*confirmed) {
                    return Err("结算预览标识或复选确认无效".into());
                }
                ledger
                    .finish_fund_settlement(&preview, *publish, now)?;
                let mut response = current(ledger, now)?;
                response.fund_settlement_view = Some(
                    ledger
                        .fund_settlement_view()?,
                );
                response.snapshot = Some(
                    ledger
                        .read(&preview.context.account, now)?,
                );
                *result = Some(response);
            }
            _ => return Err("非基金现金衔接请求".into()),
        }
        Ok(())
    }

pub(crate) fn preserves_settlement(operation: &crate::ledger::Request) -> bool {
    use crate::ledger::Request as F;
    matches!(
            operation,
            F::Accounts
                | F::DatabaseHealth
                | F::Read { .. }
                | F::TermDepositRead { .. }
                | F::Receipt
                | F::FileReceipt { .. }
                | F::CashReports
                | F::FileSources { .. }
                | F::HoldingSources { .. }
                | F::HoldingSource { .. }
                | F::HoldingReports
                | F::HoldingReportsPage { .. }
                | F::ActivityCashMapping { .. }
                | F::Terminal { .. }
                | F::SummaryRead { .. }
                | F::FundProfitOrderSources { .. }
                | F::SummaryHistory
                | F::FxArchiveReceipt { .. }
                | F::PortfolioReturnHistory
                | F::PortfolioReturnHistoryPage { .. }
                | F::PortfolioReturnById { .. }
                | F::PortfolioReturnContribution { .. }
                | F::PortfolioReturnTransferFeeTaxCost { .. }
                | F::InvestmentReviewView
                | F::MeetingView { .. }
                | F::MarketQuoteInputs { .. }
                | F::MarketQuoteRead { .. }
                | F::FoundationRecover { .. }
                | F::SecurityHistory { .. }
                | F::FxArchiveHistory { .. }
                | F::WatchSchedulerState
                | F::WatchSchedulerStopAll
                | F::WatchNotificationControl { .. }
                | F::CorporateSourceRead { .. }
                | F::CorporateSourceView { .. }
                | F::DividendReceiptView { .. }
                | F::DividendReceiptRead { .. }
                | F::CorporateApplicationRead { .. }
                | F::SellPriceObserve { .. }
                | F::SellFollowupView
                | F::TypedDecisionView
                | F::TypedDecisionListings { .. }
                | F::ExecutionLinkChoices { .. }
                | F::FundExecutionLinkChoices { .. }
                | F::FundExecutionLinkView
                | F::SummaryScopeView
                | F::FundView
                | F::FundHistoryPage { .. }
                | F::FundFileById { .. }
                | F::FundFileMatch { .. }
                | F::FundOverlapView
                | F::FundOverlapValue { .. }
                | F::FundSettlementView
                | F::FundOrdersView
                | F::ResearchView { .. }
                | F::ResearchCompare { .. }
                | F::ValuationView { .. }
                | F::ValuationPortfolioSource { .. }
                | F::ValuationConcentrationInventory { .. }
                | F::SyncView
                | F::WatchView
                | F::WatchlistView
                | F::AiView
                | F::RecoveryList
        )
}
