import assert from 'node:assert/strict';
import {writeFileSync,readFileSync} from 'node:fs';
import {accountTruth} from './ordinary-research-journey.mjs';

// Observation receipt: a passing diagnostic does not release the draft gate.
const receipt='.runtime/g04-ordinary-market-draft-gap-observation.json';
const insightTitle='G19 ordinary source review candidate';
const q=s=>`document.querySelector(${JSON.stringify(s)})`;
const scopes={note:'form[aria-label="工具使用登记"]',insight:'.market-insight-form',review:'.market-insight-review'};
async function idle(c){await c.waitFor(`![...document.querySelectorAll('[role="status"]')].some(x=>x.checkVisibility()&&x.textContent.includes('正在处理请求'))`);}
async function route(c,name){await c.page.evaluate(`${q(`button[aria-label="${name}"]`)}.click()`);await c.waitFor(`${q(`button[aria-label="${name}"]`)}?.getAttribute('aria-current')==='page'`);await idle(c);}
async function button(c,name,scope=''){
 await idle(c);const expression=`[...document.querySelectorAll(${JSON.stringify((scope?scope+' ':'')+'button')})].find(b=>b.checkVisibility()&&b.textContent.trim()===${JSON.stringify(name)}&&!b.matches(':disabled'))`;
 await c.waitFor(`!!(${expression})`);assert.equal(await c.page.evaluate(`(()=>{const b=${expression};if(!b)return false;b.click();return true})()`),true);
}
async function fill(c,scope,index,value){const selector=`${scope} :is(input,textarea,select):nth-of-type(1)`;
 // Assign a temporary selector to the observed control; no product state is injected.
 const id=`market-gap-${Object.keys(scopes).find(k=>scopes[k]===scope)}-${index}`;
 assert.equal(await c.page.evaluate(`(()=>{const e=${q(scope)}?.querySelectorAll('input,textarea,select')[${index}];if(!e||e.matches(':disabled'))return false;e.dataset.marketGap=${JSON.stringify(id)};return true})()`),true,selector);
 assert.equal(await c.fill(`[data-market-gap="${id}"]`,value),true);
}
async function controls(c){return c.page.evaluate(`(()=>{const scopes=${JSON.stringify(scopes)};return Object.fromEntries(Object.entries(scopes).map(([name,s])=>[name,[...document.querySelector(s).querySelectorAll('input,textarea,select')].map(e=>({label:e.closest('label')?.textContent.trim(),type:e.type,value:e.value,checked:e.checked??null,disabled:e.matches(':disabled')}))]))})()`);}
async function read(c,operation){const r=await c.page.evaluate(`(async()=>{const s=await window.__TAURI_INTERNALS__.invoke('identity_action',{request:{action:'boot'}});if(!s.profile||!s.access_id)throw Error('owner locked');return window.__TAURI_INTERNALS__.invoke('identity_action',{request:{action:'finance',key:s.profile.authority+'-'+s.profile.user_id,access_id:s.access_id,operation:${JSON.stringify(operation)}}})})()`);assert.equal(r.error,null);assert.equal(r.finance.unlocked,true);return r.finance;}
async function saved(c){
 const account=await accountTruth(c),a=await read(c,{action:'accounts'}),s=a.securities.find(x=>x.instrument==='ef6fec4b008c8795497d2517d08cd440');assert.ok(s);
 const selection={catalog:s.catalog,entity:s.instrument};
 const research=(await read(c,{action:'research_view',selection:{...selection,thesis_id:'0'.repeat(32),branch:'main'}})).research_view;
 const valuation=(await read(c,{action:'valuation_view',selection})).valuation_view;
 const journal=(await read(c,{action:'typed_decision_view'})).typed_decision_view;
 const review=(await read(c,{action:'investment_review_view'})).investment_review_view;
 const ids=JSON.parse(readFileSync('.runtime/g12-ordinary-journal-progress.json','utf8'));
 const {now_ms,...meeting}=(await read(c,{action:'meeting_view',plan_id:ids.meeting,start:0})).meeting_view;assert(Number.isSafeInteger(now_ms));
 const market=await read(c,{action:'market_insight_list'}),notes=(await read(c,{action:'market_tool_notes'})).market_tool_notes;
 return {account,securities:a.securities,files:a.files,research:{scope:research.scope,facts:research.facts,questions:research.questions},valuation:{scope:valuation.scope,facts:valuation.facts},journal,review,meeting,market:{insights:market.market_insights,reviews:market.market_insight_reviews,links:market.market_insight_original_links,notes}};
}
function persist(result){writeFileSync(receipt,JSON.stringify(result,null,2));}
export async function runOrdinaryMarketDraftGap(c){
 await route(c,'投资终端');await c.waitFor(`!!${q('.ledger-form')}&&!${q('.ledger-form')}?.closest('fieldset')?.disabled`);
 const before=await saved(c);assert.ok(before.market.insights.some(x=>x.draft.title===insightTitle));
 await route(c,'市场观察台');await button(c,'登记本人使用情况','.market-tool-card');await c.waitFor(`!!${q(scopes.note)}`);
 for(const [i,v] of ['gap-unsaved-version','unknown','gap-unsaved-association','synthetic no credentials','gap-unsaved-note'].entries())await fill(c,scopes.note,i,v);
 await c.page.evaluate(`(()=>{const f=${q(scopes.insight)};f.closest('details').open=true})()`);
 const values=['gap-unsaved-insight','https://example.test/unsaved-market','2026-08-01T09:00','2026-08-02T10:00','Synthetic unsaved viewpoint','42','ddddddddddddddddddddddddddddddd1/ef6fec4b008c8795497d2517d08cd440','Synthetic theme','Synthetic support','Synthetic opposition','Synthetic impact'];
 for(const [i,v]of values.entries())await fill(c,scopes.insight,i,v);
 const card=`[...document.querySelectorAll('.market-insight-card')].find(e=>e.querySelector('h3')?.textContent===${JSON.stringify(insightTitle)})`;
 await c.waitFor(`!!${card}`);assert.equal(await c.page.evaluate(`(()=>{const b=[...${card}.querySelectorAll('button')].find(x=>x.textContent==='人工修订状态'&&!x.disabled);if(!b)return false;b.click();return true})()`),true);
 await c.waitFor(`!!${q(scopes.review)}`);await fill(c,scopes.review,0,'strengthened');await fill(c,scopes.review,1,'Synthetic unsaved review reason');
 const drafts=await controls(c);assert.equal(Object.values(drafts).reduce((n,a)=>n+a.length,0),18);
 const routes=['首页','投资终端','基金中心','组合','公司研究','估值','机会观察','投资日志与会议','提醒中心','市场观察台'];
 for(const name of routes){await route(c,name);await c.waitFor(`!${q(scopes.insight+' input')}?.matches(':disabled')`);assert.deepEqual(await controls(c),drafts,`market controls retained at ${name}`);}
 assert.deepEqual(await saved(c),before);
 const result={kind:'diagnostic-observation',ordinaryRelease:true,probe:false,productDraftGatePassed:false,before,drafts,routes,exactCrossModuleControls:true,savedFactsUnchangedBeforeLogout:true,logoutGuard:null,closeGuard:'not-tested',marketEvidenceReview:'not-tested-no-source-confirmed',confirmedWrites:false};persist(result);
 await route(c,'设置');await button(c,'注销当前身份');
 await c.waitFor(`!!${q('.investment-workspace.is-guest')}||!!${q('.workspace-logout-confirm')}`);
 result.logoutGuest=await c.page.evaluate(`!!${q('.investment-workspace.is-guest')}`);
 result.logoutGuard=await c.page.evaluate(`!!${q('.workspace-logout-confirm')}`);
 result.draftFormsUnmounted=await c.page.evaluate(`!${q(scopes.note)}&&!${q(scopes.insight)}&&!${q(scopes.review)}`);persist(result);
 assert.equal(result.logoutGuest,true,'expected observed current unguarded logout; if fixed, update diagnostic');
 assert.equal(result.logoutGuard,false);assert.equal(result.draftFormsUnmounted,true);
 return result;
}
export async function verifyOrdinaryMarketDraftGapReopened(c,result){
 assert.deepEqual(await saved(c),result.before);result.savedFactsExactlyEqualOnReopen=true;
 await route(c,'市场观察台');await c.waitFor(`!!${q(scopes.insight)}&&!${q(scopes.insight+' input')}?.matches(':disabled')`);
 const values=await c.page.evaluate(`[...${q(scopes.insight)}.querySelectorAll('input,textarea,select')].map(e=>e.value)`);
 assert.equal(values[0],'');assert.equal(values[1],'');assert.equal(values[4],'');assert.equal(await c.page.evaluate(`!!${q(scopes.note)}||!!${q(scopes.review)}`),false);
 result.reopenedInsightValues=values;result.unsavedInputsLostOnLogout=true;persist(result);
}
