import assert from "node:assert/strict";
import {test,after} from "node:test";
import {createServer} from "vite";
import {createElement} from "react";
import {renderToStaticMarkup} from "react-dom/server";

const server=await createServer({server:{middlewareMode:true,watch:null},appType:"custom"});
const {TermDepositPanel,DepositReconciliationCard}=await server.ssrLoadModule("/src/TermDepositPanel.tsx");
after(async()=>server.close());
const account={id:"a".repeat(32),label:"合成账户",currency:"USD",opening:"0",opening_ms:0,evidence:"fixture"};
const render=readonly=>renderToStaticMarkup(createElement(TermDepositPanel,{account,readonly,request(){throw Error("render must not write")}}));

test("portfolio exposes confirmed-cash deposit workflow without invented accrual",()=>{
  const html=render(false);
  for(const label of ["定期存款","已确认现金支出","已确认入账","当前账户尚无定期存款","合同到期日","确认登记"])assert.match(html,new RegExp(label));
  assert.doesNotMatch(html,/预计收益|自动计息|绿色卡片/);
});

test("recovery view cannot open or settle a term deposit",()=>{
  const html=render(true);
  assert.match(html,/定期存款/);
  assert.doesNotMatch(html,/确认登记|确认结清|登记定期存款|核对到期或提前支取/);
});

test("settled deposit shows actual cash receipt, interest and evidence instead of only zero principal",()=>{
  const root="a".repeat(32),receipt="b".repeat(32);
  const row={terms:{id:"c".repeat(32),principal:"100",opened_ms:"20",maturity_ms:"30",funding_cash_root:root,evidence:{source:"银行存单",natural_key:"deposit-1"}},settlement:{id:"d".repeat(32),settled_ms:"31",interest:"3",tax:"1",penalty:"0",receipt_cash_root:receipt,evidence:{source:"银行回单",natural_key:"receipt-1"}},projection:{status:"closed_matured",outstanding_principal:"0",actual_interest:"3",net_interest:"2"},funding_cash:{id:root,amount:"-100",effective_ms:"20"},receipt_cash:{id:receipt,amount:"102",effective_ms:"31"}};
  const html=renderToStaticMarkup(createElement(DepositReconciliationCard,{row,currency:"USD"}));
  for(const text of ["实际到账","102","实际利息","3","税额","1","净利息","2","银行存单","银行回单",root,receipt])assert.ok(html.includes(text),text);
  assert.doesNotMatch(html,/<strong[^>]*>0<\/strong>/);
  assert.match(html,/原始凭证文字不可用/);
  const original='合成合同本金100；利率未提供';const receiptText='合成提前支取：实际利息1、扣费5';
  const withSources={...row,terms:{...row.terms,evidence:{...row.terms.evidence,raw:[...Buffer.from(original)]}},settlement:{...row.settlement,evidence:{...row.settlement.evidence,raw:[...Buffer.from(receiptText)]}}};
  const exact=renderToStaticMarkup(createElement(DepositReconciliationCard,{row:withSources,currency:'USD'}));
  assert.ok(exact.includes(original));assert.ok(exact.includes(receiptText));
});
