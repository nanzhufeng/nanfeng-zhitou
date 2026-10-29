import assert from 'node:assert/strict';
import fs from 'node:fs/promises';
import {fileURLToPath} from 'node:url';
import {createRequire} from 'node:module';
import {createServer} from 'vite';
const require=createRequire('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json'),{chromium}=require('playwright');
const server=await createServer({server:{host:'127.0.0.1',port:0,strictPort:false,watch:null,hmr:false}});let browser;
const output=new URL('../../../.runtime/ui-implementation-20261014/',import.meta.url),checks=[];
try{
 await server.listen();browser=await chromium.launch({headless:true,executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe'});
 for(const [screen,width,height] of [['inner',842,641],['outer',412,732],['narrow',320,732]]){
  const context=await browser.newContext({viewport:{width,height}}),page=await context.newPage(),errors=[];page.on('pageerror',e=>errors.push(e.message));
  await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/design/layout-regression.html`);
  await page.locator('.mobile-avatar').click();
  const geometry=()=>page.evaluate(()=>{const e=[...document.querySelectorAll('.workspace-page-heading')].find(e=>e.checkVisibility({visibilityProperty:true})),r=e.getBoundingClientRect(),h=e.querySelector('h1'),hr=h.getBoundingClientRect();return {header:{x:r.x,y:r.y,w:r.width,h:r.height},title:{x:hr.x,y:hr.y,font:getComputedStyle(h).fontSize},scroll:document.querySelector('.investment-main').scrollTop,overflow:document.documentElement.scrollWidth>innerWidth}});
  const baseline=await geometry();
  if(width>600){assert.ok(baseline.header.h<=76,'inner secondary heading follows the confirmed responsive scale');const identity=await page.locator('.personal-identity-card').boundingBox();assert.ok(identity.height<=124,'personal account card uses compact inner proportions');}
  const check=async(name)=>{if(!name.startsWith('personal')||name==='personal-alerts'||name==='personal-tasks')assert.equal(await page.locator('.mobile-bottom-nav').isVisible(),false);const state=await geometry();if(JSON.stringify(state.header)!==JSON.stringify(baseline.header))console.log(JSON.stringify(await page.evaluate(()=>({scroll:document.querySelector('.investment-main').scrollTop,children:[...document.querySelector('.investment-main').children].filter(e=>e.checkVisibility({visibilityProperty:true})).slice(0,8).map(e=>({cls:e.className,top:e.getBoundingClientRect().top,h:e.getBoundingClientRect().height,text:e.innerText.slice(0,70)}))}))));assert.deepEqual(state.header,baseline.header,`${screen}/${name} header moved`);assert.deepEqual(state.title,baseline.title,`${screen}/${name} title moved`);assert.equal(state.overflow,false);checks.push({screen,name,...state});await page.screenshot({path:fileURLToPath(new URL(`secondary-shared-${name}-${screen}.png`,output))})};
  await check('personal');await page.getByRole('button',{name:'全部功能',exact:true}).click();await check('personal-all');assert.equal(await page.getByRole('button',{name:'组合',exact:true}).count(),0,'removed portfolio entry stays removed');
  assert.equal(await page.getByRole('button',{name:'基金中心',exact:true}).count(),0,'old standalone fund-center label stays removed');await page.getByRole('button',{name:'基金',exact:true}).click();await page.waitForFunction(()=>document.querySelector('.investment-workspace').dataset.page==='funds');assert.equal(await page.locator('.mobile-bottom-nav [aria-current=page] span').innerText(),'资产','fund shortcut selects the existing asset navigation');await page.getByRole('button',{name:'打开个人中心',exact:true}).click();await page.getByRole('button',{name:'全部功能',exact:true}).click();await page.getByRole('button',{name:'估值',exact:true}).click();await page.locator('.valuation-confirmed-summary').waitFor();assert.equal(await page.locator('.investment-workspace').getAttribute('data-page'),'valuation');assert.equal(await page.getByRole('navigation',{name:'研究分类',exact:true}).getByRole('button',{name:'估值',exact:true}).getAttribute('aria-current'),'page','valuation belongs to primary research categories');assert.doesNotMatch(await page.locator('body').innerText(),/私人资料已锁定/);await page.getByRole('button',{name:'打开个人中心',exact:true}).click();await page.getByRole('button',{name:'全部功能',exact:true}).click();await page.locator('.personal-center-heading > button').click();await page.locator('.personal-center-rows > button:first-child').click();await check('settings');
  if(width>600){const heights=await page.locator('.settings-index:visible .settings-index-group > button').evaluateAll(nodes=>nodes.map(e=>e.getBoundingClientRect().height));assert.ok(heights.every(h=>h>=44&&h<=56),'settings rows retain touch size while matching compact inner layout');}
  await page.locator('.settings-index:visible > .settings-index-group:first-child > button:first-of-type').click();await check('security');assert.match(await page.locator('.confirmed-security-public-note').innerText(),/首页、市场、自选与公共研究无需解锁/);await page.locator('.settings-detail-heading > button').click();
  for(const [index,name] of [[2,'appearance'],[3,'notifications']]){
   await page.locator(`.settings-index:visible > .settings-index-group:first-child > button:nth-of-type(${index})`).click();await check(name);
   if(name==='notifications'){
    for(const [n,mode] of [[1,'alerts'],[2,'tasks']]){
     const trigger=page.locator(`.notification-settings-entries > button:nth-of-type(${n})`);await trigger.scrollIntoViewIfNeeded();const origin=(await geometry()).scroll;
     await trigger.click();await check(mode);assert.equal(await page.locator('.ordinary-watch-workspace').getAttribute('data-watch-mode'),mode==='alerts'?'inbox':'tasks');
     if(mode==='alerts')assert.equal(await page.locator('.ordinary-watch-create').isVisible(),false);else assert.equal(await page.locator('.ordinary-watch-create').isVisible(),true);
     await page.locator('.secondary-workspace-page .workspace-page-heading > button').click();assert.equal(await page.locator('.investment-workspace').getAttribute('data-settings-group'),'notifications');assert.ok(Math.abs((await geometry()).scroll-origin)<1);
    }
   }
   await page.locator('.settings-detail-heading > button').click();
  }
  await page.locator('.settings-detail-heading > button').click();await page.locator('.personal-center-heading').waitFor();await check('personal-return');
  await page.locator('.personal-quick-links > button:nth-child(2)').click();await check('personal-alerts');await page.locator('.secondary-workspace-page .workspace-page-heading > button').click();assert.equal(await page.locator('.personal-center-page').isVisible(),true);
  await page.locator('.personal-center-rows > button:nth-child(2)').click();await check('personal-tasks');await page.locator('.secondary-workspace-page .workspace-page-heading > button').click();await page.locator('.personal-center-heading > button').click();
  assert.deepEqual(errors,[]);await context.close();
 }
 await fs.writeFile(new URL('secondary-shared-browser.json',output),JSON.stringify(checks,null,2));console.log(JSON.stringify({checks:checks.length,viewports:3,returnOriginsPreserved:true,errors:0}));
}finally{await browser?.close();await server.close()}
