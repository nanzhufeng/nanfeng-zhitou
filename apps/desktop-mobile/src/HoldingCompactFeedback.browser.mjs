import assert from 'node:assert/strict';
import {createRequire} from 'node:module';
import {createServer} from 'vite';
const {chromium}=createRequire('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json')('playwright');
const entry=`import React from 'react';import {createRoot} from 'react-dom/client';import {PreviewShell} from '/design/PreviewShell';import {BrokerAssetPageView} from '/src/BrokerAssetPageView';import {FundHoldingsView} from '/src/FundAssetPageView';import {WatchlistIndicatorView} from '/src/WatchlistIndicatorView';
window.opened=[];const open=()=>window.opened.push('holding');const row={id:'synthetic',name:'长名称证券用于核对完整显示',symbol:'SYN',quantity:'12',marketValue:'120 USD',price:'10 USD',cost:'100 USD',profit:'20',today:'1',weight:'10%',onOpen:open};
const kind=new URLSearchParams(location.search).get('kind');createRoot(document.getElementById('root')).render(<PreviewShell page="portfolio">{kind==='fund'?<FundHoldingsView rows={[{id:'fund',name:row.name,channel:'合成渠道',confirmed:'120',estimated:'121',latest:'1',held:'20',cumulative:'21',onOpen:open}]} currencyLabel="CNY" platform="all" onPlatform={()=>{}} platforms={[{id:'all',label:'全部'}]}/>:kind==='indicator'?<WatchlistIndicatorView metric="盈利预期" rows={[{...row,subtitle:'SYN · 美股',kind:'stock'}]}/>:<BrokerAssetPageView name="盈透" scopeLabel="合成测试" masked={false} onMask={()=>{}} sourceNavigation={null} actions={null} rows={[row]}/>}</PreviewShell>);`;
const plugin={name:'compact-feedback',configureServer(s){s.middlewares.use(async(req,res,next)=>{if(!req.url?.startsWith('/compact-feedback'))return next();res.setHeader('Content-Type','text/html;charset=utf-8');res.end(await s.transformIndexHtml(req.url,'<!doctype html><meta name="viewport" content="width=device-width, initial-scale=1"><div id="root"></div><script type="module" src="/@compact-feedback.jsx"></script>'));});},resolveId(id){if(id==='/@compact-feedback.jsx')return '/virtual/compact-feedback.jsx'},load(id){if(id==='/virtual/compact-feedback.jsx')return entry}};
const server=await createServer({plugins:[plugin],server:{host:'127.0.0.1',port:0,watch:null,hmr:false}});let browser;
try{await server.listen();browser=await chromium.launch({headless:true,executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe'});
 for(const width of [413,814])for(const kind of ['broker','fund','indicator']){
  const page=await browser.newPage({viewport:{width,height:1000}}),errors=[];page.on('pageerror',e=>errors.push(e.message));
  await page.goto('http://127.0.0.1:'+server.httpServer.address().port+'/compact-feedback?kind='+kind);
  const row=page.locator(kind==='indicator'?'.watchlist-indicator-row':'.workspace-holdings-table tbody tr');await row.waitFor();
  assert.equal(await row.locator('.workspace-holding-open').count(),0);
  if(kind==='indicator'){assert.equal(await row.locator(':scope > svg').count(),0);await row.click();}
  else {const names=row.locator('td:first-child');if(width<600){const metrics=await names.evaluate(e=>({padding:getComputedStyle(e).paddingRight,width:e.getBoundingClientRect().width,button:e.querySelector('button').getBoundingClientRect().width}));assert.equal(metrics.padding,'0px');assert.ok(Math.abs(metrics.width-metrics.button)<2);}await row.locator('td:first-child button').click();}
  assert.equal(await page.evaluate(()=>window.opened.length),1);assert.deepEqual(errors,[]);assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth),false);await page.close();
 }console.log('PASS 6 rendered views: arrows removed, name opens holding, full name width, no overflow');
}finally{await browser?.close();await server.close();}
