import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {createServer} from 'vite';
// Browser plugin not available. Isolated browser/transport replay; no phone or private store.
const {chromium}=createRequire('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json')('playwright');
const body=name=>readFileSync(new URL(`../../../.runtime/public-market-live/${name}.txt`,import.meta.url),'utf8');
const fixtures={quotes:body('quotes'),us:body('msft-1d'),hk:body('tencent-1d')};
const entry=`import React,{useState} from'react';import{createRoot}from'react-dom/client';import{usePublicCharts}from'/src/usePublicMarket';
window.isTauri=true;window.calls=[];window.failCharts=true;window.price=null;window.hold=false;
window.__TAURI_INTERNALS__={invoke:async(command,{request:r})=>{if(command!=='public_market_request')throw Error('unexpected private command');window.calls.push(r);if(window.hold)await new Promise(resolve=>window.release=resolve);if(r.action==='quotes'){let body=${JSON.stringify(fixtures.quotes)};if(window.price)body=body.replace(/(v_usMSFT="[^"~]*~[^"~]*~[^"~]*~)[^~]*/,(_,prefix)=>prefix+window.price);return {body,fetchedMs:Date.now()}}if(window.failCharts)throw Error('走势图暂时不可用');return{body:r.symbol.startsWith('hk')?${JSON.stringify(fixtures.hk)}:${JSON.stringify(fixtures.us)},fetchedMs:Date.now()}}};
function App(){const[symbol,setSymbol]=useState('MSFT'),[active,setActive]=useState(true);const state=usePublicCharts([symbol],'1d',active);return React.createElement('main',null,React.createElement('button',{onClick:()=>setActive(v=>!v)},'活动'),React.createElement('button',{onClick:()=>setSymbol('0700.HK')},'腾讯'),React.createElement('output',null,JSON.stringify({symbol,...state})))};createRoot(document.getElementById('root')).render(React.createElement(App));`;
const server=await createServer({server:{host:'127.0.0.1',port:0},plugins:[{name:'refresh-replay',configureServer(s){s.middlewares.use(async(req,res,next)=>{if(req.url!=='/refresh-check')return next();res.setHeader('Content-Type','text/html');res.end(await s.transformIndexHtml('/refresh-check',`<div id="root"></div><script type="module">${entry}</script>`))})}}]});
let browser;
try{
 await server.listen();browser=await chromium.launch({headless:true,executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe'});
 for(const width of [413,814]){
  const page=await browser.newPage({viewport:{width,height:896}});const errors=[];page.on('pageerror',e=>errors.push(e.message));
  await page.clock.install({time:new Date()});await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/refresh-check`);
  const state=()=>page.locator('output').evaluate(e=>JSON.parse(e.textContent));
  await page.waitForFunction(()=>JSON.parse(document.querySelector('output')?.textContent||'{}').values?.MSFT?.price);
  let value=await state();assert.equal(value.values.MSFT.price,'532.95');assert.equal(value.values.MSFT.series.length,0,'quote must survive initial chart failure');assert.ok(value.errors.MSFT);
  await page.evaluate(()=>window.price='535.00');await page.clock.fastForward(5_100);await page.waitForFunction(()=>JSON.parse(document.querySelector('output').textContent).values.MSFT.price==='535.00');
  await page.evaluate(()=>{window.failCharts=false;window.dispatchEvent(new Event('online'))});await page.waitForFunction(()=>JSON.parse(document.querySelector('output').textContent).values.MSFT.series.length>1);
  const before=await page.evaluate(()=>window.calls.length);await page.getByText('活动',{exact:true}).click();await page.clock.fastForward(120_000);assert.equal(await page.evaluate(()=>window.calls.length),before,'inactive view stops polling');
  await page.getByText('腾讯',{exact:true}).click();value=await state();assert.equal(value.values.MSFT,undefined,'old security must disappear immediately');
  await page.getByText('活动',{exact:true}).click();await page.waitForFunction(()=>JSON.parse(document.querySelector('output').textContent).values['0700.HK']?.price==='382.400');
  assert.deepEqual(errors,[]);await page.close();
 }
 console.log('PASS 2 widths: quote refresh at 5s; chart failure does not hide quote; reconnect restores trend; inactive stop; security isolation; no private calls');
}finally{await browser?.close();await server.close()}
