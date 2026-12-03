import assert from 'node:assert/strict';
import {createRequire} from 'node:module';
import {createServer} from 'vite';
const {chromium}=createRequire('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json')('playwright');
const entry=`import React from'react';import{createRoot}from'react-dom/client';import{useAssetExchangeRates}from'/src/useAssetExchangeRates';
window.isTauri=true;let round=0;const now=Math.floor(Date.now()/1000);
window.__TAURI_INTERNALS__={invoke:async(_,args)=>{const currency=args.request.symbol.slice(0,3);if(currency==='HKD')round++;const generation=round;return {body:JSON.stringify({chart:{result:[{meta:{symbol:currency+'=X',currency,instrumentType:'CURRENCY',regularMarketPrice:currency==='HKD'?7.8:generation===1?7:generation===2?8:6,regularMarketTime:now-(generation===1?100:generation===2?50:150)}}]}}),fetchedMs:Date.now()}}};
function Amount({name}){const fx=useAssetExchangeRates();return React.createElement('output',{'data-testid':name},fx.rate('USD','CNY')??'pending')}
function App(){const[second,setSecond]=React.useState(false);return React.createElement(React.Fragment,null,React.createElement(Amount,{name:'total'}),second&&React.createElement(Amount,{name:'card'}),React.createElement('button',{onClick:()=>setSecond(v=>!v)},'Toggle card'))}createRoot(document.getElementById('root')).render(React.createElement(App));`;
const plugin={name:'fx-sharing',configureServer(s){s.middlewares.use(async(req,res,next)=>{if(req.url!=='/fx-sharing')return next();res.setHeader('Content-Type','text/html');res.end(await s.transformIndexHtml(req.url,'<div id="root"></div><script type="module" src="/@fx-sharing.jsx"></script>'))})},resolveId(id){if(id==='/@fx-sharing.jsx')return '\0fx-sharing.jsx'},load(id){if(id==='\0fx-sharing.jsx')return entry}};
const server=await createServer({plugins:[plugin],server:{host:'127.0.0.1',port:0,watch:null,hmr:false}});let browser;
try{
 await server.listen();browser=await chromium.launch({headless:true,executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe'});
 const page=await browser.newPage();await page.goto('http://127.0.0.1:'+server.httpServer.address().port+'/fx-sharing');
 await page.getByTestId('total').getByText('7.00000000',{exact:true}).waitFor();await page.getByRole('button').click();await page.waitForTimeout(500);
 assert.equal(await page.getByTestId('card').textContent(),await page.getByTestId('total').textContent(),'opening a platform must not create a second exchange-rate value');
 await page.evaluate(()=>document.dispatchEvent(new Event('visibilitychange')));await page.getByTestId('total').getByText('8.00000000',{exact:true}).waitFor();assert.equal(await page.getByTestId('card').textContent(),'8.00000000');
 await page.evaluate(()=>document.dispatchEvent(new Event('visibilitychange')));await page.waitForTimeout(500);assert.equal(await page.getByTestId('total').textContent(),'8.00000000','older quote must not replace the shared newer quote');assert.equal(await page.getByTestId('card').textContent(),'8.00000000');
 await page.getByRole('button').click();await page.getByRole('button').click();assert.equal(await page.getByTestId('card').textContent(),'8.00000000');
 console.log('PASS shared FX: platform mount, live update, out-of-order rejection and remount retain one value');
}finally{await browser?.close();await server.close()}
