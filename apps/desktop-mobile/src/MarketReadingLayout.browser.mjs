import assert from 'node:assert/strict';
import {writeFileSync} from 'node:fs';
import {createServer} from 'vite';
import {createRequire} from 'node:module';
const require=createRequire('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json'),{chromium}=require('playwright');
const server=await createServer({server:{host:'127.0.0.1',port:0,watch:null,hmr:false}});let browser;
const output='../../.runtime/ui-implementation-20261014/',receipts=[];
try{
 await server.listen();browser=await chromium.launch({headless:true,executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe'});
 for(const [screen,width,height] of [['inner',857,885],['outer',435,945]]){
  const page=await browser.newPage({viewport:{width,height}}),errors=[];page.setDefaultTimeout(10000);page.on('pageerror',e=>errors.push(e.message));
  await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/design/layout-regression.html`);
  await page.locator('.mobile-bottom-nav button[aria-label="市场"]').click();
  const main=page.locator('.investment-main'),nav=page.getByRole('navigation',{name:'市场分类',exact:true});
  const empty=page.locator('.market-volatility-chart.is-empty');assert.ok((await empty.boundingBox()).height<=140,'missing volatility history stays compact');assert.equal(await empty.locator('.market-chart-plot').count(),0);
  const quoteHeights=await page.locator('.market-quote-cards > article').evaluateAll(rows=>rows.map(row=>row.getBoundingClientRect().height));
  assert.equal(quoteHeights.length,2);assert.ok(Math.abs(quoteHeights[0]-quoteHeights[1])<=1);
  if(width>600)assert.ok(quoteHeights.every(h=>h>=96&&h<=112),'inner quote cards follow the approved compact proportion');
  else{assert.ok((await page.locator('.market-chart-legend > button').evaluateAll(rows=>rows.map(row=>row.getBoundingClientRect().height))).every(h=>h>=44),'outer chart legend supports touch');assert.ok((await nav.boundingBox()).height<=51,'five categories fit one row on the standard outer screen');}
  const trendGeometry=()=>page.locator('.market-trend-heading').evaluate(e=>{const r=e.getBoundingClientRect();return {x:r.x,y:r.y,w:r.width,h:r.height}}),trendBefore=await trendGeometry();
  await page.getByRole('navigation',{name:'波动趋势期间',exact:true}).getByRole('button',{name:'3月',exact:true}).click();
  await page.getByRole('navigation',{name:'波动序列',exact:true}).getByRole('button',{name:'VIX',exact:true}).click();
  assert.deepEqual(await trendGeometry(),trendBefore,'chart controls retain heading position and size');
  await page.screenshot({path:output+`market-volatility-proportion-${screen}.png`});
  const choose=label=>nav.getByRole('button',{name:label,exact:true}).click();
  const source=page.locator('.market-source-detail');
  // Begin at a real, deep source trigger; returning must restore the same control.
  const trigger=page.locator('.market-bottom-actions').getByRole('button',{name:'原始数据与口径',exact:true});
  // A compact empty state may fit a tall viewport. Use a real short window to keep the scroll-return check meaningful.
  if(await main.evaluate(e=>e.scrollHeight-e.clientHeight)<=40)await page.setViewportSize({width,height:420});
  await trigger.scrollIntoViewIfNeeded();await trigger.evaluate(e=>{const m=e.closest('.investment-main'),top=document.querySelector('.investment-topbar').getBoundingClientRect().bottom,bottom=document.querySelector('.mobile-bottom-nav').getBoundingClientRect().top;m.scrollTop+=e.getBoundingClientRect().top-(top+bottom)/2});const original=await main.evaluate(e=>e.scrollTop);assert.ok(original>40,`${screen}: meaningful source reading offset`);
  await trigger.click();await source.waitFor();
  assert.equal(await main.evaluate(e=>e.scrollTop),0,`${screen}: source begins at workspace top`);
  const sourceFields=await source.locator('dl').evaluate(e=>({columns:getComputedStyle(e).gridTemplateColumns.split(' ').length,widths:[...e.querySelectorAll('dd')].map(d=>d.getBoundingClientRect().width)}));assert.equal(sourceFields.columns,width>600?2:1);assert.ok(sourceFields.widths.every(w=>w>=200),`${screen}: source values must have readable column widths ${sourceFields.widths}`);
  await page.screenshot({path:output+`market-source-detail-${screen}.png`});
  await source.getByRole('button',{name:'返回上一页',exact:true}).click();
  const returned=await main.evaluate(e=>e.scrollTop);assert.ok(Math.abs(returned-original)<=1,`${screen}: source return ${original} -> ${returned}`);
  assert.equal(await trigger.evaluate(e=>document.activeElement===e),true,'focus returns to the original source trigger');
  await page.screenshot({path:output+`market-source-return-${screen}.png`});
  // Keyboard focus and direct monitoring must remain in this ordinary market reading context.
  const rules=page.locator('.market-bottom-actions').getByRole('button',{name:'监测规则',exact:true});
  for(const backKind of ['button','system']){
   await trigger.focus();await page.keyboard.press('Tab');
   assert.equal(await rules.evaluate(e=>document.activeElement===e),true);
   const fit=await rules.evaluate(e=>{const r=e.getBoundingClientRect(),main=e.closest('.investment-main').getBoundingClientRect(),dock=document.querySelector('.mobile-bottom-nav').getBoundingClientRect();return {bottom:r.bottom,mainBottom:main.bottom,dockTop:dock.top};});
   assert.ok(fit.bottom<=fit.mainBottom&&fit.bottom<=fit.dockTop-12,`${screen}: keyboard action hidden behind navigation ${JSON.stringify(fit)}`);
   const ruleOrigin=await main.evaluate(e=>e.scrollTop);await rules.click();
   await page.locator('.investment-workspace[data-page="settings"][data-settings-group="monitoring"]').waitFor();
   assert.equal(await page.locator('.mobile-bottom-nav').isVisible(),false);
   assert.ok(Math.abs((await main.boundingBox()).height-page.viewportSize().height)<=1,'secondary reading retains its full viewport');
   const back=page.getByRole('button',{name:'返回市场',exact:true});await back.waitFor();
   if(backKind==='button')await back.click();else assert.equal(await page.evaluate(()=>window.dispatchEvent(new Event('nanfeng:android-back',{cancelable:true}))),false);
   await rules.waitFor();assert.ok(Math.abs(await main.evaluate(e=>e.scrollTop)-ruleOrigin)<=2);
   assert.equal(await rules.evaluate(e=>document.activeElement===e),true);
   assert.equal(await page.getByRole('navigation',{name:'波动趋势期间',exact:true}).getByRole('button',{name:'3月',exact:true}).getAttribute('aria-pressed'),'true');
  }
  for(const tab of ['宏观与风险','观察与信息源']){
   await nav.getByRole('button',{name:tab,exact:true}).click();
   const entry=page.locator('.market-overview-actions button,.market-source-link').filter({hasText:'监测规则'}).filter({visible:true});
   await entry.scrollIntoViewIfNeeded();const offset=await main.evaluate(e=>e.scrollTop);await entry.click();
   await page.getByRole('button',{name:'返回市场',exact:true}).click();await entry.waitFor();
   assert.equal(await entry.evaluate(e=>document.activeElement===e),true);
   assert.ok(Math.abs(await main.evaluate(e=>e.scrollTop)-offset)<=2);
   assert.equal(await nav.getByRole('button',{name:tab,exact:true}).getAttribute('aria-pressed'),'true');
  }
  await nav.getByRole('button',{name:'波动环境',exact:true}).click();
  // Primary geometry must stay fixed across selected labels and deep scrolls.
  await choose('宏观与风险');assert.equal(await main.evaluate(e=>e.scrollTop),0);
  const geometry=()=>nav.evaluate(e=>{const r=e.getBoundingClientRect();return {x:r.x,y:r.y,w:r.width,h:r.height,buttons:[...e.children].map(b=>{const r=b.getBoundingClientRect();return [r.x,r.y,r.width,r.height]})}});
  const baseline=await geometry();
  for(const label of ['概览','观察与信息源','波动环境','宏观与风险']){
   await main.evaluate(e=>e.scrollTop=100);await choose(label);
   assert.equal(await main.evaluate(e=>e.scrollTop),0,`${screen}/${label}: peer switch resets reading offset`);
   assert.deepEqual(await geometry(),baseline,`${screen}/${label}: selected geometry`);
  }
  // A source directory has its own origin; detail back and directory back are separate.
  const allSources=page.locator('.market-risk-view').getByRole('button',{name:'原始数据与口径',exact:true});
  await allSources.scrollIntoViewIfNeeded();const macroOrigin=await main.evaluate(e=>e.scrollTop);await allSources.click();
  const index=page.locator('.market-sources-index');await index.waitFor();assert.equal(await main.evaluate(e=>e.scrollTop),0);
  const row=index.locator('.market-source-row').last();const rowText=await row.textContent();await row.scrollIntoViewIfNeeded();const indexOrigin=await main.evaluate(e=>e.scrollTop);await row.click();
  await source.waitFor();assert.equal(await main.evaluate(e=>e.scrollTop),0);
  await source.getByRole('button',{name:'返回上一页',exact:true}).click();
  assert.ok(Math.abs(await main.evaluate(e=>e.scrollTop)-indexOrigin)<=1,'detail returns to source directory offset');
  assert.equal(await index.locator('.market-source-row').last().evaluate(e=>document.activeElement===e),true);
  await index.getByRole('button',{name:'返回上一页',exact:true}).click();
  assert.ok(Math.abs(await main.evaluate(e=>e.scrollTop)-macroOrigin)<=1,'directory returns to original macro offset');
  assert.equal(await allSources.evaluate(e=>document.activeElement===e),true);
  await page.screenshot({path:output+`market-macro-return-${screen}.png`});
  await choose('观察与信息源');
  const tools=index.locator('.market-source-link').filter({hasText:'工具管理'});await tools.scrollIntoViewIfNeeded();const toolsOrigin=await main.evaluate(e=>e.scrollTop);await tools.click();
  await page.locator('.market-source-manager').waitFor();assert.equal(await main.evaluate(e=>e.scrollTop),0);
  await page.screenshot({path:output+`market-tools-detail-${screen}.png`});
  await page.getByRole('button',{name:'返回信息源',exact:true}).click();
  assert.ok(Math.abs(await main.evaluate(e=>e.scrollTop)-toolsOrigin)<=1,'tool directory restores reading offset');assert.equal(await tools.evaluate(e=>document.activeElement===e),true);
  await choose('波动环境');await trigger.scrollIntoViewIfNeeded();await trigger.click();await source.waitFor();
  await page.locator('.mobile-bottom-nav button[aria-label="首页"]').click();await page.locator('.mobile-bottom-nav button[aria-label="市场"]').click();
  await source.getByRole('button',{name:'返回上一页',exact:true}).click();assert.equal(await main.evaluate(e=>e.scrollTop),0,'leaving the workspace invalidates old reading bookmarks');

  await page.locator('.mobile-bottom-nav button[aria-label="首页"]').click();
  const home=page.locator('.home-market-overview > header > button');await home.focus();
  const homeOffset=await main.evaluate(e=>e.scrollTop);await home.click();
  await rules.scrollIntoViewIfNeeded();await rules.click();
  await page.getByRole('button',{name:'返回市场',exact:true}).click();await rules.waitFor();
  assert.equal(await page.evaluate(()=>window.dispatchEvent(new Event('nanfeng:android-back',{cancelable:true}))),false,'monitoring detour must preserve the parent home shortcut');
  await page.locator('.investment-workspace[data-page="overview"]').waitFor();
  assert.equal(await home.evaluate(e=>document.activeElement===e),true);assert.ok(Math.abs(await main.evaluate(e=>e.scrollTop)-homeOffset)<=2);
  assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth),false);assert.deepEqual(errors,[]);
  receipts.push({screen,original,returned,macroOrigin,indexOrigin,rowText,primaryStable:true,sourceReturn:true,directoryReturn:true});await page.close();
 }
 writeFileSync(output+'market-reading-layout-browser.json',JSON.stringify(receipts,null,2));console.log(JSON.stringify({viewports:2,sourceReturn:true,twoLevelReturn:true,primaryGeometry:true,errors:0}));
}finally{await browser?.close();await server.close()}
