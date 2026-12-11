import assert from 'node:assert/strict';
import {createRequire} from 'node:module';
import {readFileSync,writeFileSync,mkdirSync} from 'node:fs';
import {createServer} from 'vite';
const require=createRequire(process.env.NANFENG_TEST_PLAYWRIGHT??'C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json'),{chromium}=require('playwright');
const output=process.env.NANFENG_VOLATILITY_FIXTURES??'../../.runtime/volatility-ui/';mkdirSync(output,{recursive:true});
const fixtures=Object.fromEntries(['VIX','VXN'].map(k=>['^'+k,readFileSync(output+k+'.csv','utf8')]));
const entry=`import React from'react';import{createRoot}from'react-dom/client';import{PreviewShell}from'/design/PreviewShell';import{MarketWorkspace}from'/src/MarketWorkspace';window.isTauri=true;window.requests=[];window.fail=false;window.partial=false;window.hold=true;window.pending=[];window.__TAURI_INTERNALS__={invoke:async(command,args)=>{if(command==='plugin:opener|open_url'){window.openedSource=args.url;if(window.openFail)throw Error('来源打开失败');return;}if(command!=='public_market_request')throw Error('禁止私人或写入命令');const r=args.request;window.requests.push(r);if(r.action!=='chart'||!['^VIX','^VXN'].includes(r.symbol))throw Error('非本轮公开数据请求');if(window.hold)await new Promise(resolve=>window.pending.push(resolve));if(window.fail||window.partial&&r.symbol==='^VXN')throw Error('隔离断网');return{body:(${JSON.stringify(fixtures)})[r.symbol],fetchedMs:Date.now()};}};createRoot(document.getElementById('root')).render(<PreviewShell page="market"><MarketWorkspace active readonly/></PreviewShell>);`;
const plugin={name:'volatility-components',configureServer(s){s.middlewares.use(async(req,res,next)=>{if(req.url!=='/volatility-check'){next();return;}res.setHeader('Content-Type','text/html;charset=utf-8');res.end(await s.transformIndexHtml('/volatility-check','<!doctype html><html lang="zh-CN"><head><meta name="viewport" content="width=device-width,initial-scale=1"></head><body><div id="root"></div><script type="module" src="/__volatility_check.tsx"></script></body></html>'));});},resolveId(id){if(id==='/__volatility_check.tsx')return id;},load(id){if(id==='/__volatility_check.tsx')return entry;}};
const eventSlotOnly=process.argv.includes('--event-slot');
const server=await createServer({server:{host:'127.0.0.1',port:0,watch:null,hmr:false},plugins:[plugin]});let browser;const receipts=[];
try{
 await server.listen();const {volatilityEvents,eventGroups,buildVolatilityEvents}=await server.ssrLoadModule('/src/volatilityEvents.ts');
 const {alignVolatility,periodRange}=await server.ssrLoadModule('/src/volatilityHistory.ts');
 const {parseCboeChart}=await server.ssrLoadModule('/src/publicMarket.ts');
 const rows=alignVolatility(...['^VIX','^VXN'].map(symbol=>parseCboeChart(fixtures[symbol],symbol,Date.now(),'5y').dailyHistory));
 const annotationsFor=period=>{const range=periodRange(rows,period);return buildVolatilityEvents(rows).filter(event=>day(event.date)>=range.start&&day(event.date)<=range.end);};
 const day=s=>Date.parse(s+'T00:00:00Z')/86400000;
 const allow=JSON.parse(readFileSync('src-tauri/capabilities/default.json','utf8')).permissions.find(p=>p.identifier==='opener:allow-open-url').allow.map(x=>x.url);assert.ok(annotationsFor('全部').every(e=>allow.some(url=>new RegExp('^'+url.replace(/[.?]/g,'\\$&')+'$').test(e.url))));assert.equal(new Set(volatilityEvents.map(e=>e.id)).size,volatilityEvents.length);
 const range={start:day('2020-01-01'),end:day('2025-01-01')};for(const width of [180,300,760]){const g=eventGroups(range,width);assert.equal(g.flatMap(x=>x.events).length,volatilityEvents.filter(event=>day(event.date)>=range.start&&day(event.date)<=range.end).length);assert.ok(g.every(x=>x.x>=22&&x.x<=width-22));for(let i=1;i<g.length;i++)assert.ok(g[i].x-g[i-1].x>=48)}
 assert.equal(eventGroups({start:day('2024-07-31'),end:day('2024-08-01')},300)[0].events[0].id,'boj-20240731');assert.equal(eventGroups({start:day('2026-01-01'),end:day('2026-02-01')},300).length,0);
 browser=await chromium.launch({headless:true,executablePath:process.env.NANFENG_TEST_CHROME??'C:/Program Files/Google/Chrome/Application/chrome.exe'});
 const viewports=[['inner',814,898],['outer',413,947]];
 if(eventSlotOnly)viewports.push(['narrow',320,740]);
 for(const [screen,width,height] of viewports){
  const page=await browser.newPage({viewport:{width,height},isMobile:true,hasTouch:true}),errors=[];page.setDefaultTimeout(12000);page.on('pageerror',e=>errors.push(e.message));
  await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/volatility-check`);
  if(eventSlotOnly)await page.waitForFunction(()=>window.pending?.length===2);
  else {
   await page.getByText('正在读取波动历史',{exact:true}).waitFor();
   assert.equal(await page.locator('.vol-value').allTextContents().then(x=>x.join('')),'——','loading never flashes example values');
  }
  await page.evaluate(()=>{window.hold=false;window.pending.forEach(fn=>fn());});await page.locator('.vol-line-vix').first().waitFor();
  for(const [symbol,stroke,marker] of [['vix','#ef6052','rgb(239, 96, 82)'],['vxn','#1394cf','rgb(19, 148, 207)']]){
   const line=page.locator(`.vol-line-${symbol}`).first();
   const spark=page.locator(`.vol-quote.vol-${symbol} .vol-spark path`).first();
   assert.equal(await line.getAttribute('stroke'),stroke);
   assert.equal(await line.getAttribute('stroke-width'),'0.8');
   assert.equal(await spark.getAttribute('stroke'),stroke);
   assert.equal(await spark.getAttribute('stroke-width'),'0.75');
   const legendMarker=page.getByRole('button',{name:new RegExp(`^${symbol.toUpperCase()}（`)}).locator('i');
   assert.equal(await legendMarker.evaluate(element=>getComputedStyle(element).backgroundColor),marker);
   assert.equal(await page.locator(`.vol-navigator path[stroke="${stroke}"]`).first().getAttribute('stroke-width'),'0.45');
  }
  const fillToggle=page.getByLabel('显示填充区域',{exact:true});
  await fillToggle.uncheck();
  assert.equal(await page.locator('.vol-area').count(),0);
  await fillToggle.check();
  const blueToggle=page.getByRole('button',{name:'VXN（纳斯达克100）',exact:true});
  await blueToggle.click();
  assert.ok(await page.locator('.vol-area').evaluate(canvas=>{
   const pixels=canvas.getContext('2d').getImageData(0,0,canvas.width,canvas.height).data;
   return pixels.some((value,index)=>index%4===3&&value>0)&&
    pixels.every((value,index)=>index%4!==3||value===0||pixels[index-3]>200);
  }),'hiding VXN removes its contribution to the painted fill');
  await blueToggle.click();
  const controls=page.locator('.vol-controls');
  assert.deepEqual(await controls.locator(':scope > *').allTextContents(),['显示填充区域','显示事件标注','技术指标']);
  const positionsInRow=await controls.locator(':scope > *').evaluateAll(elements=>elements.map(element=>{
   const {left,right,top,height}=element.getBoundingClientRect();
   return {left,right,center:top+height/2};
  }));
  assert.ok(positionsInRow.every(({center})=>Math.abs(center-positionsInRow[0].center)<1),`${width}px: all three controls stay on one row: ${JSON.stringify(positionsInRow)}`);
  assert.ok(positionsInRow.every(({left},i)=>i===0||left>=positionsInRow[i-1].right),'controls do not overlap');

  const technicalButton=controls.getByRole('button',{name:'技术指标',exact:true});
  const technicalDialog=page.getByRole('dialog',{name:'技术指标',exact:true});
  assert.equal(await page.locator('.vol-ma').count(),0);
  await technicalButton.click();
  const averageToggle=technicalDialog.getByLabel('显示 SMA20 移动平均线',{exact:true});
  await averageToggle.check();
  assert.equal(await page.locator('.vol-ma').first().getAttribute('stroke-width'),'0.6');
  await averageToggle.uncheck();
  assert.equal(await page.locator('.vol-ma').count(),0);
  await page.keyboard.press('Escape');
  await technicalDialog.waitFor({state:'detached'});
  assert.equal(await technicalButton.evaluate(button=>document.activeElement===button),true);
  const periods=page.getByRole('navigation',{name:'波动趋势期间',exact:true}),plot=page.locator('.vol-plot');
  const eventSlotLayout=()=>page.locator('.volatility-panel').evaluate(panel=>{
   const plot=panel.querySelector('.vol-chart').getBoundingClientRect();
   const navigator=panel.querySelector('.vol-navigator').getBoundingClientRect();
   const controls=panel.querySelector('.vol-controls').getBoundingClientRect();
   return {plotHeight:plot.height,navigatorTop:navigator.top-plot.bottom,controlsTop:controls.top-plot.bottom};
  });
  const annotationToggle=page.getByLabel('显示事件标注',{exact:true});
  const eventMarkers=page.locator('.vol-event-marker');
  assert.ok(await eventMarkers.count()>0,'five-year range has historical annotations');
  const visibleLayout=await eventSlotLayout();
  await annotationToggle.uncheck();
  assert.equal(await eventMarkers.count(),0);
  assert.equal(await page.locator('.vol-event-line').count(),0);
  assert.deepEqual(await eventSlotLayout(),visibleLayout,'hiding labels preserves the plot, navigator and control spacing');
  await annotationToggle.check();
  assert.deepEqual(await eventSlotLayout(),visibleLayout,'showing labels again preserves the reserved space');
  if(eventSlotOnly){
   const fiveYearVxnSegments=await page.locator('.vol-line-vxn').count();
   for(const period of ['1M','全部']){
    await periods.getByRole('button',{name:period,exact:true}).click();
    await annotationToggle.uncheck();
    assert.deepEqual(await eventSlotLayout(),visibleLayout,'the annotation space is independent of the visible date range');
    await annotationToggle.check();
    assert.deepEqual(await eventSlotLayout(),visibleLayout,'ranges with different event counts keep the same annotation space');
   }
   const fullVxnSegments=await page.locator('.vol-line-vxn').count();
   const assertPlotEdges=async selection=>{
    for(const symbol of ['vix','vxn']){
     const lines=await page.locator(`.vol-line-${symbol}`).evaluateAll(paths=>paths.map(path=>path.getAttribute('d')));
     assert.match(lines[0],/^M0\.00,/, `${selection} ${symbol} line reaches the left grid edge`);
     assert.match(lines.at(-1),/ L1000\.00,[\d.-]+$/, `${selection} ${symbol} line reaches the right grid edge`);

    }
    const reachesBothEdges=await page.locator('.vol-area').evaluate(canvas=>{
     const context=canvas.getContext('2d');
     return [0,canvas.width-1].every(x=>context.getImageData(x,0,1,canvas.height).data.some((value,i)=>i%4===3&&value>0));
    });
    assert.ok(reachesBothEdges,`${selection} fill reaches both grid edges`);
   };
   for(const period of ['3Y','1M','3M','6M','1Y','5Y','10Y','全部']){
    await periods.getByRole('button',{name:period,exact:true}).click();
    await assertPlotEdges(period);
   }
   await periods.getByRole('button',{name:'1M',exact:true}).click();
   await plot.focus();
   await plot.press('+');
   await page.waitForFunction(()=>!document.querySelector('.vol-periods [aria-pressed=true]'));
   await assertPlotEdges('custom zoom');
   const zoomedRange=await page.locator('.vol-nav-selection').getAttribute('aria-label');
   await plot.press('Shift+ArrowLeft');
   await page.waitForFunction(previous=>document.querySelector('.vol-nav-selection')?.getAttribute('aria-label')!==previous,zoomedRange);
   await assertPlotEdges('custom pan');
   const fillDepthChecks=[];
   if(screen==='inner'){
    const svg=plot.locator(':scope > svg');
    for(const period of ['1M','3M','6M','1Y','3Y','5Y','10Y','全部']){
     await periods.getByRole('button',{name:period,exact:true}).click();
     for(const [symbol,other,channel,color,expected] of [['vix','vxn',2,82,.07275],['vxn','vix',0,19,.0958]]){
      const legend=page.getByRole('navigation',{name:'波动序列',exact:true});
      const toggle=key=>legend.getByRole('button',{name:new RegExp(`^${key.toUpperCase()}（`)});
      if(await toggle(symbol).getAttribute('aria-pressed')==='false')await toggle(symbol).click();
      if(await toggle(other).getAttribute('aria-pressed')==='true')await toggle(other).click();
      const locations=await svg.evaluate((node,key)=>{
       const segments=[...node.querySelectorAll(`.vol-line-${key}`)].map(path=>
        [...path.getAttribute('d').matchAll(/[ML]([\d.-]+),([\d.-]+)/g)].map(match=>[Number(match[1]),Number(match[2])]));
       const width=node.getBoundingClientRect().width;
       const yAt=x=>{
        for(const points of segments){
         const right=points.findIndex(point=>point[0]>=x);
         if(right<1)continue;
         const [a,b]=points.slice(right-1,right+1);
         return a[1]+(b[1]-a[1])*(x-a[0])/(b[0]-a[0]);
        }
       };
       return [.17,.365,.64,.825].map(target=>{
        const center=Math.floor(width*target);
        let sample;
        for(let pixel=center-12;pixel<=center+12;pixel++){
         const x=(pixel+.5)/width;
         const levels=[-1,-.5,0,.5,1].map(offset=>yAt((x+offset/width)*1000));
         if(levels.some(value=>value===undefined))continue;
         const slope=Math.max(...levels)-Math.min(...levels);
         if(!sample||slope<sample.slope)sample={x,y:levels[2],slope};
        }
        if(!sample)throw Error("No continuous fill near sample position");
        return [sample.x,(sample.y+(260-sample.y)*.1)/260];
       });
      },symbol);
      assert.equal(locations.length,4);
      await svg.evaluate(node=>node.scrollIntoView({block:'center'}));
      await fillToggle.uncheck();
      const bare=await svg.screenshot({scale:'css'});
      await fillToggle.check();
      const painted=await svg.screenshot({scale:'css'});
      const strengths=await page.evaluate(async ({images,locations,channel,color})=>{
       const pixels=await Promise.all(images.map(async data=>{
        const image=new Image();image.src='data:image/png;base64,'+data;await image.decode();
        const canvas=document.createElement('canvas');canvas.width=image.width;canvas.height=image.height;
        const context=canvas.getContext('2d');context.drawImage(image,0,0);
        return locations.map(([x,y])=>context.getImageData(Math.floor(x*image.width),Math.floor(y*image.height),1,1).data[channel]);
       }));
       return pixels[0].map((base,i)=>(base-pixels[1][i])/(base-color));
      },{images:[bare,painted].map(data=>data.toString('base64')),locations,channel,color});
      fillDepthChecks.push({period,symbol,actual:strengths.map(value=>Number(value.toFixed(3)))});
      assert.ok(strengths.every(value=>Math.abs(value-expected)<.018),`${period} ${symbol} local fill opacity: ${strengths}`);
     }
    }
   }
   if(screen==='narrow'){
    await page.addStyleTag({content:'.volatility-panel{font-size:20px}.volatility-panel button,.vol-controls{font-size:1em!important}'});
    const allControlsFit=await controls.evaluate(row=>{
     const bounds=row.getBoundingClientRect();
     return [...row.children].every(child=>{
      const rect=child.getBoundingClientRect();
      return rect.left>=bounds.left&&rect.right<=bounds.right+1;
     });
    });
    assert.ok(allControlsFit,'enlarged text keeps all controls inside the panel');
   }
   assert.deepEqual(errors,[]);
   receipts.push({screen,viewport:{width,height},eventSlotLayout:visibleLayout,controlsOnOneRow:true,largeTextControlsFit:screen==='narrow'?true:undefined,technicalDialogAndFocus:true,vxnFillOpacity:.13,presetAndCustomEdges:true,fillDepthChecks,reservedAcrossTogglesAndPeriods:true,fiveYearVxnSegments,fullVxnSegments});
   await page.close();
   continue;
  }
  assert.deepEqual(await page.getByRole('navigation',{name:'市场分类',exact:true}).getByRole('button').allTextContents(),['波动环境','事件','观察与信息源'],'only approved differentiated market entrances remain');
  assert.equal(await page.locator('.market-overview-view,.market-risk-view').count(),0,'removed pages are not mounted');
  assert.deepEqual(await periods.locator('button').allTextContents(),['1M','3M','6M','1Y','3Y','5Y','10Y','全部']);assert.equal(await periods.getByRole('button',{name:'5Y',exact:true}).getAttribute('aria-pressed'),'true');
  await page.waitForTimeout(200);
  const selectedColor=await periods.getByRole('button',{name:'5Y',exact:true}).evaluate(e=>getComputedStyle(e).backgroundColor);assert.equal(selectedColor,'rgb(233, 233, 233)');assert.equal(await periods.getByRole('button',{name:'5Y',exact:true}).evaluate(e=>getComputedStyle(e).color),'rgb(185, 80, 10)');const sizes=await periods.locator('button').evaluateAll(es=>es.map(e=>({w:e.getBoundingClientRect().width,h:e.getBoundingClientRect().height,shadow:getComputedStyle(e).boxShadow})));assert.ok(Math.max(...sizes.map(s=>s.w))-Math.min(...sizes.map(s=>s.w))<1);assert.ok(sizes.every(s=>s.shadow==='none'));
  assert.deepEqual(await page.locator('.vol-value').allTextContents(),['19.03','28.72']);assert.ok((await page.locator('.vol-statistics').textContent()).includes('9.69'));assert.ok((await page.locator('.vol-statistics').textContent()).includes('+50.9%'));
  const structure=await page.locator('.volatility-panel').evaluate(e=>({cards:[...e.querySelectorAll('.vol-quote')].map(e=>{const r=e.getBoundingClientRect();return{x:r.x,y:r.y,w:r.width,h:r.height}}),statistics:[...e.querySelectorAll('.vol-statistics article')].map(e=>{const r=e.getBoundingClientRect();return {x:r.x,y:r.y,w:r.width}}),overflow:document.documentElement.scrollWidth>innerWidth,panel:e.getBoundingClientRect().width}));
  assert.equal(structure.overflow,false);assert.equal(structure.cards[0].y,structure.cards[1].y);if(screen==='inner')assert.ok(structure.statistics.every(e=>e.y===structure.statistics[0].y),'inner screen four statistics in one row');else assert.equal(structure.statistics[0].y,structure.statistics[1].y);
  if(process.argv.includes('--period-controls')){await periods.getByRole('button',{name:'3Y',exact:true}).click();assert.equal(await periods.getByRole('button',{name:'3Y',exact:true}).getAttribute('aria-pressed'),'true');await periods.getByRole('button',{name:'5Y',exact:true}).click();if(!process.env.NANFENG_TEST_SKIP_IMAGES)await page.screenshot({path:output+screen+'-periods.png'});receipts.push({screen,periods:true,readableSelection:true,equalWidth:true});await page.close();continue;}
  // Same real records as the reference; no screenshot numbers or generated waveforms injected.
  await plot.scrollIntoViewIfNeeded();await plot.focus();await page.keyboard.press('End');await page.locator('.vol-tooltip').waitFor();assert.ok((await page.locator('.vol-tooltip').textContent()).includes('2026-10-22'));
  if(!process.env.NANFENG_TEST_SKIP_IMAGES)await page.screenshot({path:output+screen+'.png',fullPage:false});
  await page.locator('.investment-main').evaluate(e=>e.scrollTop=e.scrollHeight);
  const dockTop=(await page.locator('.mobile-bottom-nav').boundingBox()).y,statisticsBox=await page.locator('.vol-statistics').boundingBox();assert.ok(statisticsBox.y+statisticsBox.height<dockTop,'all four statistics remain reachable above dock at scroll end');
  if(!process.env.NANFENG_TEST_SKIP_IMAGES)await page.screenshot({path:output+screen+'-statistics.png',fullPage:false});
  await plot.scrollIntoViewIfNeeded();await plot.focus();
  await page.keyboard.press('ArrowLeft');assert.ok(!(await page.locator('.vol-tooltip').textContent()).includes('2026-10-22'),'keyboard reads preceding original record');
  const requestsBeforePeriods=await page.evaluate(()=>window.requests.length);
  for(const period of ['10Y','全部','1M','3M','6M','1Y','3Y','5Y']){await periods.getByRole('button',{name:period,exact:true}).click();assert.equal(await periods.getByRole('button',{name:period,exact:true}).getAttribute('aria-pressed'),'true');}
  assert.equal(await page.evaluate(()=>window.requests.length),requestsBeforePeriods,'local periods do not refetch');
  await periods.getByRole('button',{name:'全部',exact:true}).click();const start=page.getByRole('slider',{name:'历史范围起点'}),end=page.getByRole('slider',{name:'历史范围终点'});
  assert.equal(await start.getAttribute('aria-valuetext'),'2009-09-14');assert.equal(await end.getAttribute('aria-valuetext'),'2026-10-22');
  await start.focus();await page.keyboard.press('ArrowRight');await page.waitForFunction(()=>document.querySelector('[aria-label="历史范围起点"]').getAttribute('aria-valuetext')!=='2009-09-14');
  await periods.getByRole('button',{name:'5Y',exact:true}).click();await end.evaluate(e=>e.scrollIntoView({block:"center"}));let box=await end.boundingBox(),before=await end.getAttribute('aria-valuenow');await page.mouse.move(box.x+box.width/2,box.y+box.height/2);await page.mouse.down();await page.mouse.move(box.x+box.width/2-30,box.y+box.height/2,{steps:8});await page.mouse.up();await page.waitForTimeout(50);assert.ok(Number(await end.getAttribute('aria-valuenow'))<Number(before),'navigator right handle changes main range');
  const selection=page.locator('.vol-nav-selection');box=await selection.boundingBox();before=await start.getAttribute('aria-valuenow');await page.mouse.move(box.x+box.width/2,box.y+box.height/2);await page.mouse.down();await page.mouse.move(box.x+box.width/2-20,box.y+box.height/2,{steps:6});await page.mouse.up();await page.waitForTimeout(50);assert.ok(Number(await start.getAttribute('aria-valuenow'))<Number(before),'navigator selection pans');
  await periods.getByRole('button',{name:'5Y',exact:true}).click();await plot.scrollIntoViewIfNeeded();await plot.focus();before=await start.getAttribute('aria-valuenow');await page.keyboard.press('+');await page.waitForTimeout(40);assert.ok(Number(await start.getAttribute('aria-valuenow'))>Number(before),'main zoom synchronizes navigator');
  await periods.getByRole('button',{name:'5Y',exact:true}).click();await plot.scrollIntoViewIfNeeded();box=await plot.boundingBox();const cdp=await page.context().newCDPSession(page),x=box.x+box.width*.6,y=box.y+box.height*.7;
  const scroll=await page.locator('.investment-main').evaluate(e=>e.scrollTop);
  await cdp.send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[{x,y,id:1}]});await page.waitForTimeout(420);await cdp.send('Input.dispatchTouchEvent',{type:'touchMove',touchPoints:[{x:x-25,y:y+2,id:1}]});await cdp.send('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[]});
  assert.ok(await page.locator('.vol-tooltip').isVisible(),'real touch long press inspects');assert.ok(Math.abs((await page.locator('.investment-main').evaluate(e=>e.scrollTop))-scroll)<2,'long press drag does not scroll page');
  await periods.getByRole('button',{name:'5Y',exact:true}).click();await plot.scrollIntoViewIfNeeded();box=await plot.boundingBox();const touchY=box.y+box.height*.65,touchX=box.x+box.width*.5;
  before=await start.getAttribute('aria-valuenow');await cdp.send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[{x:touchX-40,y:touchY,id:1},{x:touchX+40,y:touchY,id:2}]});await cdp.send('Input.dispatchTouchEvent',{type:'touchMove',touchPoints:[{x:touchX-70,y:touchY,id:1},{x:touchX+70,y:touchY,id:2}]});await cdp.send('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[]});await page.waitForTimeout(50);assert.ok(Number(await start.getAttribute('aria-valuenow'))>Number(before),'two-finger main zoom synchronizes navigator');
  await periods.getByRole('button',{name:'5Y',exact:true}).click();await plot.scrollIntoViewIfNeeded();box=await plot.boundingBox();before=await start.getAttribute('aria-valuenow');await page.mouse.move(box.x+box.width*.5,box.y+box.height*.5);await page.keyboard.down('Shift');await page.mouse.down();await page.mouse.move(box.x+box.width*.6,box.y+box.height*.5,{steps:5});await page.mouse.up();await page.keyboard.up('Shift');await page.waitForTimeout(50);assert.ok(Number(await start.getAttribute('aria-valuenow'))<Number(before),'main pan synchronizes navigator');
  await periods.getByRole('button',{name:'5Y',exact:true}).click();await start.evaluate(e=>e.scrollIntoView({block:"center"}));box=await start.boundingBox();before=await start.getAttribute('aria-valuenow');await page.mouse.move(box.x+box.width/2,box.y+box.height/2);await page.mouse.down();await page.mouse.move(box.x+box.width/2+30,box.y+box.height/2,{steps:6});await page.mouse.up();await page.waitForTimeout(50);assert.ok(Number(await start.getAttribute('aria-valuenow'))>Number(before),'navigator left handle changes main range');
  // Query a known original date; source values differ from the illustrative screenshot.
  await periods.getByRole('button',{name:'5Y',exact:true}).click();await plot.scrollIntoViewIfNeeded();box=await plot.boundingBox();const begin=Number(await start.getAttribute('aria-valuenow')),finish=Number(await end.getAttribute('aria-valuenow')),known=Date.parse('2024-08-05T00:00:00Z')/86400000;
  await page.mouse.move(box.x+box.width*(known+.2-begin)/(finish-begin),box.y+box.height*.4);assert.ok((await page.locator('.vol-tooltip').textContent()).includes('2024-08-05'));assert.ok((await page.locator('.vol-tooltip').textContent()).includes('38.57'));assert.ok((await page.locator('.vol-tooltip').textContent()).includes('35.10'));
  const fill=page.getByLabel('显示填充区域',{exact:true});assert.equal(await fill.isChecked(),true);await fill.uncheck();assert.equal(await page.locator('.vol-area').count(),0);await fill.check();
  const events=page.getByLabel('显示事件标注',{exact:true});assert.equal(await events.isDisabled(),false);assert.equal(await events.isChecked(),true);
  assert.equal(await page.locator('.vol-event-line').count(),annotationsFor('5Y').length);const markers=page.locator('.vol-event-marker');assert.ok(await markers.count()>0);
  const positions=await markers.evaluateAll(nodes=>nodes.map(n=>{const r=n.getBoundingClientRect();return{x:r.x,y:r.y,width:r.width,height:r.height}}));for(let i=1;i<positions.length;i++)assert.ok(positions[i].x-positions[i-1].x>=44,'event touch targets do not overlap');
  await markers.first().click();const eventDialog=page.getByRole('dialog',{name:'历史事件',exact:true});await eventDialog.waitFor();
  assert.ok(await eventDialog.locator('article>p').first().isVisible());
  assert.equal(await eventDialog.locator('article').first().getByRole('link').innerText(),'来源');
  const close=eventDialog.getByRole('button',{name:'关闭历史事件'});assert.equal(await close.innerText(),'');assert.equal(await close.locator('[data-icon="close"]').count(),1);
  const openedLink=await eventDialog.getByRole('link').first().getAttribute('href');assert.ok(annotationsFor('5Y').some(event=>event.url===openedLink));
  await eventDialog.getByRole('link').first().click();assert.equal(await page.evaluate(()=>window.openedSource),await eventDialog.getByRole('link').first().getAttribute('href'));
  await page.evaluate(()=>window.openFail=true);await eventDialog.getByRole('link').first().click();await eventDialog.getByRole('alert').waitFor();await page.evaluate(()=>window.openFail=false);await eventDialog.getByRole('link').first().click();await eventDialog.getByRole('alert').waitFor({state:'detached'});
  if(!process.env.NANFENG_TEST_SKIP_IMAGES)await page.screenshot({path:output+screen+'-event.png'});await page.keyboard.press('Escape');assert.equal(await eventDialog.count(),0);assert.equal(await markers.first().evaluate(e=>e===document.activeElement),true);
  await events.uncheck();assert.equal(await markers.count(),0);assert.equal(await page.locator('.vol-event-line').count(),0);await events.check();
  await periods.getByRole('button',{name:'1M',exact:true}).click();assert.equal(await page.locator('.vol-event-line').count(),annotationsFor('1M').length);
  await periods.getByRole('button',{name:'全部',exact:true}).click();assert.equal(await page.locator('.vol-event-line').count(),annotationsFor('全部').length);assert.ok(await markers.count()<annotationsFor('全部').length,'dense historical events cluster');
  assert.equal(await page.locator('[data-event-date="2020-03-15"]').count(),1,'Sunday event retains its actual date');
  await periods.getByRole('button',{name:'5Y',exact:true}).click();assert.equal(await page.locator('.vol-event-line').count(),annotationsFor('5Y').length);
  assert.equal(await periods.getByRole('button',{name:'5Y',exact:true}).evaluate(e=>getComputedStyle(e).borderRadius),'9px');
  const legend=page.getByRole('navigation',{name:'波动序列',exact:true});await legend.getByRole('button').first().click();assert.equal(await page.locator('.vol-line-vix').count(),0);await legend.getByRole('button').last().click();assert.ok(await page.locator('.vol-line-vxn').count()>0,'cannot hide both');await legend.getByRole('button').first().click();
  await page.getByRole('button',{name:'波动率说明与数据口径',exact:true}).click();await page.getByText(/源文件仅提供交易日/).waitFor();await page.getByRole('button',{name:'原始数据与口径',exact:true}).click();await page.locator('.market-source-detail').waitFor();await page.getByRole('button',{name:'返回上一页',exact:true}).click();await plot.waitFor();assert.equal(await periods.getByRole('button',{name:'5Y',exact:true}).getAttribute('aria-pressed'),'true');
  await page.evaluate(()=>{window.fail=true;const realNow=Date.now.bind(Date);Date.now=()=>realNow()+16*60*1000;window.dispatchEvent(new Event('online'));});await page.getByText(/保留上次收盘数据/).waitFor();assert.deepEqual(await page.locator('.vol-value').allTextContents(),['19.03','28.72']);await page.evaluate(()=>window.fail=false);await page.getByRole('button',{name:'重新读取',exact:true}).click();await page.locator('.vol-notice').waitFor({state:'detached'});
  // Width and enlarged-font adaptation must retain the active range and every control.
  await periods.getByRole('button',{name:'3Y',exact:true}).click();await page.setViewportSize({width:screen==='inner'?413:814,height});assert.equal(await periods.getByRole('button',{name:'3Y',exact:true}).getAttribute('aria-pressed'),'true');
  await page.setViewportSize({width:320,height:740});await page.addStyleTag({content:'.volatility-panel{font-size:20px}.volatility-panel button,.vol-controls,.vol-quote header>span:last-child{font-size:1em!important}'});assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth),false,'split view and enlarged font do not overflow');assert.equal(await periods.getByRole('button').count(),8);
  assert.deepEqual(errors,[]);
  receipts.push({screen,viewport:{width,height},structure,eventSlotLayout:visibleLayout,marketEntrancesReduced:true,eightPeriods:true,defaultFiveYearsNeutralOrange:true,realOfficialDailyFixture:true,originalPointRead:true,navigatorHandleAndPan:true,mainZoomSync:true,touchPinchAndMainPan:true,twoHandleDrags:true,knownDateOriginalValues:true,touchLongPress:true,fillAndSma:true,eventRangeToggleClusterSources:true,technicalDialogAndFocus:true,legendGuard:true,sourceReturn:true,cacheAndRetry:true,resizeState:true,largeFontNoOverflow:true,statisticsReachableAboveDock:true,pageErrors:errors});await page.close();
 }
 // Single-source and empty failures are distinct states without invented comparison values.
 for(const mode of eventSlotOnly?[]:['partial','fail']){const page=await browser.newPage();await page.addInitScript(m=>window.initialFailureMode=m,mode);await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/volatility-check`);await page.waitForFunction(()=>window.pending?.length===2);await page.evaluate(m=>{window.hold=false;window[m]=true;window.pending.forEach(fn=>fn());},mode);await page.getByRole('button',{name:'重新读取',exact:true}).waitFor();assert.equal(await page.locator('.vol-statistics article').first().locator('strong').textContent(),'—');assert.equal(await page.locator('.vol-value').last().textContent(),'—');if(mode==='partial')assert.equal(await page.locator('.vol-value').first().textContent(),'19.03');else assert.equal(await page.locator('.vol-line-vix').count(),0);receipts.push({mode,honestMissingValues:true});await page.close();}
 const reportPath=output+(eventSlotOnly?'event-slot-verification.json':process.argv.includes('--period-controls')?'period-controls-verification.json':'browser-verification.json');
 writeFileSync(reportPath,JSON.stringify({passed:receipts.length,failed:0,receipts,scope:'real MarketWorkspace with frozen official public CSV through isolated transport; browser viewport checks, not Android or native proof'},null,2));
 console.log(JSON.stringify({passed:receipts.length,failed:0,receipts:reportPath}));
}finally{await browser?.close();await server.close();}
