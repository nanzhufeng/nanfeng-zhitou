import assert from 'node:assert/strict';
import {createRequire} from 'node:module';
import {mkdirSync,writeFileSync} from 'node:fs';
import {createServer} from 'vite';
const require=createRequire('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json'),{chromium}=require('playwright');
const output='../../.runtime/app-chrome-chart/';mkdirSync(output,{recursive:true});
const entry=`import React,{useState}from'react';import{createRoot}from'react-dom/client';import{PreviewShell}from'/design/PreviewShell';import{SecurityPageLayout}from'/src/SecurityPageLayout';import{StockOverviewView}from'/src/StockOverviewView';const series=Array.from({length:240},(_,i)=>{const value=400+i*.4+Math.sin(i/12)*30;return{x:i/239,value,open:value+(i%2?4:-4),high:value+6,low:value-6,time:1761004800+i*86400}});function App(){const[period,setPeriod]=useState('日K');return <PreviewShell page="watchlist"><SecurityPageLayout name="微软" symbol="MSFT" description="微软" price="521.08" change="-2.23%" primary="概览" onPrimary={()=>{}} onBack={()=>{}} onSearch={()=>{}} quoteNote="腾讯财经 · 2026-10-22 16:00 美东 · 延迟"><StockOverviewView period={period} onPeriod={setPeriod} onSources={()=>{}} series={series} range={{min:350,max:550}} labels={[{label:'2025/10/21',x:0},{label:'2026/10/22',x:1}]} metrics={[{label:'今开',value:'533.14'},{label:'昨收',value:'532.95'},{label:'最高',value:'533.60'},{label:'最低',value:'520.30'}]}/><div style={{height:800}} aria-hidden="true"/></SecurityPageLayout></PreviewShell>}createRoot(document.getElementById('root')).render(<App/>);`;
const plugin={name:'stock-chart-viewport',configureServer(s){s.middlewares.use(async(req,res,next)=>{if(req.url!=='/stock-chart-viewport')return next();res.setHeader('Content-Type','text/html;charset=utf-8');res.end(await s.transformIndexHtml('/stock-chart-viewport','<!doctype html><html lang="zh-CN"><meta name="viewport" content="width=device-width,initial-scale=1"><div id="root"></div><script type="module" src="/__stock_chart_viewport.tsx"></script></html>'));});},resolveId(id){if(id==='/__stock_chart_viewport.tsx')return id;},load(id){if(id==='/__stock_chart_viewport.tsx')return entry;}};
const server=await createServer({server:{host:'127.0.0.1',port:0,watch:null,hmr:false},plugins:[plugin]});let browser;const receipts=[];
try{
 await server.listen();browser=await chromium.launch({headless:true,executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe'});
 for(const[screen,width,height]of[['inner',814,898],['outer',413,947]]){
  const context=await browser.newContext({viewport:{width,height},isMobile:true,hasTouch:true}),page=await context.newPage(),errors=[];page.setDefaultTimeout(10000);page.on('pageerror',e=>errors.push(e.message));
  await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/stock-chart-viewport`);const plot=page.locator('.stock-price-plot');await plot.waitFor();
  const cdp=await context.newCDPSession(page),box=await plot.boundingBox(),cx=box.x+box.width/2,cy=box.y+box.height/2;
  const range=()=>plot.evaluate(e=>[Number(e.dataset.chartStart),Number(e.dataset.chartEnd)]);
  const frame=()=>page.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r))));
  const geometry=()=>page.evaluate(()=>({scale:visualViewport.scale,width:innerWidth,items:['.security-page-heading','.security-current-quote','.mobile-bottom-nav'].map(selector=>{const e=document.querySelector(selector);if(!e)return null;const b=e.getBoundingClientRect();return{width:b.width,height:b.height,font:getComputedStyle(e).fontSize};})}));
  const before=await geometry(),count=await plot.locator('rect').count();assert.equal(count,240);
  const touches=(distance,y=cy)=>[{id:1,x:cx-distance/2,y},{id:2,x:cx+distance/2,y}];
  await cdp.send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:touches(box.width*.25)});
  for(let i=1;i<=6;i++){await cdp.send('Input.dispatchTouchEvent',{type:'touchMove',touchPoints:touches(box.width*(.25+i*.07))});await frame();}
  await cdp.send('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[]});await frame();
  const zoom=await range();assert.ok(zoom[1]-zoom[0]<.6,'pinch narrows chart time window');assert.ok(await plot.locator('rect').count()<count,'only visible candles rendered');assert.deepEqual(await geometry(),before,'app chrome dimensions and viewport scale unchanged');
  const reset=page.getByRole('button',{name:'恢复完整走势图'});assert.equal(await reset.evaluate(e=>getComputedStyle(e).backgroundColor),'rgb(244, 246, 248)','reset label stays readable over chart data');assert.ok((await reset.boundingBox()).height>=44);
  await page.screenshot({path:output+screen+'-chart-zoom.png'});
  await cdp.send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[{id:3,x:cx,y:cy}]});
  for(let i=1;i<=5;i++){await cdp.send('Input.dispatchTouchEvent',{type:'touchMove',touchPoints:[{id:3,x:cx+box.width*i*.025,y:cy}]});await frame();}
  await cdp.send('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[]});await frame();const pan=await range();assert.ok(pan[0]<zoom[0],'horizontal pan moves only chart window');
  await page.getByRole('button',{name:'恢复完整走势图'}).click();await frame();assert.deepEqual(await range(),[0,1]);
  await plot.focus();await page.keyboard.press('+');await frame();assert.ok((await range())[1]-(await range())[0]<1);await page.getByRole('button',{name:'周K',exact:true}).click();await frame();assert.deepEqual(await range(),[0,1],'period switch resets chart');
  // Pinch on the quote area must never scale the app document.
  const quote=await page.locator('.security-current-quote').boundingBox(),qy=quote.y+quote.height/2;
  await cdp.send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:touches(box.width*.25,qy)});
  for(let i=1;i<=4;i++){await cdp.send('Input.dispatchTouchEvent',{type:'touchMove',touchPoints:touches(box.width*(.25+i*.1),qy)});await frame();}
  await cdp.send('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[]});await frame();assert.deepEqual(await geometry(),before);assert.deepEqual(await range(),[0,1]);
  const scroll=()=>page.evaluate(()=>[document.scrollingElement.scrollTop,...[...document.querySelectorAll('*')].filter(e=>e.scrollHeight>e.clientHeight+20&&/auto|scroll/.test(getComputedStyle(e).overflowY)).map(e=>e.scrollTop)].reduce((a,b)=>a+b,0));const scrollBefore=await scroll();
  await cdp.send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[{id:4,x:cx,y:cy+40}]});
  for(let i=1;i<=6;i++){await cdp.send('Input.dispatchTouchEvent',{type:'touchMove',touchPoints:[{id:4,x:cx,y:cy+40-i*25}]});await frame();}
  await cdp.send('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[]});await frame();assert.ok(await scroll()>scrollBefore,'vertical swipe over chart still scrolls page');
  assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth),false);assert.deepEqual(errors,[]);receipts.push({screen,width,height,pinchWindow:zoom,panWindow:pan,appScale:before.scale,appChromeStable:true,outsidePinchBlocked:true,verticalScroll:true,reset:true,periodReset:true,errors});await context.close();
 }
 writeFileSync(output+'browser-verification.json',JSON.stringify({passed:receipts.length,failed:0,scope:'actual stock chart and security layout, isolated OHLC fixture, browser viewport only; no native device',receipts},null,2));console.log(JSON.stringify({passed:receipts.length,failed:0}));
}finally{await browser?.close();await server.close();}
