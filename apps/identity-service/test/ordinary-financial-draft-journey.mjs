import assert from 'node:assert/strict';
import {writeFileSync} from 'node:fs';
import {DatabaseSync} from 'node:sqlite';
import {setTimeout as sleep} from 'node:timers/promises';
import {accountTruth} from './ordinary-research-journey.mjs';

const label=n=>`[aria-label="${n}"]`, q=s=>`document.querySelector(${JSON.stringify(s)})`;
const forms=['证券代码与交易所变更','负债事实与只读计算','组合范围映射','基金平台资料与只读对账','本地基金候选与独立确认'];
function rateSnapshot(){const db=new DatabaseSync('.runtime/g06-candidate-native-gZQYlJ/data/identity-service-v1/identity.sqlite',{readOnly:true});try{return {at_ms:Date.now(),...db.prepare("SELECT count,until_ms FROM nf_rate WHERE key='global'").get()}}finally{db.close()}}
async function route(c,n){await c.page.evaluate(`${q('button'+label(n))}.click()`);await c.waitFor(`${q('button'+label(n))}?.getAttribute('aria-current')==='page'`);}
async function open(c,n){await c.waitFor(`!!${q(label(n))}`);await c.page.evaluate(`(()=>{const e=${q(label(n))};for(let p=e;p;p=p.parentElement)if(p.tagName==='DETAILS')p.open=true;e.querySelectorAll('details').forEach(d=>d.open=true)})()`);}
async function button(c,n,scope=''){
 await c.waitFor(`![...document.querySelectorAll('[role="status"]')].some(x=>/正在处理/.test(x.textContent))`);
 const e=`[...document.querySelectorAll(${JSON.stringify((scope?scope+' ':'')+'button')})].find(b=>b.checkVisibility()&&b.textContent.trim()===${JSON.stringify(n)}&&!b.matches(':disabled'))`;
 await c.waitFor(`!!(${e})`);assert.equal(await c.page.evaluate(`(()=>{const b=${e};if(!b)return false;b.click();return true})()`),true,n);
}
async function fill(c,s,v){await c.waitFor(`!!${q(s)}&&!${q(s)}.matches(':disabled')`);assert.equal(await c.fill(s,v),true,s);}
async function change(c,n,v){return fill(c,label(n),v);}
async function empty(c,n){await c.waitFor(`!!${q(label(n))}&&!${q(label(n))}.matches(':disabled')`);assert.equal(await c.page.evaluate(`${q(label(n))}.value`),'',n);}
async function tick(c,s){await c.waitFor(`!!${q(s)}&&!${q(s)}.matches(':disabled')`);assert.equal(await c.page.evaluate(`(()=>{const e=${q(s)};if(!e.checked)e.click();return e.checked})()`),true);}
async function read(c,operation){
 const r=await c.page.evaluate(`(async()=>{const s=await window.__TAURI_INTERNALS__.invoke('identity_action',{request:{action:'boot'}});return window.__TAURI_INTERNALS__.invoke('identity_action',{request:{action:'finance',key:s.profile.authority+'-'+s.profile.user_id,access_id:s.access_id,operation:${JSON.stringify(operation)}}})})()`);
 assert.equal(r.error,null,operation.action);assert.equal(r.finance.unlocked,true);return r.finance;
}
async function readMany(c,operations){
 return c.page.evaluate(`(async()=>{const s=await window.__TAURI_INTERNALS__.invoke('identity_action',{request:{action:'boot'}});const result=[];for(const operation of ${JSON.stringify(operations)}){const r=await window.__TAURI_INTERNALS__.invoke('identity_action',{request:{action:'finance',key:s.profile.authority+'-'+s.profile.user_id,access_id:s.access_id,operation}});if(r.error||!r.finance?.unlocked)throw Error(operation.action+': '+r.error);result.push(r.finance)}return result})()`);
}
async function saved(c){
 const account=await accountTruth(c),inventory=await read(c,{action:'accounts'});
 const security=inventory.securities.find(s=>s.instrument==='ef6fec4b008c8795497d2517d08cd440');assert.ok(security);
 const selection={catalog:security.catalog,entity:security.instrument};
 const editable=inventory.securities.filter(s=>s.editable);
 const results=await readMany(c,[...editable.map(s=>({action:'security_history',listing:s.listing})),{action:'liability_read',account:inventory.accounts[0].id,history:null},{action:'fx_archive_history',since_ms:0},{action:'fund_view'},{action:'summary_scope_view'},{action:'research_view',selection:{...selection,thesis_id:'0'.repeat(32),branch:'main'}},{action:'valuation_view',selection},{action:'typed_decision_view'}]);
 const histories=results.slice(0,editable.length).map(r=>r.security_history);
 const [l,f,u,s,r,v,j]=results.slice(editable.length);
 const liability=l.liability_view,fx=f.fx_archive_history,fund=u.fund_view,scopes=s.summary_scope_inventory,research=r.research_view,valuation=v.valuation_view,journal=j.typed_decision_view;
 return {account,securities:inventory.securities,files:inventory.files,histories,liability,fx,fund,scopes,research:{scope:research.scope,facts:research.facts,questions:research.questions},valuation:{scope:valuation.scope,facts:valuation.facts},journal};
}
async function controls(c){return c.page.evaluate(`(()=>{const result=Object.fromEntries(${JSON.stringify(forms)}.map(n=>{const e=document.querySelector('[aria-label="'+n+'"]');return [n,e?[...e.querySelectorAll('input,textarea,select')].map(x=>({name:x.getAttribute('aria-label')||x.closest('label')?.textContent.trim()||x.type,type:x.type,value:x.value,checked:x.checked??null,files:x.files?[...x.files].map(f=>({name:f.name,size:f.size,type:f.type})):null})):null]}));result.fx=[...document.querySelectorAll('[aria-label="身份多币种汇总"] input')].filter(x=>['本地FX文件','FX归档理由'].includes(x.getAttribute('aria-label'))||x.type==='checkbox'&&x.closest('details')?.querySelector(':scope > summary')?.textContent==='独立归档本地FX证据').map(x=>({name:x.getAttribute('aria-label')||x.type,value:x.value,checked:x.checked,files:x.files?[...x.files].map(f=>({name:f.name,size:f.size})):null}));return result})()`);}
export async function runOrdinaryFinancialDraft(c,requestClose){
 const before=await saved(c);assert.equal(before.account.owner,'73afa16fa57bc14536fa39203b377ee2');
 assert.ok(before.histories.every(Boolean));assert.ok(before.fx&&before.liability&&before.fund&&before.scopes);
 await route(c,'投资终端');await open(c,forms[0]);
 const choices=await c.page.evaluate(`[...${q(label('当前证券身份'))}.options].filter(x=>x.value).map(x=>x.value)`);assert.ok(choices.length>=2);
 await change(c,'当前证券身份',choices[0]);await change(c,'新代码','G04UNSAVED');await change(c,'变更依据','Synthetic unsaved identity revision; no publication');await change(c,'证券变更审阅理由','Retain the existing listing and history');
 const securityDraft=(await controls(c))[forms[0]];
 await change(c,'当前证券身份',choices[1]);await button(c,'继续编辑当前证券草稿',label('证券草稿替换确认'));assert.deepEqual((await controls(c))[forms[0]],securityDraft);
 await button(c,'生成身份变更预览',label(forms[0]));await c.waitFor(`!!${q(label('证券身份变更确认预览'))}`);
 const securityPreview=await c.page.evaluate(`${q(label('证券身份变更确认预览'))}.textContent`);assert.ok(securityPreview.includes('G04UNSAVED'));
 await button(c,'取消预览',label(forms[0]));await c.waitFor(`!${q(label('证券身份变更确认预览'))}`);assert.deepEqual((await controls(c))[forms[0]],securityDraft);
 await route(c,'组合');await open(c,forms[1]);await button(c,'读取负债事实',label(forms[1]));
 await c.waitFor(`${q(label(forms[1]))}.textContent.includes('已核验负债事实')`);
 await fill(c,label(forms[1])+' input[type="datetime-local"]','2026-08-01T00:00');
 await fill(c,label(forms[1])+' input[placeholder]', 'Synthetic unsaved no-liability history basis');
 await tick(c,label(forms[1])+' input[type="checkbox"]');
 const liabilityDraft=(await controls(c))[forms[1]];
 await button(c,'生成历史声明预览',label(forms[1]));
 await c.waitFor(`!!${q(label('零负债历史确认预览'))}||!!${q(label(forms[1])+' [role="alert"]')}`);
 if(!await c.page.evaluate(`!!${q(label('零负债历史确认预览'))}`)){
  const diagnostic=await c.page.evaluate(`({messages:[...document.querySelectorAll('[role="alert"],[role="status"],.error')].map(x=>x.textContent),draft:[...${q(label(forms[1]))}.querySelectorAll('input')].map(x=>({value:x.value,checked:x.checked,disabled:x.matches(':disabled')}))})`);
  writeFileSync('.runtime/g04-ordinary-financial-draft-liability-diagnostic.json',JSON.stringify(diagnostic,null,2));throw Error('Liability preview rejected; preserved diagnostic messages: '+JSON.stringify(diagnostic.messages));
 }
 await button(c,'取消历史预览',label(forms[1]));await c.waitFor(`!${q(label('零负债历史确认预览'))}`);assert.deepEqual((await controls(c))[forms[1]],liabilityDraft);
 await open(c,'身份多币种汇总');await open(c,forms[2]);await button(c,'读取全部可选账户与持仓',label(forms[2]));
 await change(c,'组合范围名称','G04 unsaved existing-source scope');await change(c,'组合范围核对理由','Synthetic selection only; no persisted scope');
 const account=before.account.accounts[0].id;await tick(c,label('范围现金 '+account));
 const scopeDraft=(await controls(c))[forms[2]];
 await button(c,'预览所选组合范围',label(forms[2]));await c.waitFor(`!!${q(label('组合范围确认预览'))}`);
 const scopePreview=await c.page.evaluate(`${q(label('组合范围确认预览'))}.textContent`);assert.ok(scopePreview.includes(account));
 await button(c,'取消范围预览',label(forms[2]));await c.waitFor(`!${q(label('组合范围确认预览'))}`);assert.deepEqual((await controls(c))[forms[2]],scopeDraft);
 await open(c,'本地FX文件');await c.page.evaluate(`(()=>{const e=${q(label('本地FX文件'))};const d=new DataTransfer();d.items.add(new File(['{"synthetic":"unsaved FX draft only"}'],'g04-unsaved-fx.json',{type:'application/json'}));e.files=d.files;e.dispatchEvent(new Event('change',{bubbles:true}))})()`);await change(c,'FX归档理由','Synthetic file selection only; no FX observation archived');
 await route(c,'基金中心');await open(c,forms[3]);await button(c,'读取基金平台与资料历史',label(forms[3]));
 await change(c,'基金账户本地别名','G04 unsaved account label');await change(c,'基金配置理由','Synthetic unsaved configuration; no account creation');
 const fundDraft=(await controls(c))[forms[3]],platform=await c.page.evaluate(`${q(label('基金平台'))}.value`),otherPlatform=await c.page.evaluate(`[...${q(label('基金平台'))}.options].find(x=>x.value!==${JSON.stringify(platform)}).value`);
 await change(c,'基金平台',otherPlatform);await button(c,'继续编辑当前基金草稿',label('基金草稿替换确认'));assert.deepEqual((await controls(c))[forms[3]],fundDraft);
 await open(c,forms[4]);await button(c,'读取基金候选与投影',label(forms[4]));await change(c,'基金申请理由','Synthetic unsaved application; no order submitted');
 const orderSources=await c.page.evaluate(`[...${q(label('基金订单身份来源'))}.options].filter(x=>x.value).map(x=>x.value)`);
 const draft=await controls(c),navigation=[];assert.ok(Object.values(draft).every(Boolean));
 for(const n of ['首页','投资终端','公司研究','估值','机会观察','市场观察台','提醒中心','基金中心','组合']){await route(c,n);assert.deepEqual(await controls(c),draft,n);navigation.push(n);}
 await requestClose();await c.waitFor(`!!${q('.workspace-close-dialog')}`);const closeText=await c.page.evaluate(`${q('.workspace-close-dialog')}.textContent`);await button(c,'继续编辑','.workspace-close-dialog');assert.deepEqual(await controls(c),draft);
 await route(c,'设置');await button(c,'注销当前身份');await button(c,'继续编辑当前工作区','.workspace-logout-confirm');
 const returnedModule=await c.page.evaluate(`document.querySelector('button[aria-current="page"]')?.getAttribute('aria-label')`);assert.ok(['投资终端','组合','基金中心'].includes(returnedModule));assert.deepEqual(await controls(c),draft);
 assert.deepEqual(await saved(c),before,'cancelled previews and exits preserve every saved financial fact');
 await requestClose();await c.waitFor(`!!${q('.workspace-close-dialog')}`);await button(c,'丢弃草稿并退出','.workspace-close-dialog');
 return {before,draft,navigation,securityPreview,scopePreview,closeText,returnedModule,securityReplacementCancelled:true,securityPreviewCancelled:true,liabilityHistoryPreviewCancelled:true,scopePreviewCancelled:true,fundPlatformReplacementCancelled:true,closeCancelled:true,logoutCancelled:true,explicitDirtyCloseDiscard:true,orderSources,skipped:{quote:'Existing owner has only watch decisions and no linked sale; do not create sources',fundOrder:orderSources.length?'Order source exists; publish/settlement outside this draft-only increment':'No existing statement source for order preview',fxPreview:'FX archive has direct confirmation, no preview; file and reason unsaved only'}};
}
export async function verifyOrdinaryFinancialDraftReopened(c,result){
 assert.deepEqual(await saved(c),result.before,'full original saved facts on same-owner reopen');
 result.rateAfterReopenSnapshot=rateSnapshot();result.reopenReadPacingMs=60000;
 writeFileSync('.runtime/g04-ordinary-financial-draft-reopen-read-checkpoint.json',JSON.stringify({sameSavedFacts:true,rate:result.rateAfterReopenSnapshot,pacingMs:result.reopenReadPacingMs},null,2));
 await sleep(result.reopenReadPacingMs);result.rateBeforeReopenControls=rateSnapshot();
 await route(c,'投资终端');await open(c,forms[0]);await c.waitFor(`!!${q(label('新代码'))}&&!${q(label('新代码'))}.matches(':disabled')`);
 for(const n of ['当前证券身份','新代码','变更依据','证券变更审阅理由'])await empty(c,n);
 await route(c,'组合');await open(c,forms[1]);await button(c,'读取负债事实',label(forms[1]));await c.waitFor(`!!${q(label(forms[1])+' input[placeholder]')}`);assert.equal(await c.page.evaluate(`${q(label(forms[1])+' input[placeholder]')}.value`),'');
 await open(c,'身份多币种汇总');await open(c,forms[2]);await button(c,'读取全部可选账户与持仓',label(forms[2]));
 for(const n of ['组合范围名称','组合范围核对理由','FX归档理由'])await empty(c,n);
 assert.equal(await c.page.evaluate(`${q(label('本地FX文件'))}.files.length`),0);assert.equal(await c.page.evaluate(`${q(label('范围现金 '+result.before.account.accounts[0].id))}.checked`),false);
 await route(c,'基金中心');await open(c,forms[3]);await button(c,'读取基金平台与资料历史',label(forms[3]));await c.waitFor(`!!${q(label('基金账户本地别名'))}&&!${q(label('基金账户本地别名'))}.matches(':disabled')`);
 for(const n of ['基金账户本地别名','基金配置理由'])await empty(c,n);
 await open(c,forms[4]);await button(c,'读取基金候选与投影',label(forms[4]));await empty(c,'基金申请理由');
 result.exactSavedFactsOnReopen=true;result.discardedDraftsAbsentOnReopen=true;
}
