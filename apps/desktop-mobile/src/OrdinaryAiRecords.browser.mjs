import assert from 'node:assert/strict';
import {readFileSync,writeFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {createServer} from 'vite';
const require=createRequire('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json'),{chromium}=require('playwright');
const aiReceipt=JSON.parse(readFileSync('../../.runtime/ui-implementation-20261014/ordinary-ai-fixture.json','utf8'));
const actual=JSON.parse(readFileSync('../../.runtime/android-identity-qa/research-ordinary-native.json','utf8'));
const entry=`import React from 'react';import {createRoot} from 'react-dom/client';import {InvestmentWorkspace} from '/src/InvestmentWorkspace.tsx';import '/src/styles.css';import '/src/compact-navigation.css';
const aiReceipt=${JSON.stringify(aiReceipt)},actual=${JSON.stringify(actual)},security=actual.boot.securities[0],declaration={id:security.venue+':'+security.symbol+':'+security.currency+':'+security.kind,symbol:security.symbol,name:security.name,venue:security.venue,currency:security.currency,kind:security.kind,changed_ms:1};globalThis.isTauri=true;window.calls=[];window.__TAURI_INTERNALS__={transformCallback:()=>1,unregisterCallback(){},invoke:async(command,args)=>{window.calls.push({command,request:structuredClone(args?.request??null)});if(command==='ordinary_security_overview')return structuredClone(actual.reopened);if(command==='ordinary_backup_action')return {namespace:'guest',readonly:false,active:null,pending:false,workspaces:[],source_blocked:false};if(command==='build_capabilities')return {platform:'android',assetAccess:true};if(command==='asset_access_action')return {supported:true,deviceSecure:true,unlocked:false,generation:'1',scopeGeneration:'1',authenticating:false,method:'strong_biometric_or_device_credential',reason:'locked'};if(command.startsWith('plugin:event|'))return 1;if(command==='ordinary_research_action'){const op=args.request.operation;if(op.action==='ai_view'){if(window.badAiRead)throw Error('本机任务读取失败');if(args.request.security){return {ai_view:{tasks:[],facts:[]},ordinary_ai_namespace:'guest',ordinary_ai_scopes:[window.foreignAiScope?aiReceipt.ordinary_ai_scopes[0]:actual.reopened.research_view.scope]};}return structuredClone(aiReceipt);}if(op.action==='accounts')return args.request.security?structuredClone(actual.boot):{ordinary_securities:[declaration]};if(op.action==='watch_view')return {watch_view:{reports:[],facts:[],handling:[]}};if(op.action==='research_view')return structuredClone(actual.reopened);if(op.action==='typed_decision_view')return {typed_decision_view:{coverage:'complete',decisions:[],links:[],summaries:[]}};if(op.action==='ordinary_review_view')return {ordinary_review_view:{history:[]}};}throw Error('Unexpected mutation or command '+command);}};
window.original=JSON.stringify({version:1,revision:1,entries:[declaration]});localStorage.setItem('nanfeng.ordinary-watchlist.v1:guest',window.original);
const props={windowLifecycle:{onCloseRequested:async()=>()=>{},destroy:async()=>{}},profile:{username:'guest',email:'',device_id:'isolated'},guest:true,busy:false,devices:[],sample:'',sampleEnabled:false,onCheck(){},onDevices(){},onLogout(){},onRevoke(){},onSampleChange(){},onSaveSample(){}};createRoot(document.getElementById('root')).render(React.createElement(InvestmentWorkspace,props));`;
const plugin={name:'financial-reminders',configureServer(s){s.middlewares.use(async(req,res,next)=>{if(!req.url?.startsWith('/financial-reminders-check'))return next();res.setHeader('Content-Type','text/html; charset=utf-8');res.end(await s.transformIndexHtml(req.url,'<!doctype html><meta name="viewport" content="width=device-width,initial-scale=1"><div id="root"></div><script type="module" src="/@financial-reminders.js"></script>'));});},resolveId(id){if(id==='/@financial-reminders.js')return '\0financial-reminders';},load(id){if(id==='\0financial-reminders')return entry;}};
const server=await createServer({plugins:[plugin],server:{host:'127.0.0.1',port:0,watch:null,hmr:false}});let browser;const results=[];
try{await server.listen();browser=await chromium.launch({headless:true,executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe'});
 for(const width of [842,412,320]){
  const page=await browser.newPage({viewport:{width,height:732}}),errors=[];page.on('pageerror',e=>errors.push(e.message));
  await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/financial-reminders-check`);
  await page.locator('.mobile-bottom-nav button[aria-label="研究"]').click();
  const entry=page.locator('.research-directory-recent > header > button'),main=page.locator('.investment-main');
  for(const returnKind of ['button','system']){
   await entry.scrollIntoViewIfNeeded();await entry.evaluate(e=>e.addEventListener('click',()=>window.origin=document.querySelector('.investment-main').scrollTop,{once:true,capture:true}));await entry.click();
   await page.locator('.investment-workspace[data-page="ai-records"]').waitFor();
   const list=page.getByRole('region',{name:'普通研究AI任务记录'});await list.getByRole('button',{name:'合成本地分析生命周期',exact:false}).click();
   await page.getByRole('region',{name:'普通研究AI任务详情'}).waitFor();
   assert.equal(await page.locator('.workspace-page-heading > h1').filter({visible:true}).innerText(),'AI任务记录');
   assert.equal(await page.locator('.mobile-bottom-nav').isVisible(),false);
   if(returnKind==='button')await page.getByRole('button',{name:'返回历史任务',exact:true}).click();
   else assert.equal(await page.evaluate(()=>window.dispatchEvent(new Event('nanfeng:android-back',{cancelable:true}))),false);
   await list.getByRole('button',{name:'合成本地分析生命周期',exact:false}).waitFor();
   // A failed refresh keeps the successful records and never becomes an empty list.
   await page.evaluate(()=>window.badAiRead=true);await page.getByRole('button',{name:'读取任务记录',exact:true}).click();await page.getByRole('alert').filter({hasText:'本机任务读取失败'}).waitFor();assert.equal(await list.getByRole('button',{name:'合成本地分析生命周期',exact:false}).isVisible(),true);await page.evaluate(()=>window.badAiRead=false);
   await page.mouse.move(1,1);
   const buttonStyle=await page.getByRole('button',{name:'读取任务记录',exact:true}).evaluate(e=>{const s=getComputedStyle(e);return {background:s.backgroundColor,color:s.color,radius:parseFloat(s.borderRadius),height:e.getBoundingClientRect().height}});assert.equal(buttonStyle.background,'rgb(241, 241, 241)');assert.equal(buttonStyle.color,'rgb(36, 36, 36)');assert.ok(buttonStyle.radius>=buttonStyle.height/2);
   const geometry=await page.locator('.secondary-workspace-content').filter({visible:true}).evaluate(e=>({x:e.getBoundingClientRect().x,right:e.getBoundingClientRect().right,width:innerWidth,overflow:document.documentElement.scrollWidth>innerWidth+1}));assert.equal(geometry.overflow,false);assert.ok(geometry.x>=0&&geometry.right<=geometry.width+1);
   if(returnKind==='button')await page.getByRole('button',{name:'返回来源页面',exact:true}).click();else assert.equal(await page.evaluate(()=>window.dispatchEvent(new Event('nanfeng:android-back',{cancelable:true}))),false);
   await entry.waitFor();assert.equal(await page.locator('.investment-workspace').getAttribute('data-page'),'research');assert.equal(await entry.evaluate(e=>document.activeElement===e),true);assert.ok(Math.abs(await main.evaluate(e=>e.scrollTop)-await page.evaluate(()=>window.origin))<=2);
  }
  await entry.click();await page.locator('.investment-workspace[data-page="ai-records"]').waitFor();await page.reload();await page.locator('.investment-workspace[data-page="ai-records"]').waitFor();await page.getByRole('button',{name:'返回来源页面',exact:true}).click();await page.locator('.investment-workspace[data-page="research"]').waitFor();
  await page.locator('.mobile-bottom-nav button[aria-label="自选"]').click();
  await page.locator('.ordinary-watchlist-security').first().click();
  const primary=page.getByRole('navigation',{name:'证券分类',exact:true});
  await primary.getByRole('button',{name:'AI分析',exact:true}).click();
  const analysis=page.getByRole('region',{name:'普通研究AI任务记录',exact:true});
  await analysis.getByRole('status').filter({hasText:'没有已保存'}).waitFor({timeout:5000}).catch(async error=>{console.log(JSON.stringify(await page.evaluate(()=>({body:document.querySelector('.security-overview')?.innerText,calls:window.calls.slice(-5)}))));throw error});
  assert.equal(await primary.getByRole('button',{name:'AI分析',exact:true}).getAttribute('aria-pressed'),'true');
  assert.equal(await page.evaluate(()=>window.calls.filter(c=>c.request?.operation?.action==='ai_view').at(-1).request.security.symbol),actual.boot.securities[0].symbol);
  await page.evaluate(()=>window.foreignAiScope=true);await analysis.getByRole('button',{name:'读取任务记录',exact:true}).click();
  await analysis.getByRole('alert').filter({hasText:'当前证券不匹配'}).waitFor();
  await primary.getByRole('button',{name:'概览',exact:true}).click();
  assert.equal(await analysis.count(),0);assert.equal(await page.locator('.stock-overview-metrics').isVisible(),true);
  assert.deepEqual(errors,[]);assert.equal(await page.evaluate(()=>window.calls.some(c=>c.command==='asset_access_action'&&c.request?.action==='unlock')),false);assert.equal(await page.evaluate(()=>localStorage.getItem('nanfeng.ordinary-watchlist.v1:guest')===window.original),true);
  results.push({width,stockAiTab:true,exactSecurityRead:true,foreignSecurityRejected:true,overviewReturn:true,realOrdinaryReceipt:true,listDetailReturn:true,sourceButtonAndSystemReturn:true,failedReadRetains:true,noPrivateUnlock:true});await page.close();
 }
 writeFileSync('../../.runtime/ui-implementation-20261014/ordinary-ai-browser.json',JSON.stringify(results,null,2));console.log(JSON.stringify({passed:results.length,errors:0}));
}finally{await browser?.close();await server.close();}
