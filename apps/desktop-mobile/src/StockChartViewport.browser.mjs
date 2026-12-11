import assert from 'node:assert/strict';
import {createRequire} from 'node:module';
import {mkdirSync,writeFileSync} from 'node:fs';
import {createServer} from 'vite';
import {fixtureFetchedMs,stockIntradayFixture} from '../tests/fixtures/stock-intraday-recent.mjs';
const require=createRequire(process.env.PLAYWRIGHT_PACKAGE??'C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json'),{chromium}=require('playwright');
const output=process.env.NF_STOCK_CHART_QA_OUT??'../../.runtime/app-chrome-chart/';mkdirSync(output,{recursive:true});
const entry=`import React,{useState}from'react';import{createRoot}from'react-dom/client';import{PreviewShell}from'/design/PreviewShell';import{SecurityPageLayout}from'/src/SecurityPageLayout';import{StockOverviewView}from'/src/StockOverviewView';const series=Array.from({length:240},(_,i)=>{const samples={
 234:{value:445.45,open:442,high:447,low:440},
 235:{value:450.04,open:440.72,high:451.45,low:439.52,volume:7720300},
 236:{value:99.2,open:450.04,high:452,low:89.1,volume:undefined},
 237:{value:99.2,open:99.2,high:99.2,low:99.2,volume:0},
 };const value=400+i*.4+Math.sin(i/12)*30+(i>=229&&i<=232?35:0);return{x:i/239,value,open:value+(i%2?4:-4),high:value+6,low:value-6,time:1761004800+i*86400+(Math.floor(i/5)*2*86400),volume:(1+Math.sin(i/7)**2)*310000,...samples[i]}});function App(){const[period,setPeriod]=useState('日K'),[basis,setBasis]=useState('adjusted');return <PreviewShell page="watchlist"><SecurityPageLayout name="微软" symbol="MSFT" description="微软" price="521.08" change="-2.23%" primary="概览" onPrimary={()=>{}} onBack={()=>{}} onSearch={()=>{}} quoteNote="盘前 · 12-10 08:21 美东"><StockOverviewView period={period} onPeriod={setPeriod} onSources={()=>{}} usMarket basis={basis} adjustment={basis} onAdjustment={setBasis} series={period==='1分'?[{x:0,value:20,time:1796812200},{x:.1,value:21,time:1796813100},{x:.7,value:23,time:1796818500},{x:1,value:24,time:1796821200}]:basis==='backward'?series.map(point=>({...point,value:point.value+100,open:point.open+100,high:point.high+100,low:point.low+100})):series} range={{min:350,max:550}} labels={[{label:'2025/10/21',x:0},{label:'2026/10/22',x:1}]} metrics={[{label:'今开',value:'533.14'},{label:'昨收',value:'532.95'},{label:'最高',value:'533.60'},{label:'最低',value:'520.30'}]}/><div style={{height:800}} aria-hidden="true"/></SecurityPageLayout></PreviewShell>}createRoot(document.getElementById('root')).render(<App/>);`;
