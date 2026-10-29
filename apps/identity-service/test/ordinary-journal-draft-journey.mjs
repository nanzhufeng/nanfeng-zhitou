import assert from 'node:assert/strict';
import {readFileSync,writeFileSync} from 'node:fs';
import {accountTruth} from './ordinary-research-journey.mjs';

const ids=JSON.parse(readFileSync('.runtime/g12-ordinary-journal-progress.json','utf8'));
const instrument='ef6fec4b008c8795497d2517d08cd440';
const label=name=>`[aria-label="${name}"]`;
const q=s=>`document.querySelector(${JSON.stringify(s)})`;
const forms=['区间投资复盘','月季投资会议'];
async function route(c,name){await c.page.evaluate(`${q(label(name))}.click()`);await c.waitFor(`${q(label(name))}?.getAttribute('aria-current')==='page'`);}
async function button(c,name,scope=''){
 const expr=`[...document.querySelectorAll(${JSON.stringify((scope?scope+' ':'')+'button')})].find(b=>b.checkVisibility()&&b.textContent.trim()===${JSON.stringify(name)}&&!b.matches(':disabled'))`;
 await c.waitFor(`!!(${expr})`);assert.equal(await c.page.evaluate(`(()=>{const b=${expr};if(!b)return false;b.click();return true})()`),true);
}
async function change(c,name,value){await c.waitFor(`!!${q(label(name))}&&!${q(label(name))}.matches(':disabled')`);assert.equal(await c.fill(label(name),value),true,name);}
async function open(c,name){await c.page.evaluate(`(()=>{const e=${q(label(name))};for(let p=e;p;p=p.parentElement)if(p.tagName==='DETAILS')p.open=true})()`);}
async function read(c,operation){
 const r=await c.page.evaluate(`(async()=>{const s=await window.__TAURI_INTERNALS__.invoke('identity_action',{request:{action:'boot'}});return window.__TAURI_INTERNALS__.invoke('identity_action',{request:{action:'finance',key:s.profile.authority+'-'+s.profile.user_id,access_id:s.access_id,operation:${JSON.stringify(operation)}}})})()`);
 assert.equal(r.error,null);assert.equal(r.finance.unlocked,true);return r.finance;
}
async function saved(c){
 const account=await accountTruth(c),a=await read(c,{action:'accounts'});
 const security=a.securities.find(s=>s.instrument===instrument);assert.ok(security);
 const selection={catalog:security.catalog,entity:instrument};
 const research=(await read(c,{action:'research_view',selection:{...selection,thesis_id:'0'.repeat(32),branch:'main'}})).research_view;
 const valuation=(await read(c,{action:'valuation_view',selection})).valuation_view;
 const journal=(await read(c,{action:'typed_decision_view'})).typed_decision_view;
 const review=(await read(c,{action:'investment_review_view'})).investment_review_view;
 const {now_ms,...meeting}=(await read(c,{action:'meeting_view',plan_id:ids.meeting,start:null})).meeting_view;assert(Number.isSafeInteger(now_ms));
 return {account,securities:a.securities,files:a.files,research:{scope:research.scope,facts:research.facts,questions:research.questions},valuation:{scope:valuation.scope,facts:valuation.facts},journal,review,meeting};
}
async function controls(c){return c.page.evaluate(`(()=>{const names=${JSON.stringify(forms)};return Object.fromEntries(names.map(name=>{const e=document.querySelector('[aria-label="'+name+'"]');return [name,[...e.querySelectorAll('input,textarea,select')].map(x=>({name:x.getAttribute('aria-label')||x.closest('label')?.textContent.trim(),type:x.type,value:x.value,checked:x.checked??null}))]}))})()`);}
export async function runOrdinaryJournalDraft(c,requestClose){
 const before=await saved(c);assert.equal(before.account.owner,'73afa16fa57bc14536fa39203b377ee2');
 assert.equal(before.journal.links.length,0);assert.ok(before.journal.decisions.every(d=>d.draft.body.action==='watch'));
 assert.ok(before.review.returns.some(r=>r.id===ids.returns));assert.ok(before.meeting.plans.some(p=>p.id===ids.meeting));
 await route(c,'投资日志与会议');await open(c,'区间投资复盘');await button(c,'读取复盘与收益来源',label(forms[0]));
 await change(c,'复盘收益冻结',ids.returns);
 for(const name of ['复盘标题','原判断与依据','结果与原判断对照','纪律与风险检查','替代解释','本次资料缺口','本版记录原因'])await change(c,name,'G04 synthetic unsaved '+name);
 await c.page.evaluate(`[...${q(label(forms[0]))}.querySelectorAll('summary')].find(s=>s.textContent==='选择精确投资决定与执行快照（可选）').click()`);
 await button(c,'读取可引用投资决定',label(forms[0]));await c.waitFor(`!!${q(label('引用投资决定 '+ids.decision))}&&!${q(label('引用投资决定 '+ids.decision))}.matches(':disabled')`);await open(c,'引用投资决定 '+ids.decision);
 assert.equal(await c.page.evaluate(`(()=>{const x=${q(label('引用投资决定 '+ids.decision))};if(!x.checked)x.click();return x.checked})()`),true);
 await change(c,'行动1内容','Synthetic next-period verification; no trade');await change(c,'行动1日期','2026-11-01');
 const reviewDraft=(await controls(c))[forms[0]];
 await button(c,'预览人工复盘',label(forms[0]));await c.waitFor(`!!${q(label('人工复盘预览'))}`);
 const reviewPreview=await c.page.evaluate(`${q(label('人工复盘预览'))}.textContent`);assert.ok(reviewPreview.includes(ids.returns)&&reviewPreview.includes(ids.decision));
 await button(c,'取消复盘预览',label(forms[0]));await c.waitFor(`!${q(label('人工复盘预览'))}`);assert.deepEqual((await controls(c))[forms[0]],reviewDraft);
 await open(c,'月季投资会议');await button(c,'读取会议日历',label(forms[1]));
 await c.waitFor(`!!${q(label('查看会议日历'))}?.querySelector('option[value="${ids.meeting}"]')`);await change(c,'查看会议日历',ids.meeting);
 await button(c,'修订会议计划',label(forms[1]));await c.waitFor(`!!${q(label('会议组合范围'))}?.querySelector('option[value="${ids.scope}"]')`);
 await change(c,'会议计划名称','G04 unsaved existing-plan revision');await change(c,'会议计划说明','Synthetic original scope remains; do not save revision');
 assert.equal(await c.page.evaluate(`${q(label('会议组合范围'))}.value`),ids.scope);
 const meetingDraft=(await controls(c))[forms[1]];
 await button(c,'预览会议日历计划',label(forms[1]));await c.waitFor(`!!${q(label('会议记录预览'))}`);
 const meetingPreview=await c.page.evaluate(`${q(label('会议记录预览'))}.textContent`);assert.ok(meetingPreview.includes(ids.scope));
 await button(c,'取消会议预览',label(forms[1]));await c.waitFor(`!${q(label('会议记录预览'))}`);assert.deepEqual((await controls(c))[forms[1]],meetingDraft);assert.deepEqual((await controls(c))[forms[0]],reviewDraft);
 const draft=await controls(c),navigation=[];
 for(const name of ['首页','投资终端','组合','市场观察台','提醒中心','公司研究','估值','投资日志与会议']){await route(c,name);assert.deepEqual(await controls(c),draft,name);navigation.push(name);}
 await requestClose();await c.waitFor(`!!${q('.workspace-close-dialog')}`);
 const closeText=await c.page.evaluate(`${q('.workspace-close-dialog')}.textContent`);assert.ok(closeText.includes('日志'));await button(c,'继续编辑','.workspace-close-dialog');assert.deepEqual(await controls(c),draft);
 await route(c,'设置');await button(c,'注销当前身份');await button(c,'继续编辑当前工作区','.workspace-logout-confirm');
 await c.waitFor(`${q(label('投资日志与会议'))}?.getAttribute('aria-current')==='page'`);assert.deepEqual(await controls(c),draft);
 assert.deepEqual(await saved(c),before,'cancelled previews and protected exits must leave every saved fact unchanged');
 await requestClose();await c.waitFor(`!!${q('.workspace-close-dialog')}`);await button(c,'丢弃草稿并退出','.workspace-close-dialog');
 return {ids,before,draft,reviewPreview,meetingPreview,navigation,closeText,reviewPreviewCancelled:true,meetingRevisionPreviewCancelled:true,closeCancelled:true,logoutCancelledToJournal:true,explicitDirtyCloseDiscard:true,skipped:{sell:'No sell/reduce decision or linked sale in this owner',execution:'No canonical trade links; do not create trades for acceptance'}};
}
export async function verifyOrdinaryJournalDraftReopened(c,result){
 assert.deepEqual(await saved(c),result.before,'full saved facts after explicit dirty exit and normal login');
 await route(c,'投资日志与会议');await open(c,forms[0]);await button(c,'读取复盘与收益来源',label(forms[0]));
 try{
  await c.waitFor(`!!${q(label('复盘标题'))}&&!${q(label('复盘标题'))}.matches(':disabled')`);
  await open(c,forms[1]);await button(c,'读取会议日历',label(forms[1]));
  await c.waitFor(`!!${q(label('会议计划名称'))}&&!${q(label('会议计划名称'))}.matches(':disabled')`);
 }catch(error){writeFileSync('.runtime/g04-ordinary-journal-draft-reopen-diagnostic.json',JSON.stringify(await c.page.evaluate(`Object.fromEntries(${JSON.stringify(forms)}.map(name=>{const e=document.querySelector('[aria-label="'+name+'"]');return [name,{controls:[...e.querySelectorAll('input,textarea,select')].map(x=>({name:x.getAttribute('aria-label'),disabled:x.matches(':disabled'),value:x.value})),status:[...e.querySelectorAll('[role="status"],[role="alert"]')].map(x=>x.textContent)}]}))`),null,2));throw error;}
 for(const name of ['复盘标题','原判断与依据','结果与原判断对照','纪律与风险检查','替代解释','本次资料缺口','本版记录原因','复盘收益冻结','会议计划名称','会议计划说明','会议组合范围','会议固定时差'])assert.equal(await c.page.evaluate(`${q(label(name))}.value`),'',name);
 assert.equal(await c.page.evaluate(`!!${q(label('人工复盘预览'))}||!!${q(label('会议记录预览'))}`),false);
 result.exactSavedFactsOnReopen=true;result.discardedDraftsAbsentOnReopen=true;
}
