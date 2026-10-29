import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {verifyMergedFundProvenance} from './fund-merged-contribution-provenance.mjs';

async function ready(c,label){await c.waitFor(`!![...document.querySelectorAll('.ledger-shell button')].find(x=>x.textContent.trim()===${JSON.stringify(label)}&&!x.disabled&&!x.closest('fieldset')?.disabled)`);assert.equal(await c.click(label),true);}
async function read(c,operation){
 await c.page.evaluate(`(()=>{window.__fundContributionRead={pending:true};(async()=>{const invoke=window.__TAURI_INTERNALS__.invoke,s=await invoke('identity_action',{request:{action:'boot'}}),r=await invoke('identity_action',{request:{action:'finance',key:s.profile.authority+'-'+s.profile.user_id,access_id:s.access_id,operation:${JSON.stringify(operation)}}});window.__fundContributionRead={pending:false,result:r};})().catch(e=>window.__fundContributionRead={pending:false,error:String(e)})})()`);
 await c.waitFor(`window.__fundContributionRead?.pending===false`);const r=await c.page.evaluate(`window.__fundContributionRead`);assert.equal(r.error,undefined);assert.equal(r.result.error,null);return r.result.finance;
}
export async function prepareFundContributionOpening(c){
 await c.page.evaluate(`document.querySelector('[aria-label="基金期初持仓登记"]').open=true`);await ready(c,'读取可登记的基金声明与期初历史');
 await c.waitFor(`!![...document.querySelectorAll('select[aria-label="基金期初来源"] option')].find(x=>x.textContent.includes('SYNSET'))`);
 const source=await c.page.evaluate(`[...document.querySelectorAll('select[aria-label="基金期初来源"] option')].find(x=>x.textContent.includes('SYNSET')).value`);assert.equal(await c.choose('select[aria-label="基金期初来源"]',source),true);
 assert.equal(await c.fill('input[aria-label="基金期初账面成本"]','18'),true);assert.equal(await c.fill('input[aria-label="基金期初成本依据"]','Synthetic independent opening 10 shares cost 18 CNY before subscription'),true);
 await ready(c,'预览基金期初持仓');await c.waitFor(`!!document.querySelector('[aria-label="基金期初候选预览"]')`);await c.page.evaluate(`document.querySelector('[aria-label="基金期初候选预览"] input[type=checkbox]').click()`);await ready(c,'保存期初候选并继续核对');await c.waitFor(`!!document.querySelector('[aria-label="待核对基金期初"]')`);await ready(c,'生成并预览本人期初核对');await c.waitFor(`!!document.querySelector('[aria-label="基金期初确认预览"]')`);await c.page.evaluate(`document.querySelector('[aria-label="基金期初确认预览"] input[type=checkbox]').click()`);await ready(c,'明确保存期初持仓');await c.waitFor(`document.querySelector('[aria-label="基金期初持仓登记"]')?.textContent.includes('本人期初持仓已确认并保存')`);
}
async function visible(c,frozen,s){
 const pnl=s.redemption?'-1':'-2';
 const container=`[...document.querySelectorAll('[aria-label="范围收益分析"] details')].find(x=>x.querySelector('summary')?.textContent==='收益冻结 ${frozen.id}')`;
 await c.waitFor(`!!${container}`);await c.page.evaluate(`${container}.open=true`);await c.waitFor(`!![...${container}.querySelectorAll('button')].find(x=>x.textContent==='读取账户金额贡献'&&!x.disabled)`);await c.page.evaluate(`[...${container}.querySelectorAll('button')].find(x=>x.textContent==='读取账户金额贡献').click()`);
 await c.waitFor(`${container}.innerText.includes('总金额贡献：${pnl} CNY')`);
 const text=await c.page.evaluate(`${container}.querySelector('[aria-label="冻结收益账户贡献读取"]').innerText`);assert.match(text,new RegExp(`基金持仓 .*：${pnl} CNY`));assert.match(text,/分项边界资金流/);assert.match(text,s.redemption?/-7 CNY/:s.merged?/11 CNY/:/22 CNY/);return text;
}
export async function runFundContribution(c,s){
 const pnl=s.redemption?'-1':'-2',fundFlow=s.redemption?'-7':'22',cashFlow=s.redemption?'7':'-22';
 await c.page.evaluate(`document.querySelector('button[aria-label="组合"]').click()`);await c.waitFor(`!!document.querySelector('[aria-label="组合范围映射"]')`);await c.page.evaluate(`document.querySelector('[aria-label="组合范围映射"]').open=true`);await ready(c,'读取全部可选账户与持仓');
 await c.waitFor(`!!document.querySelector('[aria-label^="范围基金 "]:not(:disabled)')&&!document.querySelector('input[aria-label="组合范围名称"]').disabled`);
 s.group=await c.page.evaluate(`document.querySelector('[aria-label^="范围基金 "]:not(:disabled)').getAttribute('aria-label').slice(5)`);s.freezes=[];
 console.log('G10 fund boundary: 45000ms idle before scope freezing; production rate limit unchanged');await new Promise(r=>setTimeout(r,45000));
 for(const both of [true,false]){
  await c.page.evaluate(`document.querySelector('[aria-label="组合范围映射"]').open=true`);
  await c.waitFor(`!document.querySelector('input[aria-label="组合范围名称"]').disabled`);
  for(const [label,value] of [['组合范围名称',s.redemption?(both?'Synthetic cash and redeemed fund':'Synthetic redeemed fund only'):(both?'Synthetic cash and subscribed fund':'Synthetic subscribed fund only')],['组合范围核对理由',s.redemption?'Synthetic exact redemption4 NAV2 gross8 net7 fee1':'Synthetic exact subscription debit22 fee2 and independent10 shares NAV2']])assert.equal(await c.fill(`input[aria-label="${label}"]`,value),true);
  await c.page.evaluate(`(()=>{for(const x of document.querySelectorAll('[aria-label="组合范围映射"] input[type=checkbox]')){const a=x.getAttribute('aria-label');const wanted=a==='范围基金 ${s.group}'||(${both}&&a==='范围现金 ${s.account}');if(x.checked!==wanted)x.click();}})()`);
  await ready(c,'预览所选组合范围');await c.waitFor(`!!document.querySelector('[aria-label="组合范围确认预览"]')`);await c.page.evaluate(`document.querySelector('[aria-label="组合范围确认预览"] input[type=checkbox]').click()`);await ready(c,'确认保存组合范围');
  await c.waitFor(`!document.querySelector('input[aria-label="汇总业务时点"]')?.disabled`);
  for(const [label,value] of [['报告币','CNY'],['汇总业务时点',new Date(s.settlementAt+60000).toISOString().slice(0,16)],['汇总UTC偏移','0'],['基金净值最长天数','7']])assert.equal(await c.fill(`input[aria-label="${label}"]`,value),true);
  await ready(c,'读取跨币汇总');await c.waitFor(`!document.querySelector('input[aria-label="汇总业务时点"]').disabled`);
  await c.page.evaluate(`document.querySelector('[aria-label="范围收益分析"]').open=true`);assert.equal(await c.fill('input[aria-label="收益期初 UTC 日期时间"]',s.fundDay+'T00:00'),true);await ready(c,'读取范围收益来源');
  await c.waitFor(`document.querySelector('[aria-label="范围收益分析"]')?.innerText.includes('需审阅')`);
  const text=await c.page.evaluate(`document.querySelector('[aria-label="范围收益分析"]').innerText`);console.log('G10 fund source normal:',text.slice(0,1000));
  if(text.includes('期初 未知')){
   const scope=await c.page.evaluate(`document.querySelector('select[aria-label="已确认组合范围"]').value`);
   const source=await read(c,{action:'portfolio_return_sources',query:{from_ms:Date.parse(s.fundDay+'T00:00Z'),summary:{valuation_policy:'fund_assets_v3',fund_scope:{id:scope,nav_max_age_ms:7*86400000},currency:'CNY',at_ms:s.settlementAt+60000,known_ms:0,market_offset:0,market_max_age:300000,fx_max_age:300000}}});
   console.log('G10 exact opening diagnostics:',JSON.stringify(source.portfolio_return_sources?.opening));
  }
  assert.match(text,new RegExp(s.redemption?(both?'期初 1020，期末 1019 CNY':'期初 20，期末 12 CNY'):(both?'期初 1020，期末 1018 CNY':'期初 20，期末 40 CNY')));
  assert.equal(await c.choose('[aria-label="范围收益分析"] fieldset select','settlement'),true);assert.equal(await c.fill('[aria-label="范围收益分析"] fieldset input','Confirmed unique settlement owner; exact scope boundary'),true);
  assert.equal(await c.fill('input[aria-label="收益审阅说明"]',s.redemption?'Synthetic redemption4 confirmed8 actual receipt7 fee1; principal is not income':'Synthetic independently confirmed purchase20 actual debit22 fee2; do not count principal as income'),true);await c.page.evaluate(`document.querySelector('input[aria-label="确认收益口径"]:not(:checked)').click()`);await ready(c,'预览范围收益');await c.waitFor(`!!document.querySelector('input[aria-label="确认冻结收益"]')`);await c.page.evaluate(`document.querySelector('input[aria-label="确认冻结收益"]').click()`);await ready(c,'冻结范围收益');await c.waitFor(`document.querySelector('[aria-label="范围收益分析"]')?.innerText.includes('已冻结范围、现金流审阅及各指标状态')`);
  const f=(await read(c,{action:'portfolio_return_history_page',offset:0})).portfolio_return_history[0];assert.equal(f.report.result.money_pnl,pnl);assert.equal(f.report.result.external_total,both?'0':fundFlow);
  if(s.redemption){
   for(const [edge,shares,value] of [['opening','10','20'],['closing','6','12']]){
    const row=f.report.sources[edge].fund_portfolio.rows.find(x=>x.group.id===s.group);
    assert.equal(row.confirmed_shares,shares);assert.equal(row.value,value);assert.equal(row.currency,'CNY');assert.equal(row.nav.nav,'2');assert.equal(row.converted.amount,value);
   }
  }
  const contribution=(await read(c,{action:'portfolio_return_contribution',id:f.id})).portfolio_return_contribution;assert.equal(contribution.total_money_contribution,pnl);assert.equal(contribution.status,'certified');
  assert.equal(contribution.request.components.length,both?2:1);const fund=contribution.request.components.find(x=>x.component_id==='fund:'+s.group);assert.equal(fund.opening.amount,'20');assert.equal(fund.closing.amount,s.redemption?'12':'40');assert.equal(fund.external_flows.length,s.merged?2:1);
  if(s.merged){for(const o of s.orders){const legs=fund.external_flows.filter(x=>x.flow_id.endsWith(':receipt:'+o.receiptId+':fund:'+s.group));assert.equal(legs.length,1);assert.equal(legs[0].amount,'11');assert.equal(legs[0].at_ms,s.settlementAt);}}
  else {assert.equal(fund.external_flows[0].amount,fundFlow);assert(fund.external_flows[0].flow_id.includes(s.receiptId));}
  assert.equal(contribution.components.find(x=>x.component_id===fund.component_id).money_contribution,pnl);
  if(both){const cash=contribution.request.components.find(x=>x.component_id==='account:'+s.account);assert.equal(cash.opening.amount,'1000');assert.equal(cash.closing.amount,s.redemption?'1007':'978');assert.equal(cash.external_flows[0].amount,cashFlow);assert.equal(contribution.components.find(x=>x.component_id===cash.component_id).money_contribution,'0');}
  else assert(contribution.components.every(x=>x.component_id.startsWith('fund:')));
  const body=await visible(c,f,s);assert(body.includes(s.receiptId));if(both){assert.match(body,/账本账户 .*：0 CNY/);assert.match(body,new RegExp(`${cashFlow} CNY`));assert(body.includes(s.cashId));}
  s.freezes.push({f,contribution,body});
 }
 s.orderFacts=(await read(c,{action:'fund_orders_view'})).fund_orders_view.facts;s.settlements=(await read(c,{action:'fund_settlement_view'})).fund_settlement_view;
 if(s.merged)verifyMergedFundProvenance(s);
 if(s.redemption){
  const candidate=s.orderFacts.find(x=>x.kind==='candidate'&&x.preview.order.id===s.orderId);
  assert.equal(candidate.preview.order.kind,'redeem');assert.equal(candidate.preview.order.requested_shares,'4');assert.equal(candidate.preview.order.requested_amount,null);
  const confirmed=s.orderFacts.find(x=>x.kind==='confirmed'&&x.preview.confirmation.id===s.confirmationId).preview;
  assert.equal(confirmed.confirmation.confirmed_shares,'4');assert.equal(confirmed.confirmation.confirmed_value,'8');assert.equal(confirmed.confirmation.confirmed_nav,'2');
  assert.equal(Buffer.from(confirmed.file.raw).toString('utf8'),s.confirmationRaw);assert.equal(confirmed.file.raw_sha256,createHash('sha256').update(s.confirmationRaw).digest('hex'));
  const rows=s.settlements.receipts.filter(x=>x.receipt.preview.id===s.receiptId);assert.equal(rows.length,1);
  const r=rows[0].receipt,p=r.preview;assert.deepEqual(p.order,candidate.preview.order);assert.deepEqual(p.confirmation,confirmed.confirmation);
  assert.equal(Buffer.from(p.file.raw).toString('utf8'),s.settlementRaw);assert.equal(p.file.raw_sha256,createHash('sha256').update(s.settlementRaw).digest('hex'));
  assert.equal(p.owner,p.order.owner);assert.equal(p.context.owner,p.owner);assert.equal(p.file.owner,p.owner);assert.equal(p.context.account,s.account);assert.equal(p.context.currency,'CNY');
  assert.equal(p.amounts.confirmed_amount,'8');assert.equal(p.amounts.actual_amount,'7');assert.equal(p.amounts.cash_amount,'7');assert.equal(p.amounts.fee_amount,'1');assert.equal(p.amounts.unexplained_difference,'0');assert.equal(p.amounts.settlement_ms,s.settlementAt);
  assert.equal(r.cash_record.event.id,s.cashId);assert.equal(r.cash_record.event.action.fact.amount,'7');assert.equal(r.cash_record.event.action.fact.effective_ms,String(s.settlementAt));assert.equal(r.cash_record.event.action.fact.order,1);
  for(const saved of s.freezes){const flow=saved.f.report.sources.flows.find(x=>x.proof?.includes(s.receiptId));assert(flow);assert.equal(flow.amount,saved.contribution.request.components.length===2?'7':'-7');assert.equal(flow.converted,flow.amount);assert.equal(flow.at_ms,s.settlementAt);assert.equal(flow.currency,'CNY');assert.equal(flow.owner,p.owner);assert.deepEqual(JSON.parse(flow.source),saved.contribution.request.components.length===2?r.cash_record:r);}
  console.log('G10 independent redemption provenance: requested4, confirmed4/NAV2/value8; remaining6/value12; actual7/fee1; exact source bytes/SHA, unique owner, cash order/time and frozen source bytes verified');
 }
 console.log('G10 normal fund contribution freezes:',JSON.stringify(s.freezes.map(x=>({id:x.f.id,external:x.f.report.result.external_total,pnl:x.contribution.total_money_contribution,flows:x.contribution.request.components}))));return s;
}
export async function verifyFundContribution(c,s){
 await c.page.evaluate(`document.querySelector('button[aria-label="组合"]').click()`);await c.waitFor(`!!document.querySelector('[aria-label="范围收益分析"]')`);await c.page.evaluate(`document.querySelector('[aria-label="范围收益分析"]').open=true`);await ready(c,'读取收益冻结历史');
 const history=(await read(c,{action:'portfolio_return_history_page',offset:0})).portfolio_return_history;
 for(const saved of s.freezes){assert.deepEqual(history.find(x=>x.id===saved.f.id),saved.f);assert.deepEqual((await read(c,{action:'portfolio_return_contribution',id:saved.f.id})).portfolio_return_contribution,saved.contribution);assert.equal(await visible(c,saved.f,s),saved.body);}
 assert.deepEqual((await read(c,{action:'fund_orders_view'})).fund_orders_view.facts,s.orderFacts);assert.deepEqual((await read(c,{action:'fund_settlement_view'})).fund_settlement_view,s.settlements);
 console.log('G10 normal close/reopen exact full fund freezes, contributions, source IDs and visible bodies: verified');
}
