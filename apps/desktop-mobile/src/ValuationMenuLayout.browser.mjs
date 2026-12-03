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
  const trigger=page.getByRole('button',{name:'更多',exact:true});await trigger.click();const grid=page.locator('.workspace-entry-grid');await grid.waitFor();
  assert.equal(await page.locator('.investment-topbar').isVisible(),false);assert.equal(await grid.evaluate(e=>getComputedStyle(e).boxShadow),'none');
  await grid.getByRole('button',{name:'版本管理',exact:true}).click();const version=page.getByRole('button',{name:'显示的估值版本',exact:true});await version.click();
  const picker=page.getByRole('dialog',{name:'显示的估值版本选项'});await picker.getByRole('option',{name:'已确认 v'+publication.version,exact:true}).click();assert.equal(await version.isVisible(),true,'child picker preserves version page');
  await page.getByRole('button',{name:'返回更多',exact:true}).click();await grid.getByRole('button',{name:'估值来源',exact:true}).click();const workbench=page.locator('.valuation-workbench-page:visible');await workbench.waitFor();
  await workbench.getByRole('button',{name:'返回估值概览',exact:true}).click();await trigger.waitFor();assert.equal(await trigger.evaluate(e=>e===document.activeElement),true,'source return focuses visible more trigger');
  assert.deepEqual(errors,[]);assert.deepEqual(await page.evaluate(()=>window.__valuationCalls.map(o=>o.action)),['valuation_view']);assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth),false);await trigger.click();await page.screenshot({path:`../../.runtime/ui-implementation-20261014/valuation-menu-${screen}.png`});receipts.push({screen,childSelection:true,sourceReturn:true,readonly:true});await page.close();
 }
 writeFileSync('../../.runtime/ui-implementation-20261014/valuation-menu-layout-browser.json',JSON.stringify(receipts,null,2));console.log('PASS three-screen valuation More groups, related picker selection and source return');
}finally{await browser?.close();await server.close();}
