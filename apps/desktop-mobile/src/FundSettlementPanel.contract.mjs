import assert from "node:assert/strict";
import fs from "node:fs";

const source=fs.readFileSync(new URL("./FundSettlementPanel.tsx",import.meta.url),"utf8");
for(const text of [
  "cashStatusText",
  "现金关联当前有效",
  "现金已修订或冲正，须复核",
  "暂无归档结算原文或基金现金衔接回执",
  "未查询到资料不代表不存在结算，不能按零处理",
  "action:\"fund_settlement_prepare\"",
  "明确保存基金现金衔接",
  "不自动修改 TWR/XIRR 分类"
]) assert.ok(source.includes(text),`missing settlement presentation contract: ${text}`);
assert.ok(!source.includes("当前状态 {r.cash_status}"),"raw settlement status must not be the only user-facing status");
console.log("fund settlement panel contract passed");
