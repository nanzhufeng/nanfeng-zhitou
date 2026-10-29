import assert from "node:assert/strict";
import { financialAuditSummaryText } from "./financialAuditSummaryText.ts";

assert.equal(
  financialAuditSummaryText({
    source_files: 3,
    cash_checks: 5,
    holding_checks: 7,
    liability_events: 2,
    liability_history_events: 4,
    liability_cash_binding_events: 6,
    trade_cash_binding_events: 8,
    fund_holding_disclosures: 10,
    direct_holding_snapshots: 12,
    fund_overlap_caches: 14,
  }),
  "来源 3 · 现金核对 5 · 持仓核对 7 · 负债事实 2 · 零负债历史 4 · 负债现金配对 6 · 成交现金配对 8 · 基金披露 10 · 直接持仓快照 12 · 重叠报告 14",
);

console.log("financial audit summary contract: 1 passed");
