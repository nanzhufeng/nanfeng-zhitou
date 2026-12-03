import assert from 'node:assert/strict';
import {mkdirSync,writeFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {createServer} from 'vite';
const require=createRequire('/Users/nanzhufeng/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/node_modules/playwright/package.json');
const {chromium}=require('playwright');
const output=process.env.NANFENG_QA_OUTPUT??'../../.runtime/account-analysis-implementation-20261105/thread162/material-browser';mkdirSync(output,{recursive:true});
const entry=`import React from 'react';import {createRoot} from 'react-dom/client';import {ResearchPanel} from '/src/ResearchPanel.tsx';import {OrdinaryResearchMaterialContext,ordinaryResearchMaterialClient} from '/src/OrdinaryResearchMaterialDraft.tsx';import '/src/styles.css';import '/src/compact-navigation.css';
const kind=new URL(location.href).searchParams.get('kind'),scope={owner:'1'.repeat(32),catalog:'2'.repeat(32),entity:'3'.repeat(32)};
const view={scope,facts:[],questions:[],evidence_fingerprints:{},report:{publications:[],latest_publication:null,candidates_pending:[],pending_evidence_ids:[],evidence_sets:[],decisions:[]}};
window.qa={mode:'normal',writes:[],requests:[],uncertain:false};
const request=async op=>{window.qa.requests.push(op.action);if(op.action==='research_view'){const result=structuredClone(view);if(window.qa.mode==='foreign')result.scope={...scope,owner:'9'.repeat(32)};return {research_view:result};}if(op.action==='research_save'){if(op.authorized!==true)throw Error('No explicit authorization');window.qa.writes.push(structuredClone(op.fact));view.facts.push(structuredClone(op.fact));if(window.qa.mode==='lost')throw Error('Synthetic lost receipt');return {}}throw Error('Unexpected synthetic action '+op.action)};
const root=createRoot(document.getElementById('root'));root.render(React.createElement(OrdinaryResearchMaterialContext.Provider,{value:kind==='ordinary'?ordinaryResearchMaterialClient('material-browser'):null},React.createElement(ResearchPanel,{storageKind:kind,readonly:false,securities:[{instrument:scope.entity,catalog:scope.catalog,symbol:'SYN',name:'资料恢复（合成验收）'}],request,onUncertainChange:value=>{window.qa.uncertain=value}})));`;
const plugin={name:'material-recovery',configureServer(server){server.middlewares.use(async(req,res,next)=>{if(!req.url?.startsWith('/material-recovery-check'))return next();res.setHeader('Content-Type','text/html; charset=utf-8');res.end(await server.transformIndexHtml(req.url,'<!doctype html><html data-theme="light"><meta name="viewport" content="width=device-width,initial-scale=1"><body><div class="workspace-product investment-workspace" data-page="research"><main class="investment-main"><div class="ledger-shell" id="root"></div></main></div><script type="module" src="/@material-recovery.js"></script></body></html>'));});},resolveId(id){if(id==='/@material-recovery.js')return '\0material-recovery';},load(id){if(id==='\0material-recovery')return entry;}};
const server=await createServer({plugins:[plugin],server:{host:'127.0.0.1',port:0,watch:null,hmr:false}});let browser;const results=[];
async function choose(page,label,value){const control=page.getByLabel(label,{exact:true});if(await control.evaluate(e=>e.tagName)==='SELECT')await control.selectOption(value);else{await control.click();await page.locator(`[role="option"][value="${value}"]`).click();}}
async function reveal(page,label){const details=page.locator(`details[aria-label="${label}"]`);if(!await details.evaluate(e=>e.open))await details.locator(':scope > summary').click();}
async function authorize(page){await page.getByLabel('确认有本地存储展示权限，已审阅上述资料与本人输入',{exact:true}).check();}
try{
 await server.listen();browser=await chromium.launch({headless:true,executablePath:'/Applications/Google Chrome.app/Contents/MacOS/Google Chrome'});
 for(const kind of ['ordinary','private'])for(const width of [412,842]){
  const page=await browser.newPage({viewport:{width,height:920}}),errors=[];page.on('pageerror',e=>errors.push(String(e)));
  try{
   await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/material-recovery-check?kind=${kind}`);
   await choose(page,'研究证券','3'.repeat(32));if(kind==='private')await page.getByRole('button',{name:'研究目录',exact:true}).click();await page.getByRole('button',{name:'新建研究',exact:true}).click();await reveal(page,'补充研究资料');await reveal(page,'本人原报告录入');
   await page.getByLabel('原报告来源',{exact:true}).fill('明确合成的原报告');await page.getByLabel('原报告UTC发布时间',{exact:true}).fill('2026-11-01T01:30');await page.getByLabel('原报告正文',{exact:true}).fill('第一段：收入10，成本8。\n第二段：保留完整原件。');
   await page.getByRole('button',{name:'生成原报告待核对内容',exact:true}).click();
   // The existing fact review is disclosed by the user, not bypassed by DOM mutation.
   const auth=page.getByLabel('确认有本地存储展示权限，已审阅上述资料与本人输入',{exact:true});
   const summaries=await auth.evaluate(e=>{const list=[];for(let p=e.parentElement;p;p=p.parentElement)if(p.tagName==='DETAILS'&&!p.open)list.unshift(p.getAttribute('aria-label')??p.querySelector(':scope > summary')?.textContent);return list});
   for(const label of summaries){const d=page.locator('details').filter({has:page.locator(':scope > summary', {hasText:label})});if(await d.count()===1)await d.locator(':scope > summary').click();else await page.getByText(label,{exact:true}).click();}
   await authorize(page);await page.evaluate(()=>{window.qa.mode='foreign'});await page.getByRole('button',{name:'保存研究事实',exact:true}).click();
   await page.getByText(/研究资料不属于当前账户或公司/).waitFor();assert.equal(await page.getByLabel('原报告正文',{exact:true}).inputValue(),'第一段：收入10，成本8。\n第二段：保留完整原件。');assert.equal(await page.evaluate(()=>window.qa.uncertain),true);
   await page.evaluate(()=>{window.qa.mode='normal'});await page.getByRole('button',{name:'核对研究事实保存状态',exact:true}).click();await page.waitForFunction(()=>!window.qa.uncertain);
   const original=await page.evaluate(()=>window.qa.writes[0].fact);await reveal(page,'本人证据录入');await choose(page,'证据原报告',original.id);await page.getByRole('button',{name:'采用原报告全文',exact:true}).click();await page.getByLabel('证据标题',{exact:true}).fill('已核对的完整证据');await page.getByLabel('证据作者',{exact:true}).fill('合成核对者');await page.getByRole('button',{name:'生成证据待核对内容',exact:true}).click();await authorize(page);
   await page.evaluate(()=>{window.qa.mode='lost'});await page.getByRole('button',{name:'保存研究事实',exact:true}).click();await page.getByRole('button',{name:'核对研究事实保存状态',exact:true}).waitFor();await page.evaluate(()=>{window.qa.mode='foreign'});await page.getByRole('button',{name:'核对研究事实保存状态',exact:true}).click();await page.getByText(/研究资料不属于当前账户或公司/).waitFor();assert.equal(await page.getByLabel('证据标题',{exact:true}).inputValue(),'已核对的完整证据');
   if(width===412){await page.getByLabel('证据标题',{exact:true}).scrollIntoViewIfNeeded();await page.screenshot({path:`${output}/${kind}-${width}.png`});}
   await page.evaluate(()=>{window.qa.mode='normal'});await page.getByRole('button',{name:'核对研究事实保存状态',exact:true}).click();await page.waitForFunction(()=>!window.qa.uncertain);
   const qa=await page.evaluate(()=>({...window.qa,overflow:document.documentElement.scrollWidth>innerWidth}));assert.equal(qa.writes.length,2);assert.deepEqual(qa.writes[1].fact.document,qa.writes[0].fact.document);assert.equal(qa.writes[1].fact.original_report_id,original.id);assert.equal(qa.overflow,false);assert.deepEqual(errors,[]);results.push({kind,width,checks:['normal-entry','original-wrong-scope-keeps-input','evidence-lost-receipt','wrong-scope-keeps-evidence','explicit-reconcile-no-replay','exact-source-bytes'],requests:qa.requests,writes:qa.writes.length,overflow:qa.overflow,errors});
  }catch(e){writeFileSync(`${output}/failure-${kind}-${width}.json`,JSON.stringify(await page.locator('button').evaluateAll(es=>es.filter(e=>e.checkVisibility()).map(e=>({text:e.textContent,label:e.getAttribute('aria-label')}))),null,2));await page.screenshot({path:`${output}/failure-${kind}-${width}.png`});throw e}finally{await page.close()}
 }
 writeFileSync(`${output}/browser.json`,JSON.stringify({boundary:'Actual production ResearchPanel/shared CSS in Chromium; explicit synthetic transport. Not full InvestmentWorkspace, Runtime, Android or real financial acceptance.',results},null,2));console.log(JSON.stringify({scenes:results.length,passed:true}));
}finally{await browser?.close();await server.close()}