const dataEntry=`import React from 'react';import{createRoot}from'react-dom/client';import{PreviewShell}from'/design/PreviewShell';import{SecurityOverview}from'/src/SecurityOverview';
const entry={id:'CN:600000:CNY:stock',venue:'CN',symbol:'600000',name:'浦发银行',kind:'stock',currency:'CNY',changed_ms:1};
const key='sh600000',fields=Array(85).fill('');Object.assign(fields,{1:entry.name,2:entry.symbol,3:'15.3',4:'15',30:'20261208150000'});
window.isTauri=true;window.requestedAdjustments=[];window.__TAURI_INTERNALS__={invoke:async(command,{request}={})=>{
 if(command!=='public_market_request')throw Error('isolated chart data fixture');
 if(request.action==='quotes')return {body:'v_'+key+'="'+fields.join('~')+'";',fetchedMs:Date.now()};
 if(request.action!=='tencentChart'||request.range!=='kday')throw Error('only a day chart fixture is configured');
 window.requestedAdjustments.push(request.adjustment);
 if(request.adjustment==='adjusted')await new Promise(resolve=>{window.releaseAdjusted=resolve});
 const sourceKey=request.adjustment==='adjusted'?'qfqday':'day',price=request.adjustment==='adjusted'?50:15;
 return {fetchedMs:Date.now(),body:JSON.stringify({code:0,data:{[key]:{qt:{[key]:fields},[sourceKey]:[
  ['2026-12-07',String(price),String(price+.2),String(price+.5),String(price-.2),'20000'],
  ['2026-12-08',String(price+.2),String(price+.3),String(price+.6),String(price+.1),'21000'],
 ]}}})};
}};
createRoot(document.getElementById('root')).render(<PreviewShell page="watchlist"><SecurityOverview namespace="guest" entry={entry} onBack={()=>{}} onResearch={()=>{}}/></PreviewShell>);`;
const intradayEntry=`import React from 'react';import{createRoot}from'react-dom/client';import{PreviewShell}from'/design/PreviewShell';import{SecurityOverview}from'/src/SecurityOverview';
const entry={id:'US:NVDA:USD:stock',venue:'US',symbol:'NVDA',name:'英伟达',kind:'stock',currency:'USD',changed_ms:1};
const stamp=${fixtureFetchedMs},raw=${JSON.stringify(stockIntradayFixture)};
window.chartRequests=[];
const fields=Array(85).fill('');Object.assign(fields,{1:entry.name,2:'NVDA.OQ',3:'103',4:'100',5:'101',30:'20261021093200',32:'3',33:'104',34:'100'});
window.isTauri=true;window.__TAURI_INTERNALS__={invoke:async(command,{request}={})=>{
 if(command!=='public_market_request')throw Error('isolated chart data fixture');
 if(request.action==='quotes')return {body:'v_usNVDA="'+fields.join('~')+'";',fetchedMs:stamp};
 if(['intraday','sessions','tencentChart'].includes(request.action))window.chartRequests.push(request.range);
 if(request.action==='intraday')return {body:JSON.stringify(raw),fetchedMs:stamp};
 if(request.action==='sessions'&&request.range==='5d'){
  const {meta}=raw.chart.result[0];
  const sessions=[[15,2],[16,3],[19,2],[20,4],[21,1]];
  const timestamp=sessions.flatMap(([date,count])=>Array.from({length:count},(_,index)=>Date.UTC(2026,9,date,13,30)/1000+index*300));
  const close=[100,102,103,101,100,101,99,100,102,103,102,104];
  return {body:JSON.stringify({chart:{result:[{meta:{...meta,dataGranularity:'5m',fiftyTwoWeekHigh:130,fiftyTwoWeekLow:70},timestamp,indicators:{quote:[{close}]}}]}}),fetchedMs:stamp};
 }
 if(request.action==='tencentChart'&&request.range==='kday')return {fetchedMs:stamp,body:JSON.stringify({code:0,data:{'usNVDA.OQ':{qt:{'usNVDA.OQ':fields},qfqday:[['2026-10-20','99','100','101','98','30']]}}})};
 throw Error('only intraday or daily test receipts are configured');
}};
createRoot(document.getElementById('root')).render(<PreviewShell page="watchlist"><SecurityOverview namespace="guest" entry={entry} onBack={()=>{}} onResearch={()=>{}}/></PreviewShell>);`;
const gapEntry=`import React from 'react';import{createRoot}from'react-dom/client';import{PreviewShell}from'/design/PreviewShell';import{StockOverviewView}from'/src/StockOverviewView';
const ranges=[[90,100],[130,140],[95,105],[112,120],[102,117],[160,170]];
const series=Array.from({length:120},(_,i)=>{
 const [low,high]=ranges[i<50?0:i<56?1:i<60?2:i===60?3:i<90?4:5];
 return {x:i/119,low,high,open:low+1,value:high-1,time:1761004800+i*86400};
});
createRoot(document.getElementById('root')).render(<PreviewShell page="watchlist"><StockOverviewView period="日K" onPeriod={()=>{}} onSources={()=>{}} series={series} basis="adjusted"/></PreviewShell>);`;
const testPages=new Map([
 ['/stock-chart-viewport',['/__stock_chart_viewport.tsx',entry]],
 ['/stock-chart-gaps',['/__stock_chart_gaps.tsx',gapEntry]],
 ['/stock-chart-data',['/__stock_chart_data.tsx',dataEntry]],
 ['/stock-chart-intraday',['/__stock_chart_intraday.tsx',intradayEntry]],
]);
const modules=new Map(testPages.values());
const plugin={name:'stock-chart-viewport',
 configureServer(s){s.middlewares.use(async(req,res,next)=>{
  const page=testPages.get(req.url);if(!page)return next();
  res.setHeader('Content-Type','text/html;charset=utf-8');
  res.end(await s.transformIndexHtml(req.url,'<!doctype html><html lang="zh-CN"><meta name="viewport" content="width=device-width,initial-scale=1"><div id="root"></div><script type="module" src="'+page[0]+'"></script></html>'));
 });},
 resolveId(id){if(modules.has(id))return id;},
 load(id){return modules.get(id);},
};
const server=await createServer({server:{host:'127.0.0.1',port:0,watch:null,hmr:false},plugins:[plugin]});let browser;const receipts=[];
const focusAppearance=control=>control.evaluate(element=>{
 const css=getComputedStyle(element);
 return {focusVisible:element.matches(':focus-visible'),border:css.borderTopWidth,outline:css.outlineWidth,outlineStyle:css.outlineStyle,outlineColor:css.outlineColor,shadow:css.boxShadow,fill:css.backgroundColor};
});
function assertSoftFocus(focus,width){
 assert.ok(focus.focusVisible&&focus.border==='0px'&&focus.outline==='0px'&&focus.shadow==='none'&&focus.fill!=='rgba(0, 0, 0, 0)',JSON.stringify({width,focus}));
}
try{
 await server.listen();browser=await chromium.launch({headless:true,executablePath:process.env.CHROME_BIN??'C:/Program Files/Google/Chrome/Application/chrome.exe'});
 const focusOnly=process.argv.includes('--focus-only');
 if(!process.argv.includes('--gaps-only')){
  const adjustmentFocus=[];
  for(const [width,height,skin] of [[320,740,'classic'],[413,947,'classic'],[814,898,'classic'],[413,947,'dark']]){
   const context=await browser.newContext({viewport:{width,height},isMobile:true,hasTouch:true});
   const page=await context.newPage();
   page.setDefaultTimeout(10000);
   await page.addInitScript(selectedSkin=>{
    localStorage.setItem('nanfeng.display.v1',JSON.stringify({theme:'orange',density:'comfortable',up:'red',skin:selectedSkin}));
    localStorage.setItem('nanfeng.ordinary-watchlist.v1:guest',JSON.stringify({version:1,revision:1,entries:[
     {id:'US:SYNQ:USD:stock',symbol:'SYNQ',name:'返回核对证券',venue:'US',currency:'USD',kind:'stock',changed_ms:1}
    ]}));
   },skin);
   await page.route('**/*',route=>route.request().url().startsWith('http://127.0.0.1:')?route.continue():route.abort());
   await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/design/layout-regression.html`);
   await page.locator('.mobile-bottom-nav').getByRole('button',{name:'自选',exact:true}).click();
   await page.getByRole('button',{name:'查看 SYNQ · 返回核对证券 · US · 股票'}).click();
   assert.equal(await page.locator('.investment-workspace').getAttribute('data-skin'),skin);
   const control=page.getByLabel('复权类型');
   await control.waitFor();
   const rest=await focusAppearance(control);
   assert.equal(rest.border,'0px');
   assert.ok(rest.outline==='0px'||rest.outlineStyle==='none',JSON.stringify(rest));
   assert.equal(rest.shadow,'none');
   await page.getByRole('button',{name:'K 线指标设置',exact:true}).focus();
   await page.keyboard.press('Tab');
   assert.equal(await control.evaluate(element=>document.activeElement===element),true);
   const focus=await focusAppearance(control);
   if(process.argv.includes('--focus-only'))console.log(JSON.stringify({width,skin,rest,focus}));
   assertSoftFocus(focus,width);
   assert.notEqual(focus.fill,rest.fill);
   assert.equal(await control.evaluate(element=>getComputedStyle(element).borderRadius),'999px');
   await control.selectOption('raw');
   assert.equal(await control.inputValue(),'raw');
   adjustmentFocus.push({width,skin,rest,focus});
   await context.close();
  }
  writeFileSync(output+'adjustment-focus.json',JSON.stringify(adjustmentFocus,null,2));
  console.log('PASS adjustment focus: three widths, light and dark, no hard frame');
 }
 if(!focusOnly){
  const gapReceipts=[];
  for(const width of [320,413,814]){
   const context=await browser.newContext({viewport:{width,height:880},isMobile:true,hasTouch:true});
   const page=await context.newPage(),cdp=await context.newCDPSession(page);
   await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/stock-chart-gaps`);
   const plot=page.locator('.stock-price-plot');
   await plot.waitFor();
   const rects=()=>plot.locator('.stock-price-gap').evaluateAll(elements=>elements.map(element=>{
    const read=name=>Number(element.getAttribute(name));
    return {x:read('x'),y:read('y'),width:read('width'),height:read('height'),direction:element.dataset.direction};
   }));
   assert.equal((await rects()).length,0,'disabled gaps leave the plot clear');
   await page.getByRole('button',{name:'K 线指标设置',exact:true}).click();
   await page.getByRole('switch',{name:'K 线缺口',exact:true}).check();
   await page.getByRole('button',{name:'返回走势图'}).click();
   const range=()=>plot.evaluate(el=>[Number(el.dataset.chartStart),Number(el.dataset.chartEnd)]);
   const frame=()=>page.evaluate(()=>new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve))));
   for(let i=0;i<8;i++){
    const [left,right]=await range();
    if((right-left)*120<=15)break;
    await plot.press('+');await frame();
   }
   async function panTo(bar){
    const box=await plot.locator('.stock-plot-price').boundingBox();
    for(let step=0;step<22;step++){
     const [left,right]=await range(),span=right-left,center=(left+right)/2;
     const move=Math.max(-.72,Math.min(.72,(center-(bar+.5)/120)/span));
     if(Math.abs(move)<.006)break;
     const y=box.y+box.height*.5,x=box.x+box.width*(.5-move/2);
     await cdp.send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[{id:1,x,y}]});
     await cdp.send('Input.dispatchTouchEvent',{type:'touchMove',touchPoints:[{id:1,x:x+box.width*move,y}]});
     await cdp.send('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[]});await frame();
    }
    return range();
   }
   const before=await panTo(80),ahead=await rects();
   assert.ok(before[1]<(90.5/120),'before-gap window ends before the two forming candles');
   const formed=await panTo(91),during=await rects();
   assert.ok(formed[0]<(89.5/120)&&formed[1]>(90.5/120),'gap-forming candles visible together');
   const later=await panTo(110),stale=await rects();
   assert.ok(later[0]>(90.5/120),'formation has been panned off-screen');
   await panTo(54);
   const cross=await rects();
   const overlap=cross.some((a,i)=>cross.slice(i+1).some(b=>
    Math.min(a.x+a.width,b.x+b.width)-Math.max(a.x,b.x)>.001&&Math.min(a.y+a.height,b.y+b.height)-Math.max(a.y,b.y)>.001
   ));
   assert.deepEqual({before:ahead.length,formed:during.length,after:stale.length,overlap},{before:0,formed:1,after:0,overlap:false});
   assert.equal(during[0].direction,'up');
   assert.ok(cross.some(rect=>rect.direction==='up')&&cross.some(rect=>rect.direction==='down'),'both real gap directions are drawn');
   assert.ok([...during,...cross].every(rect=>rect.x>=-.001&&rect.y>=-.001&&rect.x+rect.width<=1000.001&&rect.y+rect.height<=280.001));
   await panTo(91);
   assert.equal((await rects()).length,1,'panning back restores the original gap');
   gapReceipts.push({width,before,formed,later,visibleGap:during[0],cross,overlap});
   await context.close();
  }
  writeFileSync(output+'gaps.json',JSON.stringify(gapReceipts,null,2));
  console.log('PASS gaps: three widths, touch pan, anchor visibility and no crossing');
 }
 if(!focusOnly&&!process.argv.includes('--gaps-only')){
 for(const[screen,width,height]of[['inner',814,898],['outer',413,947],['compact',320,740]]){
  const context=await browser.newContext({viewport:{width,height},isMobile:true,hasTouch:true}),page=await context.newPage(),errors=[];page.setDefaultTimeout(10000);page.on('pageerror',e=>errors.push(e.message));
  await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/stock-chart-viewport`);const plot=page.locator('.stock-price-plot');await plot.waitFor();
  const cdp=await context.newCDPSession(page),box=await plot.locator('.stock-plot-price').boundingBox(),cx=box.x+box.width/2,cy=box.y+box.height/2;
  const range=()=>plot.evaluate(e=>[Number(e.dataset.chartStart),Number(e.dataset.chartEnd)]);
  const frame=()=>page.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r))));
  const geometry=()=>page.evaluate(()=>({scale:visualViewport.scale,width:innerWidth,items:['.security-page-heading','.security-current-quote','.mobile-bottom-nav'].map(selector=>{const e=document.querySelector(selector);if(!e)return null;const b=e.getBoundingClientRect();return{width:b.width,height:b.height,font:getComputedStyle(e).fontSize};})}));
  const before=await geometry(),initial=await range(),count=await plot.locator('[data-candle]').count();
  assert.ok(count>25&&count<width/4,'default window uses readable candle spacing');
  assert.equal(await page.getByRole('group',{name:'价格走势',exact:true}).count(),1);
  assert.equal(await plot.getByLabel('成交量',{exact:true}).count(),1);
  assert.equal(await plot.getByLabel('MACD',{exact:true}).count(),1);
  assert.equal(await page.locator('.security-page-heading').getByText('盘前',{exact:false}).count(),0);
  assert.equal(await page.locator('.security-current-quote .security-quote-detail').textContent(),'盘前 · 12-10 08:21 美东');
  const drawing=await plot.locator('.stock-plot-price svg').boundingBox();
  if(process.argv.includes('--capture'))await page.screenshot({path:output+screen+'-overview.jpg',type:'jpeg'});
  assert.ok(drawing.width>width-105,JSON.stringify({width,drawing,parents:await plot.evaluate(e=>{const widths=[];for(let p=e;p&&widths.length<9;p=p.parentElement)widths.push([p.className,p.clientWidth]);return widths;})}));
  const axes=await plot.locator('.stock-plot-price .stock-plot-axis span').evaluateAll(labels=>labels.map(label=>{const r=label.getBoundingClientRect();return {left:r.left,right:r.right,top:r.top,bottom:r.bottom,text:label.textContent}}));
  const inset=width<600?6.33:8.41;
  assert.ok(Math.abs(drawing.x-inset)<.65&&Math.abs(width-drawing.x-drawing.width-inset)<.65,JSON.stringify({width,drawing,inset}));
  assert.equal(axes.length,5);
  assert.ok(axes.every(r=>r.left>=drawing.x&&r.right<drawing.x+drawing.width&&r.top>=drawing.y-1&&r.bottom<=drawing.y+drawing.height+1));
  const periodLabels=await page.getByRole('navigation',{name:'K线周期'}).getByRole('button').allTextContents();
  assert.deepEqual(periodLabels,['五日','日K','周K','月K','季K','年K']);
  assert.deepEqual(await page.locator('.stock-chart-actions').evaluate(el=>[...el.children].map(node=>node.getAttribute('aria-label'))),['恢复默认走势图','K 线指标设置','复权类型']);
  const candleXs=await plot.locator('[data-candle]').evaluateAll(candles=>candles.map(candle=>Number(candle.getAttribute('x'))));
  assert.ok(candleXs.slice(2).every((x,i)=>Math.abs(x-candleXs[i+1]-(candleXs[1]-candleXs[0]))<1e-6),'non-trading days do not widen candle spacing');
  await cdp.send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[{id:5,x:cx,y:cy}]});
  await page.locator('.stock-crosshair-price').waitFor();
  const firstSelection=await page.locator('.stock-crosshair-date').textContent();
  const firstPrice=await page.locator('.stock-crosshair-price').textContent();
  const selectedMark=await page.locator('.stock-crosshair-x').evaluate(el=>parseFloat(el.style.left));
  assert.ok(candleXs.some(x=>Math.abs(x+Math.min(50,(candleXs[1]-candleXs[0])*.66)/2-selectedMark*10)<.01),'the vertical line is centered on a real candle');
  await cdp.send('Input.dispatchTouchEvent',{type:'touchMove',touchPoints:[{id:5,x:cx+box.width*.23,y:cy-34}]});await frame();
  assert.notEqual(await page.locator('.stock-crosshair-date').textContent(),firstSelection);
  assert.notEqual(await page.locator('.stock-crosshair-price').textContent(),firstPrice);
  assert.deepEqual(await range(),initial);
  const readout=page.getByLabel('选中行情明细');
  const selectionFields=()=>readout.locator('dl > div').evaluateAll(fields=>fields.map(field=>{
   const label=field.querySelector('dt'),value=field.querySelector('dd');
   const box=element=>{const {x,y,width,height}=element.getBoundingClientRect();return [x,y,width,height];};
   return {label:label.textContent,value:value.textContent,color:getComputedStyle(value).color,box:box(field),valueBox:box(value),clipped:value.scrollWidth>value.clientWidth};
  }));
  const moveToBar=async(index)=>{
   const x=box.x+box.width*((index+.5)/240-initial[0])/(initial[1]-initial[0]);
   await cdp.send('Input.dispatchTouchEvent',{type:'touchMove',touchPoints:[{id:5,x,y:cy}]});
   await frame();
   return selectionFields();
  };
  const labels=['高','开','幅','额','低','收','涨跌','量'];
  const up=await moveToBar(235);
  assert.deepEqual(up.map(field=>field.label),labels,'fields are grouped as two fixed rows of four');
  assert.deepEqual(up.map(field=>field.value),['451.45','440.72','+1.03%','—','439.52','450.04','+4.59','772.03万']);
  const upDate=await readout.locator('strong').textContent();
  assert.match(upDate,/^2026-09-14 日K · 美东$/);
  const [red,green,neutral]=[up[0].color,up[1].color,up[3].color];
  const channels=color=>color.match(/\d+/g).map(Number);
  const [redR,redG]=channels(red),[greenR,greenG]=channels(green);
  assert.ok(redR>redG+40&&greenG>greenR+40,JSON.stringify({red,green}));
  assert.deepEqual(up.map(field=>field.color),[red,green,red,neutral,green,red,red,neutral]);
  assert.equal(await readout.locator('dl').evaluate(list=>getComputedStyle(list).display),'grid');
  const slots=up.map(field=>field.box);
  const valueSlots=up.map(field=>field.valueBox);
  assert.deepEqual(slots.slice(0,4).map(([x])=>x),slots.slice(4).map(([x])=>x));
  assert.ok(slots.slice(0,4).every(([x,y,w,h],i)=>y===slots[0][1]&&h===slots[4][3]&&y+h<=slots[4][1]&&(i===3||x+w<=slots[i+1][0])));
  const plotTop=(await plot.locator('.stock-plot-price').boundingBox()).y;
  assert.ok(Math.abs(plotTop-box.y)<1,JSON.stringify({width,plotTop,initialTop:box.y}));
  const down=await moveToBar(236);
  assert.deepEqual(down.map(field=>field.value),['452.00','450.04','-77.96%','—','89.10','99.20','-350.84','—']);
  assert.deepEqual(down.map(field=>field.color),[red,neutral,green,neutral,green,green,green,neutral]);
  const flat=await moveToBar(237);
  assert.deepEqual(flat.map(field=>field.value),['99.20','99.20','0%','—','99.20','99.20','0','0']);
  assert.ok(flat.every(field=>field.color===neutral));
  for(const selected of [down,flat]){
   assert.deepEqual(selected.map(field=>field.box),slots);
   assert.deepEqual(selected.map(field=>field.valueBox),valueSlots);
  }
  assert.ok([...up,...down,...flat].every(field=>!field.clipped),JSON.stringify({width,up,down,flat}));
  assert.equal((await plot.locator('.stock-plot-price').boundingBox()).y,plotTop);
  assert.deepEqual(await range(),initial);
  await moveToBar(235);
  await cdp.send('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[]});
  if(process.argv.includes('--capture'))await page.screenshot({path:output+screen+'-inspection.jpg',type:'jpeg'});
  await page.getByRole('button',{name:'恢复默认走势图'}).click();await frame();
  assert.equal(await page.locator('.stock-crosshair-date').count(),0);
  const settings=page.getByRole('button',{name:'K 线指标设置'});
  await settings.click();
  const panel=page.getByRole('region',{name:'K 线指标设置'});
  assert.equal(await page.getByRole('dialog').count(),0);
  assert.equal(await plot.isVisible(),false);
  assert.equal(await page.getByRole('navigation',{name:'证券分类'}).isVisible(),false);
  const settingsBox=await panel.boundingBox();
  assert.ok(settingsBox.x<1&&settingsBox.width>=width-2&&settingsBox.height>=height-24,JSON.stringify({settingsBox,width,height}));
  const values=await panel.locator('.stock-setting-value select').evaluateAll(nodes=>nodes.map(node=>({bg:getComputedStyle(node).backgroundColor,right:node.getBoundingClientRect().right})));
  assert.equal(values.length,3);
  assert.ok(values.every(value=>value.bg==='rgba(0, 0, 0, 0)'&&Math.abs(value.right-values[0].right)<1));
  const help=panel.getByRole('button',{name:'K 线缺口说明'});
  await help.click();assert.equal(await help.getAttribute('aria-expanded'),'true');
  await panel.getByText('相邻两根 K 线的价格区间没有重叠，且两根都在图内时，才标出缺口。',{exact:false}).waitFor();
  await help.click();
  await panel.getByLabel('K 线样式').selectOption('solid');
  await panel.getByLabel('副图指标个数').selectOption('1');
  await panel.getByRole('switch',{name:'BOLL'}).check();
  await panel.getByRole('switch',{name:'K 线缺口'}).check();
  assert.equal(await panel.getByRole('switch',{name:'历史买卖点'}).isDisabled(),true);
  if(process.argv.includes('--capture')&&screen==='outer')await page.screenshot({path:output+'outer-settings.jpg',type:'jpeg'});
  await page.evaluate(()=>window.dispatchEvent(new Event('nanfeng:android-back',{cancelable:true})));
  await settings.waitFor();
  assert.equal(await settings.evaluate(button=>document.activeElement===button),true);
  const gapRects=await plot.locator('.stock-price-gap').evaluateAll(rows=>rows.map(row=>({right:Number(row.getAttribute('x'))+Number(row.getAttribute('width'))})));
  assert.ok(gapRects.some(rect=>rect.right<980),'a later candle must narrow or end the already covered part of the first gap');
  assert.equal(await page.getByLabel('MACD',{exact:true}).count(),0);
  assert.equal(await page.getByText('BOLL (20,2)',{exact:true}).count(),1);
  assert.equal(await plot.locator('[data-candle][data-direction=up]').first().getAttribute('fill'),'var(--stock-chart-up)');
  await settings.click();await panel.getByLabel('副图指标个数').selectOption('2');await panel.getByRole('switch',{name:'BOLL'}).uncheck();await panel.getByRole('button',{name:'返回走势图'}).click();
  const adjustment=page.getByLabel('复权类型');
  await adjustment.selectOption('backward');await frame();
  assert.notEqual(await plot.locator('.stock-plot-price .stock-plot-axis span').first().textContent(),axes[0].text);
  await adjustment.selectOption('adjusted');await frame();
  const touches=(distance,y=cy)=>[{id:1,x:cx-distance/2,y},{id:2,x:cx+distance/2,y}];
  await cdp.send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:touches(box.width*.25)});
  for(let i=1;i<=6;i++){await cdp.send('Input.dispatchTouchEvent',{type:'touchMove',touchPoints:touches(box.width*(.25+i*.07))});await frame();}
  await cdp.send('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[]});await frame();
  const zoom=await range();assert.ok(zoom[1]-zoom[0]<(initial[1]-initial[0])*.65,'pinch narrows chart time window');assert.ok(await plot.locator('[data-candle]').count()<count,'only visible candles rendered');assert.deepEqual(await geometry(),before,'app chrome dimensions and viewport scale unchanged');
  const reset=page.getByRole('button',{name:'恢复默认走势图'});
  const resetBox=await reset.boundingBox();
  assert.ok(resetBox.height>=44&&resetBox.y+resetBox.height<=box.y+1,'reset belongs above the drawing');
  assert.equal(await plot.locator('.stock-chart-reset').count(),0);
  await cdp.send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[{id:3,x:cx,y:cy}]});
  for(let i=1;i<=5;i++){await cdp.send('Input.dispatchTouchEvent',{type:'touchMove',touchPoints:[{id:3,x:cx+box.width*i*.025,y:cy}]});await frame();}
  await cdp.send('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[]});await frame();const pan=await range();assert.ok(pan[0]<zoom[0],'horizontal pan moves only chart window');
  await page.getByRole('button',{name:'恢复默认走势图'}).click();await frame();assert.deepEqual(await range(),initial);
  await plot.focus();await page.keyboard.press('+');await frame();assert.ok((await range())[1]-(await range())[0]<initial[1]-initial[0]);await page.getByRole('button',{name:'周K',exact:true}).click();await frame();assert.deepEqual(await range(),initial,'period switch resets chart');
  // Pinch on the quote area must never scale the app document.
  const quote=await page.locator('.security-current-quote').boundingBox(),qy=quote.y+quote.height/2;
  await cdp.send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:touches(box.width*.25,qy)});
  for(let i=1;i<=4;i++){await cdp.send('Input.dispatchTouchEvent',{type:'touchMove',touchPoints:touches(box.width*(.25+i*.1),qy)});await frame();}
  await cdp.send('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[]});await frame();assert.deepEqual(await geometry(),before);assert.deepEqual(await range(),initial);
  const scroll=()=>page.evaluate(()=>[document.scrollingElement.scrollTop,...[...document.querySelectorAll('*')].filter(e=>e.scrollHeight>e.clientHeight+20&&/auto|scroll/.test(getComputedStyle(e).overflowY)).map(e=>e.scrollTop)].reduce((a,b)=>a+b,0));const scrollBefore=await scroll();
  await cdp.send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[{id:4,x:cx,y:cy+40}]});
  for(let i=1;i<=6;i++){await cdp.send('Input.dispatchTouchEvent',{type:'touchMove',touchPoints:[{id:4,x:cx,y:cy+40-i*25}]});await frame();}
  await cdp.send('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[]});await frame();assert.ok(await scroll()>scrollBefore,'vertical swipe over chart still scrolls page');
  await page.getByLabel('分钟周期').selectOption('1');
  await frame();
  const verticalTicks=await plot.locator('.stock-plot-price svg > .stock-plot-grid').evaluateAll(lines=>lines.filter(line=>line.getAttribute('x1')===line.getAttribute('x2')).map(line=>Number(line.getAttribute('x1'))));
  assert.deepEqual(verticalTicks,[0,100,700,1000],'a time label must line up with the actual source sample');
  const linePlot=plot.locator('.stock-plot-price');
  await linePlot.scrollIntoViewIfNeeded();
  const lineBox=await linePlot.boundingBox();
  await cdp.send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[{id:6,x:lineBox.x+.7*lineBox.width,y:lineBox.y+lineBox.height/2}]});
  await readout.waitFor();
  const intraday=await selectionFields();
  assert.deepEqual(intraday.map(({label,value})=>[label,value]),[['价','23.00'],['幅','—'],['涨跌','—'],['量','—']]);
  assert.ok(intraday.every(field=>field.color===neutral&&!field.clipped));
  assert.match(await readout.locator('strong').textContent(),/^\d{4}-\d{2}-\d{2} \d{2}:\d{2} 1分 · 美东$/);
  assert.ok(await readout.locator('strong > span').evaluate(date=>date.scrollWidth<=date.clientWidth));
  assert.equal((await linePlot.boundingBox()).y,lineBox.y);
  await cdp.send('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[]});
  assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth),false);
  assert.deepEqual(errors,[]);
  receipts.push({
   screen,width,height,pinchWindow:zoom,panWindow:pan,appScale:before.scale,appChromeStable:true,
   outsidePinchBlocked:true,verticalScroll:true,reset:true,periodReset:true,plotWidth:drawing.width,
   sideInset:[drawing.x,width-drawing.x-drawing.width],axes,settingsFullscreen:true,periodLabels,errors,
   inspection:{slots,valueSlots,plotTop,up:up.map(field=>field.value),down:down.map(field=>field.value),
    flat:flat.map(field=>field.value),intraday:intraday.map(field=>field.value),colors:{red,green,neutral}},
  });
  await context.close();
 }
 const dataContext=await browser.newContext({viewport:{width:413,height:947},isMobile:true,hasTouch:true});
 const dataPage=await dataContext.newPage();dataPage.setDefaultTimeout(10000);
 await dataPage.goto(`http://127.0.0.1:${server.httpServer.address().port}/stock-chart-data`);
 await dataPage.waitForFunction(()=>typeof window.releaseAdjusted==='function');
 const selector=dataPage.getByLabel('复权类型');
 await selector.selectOption('raw');
 const firstTick=dataPage.locator('.stock-plot-price .stock-plot-axis span').first();
 await firstTick.waitFor();
 const rawTick=await firstTick.textContent();
 assert.ok(Number(rawTick)<20,rawTick);
 const dataCdp=await dataContext.newCDPSession(dataPage);
 const dataPlot=await dataPage.locator('.stock-plot-price').boundingBox();
 await dataCdp.send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[{id:1,x:dataPlot.x+dataPlot.width*.25,y:dataPlot.y+dataPlot.height/2}]});
 const firstBar=dataPage.getByLabel('选中行情明细');
 await firstBar.waitFor();
 const firstBarFields=await firstBar.locator('dd').allTextContents();
 assert.deepEqual(firstBarFields,['15.50','15.00','—','—','14.80','15.20','—','2万']);
 assert.equal(new Set(await firstBar.locator('dd').evaluateAll(values=>values.map(value=>getComputedStyle(value).color))).size,1);
 await dataCdp.send('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[]});
 await dataPage.evaluate(()=>window.releaseAdjusted());
 await dataPage.waitForTimeout(100);
 assert.equal(await firstTick.textContent(),rawTick,'late adjusted data cannot replace visible raw bars');
 await selector.selectOption('backward');
 await dataPage.getByText('腾讯财经暂未提供本证券此周期的后复权数据，可切换口径或核对来源。').waitFor();
 assert.equal(await firstTick.count(),0,'provider raw bars must never be shown as backward adjusted');
 await selector.selectOption('adjusted');
 await firstTick.waitFor();
 assert.ok(Number(await firstTick.textContent())>50);
 assert.deepEqual(await dataPage.evaluate(()=>window.requestedAdjustments),['adjusted','raw','backward']);
 await dataContext.close();
 const intradayChecks=[];
 for(const [width,height] of [[320,740],[413,947],[814,898]]){
  const context=await browser.newContext({viewport:{width,height},isMobile:true,hasTouch:true});
  const page=await context.newPage();page.setDefaultTimeout(10000);
  await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/stock-chart-intraday`);
  const current=()=>page.getByRole('button',{name:/^(盘中|盘前|盘后)$/}).first();
  const picker=page.getByRole('dialog',{name:'分时时段与日期'});
  const chart=page.getByRole('region',{name:'行情走势'});
  await current().tap();
  assert.equal(await picker.count(),0,'from daily candles the first tap opens the intraday chart');
  const line=chart.locator('.stock-intraday-line');
  await line.waitFor();
  const checkPriceTrend=async()=>{
   const fill=chart.locator('.stock-price-trend-area');
   await fill.first().waitFor({state:'attached'});
   assert.equal(await fill.count(),1);
   const {stroke,width,stops,outline,polygon,bottom}=await fill.evaluate(area=>{
    const line=area.nextElementSibling;
    const gradient=document.getElementById(area.getAttribute('fill').slice(5,-1));
    const stops=[...gradient.querySelectorAll('stop')].map(stop=>getComputedStyle(stop));
    return {stroke:getComputedStyle(line).stroke,width:line.getAttribute('stroke-width'),
     stops:stops.map(style=>[style.stopColor,Number(style.stopOpacity)]),
     outline:Array.from(line.points,point=>[point.x,point.y]),
     polygon:Array.from(area.points,point=>[point.x,point.y]),bottom:area.ownerSVGElement.viewBox.baseVal.height};
   });
   assert.equal(stroke,'rgb(22, 135, 237)');
   assert.equal(Number(width),0.85);
   assert.ok(stops.every(([color])=>color===stroke)&&stops[0][1]>stops[1][1]);
   assert.deepEqual(polygon,[...outline,[outline.at(-1)[0],bottom],[outline[0][0],bottom]]);
   return outline;
  };
  const grid=()=>chart.locator('.stock-plot-price .stock-plot-grid').evaluateAll(lines=>({
   vertical:lines.filter(line=>line.x1.baseVal.value===line.x2.baseVal.value).map(line=>line.x1.baseVal.value),
   horizontal:lines.filter(line=>line.y1.baseVal.value===line.y2.baseVal.value).map(line=>line.y1.baseVal.value),
  }));
  await checkPriceTrend();
  const intradayGrid=await grid();
  assert.deepEqual(intradayGrid.vertical,[]);
  assert.equal(intradayGrid.horizontal.length,await chart.locator('.stock-intraday-axis-percent').count());
  const averageLine=chart.locator('polyline[stroke="var(--stock-intraday-average)"]');
  assert.equal(Number(await averageLine.getAttribute('stroke-width')),0.55);
  assert.equal(await averageLine.evaluate(line=>getComputedStyle(line).stroke),'rgb(196, 122, 34)');
  if(width===413){
   const workspace=page.locator('main.workspace-product');
   await workspace.evaluate(root=>{root.dataset.skin='dark';});
   assert.equal(await averageLine.evaluate(line=>getComputedStyle(line).stroke),'rgb(255, 202, 128)');
   await workspace.evaluate(root=>{delete root.dataset.skin;});
  }
  assert.match(await chart.locator('.stock-chart-legend[aria-label="走势"]').innerText(),/均价估算.*最新 103.00.*2026-10-21/s);
  const ticks=await chart.locator('.stock-plot-dates > span').allTextContents();
  assert.deepEqual(ticks,['09:30','12:45','16:00']);
  const lineEnd=Number((await line.getAttribute('points')).split(' ').at(-1).split(',')[0]);
  assert.ok(lineEnd>0&&lineEnd<8,'opening samples must stay near the left edge of the full session');
  assert.equal(await chart.locator('.stock-intraday-reference').count(),1);
  const plotBounds=await chart.locator('.stock-plot-price').boundingBox();
  const detailBounds=await chart.getByLabel('分钟明细',{exact:true}).boundingBox();
  const percentages=await chart.locator('.stock-intraday-axis-percent').evaluateAll(labels=>labels.map(label=>{
   const {left,right}=label.getBoundingClientRect();
   return {text:label.textContent,left,right};
  }));
  assert.ok(percentages.some(label=>label.text==='0%')&&percentages.every(label=>label.left>plotBounds.x+plotBounds.width/2&&plotBounds.x+plotBounds.width-label.right>=2&&plotBounds.x+plotBounds.width-label.right<=4&&label.right<detailBounds.x),
   JSON.stringify({width,plotBounds,detailBounds,percentages}));
  assert.equal(await chart.getByLabel('成交量',{exact:true}).getByText('600',{exact:true}).count(),1);
  assert.equal(await chart.getByLabel('分钟明细',{exact:true}).locator('.stock-intraday-detail-row').count(),3);
  assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth),false);
  if(process.argv.includes('--capture-intraday'))await page.screenshot({path:output+'intraday-'+width+'.jpg',type:'jpeg'});
  await page.keyboard.press('Tab');
  for(const control of [current(),chart.getByRole('button',{name:'日K',exact:true}),chart.getByLabel('分钟周期')]){
   await control.focus();
   assertSoftFocus(await focusAppearance(control),width);
  }
  await current().tap();
  await picker.waitFor();
  for(const name of ['盘中','盘前','盘后'])assert.equal(await picker.getByRole('button',{name,exact:true}).isEnabled(),true);
  await picker.getByRole('button',{name:'盘后',exact:true}).tap();
  await picker.waitFor({state:'hidden'});
  assert.match(await chart.locator('.stock-chart-legend[aria-label="走势"]').innerText(),/最新 101.00.*2026-10-20/s);
  await current().tap();
  await picker.getByRole('button',{name:'盘前',exact:true}).tap();
  assert.match(await chart.locator('.stock-chart-legend[aria-label="走势"]').innerText(),/最新 101.00.*2026-10-21/s);
  await current().tap();
  await picker.getByLabel('交易日期').selectOption('2026-10-20');
  assert.match(await chart.locator('.stock-chart-legend[aria-label="走势"]').innerText(),/最新 98.00.*2026-10-20/s);
  const minute=chart.getByLabel('分钟周期');
  assert.equal(await minute.locator('option[value="60"]').isEnabled(),true);
  await minute.selectOption('60');
  await chart.locator('[data-candle]').waitFor();
  await current().tap();
  assert.equal(await picker.count(),0);
  await current().tap();
  await picker.waitFor();
  await page.evaluate(()=>window.dispatchEvent(new Event('nanfeng:android-back',{cancelable:true})));
  await picker.waitFor({state:'hidden'});
  await chart.getByRole('button',{name:'五日',exact:true}).tap();
  const outline=await checkPriceTrend();
  const fiveDaysGrid=await grid();
  const fiveDayQuoteLabels=await page.locator('.stock-overview-metrics dt').allTextContents();
  assert.deepEqual(fiveDayQuoteLabels,['今开','昨收','最高','最低']);
  assert.deepEqual(fiveDaysGrid.vertical,[0,200,400,600,800,1000]);
  assert.deepEqual(await chart.locator('.stock-plot-dates > span').allTextContents(),['10/15','10/16','10/19','10/20','10/21']);
  assert.deepEqual(outline.reduce((counts,[x])=>{counts[Math.floor(x/200)]++;return counts;},[0,0,0,0,0]),[2,3,2,4,1]);
  if(width===413){
   await page.locator('main.workspace-product').evaluate(root=>{root.dataset.skin='dark';});
   await checkPriceTrend();
   await page.reload();
   assert.equal(await chart.getByRole('button',{name:'五日',exact:true}).getAttribute('aria-pressed'),'true','reload should restore the selected period');
   await checkPriceTrend();
   const chartRequests=await page.evaluate(()=>window.chartRequests);
   assert.ok(chartRequests.includes('5d')&&!chartRequests.includes('kday'),'restoring the selection must request five days directly');
   await chart.getByLabel('分钟周期').selectOption('60');
   await chart.locator('[data-candle]').first().waitFor();
   await page.reload();
   assert.equal(await chart.getByLabel('分钟周期').inputValue(),'60','reload should restore the selected minute period');
  }
  intradayChecks.push({width,height,ticks,lineEnd,historical:true,extended:true,minutes:true,priceTrendFill:true,
   fiveDayFill:true,thinAmberAverage:true,intradayGrid,fiveDaysGrid,fiveDayQuoteLabels});
  await context.close();
 }
 const routing=await browser.newContext({viewport:{width:413,height:947},isMobile:true,hasTouch:true});
 const routingPage=await routing.newPage();routingPage.setDefaultTimeout(10000);
 await routingPage.addInitScript(()=>localStorage.setItem('nanfeng.ordinary-watchlist.v1:guest',JSON.stringify({version:1,revision:1,entries:[
  {id:'US:SYNQ:USD:stock',symbol:'SYNQ',name:'返回核对证券',venue:'US',currency:'USD',kind:'stock',changed_ms:1},
  {id:'US:SYNB:USD:stock',symbol:'SYNB',name:'第二只核对证券',venue:'US',currency:'USD',kind:'stock',changed_ms:2},
 ]})));
 await routingPage.goto(`http://127.0.0.1:${server.httpServer.address().port}/design/layout-regression.html`);
 const nav=routingPage.locator('.mobile-bottom-nav');
 await nav.getByRole('button',{name:'自选',exact:true}).click();
 await routingPage.getByRole('button',{name:'查看 SYNQ · 返回核对证券 · US · 股票'}).click();
 const security=routingPage.getByRole('region',{name:'个股概览'});
 const fullPageInsets=[],settingsSwitches=[],settingsCards=[];
 const settingsLayout=panel=>panel.evaluate(element=>{
  const card=element.querySelector('.stock-chart-settings-card');
  const style=getComputedStyle(card),bounds=card.getBoundingClientRect();
  const title=element.querySelector('h2').getBoundingClientRect();
  const groups=[...card.querySelectorAll(':scope > section')].map(section=>{
   const heading=section.querySelector('h3');
   return {heading:heading.textContent,x:heading.getBoundingClientRect().left,
    divider:parseFloat(getComputedStyle(section).borderTopWidth),surface:getComputedStyle(section).backgroundColor,
    rowEdges:[...section.querySelectorAll('.stock-chart-settings-row > span:first-child')].map(label=>label.getBoundingClientRect().left)};
  });
  return {canvas:getComputedStyle(element).backgroundColor,surface:style.backgroundColor,radius:parseFloat(style.borderTopLeftRadius),
   left:bounds.left,right:innerWidth-bounds.right,width:bounds.width,top:bounds.top,titleCenter:title.x+title.width/2,
   overflows:element.scrollWidth>element.clientWidth,groups};
 });
 for(const [width,height] of [[413,947],[320,740],[814,898]]){
  await routingPage.setViewportSize({width,height});
  const bounds=await security.locator('.stock-chart-controls').boundingBox();
  const left=bounds.x,right=width-bounds.x-bounds.width;
  const expected=width<600?6.33:8.41;
  assert.ok(Math.abs(left-expected)<.65&&Math.abs(right-expected)<.65,JSON.stringify({width,left,right,expected}));
  fullPageInsets.push({width,left,right});
  await security.getByRole('button',{name:'K 线指标设置'}).click();
  const settingsPage=routingPage.getByRole('region',{name:'K 线指标设置'});
  const card=await settingsLayout(settingsPage);
  assert.deepEqual(card.groups.map(group=>group.heading),['显示方式','图上标记','主图指标','副图指标']);
  assert.deepEqual(card.groups.map(group=>group.divider),[0,1,1,1]);
  const layoutEvidence=JSON.stringify({width,height,card});
  assert.ok(card.surface==='rgb(255, 255, 255)'&&card.canvas!==card.surface&&card.radius>=20,layoutEvidence);
  assert.ok(card.width>width*.8&&card.left>=15&&Math.abs(card.left-card.right)<1&&Math.abs(card.titleCenter-width/2)<1&&!card.overflows,layoutEvidence);
  const readingEdge=card.groups[0].x;
  assert.ok(card.groups.every(group=>group.surface==='rgba(0, 0, 0, 0)'&&group.x===readingEdge&&group.rowEdges.every(x=>x===readingEdge)),layoutEvidence);
  settingsCards.push({width,height,...card});
  if(process.argv.includes('--capture-settings')){
   await routingPage.screenshot({path:output+'settings-watchlist-'+width+'.jpg',type:'jpeg'});
  }
  const switches=await settingsPage.getByRole('switch').evaluateAll(inputs=>inputs.map(input=>{
   const rect=input.getBoundingClientRect(),style=getComputedStyle(input);
   const before=getComputedStyle(input,'::before'),after=getComputedStyle(input,'::after');
   const hasSeparateTrack=after.content!=='none';
   const track=hasSeparateTrack?before:style,thumb=hasSeparateTrack?after:before;
   const pixels=value=>parseFloat(value);
   return {
    checked:input.checked,disabled:input.disabled,right:rect.right,
    hit:[rect.width,rect.height],track:[pixels(track.width),pixels(track.height)],
    trackLeft:hasSeparateTrack?pixels(track.left):0,trackTop:hasSeparateTrack?pixels(track.top):0,
    thumbLeft:pixels(thumb.left),thumbTop:pixels(thumb.top),
    thumb:[pixels(thumb.width),pixels(thumb.height)],
    radius:pixels(track.borderTopLeftRadius),color:track.backgroundColor,opacity:pixels(style.opacity),
   };
  }));
  const [gaps,trades,averages]=switches;
  assert.equal(switches.length,6);
  for(const sw of switches){
   const [trackWidth,trackHeight]=sw.track,[thumbWidth,thumbHeight]=sw.thumb;
   const diagnostic=JSON.stringify({viewport:width,sw});
   assert.ok(trackWidth>=trackHeight*1.5&&sw.radius>=trackHeight/2,diagnostic);
   assert.ok(Math.abs(sw.thumbTop-sw.trackTop-(trackHeight-thumbHeight)/2)<1,diagnostic);
   const inset=sw.checked?sw.trackLeft+trackWidth-sw.thumbLeft-thumbWidth:sw.thumbLeft-sw.trackLeft;
   assert.ok(inset>=2&&inset<=4,diagnostic);
   assert.ok(sw.hit.every(size=>size>=44)&&Math.abs(sw.right-gaps.right)<1,diagnostic);
  }
  assert.ok(!gaps.checked&&averages.checked&&gaps.color!==averages.color);
  assert.ok(trades.disabled&&!trades.checked&&trades.opacity<gaps.opacity);
  const gapSwitch=settingsPage.getByRole('switch',{name:'K 线缺口'});
  const gapBox=await gapSwitch.boundingBox();
  await routingPage.touchscreen.tap(gapBox.x+gapBox.width/2,gapBox.y+4);
  assert.equal(await gapSwitch.isChecked(),true,'tap above the visible track still toggles the switch');
  await gapSwitch.focus();
  await gapSwitch.press('Space');
  assert.equal(await gapSwitch.isChecked(),false,'the focused switch responds to Space');
  settingsSwitches.push({width,switches});
  await settingsPage.getByRole('button',{name:'返回走势图'}).click();
 }
 await routingPage.setViewportSize({width:413,height:947});
 await security.getByRole('navigation',{name:'证券分类'}).getByRole('button',{name:'研究',exact:true}).click();
 const action=security.getByRole('button',{name:'进入同证券研究'});
 await action.click();
 await routingPage.getByRole('button',{name:'返回个股详情'}).click();
 await action.waitFor();
 await security.getByRole('button',{name:'返回自选列表'}).click();
 await nav.getByRole('button',{name:'研究',exact:true}).click();
 assert.equal(await routingPage.getByRole('button',{name:'返回个股详情'}).count(),0,'ordinary workbench entry must not retain the previous security return link');
 await nav.getByRole('button',{name:'自选',exact:true}).click();
 await routingPage.getByRole('button',{name:'查看 SYNQ · 返回核对证券 · US · 股票'}).click();
 await security.getByRole('navigation',{name:'证券分类'}).getByRole('button',{name:'研究',exact:true}).click();
 await action.click();
 const researchReturn=routingPage.getByRole('button',{name:'返回个股详情'});
 await researchReturn.waitFor();
 const topbar=routingPage.locator('.investment-topbar');
 assert.equal(await nav.isVisible(),true,'entering research from a security must keep the root bottom navigation');
 assert.equal(await topbar.isVisible(),true,'the security return action must not hide the workspace top bar');
 const researchTabs=routingPage.getByRole('navigation',{name:'研究分类'});
 const tabsBox=await researchTabs.boundingBox();
 assert.ok(tabsBox);
 for(const tab of ['估值','机会观察','日志与会议','公司研究']){
  await researchTabs.getByRole('button',{name:tab,exact:true}).click();
  assert.equal(await nav.isVisible(),true,tab);
  assert.equal(await topbar.isVisible(),true,tab);
  assert.equal(await researchReturn.isVisible(),true,'peer research tabs preserve the current security return route');
  const nextTabs=await researchTabs.boundingBox();
  assert.ok(nextTabs&&Math.abs(nextTabs.y-tabsBox.y)<1&&Math.abs(nextTabs.x-tabsBox.x)<1,JSON.stringify({tab,tabsBox,nextTabs}));
 }
 await routingPage.evaluate(()=>localStorage.setItem('nanfeng.display.v1',JSON.stringify({theme:'orange',density:'comfortable',up:'red',skin:'dark'})));
 await routingPage.reload();
 await nav.getByRole('button',{name:'自选',exact:true}).click();
 await routingPage.getByRole('button',{name:'查看 SYNQ · 返回核对证券 · US · 股票'}).click();
 await security.getByRole('button',{name:'K 线指标设置'}).click();
 const darkCard=await settingsLayout(routingPage.getByRole('region',{name:'K 线指标设置'}));
 assert.equal(darkCard.canvas,'rgb(30, 30, 30)');
 assert.equal(darkCard.surface,'rgb(56, 56, 56)');
 assert.equal(darkCard.width,settingsCards[0].width);
 await routingPage.getByRole('button',{name:'返回走势图'}).click();
 await routingPage.keyboard.press('Tab');
 const darkMinute=security.getByLabel('分钟周期');
 await darkMinute.focus();
 const darkFocus=await focusAppearance(darkMinute);
 assertSoftFocus(darkFocus,413);
 await security.getByRole('button',{name:'周K',exact:true}).click();
 await security.getByRole('button',{name:'返回自选列表'}).click();
 await routingPage.getByRole('button',{name:'查看 SYNB · 第二只核对证券 · US · 股票'}).click();
 assert.equal(await security.getByRole('button',{name:'周K',exact:true}).getAttribute('aria-pressed'),'true','switching stocks should preserve the chosen period');
 await routing.close();
 writeFileSync(output+'browser-verification.json',JSON.stringify({passed:receipts.length,failed:0,adjustmentIsolation:true,detailReturnIsolation:true,chartPeriodRestored:true,fullPageInsets,settingsCards,darkCard,darkFocus,settingsSwitches,intradayChecks,firstBarFields,scope:'actual stock chart and security layout, isolated OHLC fixture, browser viewport only; no native device',receipts},null,2));console.log(JSON.stringify({passed:receipts.length,failed:0}));
}
}finally{await browser?.close();await server.close();}
