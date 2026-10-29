import assert from 'node:assert/strict';
import {readFileSync,writeFileSync,existsSync} from 'node:fs';
import {createHash} from 'node:crypto';
import {accountTruth} from './ordinary-research-journey.mjs';

const path='.runtime/g13-ordinary-opportunity-progress.json';
const instrument='ef6fec4b008c8795497d2517d08cd440';
const publication='2d1e73849527d86004e22b6d23aec1b1';
const title='G13 ordinary Unknown opportunity watch decision';
const label=s=>`[aria-label="${s}"]`;
const query=s=>`document.querySelector(${JSON.stringify(s)})`;
async function read(c,operation){
 const r=await c.page.evaluate(`(async()=>{const s=await window.__TAURI_INTERNALS__.invoke('identity_action',{request:{action:'boot'}});if(!s.profile||!s.access_id)throw Error('Synthetic owner locked');return window.__TAURI_INTERNALS__.invoke('identity_action',{request:{action:'finance',key:s.profile.authority+'-'+s.profile.user_id,access_id:s.access_id,operation:${JSON.stringify(operation)}}});})()`);
 assert.equal(r.error,null);assert.equal(r.finance.unlocked,true);return r.finance;
}
async function button(c,text,scope=''){
 const selector=scope?scope+' button':'button';
 await c.waitFor(`[...document.querySelectorAll(${JSON.stringify(selector)})].some(b=>b.textContent.trim()===${JSON.stringify(text)}&&!b.disabled)`);
 assert.equal(await c.page.evaluate(`(()=>{const b=[...document.querySelectorAll(${JSON.stringify(selector)})].find(b=>b.textContent.trim()===${JSON.stringify(text)}&&!b.disabled);if(!b)return false;b.click();return true;})()`),true);
}
async function check(c,selector){
 await c.waitFor(`!!${query(selector)}&&!${query(selector)}.disabled`);
 assert.equal(await c.page.evaluate(`(()=>{const e=${query(selector)};if(!e||e.disabled)return false;if(!e.checked)e.click();return e.checked})()`),true);
}
async function fill(c,name,value){
 const selector=label(name);await c.waitFor(`!!${query(selector)}&&!${query(selector)}.disabled&&!${query(selector)}.closest('fieldset')?.disabled`);
 assert.equal(await c.fill(selector,value),true,name);
}
async function open(c){
 await c.page.evaluate(`document.querySelector('button[aria-label="估值"]').click()`);
 await c.waitFor(`!!${query(label('估值证券')+` option[value="${instrument}"]`)}&&!${query(label('估值证券'))}.disabled`);
 assert.equal(await c.choose(label('估值证券'),instrument),true);
 await button(c,'读取估值与机会',label('透明估值与机会审阅'));
 await c.waitFor(`!!${query(label('观察所用正式估值')+` option[value="${publication}"]`)}`);
}
async function valuation(c){
 const s=await c.page.evaluate(`${query(label('估值证券'))}.value`);assert.equal(s,instrument);
 const previous=JSON.parse(readFileSync('.runtime/g13-ordinary-valuation-progress.json','utf8')).publication;
 return (await read(c,{action:'valuation_view',selection:{catalog:previous.frozen_candidate.scope.catalog,entity:instrument}})).valuation_view;
}
function stableReport(r){
 assert.ok(Number.isSafeInteger(r.request.as_of_ms));assert.match(r.input_fingerprint,/^[a-f0-9]{64}$/);
 const {input_fingerprint,request,...facts}=r;const {as_of_ms,...selection}=request;
 return {...facts,request:selection};
}
function unknownReport(r){
 const o=r.observation;assert.equal(r.status,'unknown');assert.equal(r.blocks_execution_record,false);
 assert.equal(o.price,null);assert.equal(o.price_evidence,null);assert.equal(o.valuation.id,publication);
 assert.equal(o.thesis_health,'unknown');assert.equal(o.evidence_quality,'unknown');
 assert.equal(o.latest_financials_processed,null);assert.equal(o.cooldown_elapsed,null);
 assert.ok(o.portfolio_source);assert.equal(o.portfolio_source.investable_cash,'1234.56');
 assert.equal(o.portfolio_source.portfolio_value,'1234.56');assert.equal(o.portfolio_source.position_value,'0');
 assert.equal(o.investable_cash,null);assert.equal(o.portfolio_value,null);assert.equal(o.position_value,null);
 const expected={price:'unknown',freshness:'pass',thesis:'unknown',evidence:'unknown',financials:'unknown',cooldown:'unknown',cash:'unknown',liquidity:'unknown',position:'unknown',concentration:'unknown',version_review:'pass'};
 assert.deepEqual(Object.fromEntries(r.gates.map(g=>[g.name,g.state])),expected);
}
async function readSaved(c,ids){
 await open(c);const view=await valuation(c),report=view.reports.find(r=>r.observation.id===ids.observation.id);assert.ok(report);
 unknownReport(report);assert.deepEqual(report.observation,ids.observation);
 const frozenValuation=view.facts.find(f=>f.kind==='publication'&&f.value.id===publication).value;
 assert.deepEqual(frozenValuation,JSON.parse(readFileSync('.runtime/g13-ordinary-valuation-progress.json','utf8')).publication);
 const selector=label('机会报告 '+ids.observation.id);
 await c.waitFor(`!!${query(selector)}`);
 await c.page.evaluate(`(()=>{const d=${query(selector)}.querySelector('details');if(!d.open)d.querySelector('summary').click()})()`);
 const displayed=await c.page.evaluate(`({text:${query(selector)}.innerText,report:JSON.parse(${query(selector)}.querySelector('details pre').textContent)})`);
 const visible=displayed.text;
 assert.ok(visible.includes('Unknown'));assert.ok(visible.includes(publication));
 assert.ok(visible.includes(displayed.report.input_fingerprint));assert.deepEqual(stableReport(displayed.report),stableReport(report));
 const source=(await read(c,{action:'valuation_portfolio_source',summary_id:ids.summary.id,selection:{catalog:view.scope.catalog,entity:view.scope.entity}})).valuation_portfolio_source;
 assert.equal(source.summary_id,ids.summary.id);assert.equal(source.summary_fingerprint,ids.summary.report.fingerprint);
 await c.page.evaluate(`document.querySelector('button[aria-label="投资日志与会议"]').click()`);
 await button(c,'读取决定与执行关联',label('类型化投资决定'));
 await c.waitFor(`!!${query(label('决定版本 '+ids.decision.id))}`);
 await c.page.evaluate(`(()=>{const d=${query(label('决定版本 '+ids.decision.id))};if(!d.open)d.querySelector('summary').click()})()`);
 const history=(await read(c,{action:'typed_decision_view'})).typed_decision_view;
 const decision=history.decisions.find(d=>d.id===ids.decision.id);assert.deepEqual(decision,ids.decision);
 assert.equal(decision.draft.opportunity_id,ids.observation.id);assert.deepEqual(decision.draft.valuation_ids,[publication]);
 assert.equal(decision.draft.body.action,'watch');assert.equal(decision.sources.trades.length,0);
 assert.equal(history.links.filter(x=>x.saved.preview.draft.decision_id===decision.id).length,0);
 assert.deepEqual(decision.sources.valuations.map(x=>x.value),[frozenValuation]);
 assert.deepEqual(decision.sources.opportunity.observation,report.observation);
 assert.deepEqual(stableReport(decision.sources.opportunity),stableReport(report));
 const decisionVisible=await c.page.evaluate(`${query(label('决定版本 '+decision.id))}.innerText`);
 assert.ok(decisionVisible.includes('决定形成时的精确机会报告'));assert.ok(decisionVisible.includes(ids.observation.id));
 return {report,displayedReport:displayed.report,frozenValuation,source,decision,decisionVisible,visible};
}
export async function runOrdinaryOpportunity(c){
 const baseline=await accountTruth(c),existing=existsSync(path);
 assert.equal(baseline.owner,'73afa16fa57bc14536fa39203b377ee2');
 let ids=existing?JSON.parse(readFileSync(path,'utf8')):{};
 const checkpoint=()=>writeFileSync(path,JSON.stringify(ids,null,2));
 await open(c);const view=await valuation(c);assert.deepEqual(view.facts.find(f=>f.kind==='publication'&&f.value.id===publication).value,JSON.parse(readFileSync('.runtime/g13-ordinary-valuation-progress.json','utf8')).publication);
 if(!ids.summary){
  const prior=(await read(c,{action:'summary_history'})).summary_history;
  ids.summary=prior.find(s=>s.report.total==='1234.56'&&s.report.query.currency==='USD'&&s.report.query.at_ms>=view.facts.find(f=>f.kind==='publication'&&f.value.id===publication).value.confirmed_ms);
  if(!ids.summary){
   await c.page.evaluate(`document.querySelector('button[aria-label="组合"]').click()`);
   await c.waitFor(`!!${query(label('报告币'))}&&!${query(label('报告币'))}.disabled`);
   const scope=await c.page.evaluate(`!!${query(label('已确认组合范围'))}`);
   if(scope)assert.equal(await c.choose(label('已确认组合范围'),''),true);
   await fill(c,'报告币','USD');await fill(c,'汇总业务时点',new Date().toISOString().slice(0,23));
   await button(c,'读取跨币汇总',label('身份多币种汇总'));
   await c.waitFor(`!!${query(label('当前跨币汇总'))}&&!${query(label('报告币'))}.disabled`);
   const heading=await c.page.evaluate(`${query(label('当前跨币汇总'))}.querySelector('h3').innerText`);assert.match(heading,/账本范围估算总值：1234\.56 USD/);
   await check(c,label('当前跨币汇总')+' input[type="checkbox"]');
   await button(c,'确认冻结汇总',label('身份多币种汇总'));
   await c.waitFor(`document.body.innerText.includes('已明确冻结本次范围、参数和来源前缀。')&&!${query(label('报告币'))}.disabled`);
   const current=(await read(c,{action:'summary_history'})).summary_history.filter(s=>!prior.some(p=>p.id===s.id));assert.equal(current.length,1);ids.summary=current[0];
  }
  assert.equal(ids.summary.report.status,'complete_estimate');assert.equal(ids.summary.report.total,'1234.56');checkpoint();
 }
 await open(c);
 if(ids.pendingObservation&&!ids.observation){
  const saved=(await valuation(c)).reports.find(r=>r.observation.id===ids.pendingObservation.id);
  assert.ok(saved,'Previously previewed observation must be recovered by exact ID before any replay');ids.observation=saved.observation;checkpoint();
 }
 if(!ids.observation){
  await c.page.evaluate(`(()=>{const d=${query(label('冻结组合来源'))};if(!d.open)d.querySelector('summary').click()})()`);
  await button(c,'读取本人冻结汇总',label('冻结组合来源'));
  await c.waitFor(`!!${query(label('机会组合冻结汇总')+` option[value="${ids.summary.id}"]`)}`);
  assert.equal(await c.choose(label('机会组合冻结汇总'),ids.summary.id),true);
  await button(c,'读取所选证券的冻结组合来源',label('冻结组合来源'));
  await c.waitFor(`${query(label('人工机会观察表单'))}?.innerText.includes('${ids.summary.id}')&&!${query(label('观察所用正式估值'))}.disabled`);
  assert.equal(await c.choose(label('观察所用正式估值'),publication),true);
  await fill(c,'机会观察审阅依据','隔离合成验收：无真实报价、财报质量及冷静期依据，空项保留Unknown；本人只观察，不下单。');
  await check(c,label('确认人工机会条件'));await button(c,'预览人工机会观察条件');
  await c.waitFor(`!!${query(label('机会观察预览'))}`);
  const preview=await c.page.evaluate(`JSON.parse(${query(label('机会观察预览'))}.querySelector('pre').textContent)`);
  unknownReport(preview.report);assert.deepEqual(preview.report.observation,preview.observation);
  ids.pendingObservation=preview.observation;checkpoint();
  await check(c,label('确认人工机会观察'));await button(c,'确认保存机会观察');
  await c.waitFor(`!!${query(label('机会报告 '+ids.pendingObservation.id))}&&!${query(label('机会观察预览'))}`);
  ids.observation=(await valuation(c)).reports.find(r=>r.observation.id===ids.pendingObservation.id).observation;assert.deepEqual(ids.observation,ids.pendingObservation);checkpoint();
 }
 if(!ids.decision){
  const history=(await read(c,{action:'typed_decision_view'})).typed_decision_view;
  const found=history.decisions.filter(d=>d.draft.body.title===title&&d.draft.opportunity_id===ids.observation.id);assert.ok(found.length<=1);
  if(found.length){ids.decision=found[0];checkpoint();}
  else{
   assert.equal(await c.page.evaluate(`(()=>{const b=${query(label('以机会观察 '+ids.observation.id+' 建立决定'))};if(!b||b.disabled)return false;b.click();return true})()`),true);
   await button(c,'引用此机会建立决定草稿',label('精确机会进入投资日志'));
   await c.waitFor(`${query(label('类型化投资决定'))}?.innerText.includes('已核对精确机会观察和正式估值。')`);
   assert.equal(await c.choose(label('决定账户'),baseline.accounts[0].id),true);
   await c.waitFor(`!!${query(label('决定上市线')+' option:not([value=""])')}`);
   const listing=await c.page.evaluate(`${query(label('决定上市线')+' option:not([value=""])')}.value`);assert.equal(await c.choose(label('决定上市线'),listing),true);
   assert.equal(await c.choose(label('投资动作'),'watch'),true);
   for(const [name,value] of [['决定标题',title],['计划量值缺失或不适用说明','Unknown quote and conditions; watch only, no order'],['决定理由','缺真实报价和条件依据，明确选择观察'],['核心假设','仅引用已冻结合成DCF版本与精确Unknown机会报告'],['最大风险','合成来源不证明真实投资适用性'],['逻辑失效条件','获得授权事实后重新核对，不改旧观察'],['替代方案','保留现金，取得真实来源后另作判断'],['机会成本','无业绩或收益承诺'],['未来验证指标','核对真实授权报价及财报'],['本版决定记录原因','普通Release机会到本人决定验收'],['快照UTC时差小时','0']])await fill(c,name,value);
   await button(c,'预览类型化决定');await c.waitFor(`!!${query(label('类型化决定预览'))}`);
   const previewText=await c.page.evaluate(`${query(label('类型化决定预览'))}.innerText`);assert.ok(previewText.includes(ids.observation.id));assert.ok(previewText.includes(publication));
   await check(c,label('确认类型化决定'));await button(c,'确认保存投资决定');
   await c.waitFor(`${query(label('类型化决定历史'))}?.textContent.includes(${JSON.stringify(title)})&&!${query(label('类型化决定预览'))}`);
   const saved=(await read(c,{action:'typed_decision_view'})).typed_decision_view.decisions.filter(d=>d.draft.body.title===title&&d.draft.opportunity_id===ids.observation.id);assert.equal(saved.length,1);ids.decision=saved[0];checkpoint();
  }
 }
 const saved=await readSaved(c,ids);assert.deepEqual(await accountTruth(c),baseline);
 return {baseline,baselineSha256:createHash('sha256').update(JSON.stringify(baseline)).digest('hex'),ids,saved,ordinaryRelease:true,probe:false,existingWritesFromPriorRedRun:existing,transactionConfirmed:false};
}
export async function verifyOrdinaryOpportunityReopened(c,result){
 const reopened=await readSaved(c,result.ids);
 assert.deepEqual(reopened.decision,result.saved.decision);assert.deepEqual(reopened.source,result.saved.source);
 assert.deepEqual(reopened.frozenValuation,result.saved.frozenValuation);
 assert.deepEqual(stableReport(reopened.report),stableReport(result.saved.report));
 assert.ok(reopened.report.request.as_of_ms>=result.saved.report.request.as_of_ms);
 assert.deepEqual(reopened.decisionVisible,result.saved.decisionVisible);
 assert.deepEqual(await accountTruth(c),result.baseline);result.reopened=reopened;result.exactFactsOnReopen=true;
}
