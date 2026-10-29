import assert from 'node:assert/strict';
import {createRequire} from 'node:module';
import {createServer} from 'vite';
const {chromium}=createRequire('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json')('playwright');
const csv='DATE,OPEN,HIGH,LOW,CLOSE\n10/20/2026,20,20,20,20\n10/21/2026,21,21,21,21\n10/22/2026,22,22,22,22';
const entry=`import React,{useState} from 'react';import{createRoot}from'react-dom/client';import{MarketWorkspace}from'/src/MarketWorkspace';import{WorkspacePanel}from'/src/WorkspacePanel';
window.isTauri=true;window.calls=[];window.release={};window.fail=false;
window.__TAURI_INTERNALS__={invoke:async(command,{request:r})=>{if(command!=='public_market_request')throw Error('Unexpected private request');window.calls.push(r);await new Promise(resolve=>window.release[r.symbol]=resolve);if(window.fail)throw Error('offline');return {body:${JSON.stringify(csv)},fetchedMs:Date.now()}}};
function App(){const[active,setActive]=useState(false);return React.createElement('main',{className:'investment-main'},React.createElement('button',{onClick:()=>setActive(v=>!v)},'切换市场'),React.createElement(WorkspacePanel,{active,preload:true},React.createElement(MarketWorkspace,{active})))}createRoot(document.getElementById('root')).render(React.createElement(App));`;
const server=await createServer({server:{host:'127.0.0.1',port:0,hmr:false,watch:null},plugins:[{name:'display-first',configureServer(s){s.middlewares.use(async(req,res,next)=>{if(req.url!=='/display-first')return next();res.setHeader('Content-Type','text/html');res.end(await s.transformIndexHtml('/display-first',`<div id="root"></div><script type="module">${entry}</script>`))})}}]});
let browser;
try{await server.listen();browser=await chromium.launch({headless:true,executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe'});
 for(const width of [413,814]){
  const page=await browser.newPage({viewport:{width,height:896}}),errors=[];page.on('pageerror',e=>errors.push(e.message));
  await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/display-first`);
  await page.waitForFunction(()=>window.calls.length===2);assert.equal(await page.locator('.market-workspace').isVisible(),false,'prefetch before first click');
  await page.evaluate(()=>window.release['^VIX']());
  await page.waitForFunction(()=>document.querySelector('.vol-vix .vol-value')?.textContent==='22.00');
  await page.getByText('切换市场',{exact:true}).click();
  assert.equal(await page.locator('.vol-vix .vol-value').textContent(),'22.00');
  assert.equal(await page.locator('.vol-vxn .vol-value').textContent(),'—','one slow response does not hold the other');
  await page.evaluate(()=>window.release['^VXN']());await page.waitForFunction(()=>document.querySelector('.vol-vxn .vol-value')?.textContent==='22.00');
  await page.reload();await page.waitForFunction(()=>window.calls.length===2);
  await page.getByText('切换市场',{exact:true}).click();
  assert.equal(await page.locator('.vol-vix .vol-value').textContent(),'22.00','restart shows last success before network returns');
  assert.equal(await page.locator('.vol-vxn .vol-value').textContent(),'22.00');
  await page.evaluate(()=>{window.fail=true;Object.values(window.release).forEach(fn=>fn())});
  await page.waitForTimeout(150);assert.equal(await page.locator('.vol-vix .vol-value').textContent(),'22.00','failed refresh retains values');
  await page.getByText('切换市场',{exact:true}).click();await page.getByText('切换市场',{exact:true}).click();assert.equal(await page.locator('.vol-vxn .vol-value').textContent(),'22.00');
  assert.deepEqual(errors,[]);await page.close();
 }
 console.log('PASS 2 widths: public preload, independent response, restart before refresh, failed refresh retention, revisit; no private calls');
}finally{await browser?.close();await server.close();}
