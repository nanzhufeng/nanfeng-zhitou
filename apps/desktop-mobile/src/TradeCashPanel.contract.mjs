import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {test} from "node:test";

const source=readFileSync(new URL("./TradeCashPanel.tsx",import.meta.url),"utf8");

test("cross-currency trade cash pairing exposes proof instead of an editable rate",()=>{
 for(const text of ["trade_cash_fx_pair_preview","汇率最长时效（秒）","汇率明确路径（逗号分隔）","不允许在此手填汇率","汇率观察","确认只追加配对或撤回记录，不改成交、现金或汇率事实"]){
  assert.ok(source.includes(text),text);
 }
 assert.ok(source.includes('item.status==="fx_selection_required"'));
 assert.ok(source.includes('item.trade_currency!==item.cash_currency'));
 assert.ok(!source.includes("FX 汇率<input"));
});
