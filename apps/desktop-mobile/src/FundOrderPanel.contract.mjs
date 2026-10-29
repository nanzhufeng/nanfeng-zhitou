import assert from "node:assert/strict";
import fs from "node:fs";
import {createElement} from "react";
import {renderToStaticMarkup} from "react-dom/server";
import {createServer} from "vite";

const source=fs.readFileSync(new URL("./FundOrderPanel.tsx",import.meta.url),"utf8");
for(const text of [
  "action:\"fund_view\"",
  "action:\"fund_orders_view\"",
  "重新读取此时点的基金订单与投影",
  "不按零处理，也不据此改写持仓"
]) assert.ok(source.includes(text),`missing fund-order presentation contract: ${text}`);
assert.ok(!source.includes("当前对账：{JSON.stringify(r.reconciliation.result)}"),"raw reconciliation JSON must not be rendered");

const server=await createServer({server:{middlewareMode:true,watch:null},appType:"custom"});
try {
  const {ReconciliationStatus}=await server.ssrLoadModule("/src/FundOrderPanel.tsx");
  const difference=renderToStaticMarkup(createElement(ReconciliationStatus,{result:{difference:{shares:true,nav:false,nav_date:true}},busy:false,onRefresh(){}}));
  assert.match(difference,/与来源声明存在差异（份额、净值日期）/);
  assert.match(difference,/重新读取此时点的基金订单与投影/);
  const unknown=renderToStaticMarkup(createElement(ReconciliationStatus,{result:{unknown:{reason:"conflicting_statements"}},busy:false,onRefresh(){}}));
  assert.match(unknown,/同一截止存在冲突的来源声明/);
  assert.doesNotMatch(unknown,/conflicting_statements/);
} finally {
  await server.close();
}

console.log("fund order panel contract passed");
