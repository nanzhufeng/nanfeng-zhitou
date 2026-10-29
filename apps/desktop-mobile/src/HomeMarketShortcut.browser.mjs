import assert from 'node:assert/strict';
import {writeFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {createServer} from 'vite';
const require=createRequire('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json'),{chromium}=require('playwright');
const server=await createServer({server:{host:'127.0.0.1',port:0,watch:null,hmr:false}}),receipts=[];
let browser;
try{
 await server.listen();browser=await chromium.launch({headless:true,executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe'});
 for(const [screen,width,height] of [['reference',1306,1205],['inner',842,641],['outer',412,732],['narrow',320,732]]){
  const page=await browser.newPage({viewport:{width,height}}),errors=[];page.on('pageerror',e=>errors.push(e.message));page.setDefaultTimeout(10000);
  await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/design/layout-regression.html`);
  const nav=name=>page.locator(`.mobile-bottom-nav button[aria-label="${name}"]`),tabs=page.getByRole('navigation',{name:'市场分类',exact:true}),main=page.locator('.investment-main'),home=page.locator('.home-market-overview > header > button');
  const records=()=>page.evaluate(()=>JSON.stringify(Object.fromEntries(Object.entries(localStorage).filter(([key])=>!key.startsWith('nanfeng.workspace-navigation.v1:')))));
  const stored=await records();
  const emptyAction=page.locator('.home-unavailable button').first();
  await emptyAction.waitFor();
  const emptyStyle=await emptyAction.evaluate(e=>({height:e.getBoundingClientRect().height,weight:getComputedStyle(e).fontWeight}));
  assert.ok(emptyStyle.height <= (width>600?36:48),JSON.stringify({screen,emptyStyle}));
  assert.equal(emptyStyle.weight,'400','empty-state action shares the quiet home control weight');
  const metrics=await page.locator('.home-market-values strong').evaluateAll(es=>es.map(e=>e.getBoundingClientRect().y));
  if(width>600)assert.ok(Math.max(...metrics)-Math.min(...metrics)<=1,'five market values share a baseline');
  await page.screenshot({path:`../../.runtime/ui-implementation-20261014/home-whole-page-${screen}.png`});
  await nav('市场').click();await tabs.getByRole('button',{name:'宏观与风险',exact:true}).click();
  await nav('首页').click();await home.waitFor();
  const origin=await main.evaluate(e=>e.scrollTop),buttonGeometry=await home.boundingBox();
  await home.click();await page.waitForFunction(()=>document.querySelector('.market-page-heading [aria-pressed=true]')?.textContent==='波动环境');
  assert.equal(await main.evaluate(e=>e.scrollTop),0,'shortcut starts at the correct market page top');
  await page.screenshot({path:`../../.runtime/ui-implementation-20261014/home-volatility-${screen}.png`});
  const source=page.locator('.market-bottom-actions').getByRole('button',{name:'原始数据与口径',exact:true});await source.click();await page.locator('.market-source-detail').waitFor();
  await page.evaluate(()=>window.dispatchEvent(new Event('nanfeng:android-back',{cancelable:true})));
  await page.locator('.market-volatility-content:visible').waitFor();assert.equal(await page.locator('[data-page="market"]').count(),1,'nested source back remains in market');
  await page.evaluate(()=>window.dispatchEvent(new Event('nanfeng:android-back',{cancelable:true})));
  await home.waitFor();assert.equal(await main.evaluate(e=>e.scrollTop),origin);assert.equal(await home.evaluate(e=>document.activeElement===e),true);assert.deepEqual(await home.boundingBox(),buttonGeometry);
  await home.click();await page.waitForTimeout(100);assert.equal(await main.evaluate(e=>e.scrollTop),0,'reopening shortcut after source reading must start at the title');await tabs.getByRole('button',{name:'概览',exact:true}).click();await nav('首页').click();await home.waitFor();assert.equal(await home.evaluate(e=>document.activeElement===e),true);
  // Returning to the market normally retains its own category; only the shortcut retargets it.
  await nav('市场').click();assert.equal(await tabs.getByRole('button',{name:'概览',exact:true}).getAttribute('aria-pressed'),'true');
  await nav('首页').click();await home.click();await page.waitForFunction(()=>document.querySelector('.market-page-heading [aria-pressed=true]')?.textContent==='波动环境');await nav('首页').click();await home.waitFor();
  assert.equal(await records(),stored,'navigation does not write ordinary records');assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth),false);assert.deepEqual(errors,[]);
  await page.screenshot({path:`../../.runtime/ui-implementation-20261014/home-shortcut-return-${screen}.png`});receipts.push({screen,shortcutFromOtherTab:true,nestedSourceFirst:true,systemAndHomeTabReturn:true,exactFocusAndScroll:true,normalMarketCategoryPreserved:true});await page.close();
 }
 writeFileSync('../../.runtime/ui-implementation-20261014/home-market-shortcut-browser.json',JSON.stringify(receipts,null,2));console.log('PASS four widths: whole home layout, compact empty action, aligned market values, actual home shortcut, nested source, system/home return, normal market category and records preserved');
}finally{await browser?.close();await server.close();}
