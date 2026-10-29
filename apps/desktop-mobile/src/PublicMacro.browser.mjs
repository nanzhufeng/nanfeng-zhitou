import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {createServer} from 'vite';
const {chromium}=createRequire('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json')('playwright');
const body=file=>readFileSync(new URL(`../../../.runtime/public-market-live/${file}`,import.meta.url),'utf8');
const fixtures={creditSpread:body('credit-probe.csv'),putCall:body('putcall-probe.html'),treasury:body('treasury.txt')};
const entry=`import React,{useState}from'react';import{createRoot}from'react-dom/client';import{MarketRiskView}from'/src/MarketOverviewView';import{MarketSourceDetail}from'/src/MarketSourcesView';
window.isTauri=true;window.calls=[];window.__TAURI_INTERNALS__={invoke:async(command,{request:r})=>{if(command!=='public_market_request')throw Error('Unexpected private command');window.calls.push(r.action);const body=(${JSON.stringify(fixtures).replaceAll('<','\\u003c')})[r.action];if(!body)throw Error('Unknown source');return{body,fetchedMs:Date.now()}}};
function App(){const[id,setId]=useState(null);return React.createElement('main',null,id?React.createElement(MarketSourceDetail,{id,active:true,onBack:()=>setId(null),onVolatility:()=>{}}):React.createElement(MarketRiskView,{active:true,onSource:setId,onSources:()=>{},onVolatility:()=>{}}))};createRoot(document.getElementById('root')).render(React.createElement(App));`;
const server=await createServer({server:{host:'127.0.0.1',port:0},plugins:[{name:'macro-replay',configureServer(s){s.middlewares.use(async(req,res,next)=>{if(req.url!=='/macro-check')return next();res.setHeader('Content-Type','text/html');res.end(await s.transformIndexHtml('/macro-check',`<div id="root"></div><script type="module">${entry}</script>`))})}}]});
let browser;
try{
 await server.listen();browser=await chromium.launch({headless:true,executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe'});
 for(const width of [413,814]){
  const page=await browser.newPage({viewport:{width,height:896}});const errors=[];page.on('pageerror',e=>errors.push(e.message));await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/macro-check`);
  await page.locator('[data-metric="credit"] strong').filter({hasText:'3.33%'}).waitFor();await page.locator('[data-metric="put-call"] strong').filter({hasText:'0.87'}).waitFor();
  await page.getByRole('button',{name:/信用利差/}).click();await page.getByRole('heading',{name:'信用利差 · 原始数据与口径'}).waitFor();assert.match(await page.locator('main').innerText(),/2026-10-20/);assert.match(await page.locator('main').innerText(),/低于投资级/);
  await page.getByRole('button',{name:'返回上一页',exact:true}).click();await page.getByRole('button',{name:/Put \/ Call/}).click();await page.getByRole('heading',{name:'Put / Call · 原始数据与口径'}).waitFor();assert.match(await page.locator('main').innerText(),/不是持仓量比率/);assert.match(await page.locator('main').innerText(),/2026-10-21/);
  assert.deepEqual(errors,[]);await page.close();
 }
 console.log('PASS 2 widths: real-source replay -> macro values -> source/date/scope -> return; public commands only');
}finally{await browser?.close();await server.close()}
