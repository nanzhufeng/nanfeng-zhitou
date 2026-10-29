import assert from 'node:assert/strict';
import {readFileSync,writeFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {createServer} from 'vite';
const require=createRequire('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json'),{chromium}=require('playwright');
const fixture=JSON.parse(readFileSync('../../.runtime/android-identity-qa/valuation-contract.json','utf8'));
const server=await createServer({server:{host:'127.0.0.1',port:0,watch:null,hmr:false}});let browser;const receipts=[];
try{
 await server.listen();browser=await chromium.launch({headless:true,executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe'});
 for(const [screen,width,height] of [['inner',842,641],['outer',412,732],['short',412,480]]){
  const page=await browser.newPage({viewport:{width,height}}),errors=[];page.setDefaultTimeout(10000);page.on('pageerror',e=>errors.push(e.message));await page.addInitScript(data=>window.__valuationFixture=data,fixture);await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/design/valuation-reading.html`);
  await page.getByRole('button',{name:'切换公司',exact:false}).click();await page.getByRole('button',{name:'估值证券',exact:true}).click();const security=fixture.boot.securities.find(s=>s.instrument===fixture.reopened.valuation_view.scope.entity);await page.getByRole('dialog',{name:'估值证券选项'}).getByRole('option',{name:security.name+' · '+security.symbol,exact:true}).click();await page.getByRole('button',{name:'读取估值与机会',exact:true}).click();
  const publication=fixture.reopened.valuation_view.facts.find(f=>f.kind==='publication').value,model=publication.frozen_candidate.model;await page.getByRole('button',{name:model==='price_earnings'?'PE':model==='fcff_dcf'?'DCF':'FCF',exact:true}).click();
  const details=page.locator('.valuation-main-actions > details'),trigger=details.locator(':scope > summary'),popup=details.locator('.valuation-version-controls');await trigger.click();await popup.waitFor();
  const bounds=()=>popup.evaluate(e=>{const r=e.getBoundingClientRect();return {x:r.x,y:r.y,right:r.right,bottom:r.bottom}});
  await page.waitForFunction(()=>document.querySelector('.valuation-main-actions > details[open] .valuation-version-controls')?.style.position==='fixed');
  const original=await bounds();assert.ok(original.x>=16&&original.right<=width-16&&original.y>=16&&original.bottom<=height-16,`${screen} valuation menu escaped viewport ${JSON.stringify(original)}`);
  assert.deepEqual(await popup.getByRole('button',{name:'来源与口径',exact:true}).evaluate(e=>{const s=getComputedStyle(e);return {background:s.backgroundColor,weight:s.fontWeight,height:e.getBoundingClientRect().height}}),{background:'rgb(237, 237, 237)',weight:'400',height:44});
  assert.equal(await page.locator('.valuation-security-heading > div:last-child > small').evaluate(e=>getComputedStyle(e).whiteSpace),'nowrap');
  await popup.getByRole('button',{name:'显示的估值版本',exact:true}).click();const picker=page.getByRole('dialog',{name:'显示的估值版本选项'});await picker.waitFor();await picker.getByRole('option',{name:'已确认 v'+publication.version,exact:true}).click();assert.equal(await details.evaluate(e=>e.open),true,'a related child picker must not close its parent');assert.deepEqual(await bounds(),original);
  await trigger.focus();await page.keyboard.press('ArrowDown');assert.equal(await page.evaluate(()=>document.activeElement?.getAttribute('aria-label')),'显示的估值版本');await page.keyboard.press('Escape');assert.equal(await details.evaluate(e=>e.open),false);assert.equal(await trigger.evaluate(e=>document.activeElement===e),true);
  await trigger.click();const sourceOrigin=await page.locator('.investment-main').evaluate(e=>e.scrollTop);await popup.getByRole('button',{name:'来源与口径',exact:true}).click();const workbench=page.locator('.valuation-workbench-page:visible');await workbench.waitFor();await workbench.getByRole('button',{name:'返回估值概览',exact:true}).click();await trigger.waitFor();assert.equal(await details.evaluate(e=>e.open),false);assert.equal(await trigger.evaluate(e=>e===document.activeElement),true,'source return must focus the visible more trigger');assert.equal(await page.locator('.investment-main').evaluate(e=>e.scrollTop),sourceOrigin);
  assert.deepEqual(errors,[]);assert.deepEqual(await page.evaluate(()=>window.__valuationCalls.map(o=>o.action)),['valuation_view']);assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth),false);await trigger.click();await page.screenshot({path:`../../.runtime/ui-implementation-20261014/valuation-menu-${screen}.png`});receipts.push({screen,original,childSelection:true,sourceReturn:true,readonly:true});await page.close();
 }
 writeFileSync('../../.runtime/ui-implementation-20261014/valuation-menu-layout-browser.json',JSON.stringify(receipts,null,2));console.log('PASS three-screen valuation menu bounds, related picker selection, keyboard close and source return');
}finally{await browser?.close();await server.close();}
