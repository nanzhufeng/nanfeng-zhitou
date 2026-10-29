import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {createHash} from 'node:crypto';
import {accountTruth} from './ordinary-research-journey.mjs';

const instrument='ef6fec4b008c8795497d2517d08cd440';
const label=name=>`[aria-label="${name}"]`;
const q=s=>`document.querySelector(${JSON.stringify(s)})`;
const forms=['文件导入与对账','本人原报告录入','本人证据录入','本人研究候选录入'];
async function route(ctx,name){await ctx.page.evaluate(`${q(label(name))}.click()`);await ctx.waitFor(`${q(label(name))}?.getAttribute('aria-current')==='page'`);}
async function button(ctx,name,scope=''){
 const expression=`[...document.querySelectorAll(${JSON.stringify((scope?scope+' ':'')+'button')})].find(b=>b.checkVisibility()&&b.textContent.trim()===${JSON.stringify(name)}&&!b.matches(':disabled'))`;
 await ctx.waitFor(`!!(${expression})`);assert.equal(await ctx.page.evaluate(`(()=>{const b=${expression};if(!b)return false;b.click();return true})()`),true);
}
async function change(ctx,name,value){await ctx.waitFor(`!!${q(label(name))}&&!${q(label(name))}.matches(':disabled')`);assert.equal(await ctx.fill(label(name),value),true,name);}
async function openDetails(ctx,name){await ctx.page.evaluate(`(()=>{const e=${q(label(name))};for(let p=e;p;p=p.parentElement)if(p.tagName==='DETAILS')p.open=true})()`);}
async function controls(ctx){
 return ctx.page.evaluate(`(()=>{const names=${JSON.stringify(forms)};return {forms:Object.fromEntries(names.map(name=>{const e=document.querySelector('[aria-label="'+name+'"]');return [name,e?[...e.querySelectorAll('input,textarea,select')].map(x=>({name:x.getAttribute('aria-label')||x.closest('label')?.textContent.trim(),type:x.type,value:x.value,checked:x.checked??null,files:x.files?[...x.files].map(f=>({name:f.name,size:f.size,type:f.type})):null,selection:x.tagName==='TEXTAREA'?[x.selectionStart,x.selectionEnd]:null})):null]})),scope:['已保存来源','研究证券','已有研究','Thesis ID','当前研究分支','研究事实 JSON'].map(name=>({name,value:document.querySelector('[aria-label="'+name+'"]')?.value??null})),preview:document.querySelector('[aria-label="文件确认预览"]')?.textContent??null,evidence:document.querySelector('[aria-label="证据选区预览"]')?.textContent??null}})()`);
}
async function saved(ctx){
 const account=await accountTruth(ctx);
 const inventory=await ctx.page.evaluate(`(async()=>{const s=await window.__TAURI_INTERNALS__.invoke('identity_action',{request:{action:'boot'}});const read=operation=>window.__TAURI_INTERNALS__.invoke('identity_action',{request:{action:'finance',key:s.profile.authority+'-'+s.profile.user_id,access_id:s.access_id,operation}});const a=await read({action:'accounts'});if(a.error)throw Error(a.error);const security=a.finance.securities.find(x=>x.instrument===${JSON.stringify(instrument)});if(!security)throw Error('Existing G11P missing');const selection={catalog:security.catalog,entity:security.instrument};const research=await read({action:'research_view',selection:{...selection,thesis_id:'0'.repeat(32),branch:'main'}});const valuation=await read({action:'valuation_view',selection});const journal=await read({action:'typed_decision_view'});for(const r of [research,valuation,journal])if(r.error)throw Error(r.error);return {securities:a.finance.securities,files:a.finance.files,research:{scope:research.finance.research_view.scope,facts:research.finance.research_view.facts,questions:research.finance.research_view.questions},valuation:{scope:valuation.finance.valuation_view.scope,facts:valuation.finance.valuation_view.facts},journal:journal.finance.typed_decision_view}})()`);
 return {account,inventory};
}
export async function runOrdinarySourceDraft(ctx,requestClose){
 const before=await saved(ctx);
 assert.ok(before.inventory.files?.length>=2,'reuse existing source files');
 const file=before.inventory.files.find(f=>f.name==='synthetic-g11-G11P.csv');assert.ok(file,'existing G11P source');
 await route(ctx,'投资终端');await change(ctx,'已保存来源',file.id);
 await ctx.waitFor(`!!${q(label('账户映射 G11P'))}&&!${q(label('已保存来源'))}.matches(':disabled')`);
 const account=before.account.accounts[0].id;
 await change(ctx,'账户映射 G11P',account);
 const listing=before.inventory.securities.find(s=>s.instrument===instrument).listing;assert.ok(listing);
 await change(ctx,'证券映射 G11P',listing);await button(ctx,'生成整文件预览');
 await ctx.waitFor(`!!${q(label('文件确认预览'))}`);
 const decisions=await ctx.page.evaluate(`[...${q(label('文件确认预览'))}.querySelectorAll('select')].map(x=>x.getAttribute('aria-label'))`);assert.ok(decisions.length);
 for(const name of decisions)await change(ctx,name,'skip');
 await change(ctx,'文件审阅理由','G04 synthetic unconfirmed source draft: no trade confirmation');
 const fileDraftBeforeSwitch=await controls(ctx);
 const otherFile=before.inventory.files.find(f=>f.id!==file.id);await change(ctx,'已保存来源',otherFile.id);await button(ctx,'继续审阅当前文件');
 assert.deepEqual(await controls(ctx),fileDraftBeforeSwitch,'cancel source replacement must retain every file draft control and preview');
 await route(ctx,'公司研究');await change(ctx,'研究证券',instrument);
 const study=JSON.parse(readFileSync('.runtime/g11-ordinary-research-native-receipt.research.json','utf8')).archives.find(a=>a.format==='pdf').journey.study;
 await ctx.waitFor(`!!${q(label('已有研究'))}?.querySelector('option[value="${study}"]')`);await change(ctx,'已有研究',study);
 await ctx.waitFor(`!!${q(label('本人研究候选录入'))}`);
 for(const name of forms.slice(1))await openDetails(ctx,name);
 await change(ctx,'候选研究标题','G04 unsaved source draft');await change(ctx,'候选研究正文','Synthetic candidate retained in its original study and branch');
 const stance=await ctx.page.evaluate(`[...${q(label('本人研究候选录入'))}.querySelectorAll('select')].find(x=>x.getAttribute('aria-label')?.startsWith('候选证据立场 '))?.getAttribute('aria-label')`);assert.ok(stance);await change(ctx,stance,'counter');
 const original=before.inventory.research.facts.find(f=>f.kind==='original'&&f.fact.archive_extraction?.format==='pdf');assert.ok(original,'existing saved PDF original');
 await change(ctx,'证据原报告',original.fact.id);await ctx.waitFor(`!!${q(label('证据只读原文'))}`);await button(ctx,'采用原报告全文',label('本人证据录入'));
 await change(ctx,'证据标题','G04 unsaved evidence');await change(ctx,'证据作者','Synthetic reviewer');
 const text='G04 synthetic local original draft. No investment data or credentials.';
 assert.equal(await ctx.page.evaluate(`(()=>{const e=${q(label('选择本地原报告文件'))};const t=new DataTransfer();t.items.add(new File([${JSON.stringify(text)}],'g04-source-draft.txt',{type:'text/plain'}));e.files=t.files;e.dispatchEvent(new Event('change',{bubbles:true}));return true})()`),true);
 await ctx.waitFor(`${q(label('原报告正文'))}?.value===${JSON.stringify(text)}`);
 await change(ctx,'原报告UTC发布时间','2026-09-01T00:00');await button(ctx,'生成原报告待核对内容',label('本人原报告录入'));
 await ctx.waitFor(`!!${q(label('研究事实 JSON'))}?.value`);
 const raw=JSON.parse(await ctx.page.evaluate(`${q(label('研究事实 JSON'))}.value`));assert.equal(raw.fact.scope.entity,instrument);assert.equal(raw.fact.document_sha256,createHash('sha256').update(text).digest('hex'));assert.equal(Buffer.from(raw.fact.document).toString('utf8'),text);
 const draft=await controls(ctx);for(const name of forms)assert.ok(draft.forms[name]?.length,name);
 const other=await ctx.page.evaluate(`[...${q(label('研究证券'))}.options].find(x=>x.value&&x.value!==${JSON.stringify(instrument)})?.value`);assert.ok(other);
 await change(ctx,'研究证券',other);await button(ctx,'继续编辑当前研究',label('研究草稿替换确认'));assert.deepEqual(await controls(ctx),draft);
 await change(ctx,'当前研究分支','g04-other-branch');await button(ctx,'继续编辑当前研究',label('研究草稿替换确认'));assert.deepEqual(await controls(ctx),draft);
 const navigation=[];for(const name of ['首页','组合','市场观察台','提醒中心','估值','投资日志与会议','投资终端','公司研究']){await route(ctx,name);assert.deepEqual(await controls(ctx),draft,name);navigation.push(name);}
 await requestClose();await ctx.waitFor(`!!${q('.workspace-close-dialog')}`);const closeText=await ctx.page.evaluate(`${q('.workspace-close-dialog')}.innerText`);assert.ok(closeText.includes('文件')&&closeText.includes('研究'));
 await button(ctx,'继续编辑','.workspace-close-dialog');assert.deepEqual(await controls(ctx),draft);
 await route(ctx,'设置');await button(ctx,'注销当前身份');await button(ctx,'继续审阅文件','.workspace-logout-confirm');
 await ctx.waitFor(`${q(label('投资终端'))}?.getAttribute('aria-current')==='page'`);assert.deepEqual(await controls(ctx),draft);
 await route(ctx,'投资终端');await button(ctx,'取消文件预览');await ctx.waitFor(`!${q(label('文件确认预览'))}`);
 const cancelled=await controls(ctx);assert.equal(cancelled.scope[0].value,file.id);assert.deepEqual(cancelled.forms['本人原报告录入'],draft.forms['本人原报告录入']);assert.deepEqual(cancelled.forms['本人证据录入'],draft.forms['本人证据录入']);assert.deepEqual(cancelled.forms['本人研究候选录入'],draft.forms['本人研究候选录入']);
 assert.deepEqual(await saved(ctx),before,'cancelled preview must not change account or archived facts');
 await requestClose();await ctx.waitFor(`!!${q('.workspace-close-dialog')}`);await button(ctx,'丢弃草稿并退出','.workspace-close-dialog');
 return {before,file,fileDraftBeforeSwitch,draft,cancelled,navigation,closeText,fileScopeCancelled:true,researchSecurityCancelled:true,researchBranchCancelled:true,closeCancelled:true,logoutCancelledToExactFile:true,filePreviewCancelled:true,explicitDirtyCloseDiscard:true,noTradeOrCashConfirmation:true};
}
export async function verifyOrdinarySourceDraftReopened(ctx,result){
 assert.deepEqual(await saved(ctx),result.before,'account/source inventory/research/valuation/frozen decisions after close');
 await route(ctx,'投资终端');assert.equal(await ctx.page.evaluate(`${q(label('已保存来源'))}.value`),'');assert.equal(await ctx.page.evaluate(`!!${q(label('文件确认预览'))}`),false);
 await route(ctx,'公司研究');await change(ctx,'研究证券',instrument);await change(ctx,'已有研究',result.draft.scope.find(x=>x.name==='已有研究').value);await ctx.waitFor(`!!${q(label('原报告正文'))}`);
 for(const name of ['原报告正文','原报告来源','研究事实 JSON','候选研究标题','候选研究正文','证据标题','证据原报告'])assert.equal(await ctx.page.evaluate(`${q(label(name))}.value`),'',name);
 result.exactSavedFactsOnReopen=true;result.discardedDraftsAbsentOnReopen=true;
}
