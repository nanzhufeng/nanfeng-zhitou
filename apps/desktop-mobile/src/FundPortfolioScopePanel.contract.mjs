import {Window} from 'happy-dom';
import assert from "node:assert/strict";
import {createElement} from "react";
import {renderToStaticMarkup} from "react-dom/server";
import {createServer} from "vite";

const scope={id:"scope-1",owner:"owner-1",label:"基金范围",cash_accounts:[],groups:[],reason:"人工核对",confirmed_ms:0};
const group={id:"group-1",account:"account-1",catalog:"catalog-1",fund:"fund-1",label:"基金账户",fund_code:"FUND",anchor:"statement-1",explicit_account:true};
const unknownValue={scope,excluded_cash:[],excluded_groups:[],nav_max_age_ms:86400000,rows:[{group,sources:["statement-1"],currency:"CNY",confirmed_shares:"10",value:null,nav:{state:"unknown",reason:"missing_nav"},converted:{amount:null,rate:null,issue:"direct_fx_missing"},issues:[]}]};
const emptyValue={...unknownValue,rows:[]};

const server=await createServer({server:{middlewareMode:true,watch:null},appType:"custom"});
try {
  const {FundPortfolioRows}=await server.ssrLoadModule("/src/FundPortfolioScopePanel.tsx");
  const unknown=renderToStaticMarkup(createElement(FundPortfolioRows,{value:unknownValue,currency:"USD"}));
  assert.match(unknown,/净值未知，须复核/);
  assert.match(unknown,/净值缺口：缺少有效净值/);
  assert.match(unknown,/汇率缺口：缺少直接汇率来源/);
  const view=new Window();view.document.body.innerHTML=unknown;assert.match(view.document.querySelector('pre').textContent,/direct_fx_missing/);for(const detail of view.document.querySelectorAll('details'))detail.remove();assert.doesNotMatch(view.document.body.textContent,/direct_fx_missing/);await view.happyDOM.close();
  const empty=renderToStaticMarkup(createElement(FundPortfolioRows,{value:emptyValue,currency:"CNY"}));
  assert.match(empty,/当前范围未纳入基金持仓；范围金额不代表基金为零或资料完整/);
} finally {
  await server.close();
}

console.log("fund portfolio scope panel contract passed");
