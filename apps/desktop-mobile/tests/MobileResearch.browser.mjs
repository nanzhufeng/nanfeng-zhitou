import assert from 'node:assert/strict';
import {createServer} from 'vite';
import {createRequire} from 'node:module';
import {mkdir,readFile,writeFile} from 'node:fs/promises';
import {resolve} from 'node:path';
const require=createRequire(import.meta.url);
const {chromium}=require('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/node_modules/playwright');
const root=resolve('apps/desktop-mobile').replaceAll('\\','/'),output=resolve('.runtime/android-identity-qa/mobile-research-01a1348a');
await mkdir(output,{recursive:true});
const actual=JSON.parse(await readFile('.runtime/android-identity-qa/research-ordinary-native.json','utf8'));
// Existing synthetic archive plus explicit synthetic question/log at the IPC boundary.
const view=actual.reopened.research_view;
view.questions=[{id:'qa-question',scope:view.scope,body:'合成问题正文：下一步核对收入来源。',source_fact_id:view.facts.find(f=>f.kind==='evidence').fact.id,created_ms:1700000000000}];
view.questions.push({id:'qa-invalid-date',scope:view.scope,body:'合成旧问题：时间缺失仍可阅读。',source_fact_id:null,created_ms:1e30});
view.report.decisions=[{id:'qa-decision',stage:'plan',rationale:'合成当时理由：证据仍不足。',declared_context:'合成当时上下文：等待披露。',publication_id:view.report.publications[0].id}];
const entry=`import '/src/styles.css';import '/src/workspace-product.css';import React from 'react';import {createRoot} from 'react-dom/client';import {ResearchPanel} from '/src/ResearchPanel';
const actual=${JSON.stringify(actual)};window.qaCalls=[];createRoot(document.getElementById('root')).render(<div className="workspace-product"><ResearchPanel storageKind="ordinary" readonly={false} securities={actual.boot.securities} request={async op=>{window.qaCalls.push(op.action);if(op.action==='research_view')return {research_view:actual.reopened.research_view};throw Error('QA reader must not write');}}/></div>);`;
const server=await createServer({root,logLevel:'error',server:{host:'127.0.0.1',port:0},plugins:[{name:'research-reader-qa',configureServer(s){s.middlewares.use(async(req,res,next)=>{if(req.url==='/'){res.setHeader('Content-Type','text/html');res.end(await s.transformIndexHtml('/',`<html><meta charset="UTF-8"><meta name="viewport" content="width=device-width,initial-scale=1"><style>html,body{margin:0;background:#f6f4f1}#root{padding:12px}</style><div id="root"></div><script type="module" src="/qa-research.tsx"></script></html>`));return;}next();});},resolveId(id){if(id==='/qa-research.tsx')return root+'/__qa_research.tsx';},load(id){if(id===root+'/__qa_research.tsx')return entry;}}]});
let browser;const errors=[],checks=[];
try{
 await server.listen();browser=await chromium.launch({executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
 const page=await browser.newPage({viewport:{width:412,height:915}});page.on('pageerror',e=>errors.push(e.message));await page.goto(server.resolvedUrls.local[0]);
 await page.getByRole('button',{name:'研究证券',exact:true}).click();await page.getByRole('option').filter({hasText:'SYNRESEARCH'}).click();
 const reader=page.getByRole('region',{name:'研究阅读',exact:true});await reader.waitFor();
 await page.getByRole('button',{name:'研究目录',exact:true}).click();
 const list=page.getByLabel('已保存研究目录');assert.ok(await list.getByRole('button').count()>0);await list.getByRole('button').first().click();
 for(const name of ['正文','原文','证据','候选','问题','日志']){
  await reader.getByRole('button',{name,exact:true}).click();
  const pane=reader.locator('.research-reading-pane:visible');assert.equal(await pane.count(),1);assert.ok((await pane.innerText()).length>30);checks.push({chapter:name,readable:true});
  if(name==='原文')assert.match(await pane.innerText(),/Revenue10 Costs15/);
  if(name==='候选')assert.ok((await pane.innerText()).includes(view.facts.find(f=>f.kind==='candidate').fact.body));
  if(name==='问题'){assert.match(await pane.innerText(),/合成问题正文/);assert.match(await pane.innerText(),/未提供/);}
  if(name==='日志')assert.match(await pane.innerText(),/合成当时理由.*合成当时上下文/s);
 }
 await page.getByRole('button',{name:'按需编辑',exact:true}).click();
 await page.getByText('本地原文／证据／人工候选输入',{exact:true}).click();
 await page.getByText('填写本人研究候选与证据立场',{exact:true}).click();
 await page.getByRole('textbox',{name:'候选研究标题',exact:true}).fill('合成未保存标题');
 await page.getByRole('button',{name:'返回阅读',exact:true}).click();
 await reader.getByRole('button',{name:'原文',exact:true}).click();
 const original=reader.getByLabel('原文阅读',{exact:true});const text=await original.innerText();assert.ok(text.length>50);
 await original.evaluate(e=>{e.scrollTop=100});const position=await original.evaluate(e=>e.scrollTop);
 await reader.getByRole('button',{name:'证据',exact:true}).click();await reader.getByRole('button',{name:'原文',exact:true}).click();assert.equal(await original.evaluate(e=>e.scrollTop),position);
 for(const width of [412,842]){
  await page.setViewportSize({width,height:915});
  const geometry=await page.locator('.research-workbench').evaluate(e=>({overflow:document.documentElement.scrollWidth>innerWidth,columns:getComputedStyle(e.querySelector('.research-workbench-grid')).gridTemplateColumns,indexVisible:getComputedStyle(e.querySelector('aside')).display!=='none',readerVisible:getComputedStyle(e.querySelector('main')).display!=='none'}));
  assert.equal(geometry.overflow,false);assert.equal(geometry.readerVisible,true);assert.equal(geometry.indexVisible,width===842);checks.push({width,geometry});await page.screenshot({path:resolve(output,'research-'+width+'.png')});
 }
 await page.getByRole('button',{name:'按需编辑',exact:true}).click();assert.equal(await page.getByRole('textbox',{name:'候选研究标题',exact:true}).inputValue(),'合成未保存标题');
 await page.setViewportSize({width:412,height:915});await page.getByRole('button',{name:'研究目录',exact:true}).click();
 await page.getByRole('button',{name:'新建研究',exact:true}).click();await page.getByRole('region',{name:'研究草稿替换确认'}).waitFor();
 await page.getByRole('button',{name:'继续编辑当前研究',exact:true}).click();await page.getByRole('button',{name:'返回当前详情',exact:true}).click();assert.equal(await page.getByRole('textbox',{name:'候选研究标题',exact:true}).inputValue(),'合成未保存标题');
 assert.deepEqual(errors,[]);assert.ok((await page.evaluate(()=>window.qaCalls)).every(a=>a==='research_view'));
 await writeFile(resolve(output,'receipt.json'),JSON.stringify({ok:true,checks,draftPreserved:true,readingPositionPreserved:true,noWrites:true,pageErrors:errors,boundary:'production ResearchPanel; synthetic IPC read fixture; no Native or real data'},null,2));console.log(JSON.stringify({ok:true,checks:checks.length,pageErrors:errors.length,draftPreserved:true,noWrites:true}));
}finally{await browser?.close();await server.close();}
