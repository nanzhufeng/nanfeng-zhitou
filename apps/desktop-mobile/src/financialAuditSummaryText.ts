export type FinancialAuditCounts = {
  source_files: number;
  cash_checks: number;
  holding_checks: number;
  liability_events: number;
  liability_history_events?: number;
  liability_cash_binding_events?: number;
  trade_cash_binding_events?: number;
  fund_holding_disclosures?: number;
  direct_holding_snapshots?: number;
  fund_overlap_caches?: number;
};

export function financialAuditSummaryText(value: FinancialAuditCounts): string {
  return `来源 ${value.source_files} · 现金核对 ${value.cash_checks} · 持仓核对 ${value.holding_checks} · 负债事实 ${value.liability_events} · 零负债历史 ${value.liability_history_events ?? 0} · 负债现金配对 ${value.liability_cash_binding_events ?? 0} · 成交现金配对 ${value.trade_cash_binding_events ?? 0} · 基金披露 ${value.fund_holding_disclosures ?? 0} · 直接持仓快照 ${value.direct_holding_snapshots ?? 0} · 重叠报告 ${value.fund_overlap_caches ?? 0}`;
}
