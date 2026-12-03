import assert from 'node:assert/strict';
import {mkdirSync,writeFileSync,readFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {createServer} from 'vite';
const require=createRequire('/Users/nanzhufeng/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/node_modules/playwright/package.json');
const {chromium}=require('playwright');
const output=process.env.NANFENG_QA_OUTPUT??'../../.runtime/account-analysis-implementation-20261105/thread163/formats-browser';mkdirSync(output,{recursive:true});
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
 const {pdfFixture}=await import('./researchPdfFixture.mjs');
 const files=[{name:'report.docx',mimeType:'application/vnd.openxmlformats-officedocument.wordprocessingml.document',buffer:readFileSync('tests/fixtures/research-format-synthetic.docx'),text:'合成公司报告\n利润与风险，仅作本地验收。'},{name:'report.pdf',mimeType:'application/pdf',buffer:pdfFixture(),text:'Synthetic PDF original\nProfit & risk: isolated test only.'}];
 for(const kind of ['ordinary','private'])for(const file of files.filter(f=>f.name.endsWith('.docx'))){
 const page=await browser.newPage({viewport:{width:412,height:920}}),errors=[];page.on('pageerror',e=>errors.push(String(e)));
 try{
 await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/material-recovery-check?kind=${kind}`);
 await choose(page,'研究证券','3'.repeat(32));if(kind==='private')await page.getByRole('button',{name:'研究目录',exact:true}).click();await page.getByRole('button',{name:'新建研究',exact:true}).click();await reveal(page,'补充研究资料');await reveal(page,'本人原报告录入');
 await page.getByLabel('原报告UTC发布时间',{exact:true}).fill('2026-11-01T01:30');
 const input=page.getByLabel('选择本地原报告文件',{exact:true});await input.setInputFiles({name:file.name,mimeType:file.mimeType,buffer:file.buffer});
 await page.waitForFunction(t=>document.querySelector('[aria-label="原报告正文"]').value===t,file.text);

 if(kind==='ordinary'){
 await page.waitForFunction(()=>{const key=Object.keys(localStorage).find(k=>k.startsWith('nanfeng.ordinary-research-materials'));return key&&JSON.parse(localStorage[key]).records.some(r=>r.kind==='original'&&r.snapshot.input.attachment)});
 await page.reload();await choose(page,'研究证券','3'.repeat(32));await page.getByRole('button',{name:'新建研究',exact:true}).click();await reveal(page,'补充研究资料');await reveal(page,'本人原报告录入');
 await page.getByRole('button',{name:'重新读取恢复的原件',exact:true}).click();await page.getByRole('button',{name:'重新读取恢复的原件',exact:true}).waitFor({state:'hidden'});await page.waitForFunction(t=>document.querySelector('[aria-label="原报告正文"]').value===t,file.text);
 }
 const source=await page.getByLabel('原报告来源',{exact:true}).inputValue();
 await reveal(page,'识别与导入选项');await choose(page,'图像OCR方向','1');assert.equal(await page.getByLabel('原报告正文',{exact:true}).inputValue(),file.text,'Changing image options must preserve unrelated DOCX');
 const pdf=files[1];await input.setInputFiles({name:pdf.name,mimeType:pdf.mimeType,buffer:pdf.buffer});await page.getByText(/通用PDF文字层提取需要Windows程序/).waitFor();
 assert.equal(await page.getByLabel('原报告正文',{exact:true}).inputValue(),file.text);assert.equal(await page.getByLabel('原报告来源',{exact:true}).inputValue(),source);
 
 await input.setInputFiles({name:file.name,mimeType:file.mimeType,buffer:Buffer.from('damaged file')});
 await page.getByRole('button',{name:'生成原报告待核对内容',exact:true}).waitFor();await page.waitForFunction(()=>!document.querySelector('[aria-label="原报告正文"]').disabled);
 assert.equal(await page.getByLabel('原报告正文',{exact:true}).inputValue(),file.text);assert.equal(await page.getByLabel('原报告来源',{exact:true}).inputValue(),source);
 await page.getByRole('button',{name:'生成原报告待核对内容',exact:true}).click();
 const auth=page.getByLabel('确认有本地存储展示权限，已审阅上述资料与本人输入',{exact:true});
 const summaries=await auth.evaluate(e=>{const list=[];for(let p=e.parentElement;p;p=p.parentElement)if(p.tagName==='DETAILS'&&!p.open)list.unshift(p.querySelector(':scope > summary')?.textContent);return list});for(const label of summaries)await page.getByText(label,{exact:true}).click();
 assert.equal(await page.getByRole('button',{name:'保存研究事实',exact:true}).isDisabled(),true);await authorize(page);await page.getByRole('button',{name:'保存研究事实',exact:true}).click();await page.waitForFunction(()=>window.qa.writes.length===1&&!window.qa.uncertain);
 const original=await page.evaluate(()=>window.qa.writes[0].fact);assert.deepEqual(original.document,[...file.buffer]);assert.equal(original.archive_extraction.text,file.text);
 await reveal(page,'本人证据录入');await choose(page,'证据原报告',original.id);await page.getByRole('button',{name:'采用原报告全文',exact:true}).click();await page.getByLabel('证据标题',{exact:true}).fill('文档原文证据');await page.getByLabel('证据作者',{exact:true}).fill('合成核对者');await page.getByRole('button',{name:'生成证据待核对内容',exact:true}).click();await authorize(page);await page.getByRole('button',{name:'保存研究事实',exact:true}).click();await page.waitForFunction(()=>window.qa.writes.length===2&&!window.qa.uncertain);
 const evidence=await page.evaluate(()=>window.qa.writes[1].fact);assert.equal(evidence.original_report_id,original.id);assert.equal(evidence.archive_text_reference.original_sha256,original.document_sha256);assert.equal(evidence.archive_text_reference.positions.length,2);assert.equal(new TextDecoder().decode(Uint8Array.from(evidence.document)),file.text);assert.deepEqual(errors,[]);
 results.push({kind,format:file.name,bytes:file.buffer.length,sha256:original.document_sha256,positions:evidence.archive_text_reference.positions,checks:['normal-file-input','content','pdf-unavailable-preserves-source','rejected-replacement-preserves-source',...(kind==='ordinary'?['ordinary-reload-reread']:[]),'explicit-permission','original-bytes','evidence-link-and-locations'],errors});
 }catch(e){writeFileSync(`${output}/failure-${kind}-${file.name}.txt`,await page.locator('body').innerText());throw e}finally{await page.close()}
 }
 writeFileSync(`${output}/browser.json`,JSON.stringify({boundary:'Production ResearchPanel and real local DOCX parsing; PDF capability refusal verified, successful PDF parsing NOT verified; synthetic research storage transport; no Runtime, encrypted persistence, Android or real account proof.',results},null,2));console.log(JSON.stringify({passed:true,scenes:results.length}));
}finally{await browser?.close();await server.close()}
