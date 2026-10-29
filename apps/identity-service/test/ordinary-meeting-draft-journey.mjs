import assert from 'node:assert/strict';
import {readFileSync,writeFileSync} from 'node:fs';
import {accountTruth} from './ordinary-research-journey.mjs';

const ids=JSON.parse(readFileSync('.runtime/g12-ordinary-journal-progress.json','utf8'));
const instrument='ef6fec4b008c8795497d2517d08cd440';
const publication='f329f09350a5377f1c10ab2279257f2e';
const valuation='2d1e73849527d86004e22b6d23aec1b1';
const label=name=>`[aria-label="${name}"]`;
const q=s=>`document.querySelector(${JSON.stringify(s)})`;
const meeting=label('月季投资会议'),review=label('区间投资复盘'),workflow=label('会议连续复盘流程');
async function idle(c){await c.waitFor(`![...document.querySelectorAll('[role="status"]')].some(x=>x.checkVisibility()&&x.textContent.includes('正在处理请求'))`);}
async function route(c,name){await c.page.evaluate(`${q(label(name))}.click()`);await c.waitFor(`${q(label(name))}?.getAttribute('aria-current')==='page'`);await idle(c);}
async function open(c,selector){await c.page.evaluate(`(()=>{const e=${q(selector)};for(let p=e;p;p=p.parentElement)if(p.tagName==='DETAILS')p.open=true})()`);}
async function button(c,name,scope=''){
 await idle(c);
 const expr=`[...document.querySelectorAll(${JSON.stringify((scope?scope+' ':'')+'button')})].find(b=>b.checkVisibility()&&b.textContent.trim()===${JSON.stringify(name)}&&!b.matches(':disabled'))`;
 await c.waitFor(`!!(${expr})`);assert.equal(await c.page.evaluate(`(()=>{const b=${expr};if(!b)return false;b.click();return true})()`),true,name);
}
async function change(c,name,value,scope=''){
 const selector=(scope?scope+' ':'')+label(name);
 await c.waitFor(`!!${q(selector)}&&!${q(selector)}.matches(':disabled')`);await open(c,selector);assert.equal(await c.fill(selector,value),true,name);
}
async function check(c,name,scope){const selector=scope+' '+label(name);await c.waitFor(`!!${q(selector)}&&!${q(selector)}.matches(':disabled')`);await open(c,selector);assert.equal(await c.page.evaluate(`(()=>{const x=${q(selector)};if(!x.checked)x.click();return x.checked})()`),true,name);}
async function read(c,operation){
 const r=await c.page.evaluate(`(async()=>{const s=await window.__TAURI_INTERNALS__.invoke('identity_action',{request:{action:'boot'}});return window.__TAURI_INTERNALS__.invoke('identity_action',{request:{action:'finance',key:s.profile.authority+'-'+s.profile.user_id,access_id:s.access_id,operation:${JSON.stringify(operation)}}})})()`);
 assert.equal(r.error,null);assert.equal(r.finance.unlocked,true);return r.finance;
}
async function saved(c){
 const account=await accountTruth(c),a=await read(c,{action:'accounts'}),security=a.securities.find(s=>s.instrument===instrument);assert.ok(security);
 const selection={catalog:security.catalog,entity:instrument};
 const research=(await read(c,{action:'research_view',selection:{...selection,thesis_id:'0'.repeat(32),branch:'main'}})).research_view;
 const v=(await read(c,{action:'valuation_view',selection})).valuation_view;
 const journal=(await read(c,{action:'typed_decision_view'})).typed_decision_view;
 const r=(await read(c,{action:'investment_review_view'})).investment_review_view;
 const {now_ms,...m}=(await read(c,{action:'meeting_view',plan_id:ids.meeting,start:0})).meeting_view;assert(Number.isSafeInteger(now_ms));
 return {account,securities:a.securities,files:a.files,research:{scope:research.scope,facts:research.facts,questions:research.questions},valuation:{scope:v.scope,facts:v.facts},journal,review:r,meeting:m};
}
async function controls(c,scope){return c.page.evaluate(`(()=>{const e=${q(scope)};if(!e)throw Error('missing form');return [...e.querySelectorAll('input,textarea,select')].map(x=>({name:x.getAttribute('aria-label')||x.closest('label')?.textContent.trim(),type:x.type,value:x.value,checked:x.checked??null,disabled:x.matches(':disabled')}))})()`);}
async function drafts(c){return {meeting:await controls(c,meeting),review:await controls(c,review)};}
async function previewReview(c,scope){await button(c,'预览人工复盘',scope);await c.waitFor(`!!${q(scope+' '+label('人工复盘预览'))}`);const text=await c.page.evaluate(`${q(scope+' '+label('人工复盘预览'))}.textContent`);await button(c,'取消复盘预览',scope);await c.waitFor(`!${q(scope+' '+label('人工复盘预览'))}`);return text;}
async function selectOriginalCalendar(c){
 await open(c,meeting);await button(c,'读取会议日历',meeting);
 await c.waitFor(`!!${q(label('查看会议日历'))}?.querySelector('option[value="${ids.meeting}"]')&&!${q(label('查看会议日历'))}.matches(':disabled')`);
 await change(c,'查看会议日历',ids.meeting);await button(c,'从起始期间读取',meeting);
}
export async function runOrdinaryMeetingDraft(c,requestClose){
 const before=await saved(c);assert.equal(before.account.owner,'73afa16fa57bc14536fa39203b377ee2');
 const originalReview=before.review.history.find(r=>r.id===ids.review);assert.ok(originalReview);assert.equal(originalReview.draft.body.actions[0].state,'planned');
 const originalArchive=before.meeting.archives.find(a=>a.id===ids.archive);assert.ok(originalArchive);
 const candidate=before.meeting.selection.candidates.find(x=>x.archive_id===ids.archive);assert.ok(candidate);assert.equal(candidate.period.index,0);
 await route(c,'投资日志与会议');await selectOriginalCalendar(c);
 const candidateScope=label('会议候选 '+candidate.id);await c.waitFor(`!!${q(candidateScope)}`);await open(c,candidateScope);await button(c,'开始本期复盘流程',candidateScope);
 await c.waitFor(`!!${q(workflow)}`);await button(c,'读取本期最近已确认收益',workflow);await change(c,'已有本期收益',ids.returns,workflow);await button(c,'使用这份收益继续复盘',workflow);
 const flowReview=workflow+' '+review;await c.waitFor(`!!${q(flowReview+' '+label('复盘标题'))}&&!${q(flowReview+' '+label('复盘标题'))}.matches(':disabled')`);
 for(const name of ['复盘标题','原判断与依据','结果与原判断对照','纪律与风险检查','替代解释','本次资料缺口','本版记录原因'])await change(c,name,'G04 meeting workflow unsaved '+name,flowReview);
 await change(c,'行动1内容','Synthetic workflow action; do not save',flowReview);await change(c,'行动1日期','2026-11-01',flowReview);
 assert.equal(await c.page.evaluate(`${q(flowReview+' '+label('复盘收益冻结'))}.value`),ids.returns);
 const flowDraft=await controls(c,flowReview),flowPreview=await previewReview(c,flowReview);assert.ok(flowPreview.includes(ids.returns));assert.deepEqual(await controls(c,flowReview),flowDraft);
 await button(c,'退出本期复盘流程',workflow);await button(c,'继续编辑本期复盘',workflow);assert.deepEqual(await controls(c,flowReview),flowDraft);
 const flowNavigation=[];for(const name of ['首页','组合','公司研究','投资日志与会议']){await route(c,name);assert.deepEqual(await controls(c,flowReview),flowDraft,name);flowNavigation.push(name);}
 await button(c,'退出本期复盘流程',workflow);await button(c,'丢弃本期未保存复盘并退出流程',workflow);
 try{await c.waitFor(`!${q(workflow)}`)}catch(error){writeFileSync('.runtime/g04-ordinary-meeting-draft-flow-exit-diagnostic.json',JSON.stringify(await c.page.evaluate(`({statuses:[...${q(meeting)}.querySelectorAll('[role="status"],[role="alert"]')].map(x=>x.textContent),buttons:[...${q(workflow)}.querySelectorAll('button')].map(x=>({text:x.textContent,disabled:x.matches(':disabled')}))})`),null,2));throw error;}
 await c.waitFor(`!!${q(candidateScope)}&&!${q(label('查看会议日历'))}.matches(':disabled')`);
 await open(c,candidateScope);await button(c,'开始本期复盘流程',candidateScope);await button(c,'读取本期最近已确认收益',workflow);await change(c,'已有本期收益',ids.returns,workflow);await button(c,'使用这份收益继续复盘',workflow);
 await button(c,'读取可复用本期复盘',workflow);await change(c,'复用本期复盘',ids.review,workflow);await button(c,'使用该复盘进入会议归档',workflow);await c.waitFor(`!${q(workflow)}&&!!${q(label('本人会议摘要'))}`);
 await change(c,'本人会议摘要','G04 synthetic unsaved August archive revision; preserve exact original review',meeting);
 assert.equal(await c.page.evaluate(`${q(label('会议复盘ID'))}.value`),ids.review);
 const archiveDraft=await controls(c,meeting);await button(c,'预览本期会议归档',meeting);await c.waitFor(`!!${q(label('会议记录预览'))}`);
 const archivePreview=await c.page.evaluate(`${q(label('会议记录预览'))}.textContent`);assert.ok(archivePreview.includes(ids.review)&&archivePreview.includes(ids.returns));await button(c,'取消会议预览',meeting);await c.waitFor(`!${q(label('会议记录预览'))}`);assert.deepEqual(await controls(c,meeting),archiveDraft);
 // Independent ordinary review editor: append only an unsaved action revision.
 await open(c,review);await button(c,'读取复盘与收益来源',review);const history=label('复盘版本 '+ids.review);await c.waitFor(`!!${q(history)}`);await open(c,history);await button(c,'基于此版追加复盘',history);
 await change(c,'本版记录原因','G04 unsaved original action status and exact source references',review);
 await change(c,'行动1状态','completed',review);await change(c,'行动1结果','Synthetic completed-state explanation; not a saved outcome',review);
 const completed=await controls(c,review),completedPreview=await previewReview(c,review);assert.ok(completedPreview.includes('Synthetic completed-state explanation'));assert.deepEqual(await controls(c,review),completed);
 await change(c,'行动1状态','abandoned',review);await change(c,'行动1结果','Synthetic abandoned-state explanation; do not save',review);
 await change(c,'复盘引用证券',instrument,review);await button(c,'读取正式引用',review);await check(c,'引用研究 '+publication,review);await check(c,'引用估值 '+valuation,review);
 const actionDraft=await controls(c,review),actionPreview=await previewReview(c,review);assert.ok(actionPreview.includes(publication)&&actionPreview.includes(valuation)&&actionPreview.includes(ids.decision)&&actionPreview.includes(ids.returns));assert.deepEqual(await controls(c,review),actionDraft);
 const draft=await drafts(c),navigation=[];
 for(const name of ['首页','投资终端','基金中心','组合','市场观察台','提醒中心','公司研究','估值','机会观察','投资日志与会议']){await route(c,name);assert.deepEqual(await drafts(c),draft,name);navigation.push(name);}
 await requestClose();await c.waitFor(`!!${q('.workspace-close-dialog')}`);const closeText=await c.page.evaluate(`${q('.workspace-close-dialog')}.textContent`);await button(c,'继续编辑','.workspace-close-dialog');assert.deepEqual(await drafts(c),draft);
 await route(c,'设置');await button(c,'注销当前身份');await button(c,'继续编辑当前工作区','.workspace-logout-confirm');await c.waitFor(`${q(label('投资日志与会议'))}?.getAttribute('aria-current')==='page'`);assert.deepEqual(await drafts(c),draft);
 assert.deepEqual(await saved(c),before,'all observed saved facts unchanged after every cancelled preview');
 await requestClose();await c.waitFor(`!!${q('.workspace-close-dialog')}`);await button(c,'丢弃草稿并退出','.workspace-close-dialog');
 return {ids,publication,valuation,candidate,before,flowDraft,flowPreview,flowNavigation,archiveDraft,archivePreview,completed,completedPreview,actionDraft,actionPreview,draft,navigation,closeText,flowExitCancelled:true,flowDiscardedWithoutDeletingSavedSources:true,archivePreviewCancelled:true,completedPreviewCancelled:true,abandonedReferencesPreviewCancelled:true,closeCancelled:true,logoutCancelledToJournal:true,explicitDirtyCloseDiscard:true};
}
export async function verifyOrdinaryMeetingDraftReopened(c,result){
 const after=await saved(c);assert.deepEqual(after,result.before,'full saved facts after explicit dirty exit and normal login');
 writeFileSync('.runtime/g04-ordinary-meeting-draft-reopen-saved-checkpoint.json',JSON.stringify(after,null,2));
 await route(c,'投资日志与会议');await open(c,review);await button(c,'读取复盘与收益来源',review);await c.waitFor(`!!${q(review+' '+label('复盘标题'))}&&!${q(review+' '+label('复盘标题'))}.matches(':disabled')`);
 await open(c,meeting);await button(c,'读取会议日历',meeting);await c.waitFor(`!!${q(label('会议计划名称'))}&&!${q(label('会议计划名称'))}.matches(':disabled')`);
 for(const name of ['复盘标题','本版记录原因','行动1内容','复盘收益冻结','复盘引用证券','会议计划名称','会议计划说明'])assert.equal(await c.page.evaluate(`${q(label(name))}.value`),'',name);
 assert.equal(await c.page.evaluate(`${q(label('行动1状态'))}.value`),'planned');
 assert.equal(await c.page.evaluate(`!!${q(workflow)}||!!${q(label('本人会议摘要'))}||!!${q(label('行动1结果'))}||!!${q(label('会议记录预览'))}||!!${q(label('人工复盘预览'))}`),false);
 result.exactSavedFactsOnReopen=true;result.discardedDraftsAbsentOnReopen=true;
}
