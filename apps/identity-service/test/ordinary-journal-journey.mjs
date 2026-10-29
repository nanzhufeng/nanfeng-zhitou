import assert from 'node:assert/strict';
import {readFileSync,writeFileSync,existsSync} from 'node:fs';
import {createHash} from 'node:crypto';
import {accountTruth} from './ordinary-research-journey.mjs';

// Normal visible forms create Journal facts. Native IPC below only reads facts.
const progressPath='.runtime/g12-ordinary-journal-progress.json';
const publication='1d203291eea2e626aa1b33390ae50f6c';
const newerPublication='f329f09350a5377f1c10ab2279257f2e';
const instrument='ef6fec4b008c8795497d2517d08cd440';
const title='G12 ordinary frozen PDF v1 decision';
const meetingTitle='G12 ordinary August retrospective meeting';
const reviewTitle='G12 ordinary August review with later research';
const query=s=>`document.querySelector(${JSON.stringify(s)})`;
const label=s=>`[aria-label="${s}"]`;
async function read(context,operation){
 const r=await context.page.evaluate(`(async()=>{const s=await window.__TAURI_INTERNALS__.invoke('identity_action',{request:{action:'boot'}});if(!s.profile||!s.access_id)throw Error('Owner locked');return window.__TAURI_INTERNALS__.invoke('identity_action',{request:{action:'finance',key:s.profile.authority+'-'+s.profile.user_id,access_id:s.access_id,operation:${JSON.stringify(operation)}}});})()`);
 assert.equal(r.error,null);assert.equal(r.finance.unlocked,true);return r.finance;
}
async function journal(context){await context.page.evaluate(`document.querySelector('button[aria-label="投资日志与会议"]').click()`);await context.waitFor(`!!${query(label('类型化投资决定'))}`);}
async function text(context,selector){return context.page.evaluate(`${query(selector)}?.textContent??''`);}
async function check(context,selector){await context.waitFor(`!!${query(selector)}&&!${query(selector)}.disabled`);assert.equal(await context.page.evaluate(`(()=>{const e=${query(selector)};if(!e||e.disabled)return false;if(!e.checked)e.click();return e.checked;})()`),true);}
async function button(context,caption,scope=''){
 const selector=scope?scope+' button':'button';
 await context.waitFor(`[...document.querySelectorAll(${JSON.stringify(selector)})].some(b=>b.textContent.trim()===${JSON.stringify(caption)}&&!b.disabled)`);
 assert.equal(await context.page.evaluate(`(()=>{const b=[...document.querySelectorAll(${JSON.stringify(selector)})].find(b=>b.textContent.trim()===${JSON.stringify(caption)}&&!b.disabled);if(!b)return false;b.click();return true;})()`),true);
}
async function fill(context,name,value,scope=''){
 const selector=(scope?scope+' ':'')+label(name);
 await context.waitFor(`!!${query(selector)}&&!${query(selector)}.disabled&&!${query(selector)}.closest('fieldset')?.disabled`);
 assert.equal(await context.fill(selector,value),true,name);
}
async function collect(context,ids){
 await journal(context);await button(context,'读取决定与执行关联');
 await context.waitFor(`!!${query(label('决定版本 '+ids.decision))}`);
 const d=(await read(context,{action:'typed_decision_view'})).typed_decision_view;
 const decision=d.decisions.find(x=>x.id===ids.decision);assert.ok(decision);
 assert.deepEqual(decision.draft.research_ids,[publication]);assert.equal(decision.sources.research.length,1);
 assert.equal(decision.sources.research[0].fact.id,publication);
 assert.equal(d.links.filter(x=>x.saved.preview.draft.decision_id===ids.decision).length,0);
 await button(context,'读取复盘与收益来源',label('区间投资复盘'));
 await context.waitFor(`!!${query(label('复盘版本 '+ids.review))}`);
 const r=(await read(context,{action:'investment_review_view'})).investment_review_view.history.find(x=>x.id===ids.review);assert.ok(r);
 assert.ok(JSON.stringify(r).includes(ids.decision));assert.ok(JSON.stringify(r).includes(publication));assert.ok(JSON.stringify(r).includes(ids.returns));
 await button(context,'读取会议日历',label('月季投资会议'));
 await context.waitFor(`!!${query(label('查看会议日历')+' option[value="'+ids.meeting+'"]')}&&!${query(label('查看会议日历'))}?.disabled`);
 assert.equal(await context.choose(label('查看会议日历'),ids.meeting),true);
 await context.waitFor(`!!${query(label('会议归档 '+ids.archive))}&&!${query(label('查看会议日历'))}?.disabled`);
 const m=await read(context,{action:'meeting_view',plan_id:ids.meeting,start:null});
 const frozenDecision=await text(context,label('决定版本 '+ids.decision));
 assert.ok(frozenDecision.includes(publication));assert.ok(!frozenDecision.includes(newerPublication));
 const archive=await text(context,label('会议归档 '+ids.archive));assert.ok(archive.includes(ids.review));assert.ok(archive.includes(ids.returns));
 const {now_ms,...meeting}=m.meeting_view;assert(Number.isSafeInteger(now_ms));
 return {decision,review:r,meeting,visible:{decision:frozenDecision,review:await text(context,label('复盘版本 '+ids.review)),archive}};
}
export async function runOrdinaryJournal(context){
 const {page,waitFor,choose}=context;
 const baseline=await accountTruth(context);
 assert.equal(baseline.owner,'73afa16fa57bc14536fa39203b377ee2');
 const existing=existsSync(progressPath);
 const ids=existing?JSON.parse(readFileSync(progressPath,'utf8')):{};
 const checkpoint=()=>writeFileSync(progressPath,JSON.stringify(ids,null,2));
 if(ids.archive){const facts=await collect(context,ids);return {ids,baseline,facts,existingWritesFromPriorRedRun:true,accountTruthSha256:createHash('sha256').update(JSON.stringify(baseline)).digest('hex')};}
 // Recovery reuses only the exact saved decision; later stages remain guarded.
 assert.ok(!existing||Object.keys(ids).every(k=>['decision','scope','meeting','returns'].includes(k)),'Partial later stages require exact-ID recovery');
 if(!ids.decision){
 await journal(context);await button(context,'读取决定与执行关联');
 await waitFor(`!!${query(label('决定账户'))}&&!${query(label('决定账户'))}.disabled`);
 assert.equal(await choose(label('决定账户'),baseline.accounts[0].id),true);
 assert.equal(await choose(label('决定证券'),instrument),true);
 await waitFor(`!!${query(label('决定上市线')+' option:not([value=""])')}`);
 const listing=await page.evaluate(`${query(label('决定上市线')+' option:not([value=""])')}.value`);
 assert.equal(await choose(label('决定上市线'),listing),true);
 await button(context,'读取决定引用资料');await check(context,label('决定引用研究 '+publication));
 assert.equal(await choose(label('投资动作'),'watch'),true);
 for(const [name,value] of [['决定标题',title],['计划量值缺失或不适用说明','Only observe synthetic research; no order or planned execution'],['决定理由','本人明确引用旧PDF v1，v2已存在但不替换本版'],['核心假设','Synthetic first-page support remains a frozen historical statement'],['最大风险','Second-page counter evidence exists in newer publication'],['逻辑失效条件','Independent evidence contradicts the original support'],['替代方案','Keep cash and review both publications'],['机会成本','No performance claim'],['未来验证指标','Obtain authorized real report'],['本版决定记录原因','Ordinary Release synthetic Journal acceptance'],['快照UTC时差小时','0']])await fill(context,name,value);
 await button(context,'预览类型化决定');await waitFor(`!!${query(label('类型化决定预览'))}`);
 const preview=await text(context,label('类型化决定预览'));assert.ok(preview.includes(publication));assert.ok(!preview.includes(newerPublication));
 await check(context,label('确认类型化决定'));await button(context,'确认保存投资决定');
 await waitFor(`${query(label('类型化决定历史'))}?.textContent.includes(${JSON.stringify(title)})&&!${query(label('类型化决定预览'))}`);
 ids.decision=await page.evaluate(`[...document.querySelectorAll('details[aria-label^="决定版本 "]')].find(x=>x.textContent.includes(${JSON.stringify(title)}))?.getAttribute('aria-label').replace('决定版本 ','')`);assert.match(ids.decision,/^[0-9a-f]{32}$/);checkpoint();
 }else{
  const view=(await read(context,{action:'typed_decision_view'})).typed_decision_view;
  const saved=view.decisions.find(d=>d.id===ids.decision);assert.equal(saved.draft.body.title,title);assert.deepEqual(saved.draft.research_ids,[publication]);
 }
 if(!ids.scope){
 await page.evaluate(`document.querySelector('button[aria-label="组合"]').click()`);
 await waitFor(`!!${query(label('范围现金 '+baseline.accounts[0].id))}`);
 // CurrencySummary's normal auto-read shares its request guard with scope
 // commands. Wait for the displayed aggregate controls to leave their busy state.
 await waitFor(`!!${query(label('报告币'))}&&!${query(label('报告币'))}.disabled`);
 await fill(context,'组合范围名称','G12 ordinary single cash account scope');await check(context,label('范围现金 '+baseline.accounts[0].id));
 await fill(context,'组合范围核对理由','本人只选合成现金账户，原账户和交易保持不变');
 await button(context,'预览所选组合范围');
 try{await waitFor(`!!${query(label('组合范围确认预览'))}`);}catch(error){
  const diagnostic=await page.evaluate(`({panels:[...document.querySelectorAll('[aria-label="组合范围映射"]')].map(p=>({visible:p.getBoundingClientRect().width>0,status:[...p.querySelectorAll('[role="status"]')].map(e=>e.textContent),name:p.querySelector('[aria-label="组合范围名称"]')?.value,reason:p.querySelector('[aria-label="组合范围核对理由"]')?.value,cash:[...p.querySelectorAll('input[type="checkbox"]')].map(e=>({label:e.getAttribute('aria-label'),checked:e.checked}))}))})`);
  writeFileSync('.runtime/g12-scope-diagnostic.json',JSON.stringify(diagnostic,null,2));throw error;
 }
 await check(context,label('组合范围确认预览')+' input[type="checkbox"]');await button(context,'确认保存组合范围');
 await waitFor(`!!${query(label('已确认组合范围'))}?.value`);ids.scope=await page.evaluate(`${query(label('已确认组合范围'))}.value`);checkpoint();
 }else{
  const inventory=(await read(context,{action:'summary_scope_view'})).summary_scope_inventory;
  const scope=inventory.scopes.find(s=>s.id===ids.scope);assert.deepEqual(scope.cash_accounts,[baseline.accounts[0].id]);assert.equal(scope.groups.length,0);
 }
 await journal(context);await button(context,'读取会议日历',label('月季投资会议'));
 await waitFor(`!!${query(label('会议计划名称'))}&&!${query(label('会议计划名称'))}.closest('fieldset')?.disabled`);
 if(!ids.meeting){
 await fill(context,'会议计划名称',meetingTitle);await button(context,'读取会议组合范围');
 await waitFor(`!!${query(label('会议组合范围')+' option[value="'+ids.scope+'"]')}`);assert.equal(await choose(label('会议组合范围'),ids.scope),true);
 await fill(context,'会议报告币种','USD');await fill(context,'会议起始年月','2026-08');await fill(context,'会议固定时差','0');await fill(context,'会议计划说明','Historical August backfill. Research and decision were recorded later, never claimed contemporaneous.');
 await button(context,'预览会议日历计划');await waitFor(`!!${query(label('会议记录预览'))}`);await check(context,label('确认会议记录'));await button(context,'确认保存会议记录');
 await waitFor(`[...document.querySelectorAll('[aria-label="查看会议日历"] option')].some(o=>o.textContent.includes(${JSON.stringify(meetingTitle)}))`);
 ids.meeting=await page.evaluate(`[...document.querySelectorAll('[aria-label="查看会议日历"] option')].find(o=>o.textContent.includes(${JSON.stringify(meetingTitle)})).value`);checkpoint();
 }else{
  assert.equal(await page.evaluate(`${query(label('查看会议日历')+' option[value="'+ids.meeting+'"]')}?.textContent.includes(${JSON.stringify(meetingTitle)})`),true);
 }
 assert.equal(await choose(label('查看会议日历'),ids.meeting),true);
 await waitFor(`[...document.querySelectorAll('details[aria-label^="会议候选 "]')].some(x=>x.textContent.includes('2026-08'))`);
 await page.evaluate(`[...document.querySelectorAll('details[aria-label^="会议候选 "]')].find(x=>x.textContent.includes('2026-08')).open=true`);
 const candidate=await page.evaluate(`[...document.querySelectorAll('details[aria-label^="会议候选 "]')].find(x=>x.textContent.includes('2026-08')).getAttribute('aria-label')`);
 await button(context,'开始本期复盘流程',label(candidate));
 const flow=label('会议连续复盘流程');await waitFor(`!!${query(flow)}`);
 if(!ids.returns){
 await button(context,'按本期范围核对收益来源',flow);await button(context,'读取范围收益来源',flow);
 await waitFor(`!!${query(flow+' '+label('收益审阅说明'))}`);await fill(context,'收益审阅说明','Missing August opening cash and market history; incomplete return is Unknown',flow);await check(context,flow+' '+label('确认收益口径'));await button(context,'预览范围收益',flow);
 await waitFor(`!!${query(flow+' '+label('预览范围收益'))}`);assert.match(await text(context,flow+' '+label('预览范围收益')),/未知|未完整/);
 await check(context,flow+' '+label('确认冻结收益'));await button(context,'冻结范围收益',flow);await waitFor(`[...document.querySelectorAll('${flow} summary')].some(x=>x.textContent.startsWith('收益冻结 '))`);
 ids.returns=await page.evaluate(`[...document.querySelectorAll('${flow} summary')].find(x=>x.textContent.startsWith('收益冻结 ')).textContent.replace('收益冻结 ','').trim()`);checkpoint();
 await button(context,'继续填写本期复盘',flow);await waitFor(`!!${query(flow+' '+label('复盘标题'))}`);
 }else{
  await fill(context,'更早本期收益冻结 ID',ids.returns,flow);await button(context,'按精确 ID 读取本期收益',flow);
  await waitFor(`!!${query(flow+' '+label('已有本期收益')+' option[value="'+ids.returns+'"]')}`);
  assert.equal(await choose(flow+' '+label('已有本期收益'),ids.returns),true);await button(context,'使用这份收益继续复盘',flow);
  await waitFor(`!!${query(flow+' '+label('复盘标题'))}`);
 }
 // A contextReturn already supplies the exact frozen return and intentionally
 // omits the standalone "read review and return sources" button.
 await button(context,'读取可引用投资决定',flow);await check(context,flow+' '+label('引用投资决定 '+ids.decision));
 for(const [name,value] of [['复盘标题',reviewTitle],['原判断与依据','Later recorded decision explicitly freezes older PDF v1; August had no contemporaneous decision'],['结果与原判断对照','Incomplete August return cannot prove performance or correctness'],['纪律与风险检查','No trade, no execution association, later research remains later'],['替代解释','Cash source starts outside original August interval'],['本次资料缺口','Missing August opening cash and source-backed prices'],['本版记录原因','Ordinary Release manual retrospective review'],['行动1内容','Obtain authorized independent period evidence']])await fill(context,name,value,flow);
 await button(context,'预览人工复盘',flow);await waitFor(`!!${query(flow+' '+label('人工复盘预览'))}`);const rp=await text(context,flow+' '+label('人工复盘预览'));assert.ok(rp.includes(ids.decision));assert.ok(rp.includes(publication));assert.ok(rp.includes(ids.returns));
 await check(context,flow+' '+label('确认人工复盘'));await button(context,'确认保存复盘版本',flow);await waitFor(`!!${query(label('会议复盘ID'))}?.value`);ids.review=await page.evaluate(`${query(label('会议复盘ID'))}.value`);checkpoint();
 await fill(context,'本人会议摘要','G12 ordinary August archive: Unknown retained; later frozen PDF v1 decision is not an August trade');await button(context,'预览本期会议归档');await waitFor(`!!${query(label('会议记录预览'))}`);
 const mp=await text(context,label('会议记录预览'));assert.ok(mp.includes(ids.review));assert.ok(mp.includes(ids.returns));await check(context,label('确认会议记录'));await button(context,'确认保存会议记录');
 await waitFor(`[...document.querySelectorAll('details[aria-label^="会议归档 "]')].some(x=>x.textContent.includes('G12 ordinary August archive'))`);ids.archive=await page.evaluate(`[...document.querySelectorAll('details[aria-label^="会议归档 "]')].find(x=>x.textContent.includes('G12 ordinary August archive')).getAttribute('aria-label').replace('会议归档 ','')`);checkpoint();
 assert.deepEqual(await accountTruth(context),baseline);const facts=await collect(context,ids);
 return {ids,baseline,facts,existingWritesFromPriorRedRun:existing,accountTruthSha256:createHash('sha256').update(JSON.stringify(baseline)).digest('hex')};
}
export async function verifyOrdinaryJournalReopened(context,evidence){
 assert.deepEqual(await accountTruth(context),evidence.baseline);
 assert.deepEqual(await collect(context,evidence.ids),evidence.facts,'Full Journal facts and visible frozen versions survive normal close/login');
 evidence.exactFactsOnReopen=true;
}
