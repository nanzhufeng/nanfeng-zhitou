import assert from 'node:assert/strict';
import fs from 'node:fs/promises';
import {fileURLToPath} from 'node:url';
import {createServer} from 'vite';
import {createRequire} from 'node:module';
const require=createRequire('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json');
const {chromium}=require('playwright');
const server=await createServer({server:{host:'127.0.0.1',port:0,strictPort:false,watch:{ignored:["**/src-tauri/**"]},hmr:false}});
let browser;
const receipts=[];
const output=new URL('../../../.runtime/ui-implementation-20261014/',import.meta.url);
try{
 await server.listen();const port=server.httpServer.address().port;
 browser=await chromium.launch({headless:true,executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe'});
 for(const [screen,width,height] of [['inner',842,641],['outer',412,732],['narrow',320,732]]){
  const context=await browser.newContext({viewport:{width,height}}),page=await context.newPage();
  const failures=[];page.on('pageerror',e=>failures.push(e.message));
  await page.goto(`http://127.0.0.1:${port}/design/layout-regression.html`);
  const geometry=()=>page.evaluate(()=>{
   const rect=s=>{const e=[...document.querySelectorAll(s)].find(e=>e.checkVisibility({visibilityProperty:true}));if(!e)return null;const r=e.getBoundingClientRect(),c=getComputedStyle(e);return {x:r.x,y:r.y,w:r.width,h:r.height,font:c.fontSize,padding:c.paddingLeft,radius:c.borderTopLeftRadius}};
   return {readingViewport:rect('.investment-main'),page:document.querySelector('[data-page]')?.dataset.page,topbar:rect('.investment-topbar'),avatar:rect('.mobile-avatar'),search:rect('.workspace-search'),nav:rect('.mobile-bottom-nav'),surface:rect('.confirmed-research-page,.valuation-confirmed-summary,.market-confirmed-page,.watchlist-confirmed-page,.home-confirmed-page'),heading:rect('.confirmed-research-heading'),title:rect('.confirmed-research-heading h1'),moduleTitle:rect('.confirmed-research-heading h1,.market-page-heading h1,.watchlist-confirmed-page h1,.asset-workspace-heading h1'),tabs:rect('.confirmed-research-heading nav'),scroll:document.querySelector('.investment-main').scrollTop,overflow:document.documentElement.scrollWidth>innerWidth};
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
   for(const key of ['topbar','avatar','search','nav','heading','title','tabs']){
    assert.deepEqual(current[key],baseline[key],`${screen}/${label}/${key} moved`);
   }
   assert.equal(current.scroll,0,`${screen}/${label} retained stale scroll`);
   assert.equal(current.overflow,false);
   if(label==='机会观察'&&width===412){
    const action=page.locator('.opportunity-index-empty button');await action.waitFor();
    const placement=await action.evaluate(e=>{const a=e.getBoundingClientRect(),dock=document.querySelector('.mobile-bottom-nav').getBoundingClientRect();return {bottom:a.bottom,dockTop:dock.top,covered:document.elementFromPoint(a.x+a.width/2,a.y+a.height/2)?.closest('button')!==e};});
    assert.ok(placement.bottom<=placement.dockTop-12,`outer empty-state action overlaps floating navigation: ${JSON.stringify(placement)}`);assert.equal(placement.covered,false);
    await action.click();await page.locator('.investment-workspace[data-page="watchlist"]').waitFor();await page.locator('.mobile-bottom-nav button[aria-label="研究"]').click();
    await page.locator('.confirmed-research-heading nav button:visible',{hasText:label}).click();
   }
   receipts.push({screen,label,...current});
   await page.screenshot({path:fileURLToPath(new URL(`shared-layout-${current.page}-${screen}.png`,output))});
  }
  for(const label of ['首页','市场','自选','资产']){
   await page.locator(`.mobile-bottom-nav button[aria-label="${label}"]`).click();await page.waitForTimeout(120);
   const current=await geometry();
   for(const key of ['topbar','avatar','search','nav'])assert.deepEqual(current[key],baseline[key],`${screen}/${label}/${key} moved`);
   // Financial summary/protection pages have their own confirmed heading category.
   if(label==='市场'||label==='自选'){
    assert.ok(current.moduleTitle,`${screen}/${label} missing module title`);
    for(const key of ['x','y','h','font'])assert.equal(current.moduleTitle[key],baseline.moduleTitle[key],`${screen}/${label}/module title ${key} differs`);
   }
   if(label!=='资产')for(const key of ['x','y','w','padding','radius'])assert.equal(current.surface[key],baseline.surface[key],`${screen}/${label}/surface ${key} differs`);
   assert.equal(current.overflow,false);
   if(label!=='资产')await page.screenshot({path:fileURLToPath(new URL(`shared-layout-${current.page}-${screen}.png`,output))});
  }
  assert.deepEqual(failures,[]);await context.close();
 }
 await fs.writeFile(new URL('shared-layout-browser.json',output),JSON.stringify(receipts,null,2));
 console.log(JSON.stringify({passed:receipts.length,viewports:3,errors:0}));
}finally{await browser?.close();await server.close();}
