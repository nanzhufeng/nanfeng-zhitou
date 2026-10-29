import assert from 'node:assert/strict';
import {writeFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {createServer} from 'vite';
const require=createRequire('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json'),{chromium}=require('playwright');
const entries=[{id:'US:HOMESTOCK:USD:stock',symbol:'HOMESTOCK',name:'用于核对自选管理的长名称公司',venue:'US',currency:'USD',kind:'stock',changed_ms:1},{id:'HK:HOMEETF:HKD:etf',symbol:'HOMEETF',name:'关注基金',venue:'HK',currency:'HKD',kind:'etf',changed_ms:2}];
const stored=JSON.stringify({version:1,revision:2,entries}),server=await createServer({server:{host:'127.0.0.1',port:0,watch:null,hmr:false}}),receipts=[];
let browser;
try{
 await server.listen();browser=await chromium.launch({headless:true,executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe'});
 for(const [screen,width,height] of [['inner',857,885],['outer',435,945],['narrow',320,732]]){
  const page=await browser.newPage({viewport:{width,height}}),errors=[];page.on('pageerror',e=>errors.push(e.message));page.setDefaultTimeout(10000);
  await page.addInitScript(value=>localStorage.setItem('nanfeng.ordinary-watchlist.v1:guest',value),stored);
  await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/design/layout-regression.html`);
  const nav=name=>page.locator(`.mobile-bottom-nav button[aria-label="${name}"]`),main=page.locator('.investment-main'),home=page.locator('.home-followed > header > button'),manage=page.locator('.watchlist-toolbar-actions > button:nth-child(2)'),group=page.getByRole('region',{name:'自选管理',exact:true}),query=page.getByRole('searchbox',{name:'搜索自选证券',exact:true});
  await nav('自选').click();await manage.click();await query.fill('HOME');await page.getByRole('button',{name:'添加',exact:true}).click();
  const symbol=page.getByRole('textbox',{name:'自选证券代码',exact:true}),name=page.getByRole('textbox',{name:'自选证券名称',exact:true});
  await symbol.fill('DRAFT');await name.fill('保留未保存证券');
  assert.equal(await page.getByRole('navigation',{name:'自选指标',exact:true}).count(),0);
  await nav('首页').click();await home.scrollIntoViewIfNeeded();
  await home.evaluate(e=>e.addEventListener('click',()=>window.homeOrigin=document.querySelector('.investment-main').scrollTop,{capture:true,once:true}));await home.click();await group.waitFor();
  await page.locator('.watchlist-quotes-table').waitFor();
  assert.equal(await manage.getAttribute('aria-pressed'),'true');assert.equal(await query.inputValue(),'HOME');assert.equal(await symbol.inputValue(),'DRAFT');assert.equal(await name.inputValue(),'保留未保存证券');assert.equal(await main.evaluate(e=>e.scrollTop),0);
  const layout=await group.evaluate(e=>{const r=e.getBoundingClientRect(),search=e.querySelector('.workspace-list-query').getBoundingClientRect(),title=e.querySelector('h2').getBoundingClientRect(),button=e.querySelector('button').getBoundingClientRect(),input=e.querySelector('input'),field=input.getBoundingClientRect(),icon=e.querySelector('.workspace-list-query svg').getBoundingClientRect();return {x:r.x,right:r.right,searchX:search.x,searchRight:search.right,titleBottom:title.bottom,searchY:search.y,buttonHeight:button.height,overflow:e.scrollWidth>e.clientWidth+1,searchAligned:Math.abs(icon.y+icon.height/2-field.y-field.height/2)<=1,inputBackground:getComputedStyle(input).backgroundColor}});
  assert.ok(!layout.overflow&&layout.searchRight<=layout.right+1&&layout.searchY>=layout.titleBottom);assert.ok(layout.buttonHeight>=(width>600?36:44));assert.equal(layout.searchAligned,true,'search icon and text share one row');assert.equal(layout.inputBackground,'rgba(0, 0, 0, 0)','no second pill inside the query control');
  const remove=page.locator('.ordinary-watchlist-remove').first();await remove.scrollIntoViewIfNeeded();
  const removeStyle=await remove.evaluate(e=>({height:e.getBoundingClientRect().height,background:getComputedStyle(e).backgroundColor,radius:getComputedStyle(e).borderRadius}));assert.equal(removeStyle.background,'rgb(241, 241, 241)');assert.ok(removeStyle.height>=(width>600?36:44));
  await group.scrollIntoViewIfNeeded();await page.screenshot({path:`../../.runtime/ui-implementation-20261014/watchlist-management-${screen}.png`});
  await group.getByRole('button',{name:'刷新自选',exact:true}).click();assert.equal(await symbol.inputValue(),'DRAFT');
  const row=page.locator('.watchlist-quote-row').first();await row.click();await page.getByRole('region',{name:'个股概览',exact:true}).waitFor();
  await page.evaluate(()=>window.dispatchEvent(new Event('nanfeng:android-back',{cancelable:true})));await group.waitFor();assert.equal(await manage.getAttribute('aria-pressed'),'true');
  await page.evaluate(()=>window.dispatchEvent(new Event('nanfeng:android-back',{cancelable:true})));await home.waitFor();
  assert.equal(await home.evaluate(e=>document.activeElement===e),true);assert.ok(Math.abs(await main.evaluate(e=>e.scrollTop)-await page.evaluate(()=>window.homeOrigin))<=1);
  await home.click();await group.waitFor();await manage.click();await group.waitFor({state:'detached'});await nav('首页').click();await home.waitFor();assert.equal(await home.evaluate(e=>document.activeElement===e),true);
  await nav('自选').click();assert.equal(await manage.getAttribute('aria-pressed'),'false','ordinary tab retains its own management state');assert.equal(await symbol.inputValue(),'DRAFT');assert.equal(await name.inputValue(),'保留未保存证券');assert.equal(await query.inputValue(),'HOME');
  assert.equal(await page.evaluate(()=>localStorage.getItem('nanfeng.ordinary-watchlist.v1:guest')),stored,'original declarations and revision unchanged');assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth),false);assert.deepEqual(errors,[]);
  receipts.push({screen,layout,removeStyle,homeEntryManagement:true,quoteMode:true,nestedReturnFirst:true,homeScrollFocus:true,filtersAndDraftPreserved:true,originalRecordsUnchanged:true});await page.close();
 }
 writeFileSync('../../.runtime/ui-implementation-20261014/home-watchlist-management-browser.json',JSON.stringify(receipts,null,2));console.log('PASS three widths: home management, shared layout, nested/system/nav return, draft/filter and original records preserved');
}finally{await browser?.close();await server.close();}
