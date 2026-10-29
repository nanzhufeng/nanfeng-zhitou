import assert from 'node:assert/strict';
import {writeFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {createServer} from 'vite';
const require=createRequire('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json');
const {chromium}=require('playwright'),out='../../.runtime/ui-implementation-20261014/';
const before=process.argv.includes('--before'),receipts=[];
const server=await createServer({server:{host:'127.0.0.1',port:0,watch:null,hmr:false}});let browser;
try{
 await server.listen();browser=await chromium.launch({headless:true,executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe'});
 for(const route of ['research','assets-ibkr','assets-fund','asset-analysis'])for(const [screen,width,height] of [['inner',814,839],['outer',413,896]]){
  const page=await browser.newPage({viewport:{width,height},isMobile:true,hasTouch:true}),errors=[];page.setDefaultTimeout(10000);page.on('pageerror',e=>errors.push(e.message));
  await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/design/${route}.html`);await page.locator('.workspace-product').waitFor();await page.evaluate(()=>document.fonts.ready);
  if(route==='asset-analysis'){await page.locator('.asset-more-actions > summary').click();await page.getByRole('button',{name:'收益分析',exact:true}).click();await page.getByRole('dialog',{name:'资产分析',exact:true}).waitFor();}
  const state=await page.evaluate(()=>{
   const rect=e=>{const r=e.getBoundingClientRect();return {x:r.x,y:r.y,w:r.width,h:r.height}};
   const style=e=>{const c=getComputedStyle(e),s=getComputedStyle(e,'::before');return {text:e.textContent.trim(),...rect(e),background:c.backgroundColor,feedback:s.backgroundColor,inset:s.top,radius:s.borderRadius,selected:e.matches('[aria-pressed=true],[aria-current=page],[aria-selected=true]')}};
   return {overflow:document.documentElement.scrollWidth>innerWidth,tabs:[...document.querySelectorAll('nav.workspace-section-tabs > button')].filter(e=>e.checkVisibility()).map(style),actions:[...document.querySelectorAll('.research-directory-actions > button,.research-directory-recent header > button,.confirmed-fund-platform-tools > button')].filter(e=>e.checkVisibility()).map(style),dock:rect(document.querySelector('.mobile-bottom-nav')),vertical:[...document.querySelectorAll('.confirmed-asset-actions > button,.confirmed-asset-actions > details > summary')].map(style)};
  });
  const prefix=`research-assets-shapes-${before?'before':'current'}-${route}-${screen}`;
  await page.screenshot({path:out+prefix+'.png'});assert.deepEqual(errors,[]);assert.equal(state.overflow,false,`${route}/${screen}: page overflow`);
  if(!before){
   assert.ok(state.tabs.every(t=>t.h>=44),`${route}/${screen}: touch tabs`);
   assert.ok(state.tabs.filter(t=>t.selected).every(t=>t.background==='rgba(0, 0, 0, 0)'&&t.inset==='6px'&&t.radius==='11px'),`${route}/${screen}: thin selected surface`);
   assert.ok(state.actions.every(t=>t.h>=44&&t.background==='rgba(0, 0, 0, 0)'&&t.feedback==='rgba(0, 0, 0, 0)'),`${route}/${screen}: transparent horizontal actions`);
   if(route==='research'){
    assert.ok(state.tabs.some(t=>t.text==='估值'),'valuation stays in primary research tabs');
    const filter=page.getByRole('button',{name:'筛选',exact:true});await filter.click();await page.getByRole('searchbox',{name:'筛选研究',exact:true}).fill('微软');await page.getByRole('button',{name:'完成',exact:true}).click();assert.equal(await page.locator('.research-directory-row').count(),1);assert.equal(await filter.evaluate(e=>document.activeElement===e),true);
    await page.getByRole('button',{name:'基金',exact:true}).click();await page.getByText('没有匹配的研究。',{exact:true}).waitFor();await page.getByRole('button',{name:'公司',exact:true}).click();assert.equal(await page.locator('.research-directory-row').count(),1);
   }
   if(route==='assets-ibkr')assert.equal(state.vertical.length,4,'approved vertical asset actions remain');
   if(route==='assets-fund')assert.equal(state.vertical.length,5,'approved vertical fund actions remain');
   assert.ok(state.vertical.every(t=>t.background==='rgba(0, 0, 0, 0)'&&t.feedback==='rgba(0, 0, 0, 0)'),'asset actions have no permanent gray tile');
   if(route==='asset-analysis'&&width===413){const tops=await page.locator('.asset-analysis-periods > button').evaluateAll(nodes=>nodes.map(e=>e.getBoundingClientRect().top));assert.ok(Math.max(...tops)-Math.min(...tops)<1,'six time ranges fit on one row');}
   if(route==='research'){const canvas=await page.locator('.workspace-product').evaluate(e=>getComputedStyle(e).backgroundColor);assert.equal(canvas,'rgb(255, 255, 255)');assert.equal(await page.locator('.confirmed-research-page').evaluate(e=>getComputedStyle(e).borderRadius),'0px');}
   const target=page.locator(`${route==='asset-analysis'?'.asset-visual-page ':''}nav.workspace-section-tabs > button`).first();await target.focus();await page.keyboard.press('Tab');await page.keyboard.press('Shift+Tab');
   assert.equal(await target.evaluate(e=>document.activeElement===e),true);
   const focused=await target.evaluate(e=>({outline:getComputedStyle(e).outlineWidth,ring:getComputedStyle(e,'::before').boxShadow}));assert.equal(focused.outline,'0px');assert.notEqual(focused.ring,'none','keyboard focus follows visible surface');
  }
  receipts.push({route,screen,width,height,...state});await page.close();
 }
 writeFileSync(out+`research-assets-shapes-${before?'before':'current'}.json`,JSON.stringify(receipts,null,2));console.log(JSON.stringify({passed:receipts.length,profiles:['814x839','413x896'],before,errors:0}));
}finally{await browser?.close();await server.close();}
