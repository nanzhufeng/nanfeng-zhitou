import assert from 'node:assert/strict';
import {readFileSync,writeFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {createServer} from 'vite';
const require=createRequire('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json'),{chromium}=require('playwright');
const actual=JSON.parse(readFileSync('../../.runtime/android-identity-qa/research-ordinary-native.json','utf8'));
const entry=`import React from 'react';import {createRoot} from 'react-dom/client';import {OrdinaryWatchlist} from '/src/OrdinaryWatchlist.tsx';import '/src/styles.css';import '/src/compact-navigation.css';import '/src/InvestmentWorkspace.tsx';
const fixture=${JSON.stringify(actual)},first={id:'US:SYNRESEARCH:USD:stock',symbol:'SYNRESEARCH',name:'Isolated ordinary research',venue:'US',currency:'USD',kind:'stock',changed_ms:1},second={...first,id:'HK:SYNRESEARCH:HKD:stock',venue:'HK',currency:'HKD'},entries=[first,second,...Array.from({length:10},(_,i)=>({...first,id:'US:ROW'+i+':USD:stock',symbol:'ROW'+i,name:'独立核对'+i}))];
window.calls=[];window.fixtureBefore=JSON.stringify(fixture);window.isTauri=true;window.__TAURI_INTERNALS__={invoke:async(command,{request})=>{if(command!=='ordinary_security_overview')throw Error('Unexpected command '+command);window.calls.push({command,request});await new Promise(resolve=>setTimeout(resolve,120));return structuredClone({...fixture.boot,...fixture.reopened});}};
const watchlist={state:{view:{revision:1,entries},busy:false,error:'',notice:''},readonly:false,refresh(){},async setFollowed(){throw Error('Readonly browser check cannot write');}};
const h=React.createElement;createRoot(document.getElementById('root')).render(h('div',{className:'investment-workspace workspace-product','data-page':'watchlist'},h('main',{className:'investment-main',style:{height:'100dvh',overflow:'auto'}},h('div',{className:'workspace-page workspace-ordinary-page'},h(OrdinaryWatchlist,{namespace:'guest',watchlist,onResearch(){}})))));window.fixtureUnchanged=()=>window.fixtureBefore===JSON.stringify(fixture);`;
const server=await createServer({server:{host:'127.0.0.1',port:0,watch:null,hmr:false},plugins:[{name:'readonly-review-list',configureServer(s){s.middlewares.use(async(req,res,next)=>{if(req.url!=='/review-list')return next();res.setHeader('Content-Type','text/html;charset=utf-8');res.end(await s.transformIndexHtml(req.url,'<!doctype html><html lang="zh-CN"><head><meta name="viewport" content="width=device-width,initial-scale=1"></head><body><div id="root"></div><script type="module" src="/@review-list.jsx"></script></body></html>'));});},resolveId(id){if(id==='/@review-list.jsx')return '\0review-list.jsx';},load(id){if(id==='\0review-list.jsx')return entry;}}]});
let browser;const receipts=[],out='../../.runtime/ui-implementation-20261014/';
try{
 await server.listen();browser=await chromium.launch({headless:true,executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe'});
 for(const [screen,width,height] of [['inner',842,641],['outer',412,732]]){
  const page=await browser.newPage({viewport:{width,height}}),errors=[];page.setDefaultTimeout(10000);page.on('pageerror',e=>errors.push(e.message));await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/review-list`);
  const metrics=page.getByRole('navigation',{name:'自选指标',exact:true});await metrics.waitFor();assert.equal(await page.evaluate(()=>window.calls.length),0);
  await metrics.getByRole('button',{name:'综合复核',exact:true}).click();
  const table=page.getByRole('table',{name:'自选综合复核',exact:true}),first=table.locator('.watchlist-indicator-entry').first(),row=first.locator('.watchlist-indicator-row');await row.waitFor();const before=await row.boundingBox();
  await page.waitForFunction(()=>document.querySelector('.watchlist-indicator-entry')?.textContent.includes('已归档 · 待复核'));
  assert.deepEqual(await row.boundingBox(),before,'original archive status must not resize the reading row');
  const initialCalls=await page.evaluate(()=>window.calls.length);assert.ok(initialCalls>0&&initialCalls<=4,'only visible nearby rows are read, not the entire list');
  assert.match(await row.innerText(),/已归档 · 待复核/);assert.doesNotMatch(await row.innerText(),/可买入|87分|0\.00/);
  await first.locator('summary').click();assert.match(await first.innerText(),/研究正式版本\s+1 个/);assert.match(await first.innerText(),/最近复核时间\s+未提供/);
  await page.screenshot({path:out+`ordinary-review-list-${screen}.png`});await first.locator('summary').click();
  const second=table.locator('.watchlist-indicator-entry').nth(1);await second.scrollIntoViewIfNeeded();await page.waitForFunction(()=>[...document.querySelectorAll('.watchlist-indicator-entry')][1]?.textContent.includes('无法核对'));
  assert.doesNotMatch(await second.innerText(),/已归档 · 待复核/);
  await row.scrollIntoViewIfNeeded();await row.click();const detail=page.getByRole('region',{name:'综合复核资料',exact:true});await detail.waitFor();
  await page.waitForFunction(()=>document.querySelector('[aria-label="综合复核资料"]')?.textContent.includes('Ordinary human synthetic research'));
  assert.match(await detail.innerText(),/风险资料/);await page.locator('.security-back').click();await row.waitFor();
  assert.equal(await row.evaluate(e=>document.activeElement===e),true);assert.equal(await page.evaluate(()=>window.fixtureUnchanged()),true);
  const calls=await page.evaluate(()=>window.calls);assert.ok(calls.every(c=>c.command==='ordinary_security_overview'&&c.request.namespace==='guest'&&Object.keys(c.request).sort().join(',')==='namespace,security'));
  assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth),false);assert.deepEqual(errors,[]);receipts.push({screen,initialCalls,originalArchive:true,foreignDeclarationRejected:true,sourceUnchanged:true,detailReturn:true});await page.close();
 }
 writeFileSync(out+'ordinary-review-list-browser.json',JSON.stringify(receipts,null,2));console.log(JSON.stringify({viewports:2,originalArchive:true,lazyRead:true,scopeRejected:true,noWrites:true}));
}finally{await browser?.close();await server.close()}
