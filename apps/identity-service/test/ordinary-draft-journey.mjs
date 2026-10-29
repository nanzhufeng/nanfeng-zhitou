import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {accountTruth} from './ordinary-research-journey.mjs';

const instrument='ef6fec4b008c8795497d2517d08cd440';
const label=name=>`[aria-label="${name}"]`;
const q=selector=>`document.querySelector(${JSON.stringify(selector)})`;
const forms=['本人研究问题','人工估值候选表单','类型化投资决定'];
async function route(ctx,name){
 await ctx.page.evaluate(`document.querySelector('button[aria-label="${name}"]').click()`);
 await ctx.waitFor(`document.querySelector('button[aria-label="${name}"]')?.getAttribute('aria-current')==='page'`);
}
async function button(ctx,name,scope=''){
 const selector=(scope?scope+' ':'')+'button';
 const expression=`[...document.querySelectorAll(${JSON.stringify(selector)})].find(b=>b.checkVisibility()&&b.textContent.trim()===${JSON.stringify(name)}&&!b.matches(':disabled'))`;
 await ctx.waitFor(`!!(${expression})`);assert.equal(await ctx.page.evaluate(`(()=>{const b=${expression};if(!b)return false;b.click();return true})()`),true);
}
async function change(ctx,name,value){
 const selector=label(name);await ctx.waitFor(`!!${q(selector)}&&!${q(selector)}.matches(':disabled')`);
 assert.equal(await ctx.fill(selector,value),true,name);
}
async function controls(ctx){
 return ctx.page.evaluate(`(()=>{const names=${JSON.stringify(forms)};const result=Object.fromEntries(names.map(name=>{const e=document.querySelector('[aria-label="'+name+'"]');return [name,e?[...e.querySelectorAll('input,textarea,select')].map(x=>({name:x.getAttribute('aria-label')||x.closest('label')?.textContent.trim(),type:x.type,value:x.value,checked:x.checked??null})):null]}));result.scopes=['研究证券','已有研究','Thesis ID','当前研究分支','估值证券','决定证券','决定上市线'].map(name=>({name,value:document.querySelector('[aria-label="'+name+'"]')?.value??null}));return result})()`);
}
async function saved(ctx){
 const account=await accountTruth(ctx);
 const facts=await ctx.page.evaluate(`(async()=>{const s=await window.__TAURI_INTERNALS__.invoke('identity_action',{request:{action:'boot'}});const read=operation=>window.__TAURI_INTERNALS__.invoke('identity_action',{request:{action:'finance',key:s.profile.authority+'-'+s.profile.user_id,access_id:s.access_id,operation}});const inventory=await read({action:'accounts'});const security=inventory.finance.securities.find(x=>x.instrument===${JSON.stringify(instrument)});if(!security)throw Error('Existing G11P missing');const selection={catalog:security.catalog,entity:security.instrument};const research=await read({action:'research_view',selection:{...selection,thesis_id:'0'.repeat(32),branch:'main'}});const valuation=await read({action:'valuation_view',selection});const journal=await read({action:'typed_decision_view'});for(const r of [research,valuation,journal])if(r.error)throw Error(r.error);return {research:{scope:research.finance.research_view.scope,facts:research.finance.research_view.facts,questions:research.finance.research_view.questions},valuation:{scope:valuation.finance.valuation_view.scope,facts:valuation.finance.valuation_view.facts},journal:journal.finance.typed_decision_view}})()`);
 return {account,facts};
}
export async function runOrdinaryDraft(ctx,requestClose){
 const before=await saved(ctx);
 await route(ctx,'公司研究');await change(ctx,'研究证券',instrument);
 const study=JSON.parse(readFileSync('.runtime/g11-ordinary-research-native-receipt.research.json','utf8')).archives.find(a=>a.format==='pdf').journey.study;
 await ctx.waitFor(`!!${q(label('已有研究'))}?.querySelector('option[value="${study}"]')`);
 await change(ctx,'已有研究',study);
 await ctx.waitFor(`!!${q(label('研究问题正文'))}&&!${q(label('研究问题正文'))}.matches(':disabled')`);
 await change(ctx,'研究问题正文','G04 ordinary unsaved question: retain original security and source');
 const source=await ctx.page.evaluate(`[...${q(label('研究问题来源'))}.options].find(x=>x.value)?.value`);assert.ok(source);
 await change(ctx,'研究问题来源',source);
 const researchBefore=await ctx.page.evaluate(`${q(label('研究证券'))}.value`);
 const other=await ctx.page.evaluate(`[...${q(label('研究证券'))}.options].find(x=>x.value&&x.value!==${JSON.stringify(instrument)})?.value`);assert.ok(other);
 await change(ctx,'研究证券',other);await ctx.waitFor(`!!${q(label('研究草稿替换确认'))}`);
 await button(ctx,'继续编辑当前研究',label('研究草稿替换确认'));
 assert.equal(await ctx.page.evaluate(`${q(label('研究证券'))}.value`),researchBefore);
 await route(ctx,'估值');await change(ctx,'估值证券',instrument);await button(ctx,'读取估值与机会');
 await ctx.waitFor(`!!${q(label('P/E 关键假设'))}&&!${q(label('P/E 关键假设'))}.matches(':disabled')`);
 await change(ctx,'P/E 关键假设','G04 ordinary unsaved valuation assumption');
 await change(ctx,'P/E 主要风险','G04 ordinary unsaved valuation risk');
 await change(ctx,'估值证券',other);await button(ctx,'继续编辑估值与机会');
 assert.equal(await ctx.page.evaluate(`${q(label('估值证券'))}.value`),instrument);
 await route(ctx,'投资日志与会议');await button(ctx,'读取决定与执行关联');
 await change(ctx,'决定证券',instrument);await change(ctx,'本人决定信心度','63');
 const draft=await controls(ctx);for(const name of forms)assert.ok(draft[name]?.length,name);
 const navigation=[];
 for(const name of ['首页','投资终端','组合','市场观察台','提醒中心','公司研究','估值','投资日志与会议']){
  await route(ctx,name);assert.deepEqual(await controls(ctx),draft,`drafts after ${name}`);navigation.push(name);
 }
 // Windows close is requested on this owned PID; cancellation is a normal UI button.
 await requestClose();await ctx.waitFor(`!!${q('.workspace-close-dialog')}`);
 const closeText=await ctx.page.evaluate(`${q('.workspace-close-dialog')}.innerText`);
 for(const word of ['研究','估值','日志'])assert.ok(closeText.includes(word),word);
 await button(ctx,'继续编辑','.workspace-close-dialog');await ctx.waitFor(`!${q('.workspace-close-dialog')}`);
 assert.deepEqual(await controls(ctx),draft);
 await route(ctx,'设置');await button(ctx,'注销当前身份');await ctx.waitFor(`!!${q('.workspace-logout-confirm')}`);
 await button(ctx,'继续编辑当前工作区','.workspace-logout-confirm');
 await ctx.waitFor(`document.querySelector('button[aria-label="投资日志与会议"]')?.getAttribute('aria-current')==='page'`);
 assert.deepEqual(await controls(ctx),draft);
 assert.equal(await ctx.page.evaluate(`${q(label('决定证券'))}.value`),instrument);
 assert.deepEqual(await saved(ctx),before,'editing/cancel/navigation must leave saved facts exact');
 // Explicitly discard only these synthetic unsaved inputs through normal logout.
 await route(ctx,'设置');await button(ctx,'注销当前身份');await button(ctx,'仍要注销并丢弃未保存输入','.workspace-logout-confirm');
 await ctx.waitFor(`!!document.querySelector('.investment-workspace.is-guest')`);
 assert.equal(await ctx.page.evaluate(`document.querySelectorAll('.workspace-ledger').length`),0);
 return {before,draft,navigation,closeText,researchScopeCancelled:true,valuationScopeCancelled:true,closeCancelled:true,logoutCancelled:true,explicitLogoutDiscard:true,noFinancialWrites:true};
}
export async function verifyOrdinaryDraftReopened(ctx,result){
 assert.deepEqual(await saved(ctx),result.before,'saved facts after normal close/relogin');
 await route(ctx,'公司研究');await change(ctx,'研究证券',instrument);
 await ctx.waitFor(`!!${q(label('研究问题正文'))}`);
 assert.equal(await ctx.page.evaluate(`${q(label('研究问题正文'))}.value`),'');
 await route(ctx,'估值');await change(ctx,'估值证券',instrument);await button(ctx,'读取估值与机会');
 await ctx.waitFor(`!!${q(label('P/E 关键假设'))}`);
 for(const name of ['P/E 关键假设','P/E 主要风险'])assert.equal(await ctx.page.evaluate(`${q(label(name))}.value`),'');
 await route(ctx,'投资日志与会议');await button(ctx,'读取决定与执行关联');
 await ctx.waitFor(`!!${q(label('本人决定信心度'))}`);
 assert.notEqual(await ctx.page.evaluate(`${q(label('本人决定信心度'))}.value`),'63');
 result.exactSavedFactsOnReopen=true;result.discardedDraftsAbsentOnReopen=true;
}
