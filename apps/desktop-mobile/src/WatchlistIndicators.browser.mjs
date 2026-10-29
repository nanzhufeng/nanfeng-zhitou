import assert from 'node:assert/strict';
import {writeFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {createServer} from 'vite';
const require=createRequire('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json'),{chromium}=require('playwright');
const entries=Array.from({length:16},(_,i)=>({id:`US:READ${i}:USD:${i===15?'etf':'stock'}`,symbol:`READ${i}`,name:`指标核对${i}`,venue:'US',currency:'USD',kind:i===15?'etf':'stock',changed_ms:i+1})),saved={version:1,revision:16,entries};
const server=await createServer({server:{host:'127.0.0.1',port:0,watch:null,hmr:false}});let browser;const receipts=[],out='../../.runtime/ui-implementation-20261014/';
try{
 await server.listen();browser=await chromium.launch({headless:true,executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe'});
 for(const [screen,width,height] of [['reference',1306,1205],['inner',857,885],['outer',435,945],['narrow',320,732]]){
  const page=await browser.newPage({viewport:{width,height}}),errors=[];page.setDefaultTimeout(10000);page.on('pageerror',e=>errors.push(e.message));await page.addInitScript(value=>localStorage.setItem('nanfeng.ordinary-watchlist.v1:guest',JSON.stringify(value)),saved);
  await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/design/layout-regression.html`);await page.locator('.mobile-bottom-nav button[aria-label="自选"]').click();
  const main=page.locator('.investment-main');
  assert.equal(await page.getByRole('navigation',{name:'自选类别',exact:true}).count(),0);
  assert.equal(await page.getByRole('navigation',{name:'自选指标',exact:true}).count(),0);
  assert.deepEqual(await page.getByRole('navigation',{name:'自选市场',exact:true}).locator('button').allTextContents(),['全部','港股','美股','A股']);
  const root=page.locator('.watchlist-confirmed-page');await root.locator('.watchlist-quote-row').last().waitFor();
  const geometry=await root.boundingBox();assert.equal(await root.locator('.watchlist-quote-row').count(),16,'both stocks and funds stay available');
  if(width<=600)assert.ok((await root.locator('.watchlist-toolbar-actions > button,.watchlist-notes-entry').evaluateAll(es=>es.map(e=>e.getBoundingClientRect().height))).every(h=>h>=44));
  for(const [metric,content] of [['盈利预期','.earnings-confirmed-view'],['每股现金质量','.cash-quality-confirmed-view'],['综合复核','[aria-label="综合复核资料"]']]){
   const row=root.locator('.watchlist-quote-row').nth(13);await row.scrollIntoViewIfNeeded();await row.evaluate(e=>e.addEventListener('click',()=>{window.indicatorScroll=document.querySelector('.investment-main').scrollTop},{once:true,capture:true}));await row.click();
   const origin=await page.evaluate(()=>window.indicatorScroll),detail=page.getByRole('region',{name:'个股概览',exact:true});await detail.waitFor();
   assert.match(await detail.locator('h1').innerText(),/指标核对13/);assert.equal(await main.evaluate(e=>e.scrollTop),0);
   assert.equal(await detail.locator('.stock-overview-confirmed').count(),1,'quote overview opens for the chosen security');
   await detail.getByRole('navigation',{name:'证券分类',exact:true}).getByRole('button',{name:'财务',exact:true}).click();
   const financial=detail.getByRole('navigation',{name:'公司指标',exact:true});await financial.getByRole('button',{name:metric,exact:true}).click();await detail.locator(content).waitFor();
   assert.equal(await financial.locator('[aria-pressed=true]').textContent(),metric);
   assert.equal(await detail.getByRole('navigation',{name:'证券分类',exact:true}).getByRole('button',{name:'财务',exact:true}).getAttribute('aria-pressed'),'true');
   if(metric==='综合复核'){assert.match(await detail.getByRole('region',{name:'综合复核资料'}).innerText(),/风险资料/);const fields=await detail.locator('.workspace-record-fields').first().evaluate(e=>({columns:getComputedStyle(e).gridTemplateColumns.split(' ').length,childDisplay:getComputedStyle(e.firstElementChild).display}));assert.equal(fields.columns,width>600?2:1);assert.equal(fields.childDisplay,'block');}
   await page.screenshot({path:out+`watchlist-indicator-detail-${metric==='盈利预期'?'earnings':metric==='每股现金质量'?'cash':'review'}-${screen}.png`});
   await detail.locator('.security-back').click();await row.waitFor();const restored=await main.evaluate(e=>e.scrollTop);assert.ok(Math.abs(restored-origin)<=1,`${screen}/${metric} ${origin}->${restored}`);assert.equal(await row.evaluate(e=>document.activeElement===e),true);
   assert.equal(await page.getByRole('navigation',{name:'自选指标',exact:true}).count(),0);
   assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth),false);receipts.push({screen,metric,origin,restored,matchedDetail:true,mainEntrancesRemoved:true});
  }
  await root.locator('.watchlist-quote-row').last().click();const fund=page.getByRole('region',{name:'个股概览',exact:true});await fund.waitFor();assert.match(await fund.locator('h1').innerText(),/指标核对15/);await fund.locator('.security-back').click();
  assert.deepEqual(await page.evaluate(()=>JSON.parse(localStorage.getItem('nanfeng.ordinary-watchlist.v1:guest'))),saved);assert.deepEqual(errors,[]);await page.close();
 }
 writeFileSync(out+'watchlist-indicators-browser.json',JSON.stringify(receipts,null,2));console.log(JSON.stringify({flows:receipts.length,viewports:4,correctTargets:true,sourcePreserved:true,stockAndFundRecordsPreserved:true,mainEntrancesRemoved:true}));
}finally{await browser?.close();await server.close()}
