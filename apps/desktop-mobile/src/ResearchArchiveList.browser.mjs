import assert from 'node:assert/strict';
import {readFileSync,writeFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {createServer} from 'vite';
const require=createRequire('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json'),{chromium}=require('playwright');
const journal=JSON.parse(readFileSync('../../.runtime/android-identity-qa/decision-native-actual.json','utf8'));
const actual=JSON.parse(readFileSync('../../.runtime/android-identity-qa/research-ordinary-native.json','utf8'));
const entry=`import React from 'react';import {createRoot} from 'react-dom/client';import {InvestmentWorkspace} from '/src/InvestmentWorkspace.tsx';import '/src/styles.css';import '/src/compact-navigation.css';
const journal=${JSON.stringify(journal)},actual=${JSON.stringify(actual)},security=actual.boot.securities[0],declaration={id:security.venue+':'+security.symbol+':'+security.currency+':'+security.kind,symbol:security.symbol,name:security.name,venue:security.venue,currency:security.currency,kind:security.kind,changed_ms:1};globalThis.isTauri=true;window.calls=[];window.__TAURI_INTERNALS__={transformCallback:()=>1,unregisterCallback(){},invoke:async(command,args)=>{window.calls.push({command,request:structuredClone(args?.request??null)});if(command==='ordinary_backup_action')return {namespace:'guest',readonly:false,active:null,pending:false,workspaces:[],source_blocked:false};if(command==='build_capabilities')return {platform:'android',assetAccess:true};if(command==='asset_access_action')return {supported:true,deviceSecure:true,unlocked:false,generation:'1',scopeGeneration:'1',authenticating:false,method:'strong_biometric_or_device_credential',reason:'locked'};if(command.startsWith('plugin:event|'))return 1;if(command==='ordinary_research_action'){const op=args.request.operation;if(op.action==='accounts')return args.request.security?structuredClone(actual.boot):{ordinary_securities:[declaration]};if(op.action==='watch_view')return {watch_view:{reports:[],facts:[],handling:[]}};if(op.action==='research_view')return structuredClone(actual.reopened);if(op.action==='typed_decision_view')return structuredClone(journal.reopened);if(op.action==='ordinary_review_view')return {ordinary_review_view:{history:[]}};}throw Error('Unexpected mutation or command '+command);}};
window.original=JSON.stringify({version:1,revision:1,entries:[declaration]});localStorage.setItem('nanfeng.ordinary-watchlist.v1:guest',window.original);
const props={windowLifecycle:{onCloseRequested:async()=>()=>{},destroy:async()=>{}},profile:{username:'guest',email:'',device_id:'isolated'},guest:true,busy:false,devices:[],sample:'',sampleEnabled:false,onCheck(){},onDevices(){},onLogout(){},onRevoke(){},onSampleChange(){},onSaveSample(){}};createRoot(document.getElementById('root')).render(React.createElement(InvestmentWorkspace,props));`;
const plugin={name:'research-archive-list',configureServer(s){s.middlewares.use(async(req,res,next)=>{if(!req.url?.startsWith('/research-archive-list-check'))return next();res.setHeader('Content-Type','text/html; charset=utf-8');res.end(await s.transformIndexHtml(req.url,'<!doctype html><meta name="viewport" content="width=device-width,initial-scale=1"><div id="root"></div><script type="module" src="/@research-archive-list.js"></script>'));});},resolveId(id){if(id==='/@research-archive-list.js')return '\0research-archive-list';},load(id){if(id==='\0research-archive-list')return entry;}};
const server=await createServer({plugins:[plugin],server:{host:'127.0.0.1',port:0,watch:null,hmr:false}});let browser;const results=[];
try{await server.listen();browser=await chromium.launch({headless:true,executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe'});
 for(const width of [842,412,320]){
  const page=await browser.newPage({viewport:{width,height:732}}),errors=[];page.on('pageerror',e=>errors.push(e.message));
  await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/research-archive-list-check`);
  await page.locator('.mobile-bottom-nav button[aria-label="研究"]').click();await page.locator('.research-directory-row').first().click();await page.getByRole('button',{name:'读取此公司研究',exact:true}).click();
  if(!await page.locator('.research-selection-options').evaluate(e=>e.open))await page.locator('.research-selection-options > summary').click();
  await page.locator('.research-scope-fields label:nth-child(2) .research-choice-trigger').click();await page.getByRole('option').nth(1).click();await page.getByRole('button',{name:'按需编辑',exact:true}).click();
  const archive=page.getByLabel('当前证券研究档案',{exact:true}).filter({visible:true}),summary=archive.locator(':scope > summary');
  assert.equal(await archive.evaluate(e=>e.open),false);assert.equal(await archive.locator('pre').count(),0);
  await summary.click();await archive.locator(".research-archive-groups").waitFor();
  const facts=actual.reopened.research_view.facts;
  assert.equal(await archive.locator('.research-archive-item').count(),facts.length);
  for(const kind of ['original','evidence','candidate','publication']){
   const item=archive.locator(`.research-archive-item[data-kind="${kind}"]`).first();if(!await item.count())continue;
   const trigger=item.locator(':scope > summary'),f=facts.find(f=>f.kind===kind).fact;
   assert.ok(!(await trigger.innerText()).includes(f.id));await trigger.click();await item.locator('.research-archive-content').waitFor();
   const record=item.locator('.research-archive-record');assert.equal(await record.evaluate(e=>e.open),false);
   if(kind==='original'||kind==='evidence')assert.equal(await item.locator('.research-original-text').first().innerText(),new TextDecoder().decode(new Uint8Array(f.document)));
   if(kind==='candidate')assert.ok(!(await item.locator('.research-candidate-reading').innerText()).includes('待发布'));
   await record.locator(':scope > summary').click();assert.deepEqual(JSON.parse(await record.locator('pre').innerText()),f);
   await trigger.click();await item.locator('.research-archive-content').waitFor({state:'detached'});assert.equal(await item.locator('.research-archive-content').count(),0);
  }
  await page.mouse.move(1,1);const style=await summary.evaluate(e=>{const s=getComputedStyle(e);return {background:s.backgroundColor,radius:s.borderRadius,height:e.getBoundingClientRect().height}});
  assert.equal(style.background,'rgb(241, 241, 241)');assert.equal(style.radius,'12px');assert.ok(style.height>=(width<=600?44:40));
  await page.screenshot({path:`../../.runtime/ui-implementation-20261014/research-archive-list-${width}.png`});
  await summary.click();await archive.locator(".research-archive-groups").waitFor({state:"detached"});assert.equal(await archive.locator('pre').count(),0);
  await page.getByRole('button',{name:'返回阅读',exact:true}).click();await page.getByRole('navigation',{name:'研究阅读章节'}).waitFor();
  assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth+1),false);assert.deepEqual(errors,[]);assert.deepEqual(await page.evaluate(()=>window.calls.filter(c=>c.command==='ordinary_research_action'&&!['accounts','watch_view','research_view','typed_decision_view','ordinary_review_view'].includes(c.request.operation.action))),[]);
  results.push({width,categorizedAllFacts:true,lazyBodies:true,exactArchivedRecords:true,neutralShape:true,readingReturn:true,noWrites:true});await page.close();
 }
 writeFileSync('../../.runtime/ui-implementation-20261014/research-archive-list-browser.json',JSON.stringify(results,null,2));console.log(JSON.stringify({passed:results.length,errors:0}));
}finally{await browser?.close();await server.close();}

