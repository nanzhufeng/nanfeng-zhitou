import assert from 'node:assert/strict';
import {readFileSync,writeFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {createServer} from 'vite';
const require=createRequire('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json'),{chromium}=require('playwright');
const fixture=JSON.parse(readFileSync('../../.runtime/android-identity-qa/research-ordinary-native.json','utf8'));
const entry=`import React,{useState} from 'react';import {createRoot} from 'react-dom/client';import {ResearchCompanyDirectory} from '/src/ResearchCompanyDirectory.tsx';import {ResearchPageHeading} from '/src/ResearchPageLayout.tsx';import '/src/InvestmentWorkspace.tsx';import '/src/styles.css';import '/src/compact-navigation.css';
const actual=${JSON.stringify(fixture)},security=actual.boot.securities[0],declaration={id:security.venue+':'+security.symbol+':'+security.currency+':'+security.kind,...security},mapping=new Map([[security.instrument,declaration]]),securities=[security];
window.calls=[];window.pending=[];window.__TAURI_INTERNALS__={invoke:(command,args)=>{window.calls.push(command);if(command!=='ordinary_security_overview')throw Error('unexpected command');return new Promise((resolve,reject)=>window.pending.push({resolve,reject}));}};window.finishRead=(fail)=>{const p=window.pending.shift();if(fail)p.reject(Error('isolated failure'));else p.resolve({...actual.reopened,securities});};
const h=React.createElement;function App(){const [active,setActive]=useState(true);return h('div',{className:'investment-workspace workspace-product','data-page':'research'},h('main',{className:'investment-main',style:{height:'100dvh',overflow:'auto'}},h('section',{className:'confirmed-research-page'},h(ResearchPageHeading,{active:active?'research':'opportunities',onNavigate:id=>setActive(id==='research')}),h('div',{hidden:!active},h(ResearchCompanyDirectory,{namespace:'guest',securities,mapping,active,onOpen(){}})))))};createRoot(document.getElementById('root')).render(h(App));`;
const server=await createServer({server:{host:'127.0.0.1',port:0,watch:null,hmr:false},plugins:[{name:'directory-refresh',configureServer(s){s.middlewares.use(async(req,res,next)=>{if(req.url!=='/directory-refresh')return next();res.setHeader('Content-Type','text/html; charset=utf-8');res.end(await s.transformIndexHtml(req.url,'<!doctype html><html lang="zh-CN"><head><meta name="viewport" content="width=device-width,initial-scale=1"></head><body><div id="root"></div><script type="module" src="/@directory-refresh.jsx"></script></body></html>'));});},resolveId(id){if(id==='/@directory-refresh.jsx')return '\0directory-refresh.jsx';},load(id){if(id==='\0directory-refresh.jsx')return entry;}}]});
let browser;const receipts=[],errors=[];
try{
 await server.listen();browser=await chromium.launch({headless:true,executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe'});
 for(const [screen,width,height] of [['inner',842,641],['outer',412,732],['narrow',320,732]]){
  const page=await browser.newPage({viewport:{width,height}});page.on('pageerror',e=>errors.push(e.message));
  await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/directory-refresh`);
  const geometry=()=>page.evaluate(()=>Object.fromEntries(['.confirmed-research-heading','.research-directory-toolbar','.research-directory-columns','.research-directory-row','.research-directory-recent'].map(selector=>{const e=document.querySelector(selector),r=e?.getBoundingClientRect();return [selector,r?[r.x,r.y+document.querySelector('.investment-main').scrollTop,r.width,r.height]:null]})));
  await page.waitForFunction(()=>window.pending.length===1);const initial=await geometry();await page.evaluate(()=>window.finishRead(false));await page.locator('.research-directory-row').waitFor();const loaded=await geometry();
  for(const selector of ['.confirmed-research-heading','.research-directory-toolbar','.research-directory-columns'])assert.deepEqual(loaded[selector],initial[selector],`${screen}/first load moved ${selector}`);
  const title=await page.locator('.research-topic strong').innerText();
  if(width<=600){const layout=await page.locator('.research-directory-row').evaluate(e=>{const rect=s=>{const r=e.querySelector(s).getBoundingClientRect();return {x:r.x,y:r.y,bottom:r.bottom,right:r.right}};return {identity:rect('.research-company-identity'),topic:rect('.research-topic'),evidence:rect('.research-evidence'),status:rect(':scope > span:nth-child(4)'),date:rect('.research-directory-date')}});assert.ok(layout.topic.y>=layout.identity.bottom,'outer research topic uses full width below company');assert.ok(Math.abs(layout.evidence.y-layout.status.y)<=1&&Math.abs(layout.evidence.y-layout.date.y)<=1,'research metadata shares one aligned row');assert.ok(layout.evidence.right<=layout.status.x&&layout.status.right<=layout.date.x,'metadata columns do not overlap');
   const recent=await page.locator('.research-directory-recent > button').first().evaluate(e=>{const identity=e.querySelector('.research-company-identity').getBoundingClientRect(),body=e.children[1].getBoundingClientRect();return {identityBottom:identity.bottom,bodyTop:body.top,clipped:e.scrollWidth>e.clientWidth+1}});assert.ok(recent.bodyTop>=recent.identityBottom&&!recent.clipped,'recent record text sits below the company without clipping');}
  await page.getByRole('button',{name:'机会观察',exact:true}).click();await page.getByRole('button',{name:'公司研究',exact:true}).click();await page.waitForFunction(()=>window.pending.length===1);
  assert.deepEqual(await geometry(),loaded,`${screen}/pending refresh collapsed content`);
  await page.evaluate(()=>window.finishRead(true));await page.locator('.research-directory-state',{hasText:'待重读'}).waitFor();
  assert.deepEqual(await geometry(),loaded,`${screen}/failed refresh moved content`);assert.equal(await page.locator('.research-topic strong').innerText(),title);
  assert.ok(await page.evaluate(()=>window.calls.every(c=>c==='ordinary_security_overview')));assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth),false);
  const filter=page.getByRole('button',{name:'筛选',exact:true}),filterGeometry=await geometry();
  await filter.click();
  const popup=page.getByRole('dialog',{name:'筛选研究',exact:true});await popup.waitFor();
  assert.deepEqual(await geometry(),filterGeometry,`${screen}/filter opening pushed the page`);
  const input=popup.getByRole('searchbox',{name:'筛选研究',exact:true});await input.fill('无匹配的关键词');
  await page.getByText('没有匹配的研究。',{exact:true}).waitFor();
  await page.keyboard.press('Escape');await popup.waitFor({state:'detached'});
  assert.equal(await filter.evaluate(e=>document.activeElement===e),true);
  assert.equal(await filter.getAttribute('data-active'),'true','closed filter discloses its active condition');
  await filter.click();await popup.waitFor();assert.equal(await input.inputValue(),'无匹配的关键词');
  await popup.getByRole('button',{name:'清除筛选',exact:true}).click();await page.locator('.research-directory-row').waitFor();
  assert.equal(await input.inputValue(),'');
  const placement=await popup.evaluate(e=>{const r=e.getBoundingClientRect();return {left:r.left,top:r.top,right:r.right,bottom:r.bottom,overflow:e.scrollWidth>e.clientWidth+1,controls:[...e.querySelectorAll('input,button')].map(n=>n.getBoundingClientRect().height)}});
  assert.ok(placement.left>=15&&placement.top>=15&&placement.right<=width-15&&placement.bottom<=height-15&&!placement.overflow,`${screen}/filter outside viewport`);
  assert.ok(placement.controls.every(h=>h>=48),'filter touch targets');
  await page.screenshot({path:`../../.runtime/ui-implementation-20261014/research-index-filter-${screen}.png`});
  await page.evaluate(()=>window.dispatchEvent(new Event('nanfeng:android-back',{cancelable:true})));
  await popup.waitFor({state:'detached'});
  assert.deepEqual(await geometry(),filterGeometry,`${screen}/filter close/reset moved the modules`);
  assert.equal(await filter.evaluate(e=>document.activeElement===e),true);
  await page.screenshot({path:`../../.runtime/ui-implementation-20261014/research-directory-refresh-${screen}.png`,fullPage:true});receipts.push({screen,initial,loaded,pendingAndFailureStable:true,filterPlacement:placement,filterReadOnly:true});await page.close();
 }
 assert.deepEqual(errors,[]);writeFileSync('../../.runtime/ui-implementation-20261014/research-directory-refresh-browser.json',JSON.stringify(receipts,null,2));console.log('PASS three-width directory hierarchy, loading, return refresh and failure geometry; readonly commands only');
}finally{await browser?.close();await server.close();}
