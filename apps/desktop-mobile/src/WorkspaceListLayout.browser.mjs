import assert from 'node:assert/strict';
import fs from 'node:fs/promises';
import {fileURLToPath} from 'node:url';
import {createServer} from 'vite';
import {createRequire} from 'node:module';
const require=createRequire('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json');
const {chromium}=require('playwright');
const server=await createServer({server:{host:'127.0.0.1',port:0,strictPort:false,watch:null,hmr:false}});
let browser;
const receipts=[];
const output=new URL('../../../.runtime/ui-implementation-20261014/',import.meta.url);
try{
 await server.listen();const port=server.httpServer.address().port;
 browser=await chromium.launch({headless:true,executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe'});
 for(const [screen,width,height] of [['inner',842,641],['outer',412,732]]){
  const context=await browser.newContext({viewport:{width,height}}),page=await context.newPage();
  const failures=[];page.on('pageerror',e=>failures.push(e.message));
  await page.goto(`http://127.0.0.1:${port}/design/layout-regression.html`);
  const geometry=()=>page.evaluate(()=>{
   const rect=s=>{const e=[...document.querySelectorAll(s)].find(e=>e.checkVisibility({visibilityProperty:true}));if(!e)return null;const r=e.getBoundingClientRect();return {x:r.x,y:r.y,w:r.width,h:r.height,font:getComputedStyle(e).fontSize}};
   const primary=[...document.querySelectorAll('.confirmed-research-heading nav button')].filter(e=>e.checkVisibility({visibilityProperty:true})).map(e=>{const r=e.getBoundingClientRect();return [r.x,r.y,r.width,r.height]});
   return {page:document.querySelector('[data-page]')?.dataset.page,topbar:rect('.investment-topbar'),avatar:rect('.mobile-avatar'),search:rect('.workspace-search'),nav:rect('.mobile-bottom-nav'),heading:rect('.confirmed-research-heading'),title:rect('.confirmed-research-heading h1'),tabs:rect('.confirmed-research-heading nav'),primary,scroll:document.querySelector('.investment-main').scrollTop,touchHeights:[...document.querySelectorAll('nav.workspace-section-tabs > button')].filter(e=>e.checkVisibility({visibilityProperty:true})).map(e=>e.getBoundingClientRect().height),overflow:document.documentElement.scrollWidth>innerWidth};
  });
  await page.locator('.mobile-bottom-nav button[aria-label="研究"]').click();
  await page.locator('.confirmed-research-heading').waitFor();
  const baseline=await geometry();
  for(const label of ['估值','机会观察','日志与会议','公司研究','估值','公司研究']){
   // A prior reading offset must never displace the next peer tab heading.
   await page.evaluate(()=>{const e=document.querySelector('.investment-main');e.scrollTop=160});
   await page.locator('.confirmed-research-heading nav button:visible',{hasText:label}).click();
   await page.waitForTimeout(120);
   const current=await geometry();
   for(const key of ['topbar','avatar','search','nav','heading','title','tabs','primary']){
    assert.deepEqual(current[key],baseline[key],`${screen}/${label}/${key} moved`);
   }
   assert.equal(current.scroll,0,`${screen}/${label} retained stale scroll`);
   assert.equal(current.overflow,false);if(width<=600)assert.ok(current.touchHeights.every(h=>h>=44),`${screen}/${label}: section touch heights ${current.touchHeights}`);
   receipts.push({screen,label,...current});
   await page.screenshot({path:fileURLToPath(new URL(`shared-list-${current.page}-${screen}.png`,output))});
  }
  const openTab=async label=>{await page.locator('.confirmed-research-heading nav button:visible',{hasText:label}).click();await page.waitForTimeout(100)};
  const measures=[];
  for(const [label,field] of [['公司研究','筛选研究'],['机会观察','筛选机会观察'],['日志与会议','筛选日志与会议']]){
   await openTab(label);
   const filter=page.getByRole('navigation',{name:label==='公司研究'?'研究对象类型':label==='机会观察'?'机会观察状态':'记录分类',exact:true});
   const filterGeometry=()=>filter.evaluate(e=>({nav:[e.getBoundingClientRect().x,e.getBoundingClientRect().y,e.getBoundingClientRect().width,e.getBoundingClientRect().height],buttons:[...e.querySelectorAll('button')].map(b=>{const r=b.getBoundingClientRect();return [r.x,r.y,r.width,r.height]})}));
   const originalFilter=await filterGeometry();
   const choices=await filter.getByRole('button').allTextContents();
   for(const choice of choices){
    await filter.getByRole('button',{name:choice,exact:true}).click();
    assert.deepEqual(await filterGeometry(),originalFilter,`${screen}/${label}/${choice} resized filter`);
   }
   await filter.getByRole('button',{name:choices[0],exact:true}).click();
   if(label==='公司研究')await page.locator('.research-directory-actions button',{hasText:'筛选'}).click();
   const query=page.getByRole('searchbox',{name:field,exact:true});
   await query.fill('layout-no-match');
   assert.match(await page.locator('.workspace-list-empty:visible').innerText(),/没有匹配/);
   const state=await page.evaluate(()=>{const visible=e=>e.checkVisibility({visibilityProperty:true});const root=[...document.querySelectorAll('.workspace-list-query')].find(visible);return {queryHeight:root.getBoundingClientRect().height,queryShadow:getComputedStyle(root).boxShadow,queryRadius:getComputedStyle(root).borderRadius,inputShadow:getComputedStyle(root.querySelector('input')).boxShadow,inputHeight:root.querySelector('input').getBoundingClientRect().height,emptyHeight:[...document.querySelectorAll('.workspace-list-empty')].find(visible).getBoundingClientRect().height,actionWidths:[...document.querySelectorAll('.workspace-list-toolbar > div')].filter(visible).map(e=>({width:e.getBoundingClientRect().width,available:e.parentElement.getBoundingClientRect().width})),actionHeights:[...document.querySelectorAll('.workspace-list-toolbar > div > button')].filter(visible).map(e=>e.getBoundingClientRect().height)}});
   measures.push({label,...state});
   // Directory filtering is a modal form; its existing 48px field is independent of inline list queries.
   assert.equal(state.queryHeight,label==='公司研究'?48:width>600?38:44);assert.match(state.queryShadow,/inset/);assert.equal(state.queryRadius,'999px');assert.equal(state.inputShadow,'none');
   if(width<=600)assert.ok(state.actionWidths.every(r=>Math.abs(r.width-r.available)<1),'Narrow-screen action row must fill its content width');
   assert.ok(state.actionHeights.every(h=>h===(width>600?36:44)));
   await query.fill('');
   await page.screenshot({path:fileURLToPath(new URL(`shared-list-controls-${label==='公司研究'?'research':label==='机会观察'?'opportunities':'journal'}-${screen}.png`,output))});
   if(label==='公司研究'){
    await page.getByRole('dialog',{name:'筛选研究'}).getByRole('button',{name:'完成',exact:true}).click();
    await page.getByRole('dialog',{name:'筛选研究'}).waitFor({state:'hidden'});
    assert.equal(await page.locator('.research-directory-actions button[aria-label="筛选"]').evaluate(e=>document.activeElement===e),true);
   }
  }
  await page.locator('.journal-page-toolbar button',{hasText:'记录日志'}).click();
  await page.locator('.journal-original-workspace:visible').waitFor();
  await page.locator('.journal-original-workspace:visible > .workspace-section-heading > button',{hasText:'返回日志与会议'}).click();
  await page.locator('.journal-confirmed-page:visible').waitFor();
  assert.equal(await page.getByRole('searchbox',{name:'筛选日志与会议',exact:true}).inputValue(),'');
  const returned=await geometry();assert.deepEqual(returned.heading,baseline.heading,`${screen}/journal editor return moved heading`);assert.equal(returned.scroll,0);
  // A shorter viewport makes the old scrollIntoView header displacement observable.
  await page.setViewportSize({width,height:480});
  await page.locator('.journal-page-toolbar button',{hasText:'记录日志'}).click();
  await page.locator('.journal-original-workspace:visible').waitFor();
  await page.locator('.journal-original-workspace:visible > .workspace-section-heading > button',{hasText:'返回日志与会议'}).click();
  await page.waitForTimeout(100);
  const shortReturn=await geometry();assert.equal(shortReturn.scroll,0);assert.equal(shortReturn.heading.y,baseline.heading.y);
  await page.setViewportSize({width,height});
  await fs.writeFile(new URL(`shared-list-controls-${screen}.json`,output),JSON.stringify({measures,journalEditorReturn:true,filtering:true},null,2));
  for(const label of ['首页','市场','自选','资产']){
   await page.locator(`.mobile-bottom-nav button[aria-label="${label}"]`).click();await page.waitForTimeout(120);
   const current=await geometry();
   for(const key of ['topbar','avatar','search','nav'])assert.deepEqual(current[key],baseline[key],`${screen}/${label}/${key} moved`);
   assert.equal(current.overflow,false);if(width<=600)assert.ok(current.touchHeights.every(h=>h>=44),`${screen}/${label}: section touch heights ${current.touchHeights}`);receipts.push({screen,label,...current});
  }
  assert.deepEqual(failures,[]);await context.close();
 }
 await fs.writeFile(new URL('shared-list-browser.json',output),JSON.stringify(receipts,null,2));
 console.log(JSON.stringify({passed:receipts.length,viewports:2,errors:0}));
}finally{await browser?.close();await server.close();}
