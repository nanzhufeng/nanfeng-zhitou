import assert from 'node:assert/strict';
import {prepareMixedRecovery} from './mixed-recovery-native-probe.mjs';
import {prepareMixedIncome,visibleMixedContribution} from './mixed-income-native-probe.mjs';

async function ready(c,label){await c.waitFor(`!![...document.querySelectorAll('.ledger-shell button')].find(x=>x.textContent.trim()===${JSON.stringify(label)}&&!x.disabled&&!x.closest('fieldset')?.disabled)`);assert.equal(await c.click(label),true);}
async function route(c,label){await c.page.evaluate(`document.querySelector('button[aria-label="${label}"]').click()`);}
async function read(c,operation){
 await c.page.evaluate(`(()=>{window.__g10Read={pending:true};(async()=>{const invoke=window.__TAURI_INTERNALS__.invoke;const s=await invoke('identity_action',{request:{action:'boot'}});const r=await invoke('identity_action',{request:{action:'finance',key:s.profile.authority+'-'+s.profile.user_id,access_id:s.access_id,operation:${JSON.stringify(operation)}}});window.__g10Read={pending:false,result:r};})().catch(e=>window.__g10Read={pending:false,error:String(e)})})()`);
 await c.waitFor(`window.__g10Read?.pending===false`);const r=await c.page.evaluate(`window.__g10Read`);assert.equal(r.error,undefined);assert.equal(r.result.error,null);return r.result.finance;
}
async function file(c,selector,name,raw){await c.page.evaluate(`(()=>{const i=document.querySelector(${JSON.stringify(selector)}),d=new DataTransfer();d.items.add(new File([${JSON.stringify(JSON.stringify(raw))}],${JSON.stringify(name)},{type:'application/json'}));i.files=d.files;i.dispatchEvent(new Event('change',{bubbles:true}));})()`);}
async function query(c,scope){
 await route(c,'组合');await c.waitFor(`!!document.querySelector('select[aria-label="已确认组合范围"] option[value="${scope}"]')`);
 assert.equal(await c.choose('select[aria-label="已确认组合范围"]',scope),true);
 // Scope selection starts a normal current-time auto read. Do not edit disabled
 // controls before it settles or mistake that prior report for the manual query.
 await c.waitFor(`!document.querySelector('input[aria-label="汇总业务时点"]')?.disabled&&!![...document.querySelectorAll('.ledger-shell button')].find(x=>x.textContent.trim()==='读取跨币汇总'&&!x.disabled)`);
 for(const [label,value] of [['报告币','USD'],['汇总业务时点','2026-09-20T00:00'],['汇总UTC偏移','-240'],['汇总行情时效','300'],['汇总FX时效','300']])assert.equal(await c.fill(`input[aria-label="${label}"]`,value),true);
 await ready(c,'读取跨币汇总');await c.waitFor(`document.querySelector('[aria-label="当前跨币汇总"]')?.innerText.includes('业务时点 2026-09-20T00:00:00.000Z')&&![...document.querySelectorAll('.ledger-shell button')].find(x=>x.textContent.trim()==='读取跨币汇总')?.disabled`);
}
export async function runMixedPortfolio(c,listing){
 const s=await prepareMixedRecovery(c,null);
 s.total='1043';s.pnl='20';s.fundValue='4';s.cash='699';s.termPrincipal='100';
 if(process.env.NANFENG_NATIVE_G10_MIXED_INCOME_PROBE==='1')await prepareMixedIncome(c,s);
 const at=Date.parse('2026-09-20T00:00Z');
 await route(c,'投资终端');await c.waitFor(`!!document.querySelector('select[aria-label="终端账户"]')`);assert.equal(await c.choose('select[aria-label="终端账户"]',s.account),true);
 await c.waitFor(`!!document.querySelector('select[aria-label="行情证券"] option:not([value=""])')`);
 assert.equal(await c.choose('select[aria-label="行情证券"]',listing),true);
 console.log('G10 selected market listing:',await c.page.evaluate(`document.querySelector('select[aria-label="行情证券"] option:checked').textContent`));
 await c.page.evaluate(`document.querySelector('[aria-label="统一账户与市场视图"] details').open=true`);
 for(const [kind,raw] of [['quote',{kind:'quote',effective_ms:at,price:'120',status:'derived_estimate',interval:'tick'}],['session',{kind:'session',effective_ms:at,status:'trading'}]]){
  if(kind==='session')await c.page.evaluate(`(()=>{const i=[...document.querySelectorAll('[aria-label="统一账户与市场视图"] select')].find(x=>x.closest('label')?.textContent.includes('覆盖程度'));i.value='complete';i.dispatchEvent(new Event('change',{bubbles:true}));})()`);
  assert.equal(await c.fill('input[aria-label="行情来源名称"]','Synthetic mixed quote series'),true);
  await file(c,'input[aria-label="本地行情JSON"]',kind+'.json',raw);
  try{await c.waitFor(`document.querySelector('select[aria-label="文件类型"]')?.value===${JSON.stringify(kind)}&&document.querySelector('input[aria-label="行情市场日期"]')?.value==='2026-09-19'`);}catch(e){console.log('G10 market metadata:',await c.page.evaluate(`({kind:document.querySelector('select[aria-label="文件类型"]').value,date:document.querySelector('input[aria-label="行情市场日期"]').value,offset:document.querySelector('input[aria-label="终端UTC偏移"]').value,files:document.querySelector('input[aria-label="本地行情JSON"]').files.length})`));throw e;}
  await c.page.evaluate(`document.querySelector('[aria-label="统一账户与市场视图"] input[type=checkbox]:not(:checked)')?.click()`);
  const before=await c.page.evaluate(`document.querySelector('[aria-label="统一账户与市场视图"] > p[role=status]')?.innerText??''`);
  await ready(c,'归档行情文件并保留原始证据');await c.waitFor(`(()=>{const t=document.querySelector('[aria-label="统一账户与市场视图"] > p[role=status]')?.innerText??'';return t.includes('已归档')&&t!==${JSON.stringify(before)}})()`);
 }
 await route(c,'组合');await c.waitFor(`!!document.querySelector('[aria-label="组合范围映射"]')`);await c.page.evaluate(`document.querySelector('[aria-label="组合范围映射"]').open=true`);await ready(c,'读取全部可选账户与持仓');
 await c.waitFor(`!!document.querySelector('[aria-label^="范围基金 "]:not(:disabled)')&&!document.querySelector('input[aria-label="组合范围名称"]')?.disabled`);
 const group=await c.page.evaluate(`document.querySelector('[aria-label^="范围基金 "]:not(:disabled)').getAttribute('aria-label').slice(5)`);
 for(const [label,value] of [['组合范围名称','Synthetic mixed securities term fund'],['组合范围核对理由','Synthetic exact account and independent confirmed fund shares']])assert.equal(await c.fill(`input[aria-label="${label}"]`,value),true);
 await c.page.evaluate(`document.querySelector('[aria-label="范围现金 ${s.account}"]:not(:checked)')?.click();document.querySelector('[aria-label="范围基金 ${group}"]:not(:checked)')?.click()`);
 if(s.income)console.log('G10 exact normal scope form:',JSON.stringify(await c.page.evaluate(`({name:document.querySelector('input[aria-label="组合范围名称"]').value,reason:document.querySelector('input[aria-label="组合范围核对理由"]').value,selected:[...document.querySelectorAll('[aria-label="组合范围映射"] input[type=checkbox]:checked')].map(x=>x.getAttribute('aria-label'))})`)));
 await ready(c,'预览所选组合范围');await c.waitFor(`!!document.querySelector('[aria-label="组合范围确认预览"]')`);await c.page.evaluate(`document.querySelector('[aria-label="组合范围确认预览"] input[type=checkbox]').click()`);await ready(c,'确认保存组合范围');await c.waitFor(`!!document.querySelector('select[aria-label="已确认组合范围"]')?.value`);
 s.scope=await c.page.evaluate(`document.querySelector('select[aria-label="已确认组合范围"]').value`);
 await query(c,s.scope);const missing=await c.page.evaluate(`document.querySelector('[aria-label="当前跨币汇总"]').innerText`);assert.match(missing,/账本范围估算总值：Unknown USD/);assert.match(missing,s.income?/确认份额 10 × 有效净值 3 = 30 CNY/:/确认份额 10 × 有效净值 2 = 20 CNY/);if(s.income)assert.doesNotMatch(missing,/定期存款未收回本金 100/);else assert(missing.includes(`定期存款未收回本金 ${s.termPrincipal}`));
 await c.page.evaluate(`[...document.querySelectorAll('details')].find(x=>x.querySelector('summary')?.textContent==='独立归档本地FX证据').open=true`);
 await file(c,'input[aria-label="本地FX文件"]','synthetic-mixed-fx.json',{base:'CNY',quote:'USD',rate:'0.2',effective_ms:at,source:'Synthetic mixed direct FX; declared official, external unverified',status:'official',timezone:'Etc/UTC',offset:0,market_date:'2026-09-20',session:'trading'});
 assert.equal(await c.fill('input[aria-label="FX归档理由"]','Synthetic mixed direct FX 20 CNY = 4 USD'),true);
 await c.page.evaluate(`[...document.querySelectorAll('details')].find(x=>x.querySelector('summary')?.textContent==='独立归档本地FX证据').querySelector('input[type=checkbox]').click()`);await ready(c,'明确归档FX原始证据');await c.waitFor(`document.querySelector('[aria-label="身份多币种汇总"]')?.innerText.includes('正常FX回执已核实本次原文件与理由')`);
 await query(c,s.scope);s.visible=await c.page.evaluate(`document.querySelector('[aria-label="当前跨币汇总"]').innerText`);
 // Independently: 1000 - 201 - 100 cash + 2*120 securities + 100 term principal + 10*2*0.2 fund.
 assert(s.visible.includes(`账本范围估算总值：${s.total} USD`));assert(s.visible.includes(`现金（按交收时点推算） ${s.cash} · 成交口径持仓估算 240`));if(!s.income)assert(s.visible.includes(`定期存款未收回本金 ${s.termPrincipal}`));assert(s.visible.includes(`换算 ${s.fundValue} USD`));
 await c.page.evaluate(`document.querySelector('[aria-label="本次换算的FX原始来源"]').open=true`);assert.match(await c.page.evaluate(`document.querySelector('[aria-label="本次换算的FX原始来源"]').innerText`),/Synthetic mixed direct FX/);
 await c.page.evaluate(`document.querySelector('[aria-label="当前跨币汇总"] input[type=checkbox]').click()`);await ready(c,'确认冻结汇总');await c.waitFor(`!![...document.querySelectorAll('[aria-label="身份多币种汇总"] summary')].find(x=>x.textContent.startsWith('冻结 '))`);
 s.frozen=(await read(c,{action:'summary_history'})).summary_history[0];assert.equal(s.frozen.report.total,s.total);assert.equal(s.frozen.report.query.fund_scope.id,s.scope);assert.equal(s.frozen.report.fund_portfolio.rows.length,1);
 await c.page.evaluate(`document.querySelector('[aria-label="范围收益分析"]').open=true`);assert.equal(await c.fill('input[aria-label="收益期初 UTC 日期时间"]','2026-09-19T00:00'),true);await ready(c,'读取范围收益来源');await c.waitFor(`document.querySelector('[aria-label="范围收益分析"]')?.innerText.includes('需审阅')`);
 // The only cash flow is the normally confirmed term funding: internal to this
 // selected account + principal range, not a fabricated external contribution.
 const flow=await c.page.evaluate(`[...document.querySelectorAll('[aria-label="范围收益分析"] fieldset')].map(x=>x.innerText)`);assert.equal(flow.length,s.income?2:1);for(const text of flow)assert.match(text,/定存|term-deposit/);
 const flowSelector='[aria-label="范围收益分析"] fieldset select';assert.equal(await c.choose(flowSelector,'settlement'),true);
 assert.equal(await c.fill('[aria-label="范围收益分析"] fieldset input','Synthetic confirmed term funding internal to the exact range'),true);
 if(s.income)await reviewIncomeFlows(c);
 assert.equal(await c.fill('input[aria-label="收益审阅说明"]','Synthetic mixed range; opening quotation/FX absent; preserve Unknown'),true);await c.page.evaluate(`document.querySelector('input[aria-label="确认收益口径"]').click()`);await ready(c,'预览范围收益');await c.waitFor(`!!document.querySelector('input[aria-label="确认冻结收益"]')`);await c.page.evaluate(`document.querySelector('input[aria-label="确认冻结收益"]').click()`);await ready(c,'冻结范围收益');await c.waitFor(`!![...document.querySelectorAll('[aria-label="范围收益分析"] summary')].find(x=>x.textContent.startsWith('收益冻结 '))`);
 s.returns=(await read(c,{action:'portfolio_return_history_page',offset:0})).portfolio_return_history[0];assert.equal(s.returns.report.sources.closing.total,s.total);assert.equal(s.returns.report.sources.opening.total,null);
 console.log('G10 mixed normal frozen:',JSON.stringify({scope:s.scope,summary:s.frozen.id,return:s.returns.id,total:s.total,cash:s.cash,securities:'240',term_principal:s.termPrincipal,fund:s.fundValue,confirmed_income:!!s.income,missing_fx_rejected:true,opening_unknown:true}));
 await completeOpening(c,s,listing);return s;
}
async function completeOpening(c,s,listing){
 const at=Date.parse('2026-09-19T00:00Z');
 await route(c,'投资终端');await c.waitFor(`!!document.querySelector('select[aria-label="行情证券"]')`);assert.equal(await c.choose('select[aria-label="行情证券"]',listing),true);await c.page.evaluate(`document.querySelector('[aria-label="统一账户与市场视图"] details').open=true`);
 for(const [kind,raw] of [['quote',{kind:'quote',effective_ms:at,price:'110',status:'derived_estimate',interval:'tick'}],['session',{kind:'session',effective_ms:at,status:'trading'}]]){
  if(kind==='session')await c.page.evaluate(`(()=>{const i=[...document.querySelectorAll('[aria-label="统一账户与市场视图"] select')].find(x=>x.closest('label')?.textContent.includes('覆盖程度'));i.value='complete';i.dispatchEvent(new Event('change',{bubbles:true}));})()`);
  assert.equal(await c.fill('input[aria-label="行情来源名称"]','Synthetic mixed quote series'),true);await file(c,'input[aria-label="本地行情JSON"]','opening-'+kind+'.json',raw);await c.waitFor(`document.querySelector('select[aria-label="文件类型"]')?.value===${JSON.stringify(kind)}&&document.querySelector('input[aria-label="行情市场日期"]')?.value==='2026-09-18'`);
  await c.page.evaluate(`document.querySelector('[aria-label="统一账户与市场视图"] input[type=checkbox]:not(:checked)')?.click()`);const before=await c.page.evaluate(`document.querySelector('[aria-label="统一账户与市场视图"] > p[role=status]')?.innerText??''`);await ready(c,'归档行情文件并保留原始证据');await c.waitFor(`(()=>{const t=document.querySelector('[aria-label="统一账户与市场视图"] > p[role=status]')?.innerText??'';return t.includes('已归档')&&t!==${JSON.stringify(before)}})()`);
 }
 await query(c,s.scope);await c.page.evaluate(`[...document.querySelectorAll('details')].find(x=>x.querySelector('summary')?.textContent==='独立归档本地FX证据').open=true`);
 await file(c,'input[aria-label="本地FX文件"]','synthetic-opening-fx.json',{base:'CNY',quote:'USD',rate:'0.2',effective_ms:at,source:'Synthetic mixed opening direct FX; declared official, external unverified',status:'official',timezone:'Etc/UTC',offset:0,market_date:'2026-09-19',session:'trading'});
 assert.equal(await c.fill('input[aria-label="FX归档理由"]','Synthetic opening direct FX 20 CNY = 4 USD'),true);await c.page.evaluate(`[...document.querySelectorAll('details')].find(x=>x.querySelector('summary')?.textContent==='独立归档本地FX证据').querySelector('input[type=checkbox]').click()`);await ready(c,'明确归档FX原始证据');await c.waitFor(`document.querySelector('[aria-label="身份多币种汇总"]')?.innerText.includes('正常FX回执已核实本次原文件与理由')`);
 await query(c,s.scope);await c.page.evaluate(`document.querySelector('[aria-label="范围收益分析"]').open=true`);assert.equal(await c.fill('input[aria-label="收益期初 UTC 日期时间"]','2026-09-19T00:00'),true);await ready(c,'读取范围收益来源');await c.waitFor(`document.querySelector('[aria-label="范围收益分析"]')?.innerText.includes('期初 1023，期末 ${s.total} USD')`);
 if(s.income)await reviewIncomeFlows(c);
 assert.equal(await c.choose('[aria-label="范围收益分析"] fieldset select','settlement'),true);assert.equal(await c.fill('[aria-label="范围收益分析"] fieldset input','Synthetic confirmed term funding internal to the exact range'),true);assert.equal(await c.fill('input[aria-label="收益审阅说明"]','Synthetic mixed confirmed opening and closing; term funding internal; no supplied interest'),true);await c.page.evaluate(`document.querySelector('input[aria-label="确认收益口径"]').click()`);await ready(c,'预览范围收益');await c.waitFor(`!!document.querySelector('input[aria-label="确认冻结收益"]')`);await c.page.evaluate(`document.querySelector('input[aria-label="确认冻结收益"]').click()`);await ready(c,'冻结范围收益');await c.waitFor(`document.querySelector('[aria-label="范围收益分析"]')?.innerText.includes('已冻结范围、现金流审阅及各指标状态')`);
 s.positive=(await read(c,{action:'portfolio_return_history_page',offset:0})).portfolio_return_history[0];console.log('G10 positive mixed independent result:',JSON.stringify(s.positive.report.result));assert.notEqual(s.positive.id,s.returns.id);assert.equal(s.positive.report.sources.opening.total,'1023');assert.equal(s.positive.report.sources.closing.total,s.total);assert.equal(s.positive.report.result.money_pnl,s.pnl);assert.equal(s.positive.report.result.external_total,'0');for(const flow of s.positive.report.sources.flows)assert.equal(flow.fixed_external,false);
 const result=s.positive.report.result;assert.deepEqual(result.issues,[]);assert.equal(result.twr.status,'certified');assert.equal(BigInt(result.twr.numerator)*1023n,BigInt(s.pnl)*BigInt(result.twr.denominator));assert.equal(result.twr.subperiods,1);
 const scaled=v=>{const [i,f='']=v.split('.');return BigInt(i)*10n**12n+BigInt(f.padEnd(12,'0'));};assert(scaled(result.twr.interval.lower)*1023n<=BigInt(s.pnl)*10n**12n&&scaled(result.twr.interval.upper)*1023n>=BigInt(s.pnl)*10n**12n);
 assert.equal(result.xirr.algorithm,'xirr-act365-bounded-endpoints-v2');assert.equal(result.xirr.day_basis,'utc_act_365_fixed');assert.equal(result.xirr.status.status,'no_root_in_range');assert.equal(result.xirr.maximum_rate,'100');assert(1043n**365n>101n*1023n**365n,'independent annualized growth exceeds the solver maximum rate 100');assert.equal(result.approximate,null);
 s.positiveVisible=await frozenVisible(c,s.positive.id);assert(s.positiveVisible.includes(`历史冻结 · 区间金额盈亏：${s.pnl} USD`));assert(s.positiveVisible.includes(`期初 1023 · 期末 ${s.total} · 外部净入金 0`));assert(s.positiveVisible.includes(`TWR（累计）：精确累计比率 ${result.twr.numerator}/${result.twr.denominator}`));assert.match(s.positiveVisible,/XIRR（年化）：指定利率范围内无根/);
 if(s.income){
  s.contribution=(await read(c,{action:'portfolio_return_contribution',id:s.positive.id})).portfolio_return_contribution;
  assert.equal(s.contribution.total_money_contribution,'24');assert.equal(s.contribution.components.find(x=>x.component_id.startsWith('account:')).money_contribution,'22');assert.equal(s.contribution.components.find(x=>x.component_id.startsWith('fund:')).money_contribution,'2');
  s.interest=(await read(c,{action:'portfolio_return_settled_term_interest',id:s.positive.id})).portfolio_return_settled_term_interest;assert.equal(s.interest.total,'2');
  s.contributionVisible=await visibleMixedContribution(c,s);
 }
 s.unknownVisible=await frozenVisible(c,s.returns.id);assert.equal(s.returns.report.result.money_pnl,null);assert(s.returns.report.result.issues.includes('opening_scope_value_incomplete'));
 const term=await read(c,{action:'term_deposit_read',account:s.account});const fund=await read(c,{action:'fund_view'});const orders=await read(c,{action:'fund_orders_view'});
 if(s.income){assert.equal(term.term_deposits[0].projection.outstanding_principal,'0');assert.equal(term.term_deposits[0].projection.net_interest,'2');}
 s.facts={deposits:term.term_deposits,account:term.snapshot.account,trades:term.snapshot.trades,cash:term.snapshot.cash_events,trade_sources:term.snapshot.trade_sources,trade_source_locations:term.snapshot.trade_source_locations,securities:term.snapshot.securities,fund:fund.fund_view,orders:orders.fund_orders_view.facts};
}
async function frozenVisible(c,id){
 await c.page.evaluate(`document.querySelector('[aria-label="范围收益分析"]').open=true`);await ready(c,'读取收益冻结历史');await c.waitFor(`!![...document.querySelectorAll('[aria-label="范围收益分析"] details')].find(x=>x.querySelector('summary')?.textContent==='收益冻结 ${id}')`);await c.page.evaluate(`[...document.querySelectorAll('[aria-label="范围收益分析"] details')].find(x=>x.querySelector('summary')?.textContent==='收益冻结 ${id}').open=true`);return c.page.evaluate(`[...document.querySelectorAll('[aria-label="范围收益分析"] details')].find(x=>x.querySelector('summary')?.textContent==='收益冻结 ${id}').querySelector('[aria-label="冻结范围收益"]').innerText`);
}
export async function verifyMixedPortfolio(c,s){
 await query(c,s.scope);const visible=await c.page.evaluate(`document.querySelector('[aria-label="当前跨币汇总"]').innerText`);const stable=t=>t.replace(/知识截止 \d{4}-\d{2}-\d{2}T[\d:.]+Z/,'知识截止 <live-query-time>');assert.equal(stable(visible),stable(s.visible));
 const summaries=(await read(c,{action:'summary_history'})).summary_history;assert.deepEqual(summaries.find(x=>x.id===s.frozen.id),s.frozen);
 const returns=(await read(c,{action:'portfolio_return_history_page',offset:0})).portfolio_return_history;assert.deepEqual(returns.find(x=>x.id===s.returns.id),s.returns);
 assert.deepEqual(returns.find(x=>x.id===s.positive.id),s.positive);
 const term=await read(c,{action:'term_deposit_read',account:s.account});const fund=await read(c,{action:'fund_view'});const orders=await read(c,{action:'fund_orders_view'});assert.deepEqual({deposits:term.term_deposits,account:term.snapshot.account,trades:term.snapshot.trades,cash:term.snapshot.cash_events,trade_sources:term.snapshot.trade_sources,trade_source_locations:term.snapshot.trade_source_locations,securities:term.snapshot.securities,fund:fund.fund_view,orders:orders.fund_orders_view.facts},s.facts);
 await ready(c,'读取冻结汇总历史');await c.waitFor(`!![...document.querySelectorAll('[aria-label="身份多币种汇总"] details')].find(x=>x.querySelector('summary')?.textContent.startsWith('冻结 ${s.frozen.id}'))`);await c.page.evaluate(`[...document.querySelectorAll('[aria-label="身份多币种汇总"] details')].find(x=>x.querySelector('summary')?.textContent.startsWith('冻结 ${s.frozen.id}')).open=true`);
 assert((await c.page.evaluate(`[...document.querySelectorAll('[aria-label="身份多币种汇总"] details')].find(x=>x.querySelector('summary')?.textContent.startsWith('冻结 ${s.frozen.id}')).innerText`)).includes(`历史冻结 · 账本范围估算总值：${s.total} USD`));
 assert.equal(await frozenVisible(c,s.positive.id),s.positiveVisible);assert.equal(await frozenVisible(c,s.returns.id),s.unknownVisible);
 if(s.income){assert.deepEqual((await read(c,{action:'portfolio_return_contribution',id:s.positive.id})).portfolio_return_contribution,s.contribution);assert.deepEqual((await read(c,{action:'portfolio_return_settled_term_interest',id:s.positive.id})).portfolio_return_settled_term_interest,s.interest);assert.equal(await visibleMixedContribution(c,s),s.contributionVisible);}
 console.log('G10 mixed exact normal reopen:',JSON.stringify({scope:s.scope,summary:s.frozen.id,return:s.positive.id,exact_summary:true,exact_positive_return:true,exact_unknown_return:true,exact_facts:true,visible_except_live_query_time:true}));
}
async function reviewIncomeFlows(c){
 const count=await c.page.evaluate(`document.querySelectorAll('[aria-label="范围收益分析"] fieldset').length`);assert.equal(count,2);
 for(let n=0;n<count;n++){
  await c.page.evaluate(`document.querySelectorAll('[aria-label="范围收益分析"] fieldset')[${n}].setAttribute('data-income-flow','${n}')`);
  assert.equal(await c.choose(`[data-income-flow="${n}"] select`,'settlement'),true);assert.equal(await c.fill(`[data-income-flow="${n}"] input`,'Synthetic exact funding and confirmed principal-plus-interest settlement internal to selected range'),true);
 }
}
