import assert from 'node:assert/strict';
import {createRequire} from 'node:module';
import {writeFileSync} from 'node:fs';
import {createServer} from 'vite';
const require=createRequire('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json');
const {chromium}=require('playwright');
const out='../../.runtime/nanfengji-ui-reference-20261021/';
const server=await createServer({server:{host:'127.0.0.1',port:0,watch:null,hmr:false}});
let browser;const receipts=[];
try {
 await server.listen();browser=await chromium.launch({headless:true,executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe'});
 for(const route of ['home','market','watchlist','research','assets-ibkr','assets-eastmoney','assets-fund','asset-analysis','account-security','appearance','earnings','cash-quality','valuation','settings','personal','data-sync','monitoring','notifications','stock','opportunities','journal','security-layout','all-functions'])for(const [screen,width,height] of [['inner',814,839],['outer',413,896]]) {
  const page=await browser.newPage({viewport:{width,height},isMobile:true,hasTouch:true});const errors=[];page.on('pageerror',e=>errors.push(e.message));
  await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/design/${route}.html`);await page.locator('.workspace-product').waitFor({timeout:10000}).catch(e=>{throw new Error(`${route}/${screen}: ${errors.join(';')} ${e.message}`)});await page.evaluate(()=>document.fonts.ready);
  const state=await page.evaluate(()=>{
   const visible=e=>e.checkVisibility();
   const buttons=[...document.querySelectorAll('.workspace-product button:not([role=switch])')].filter(visible);
   const filled=buttons.filter(e=>{const s=getComputedStyle(e);return !['rgba(0, 0, 0, 0)','transparent'].includes(s.backgroundColor)||s.backgroundImage!=='none'}).map(e=>({text:e.textContent.trim(),background:getComputedStyle(e).backgroundColor}));
   const icons=[...document.querySelectorAll('svg.workspace-icon')].filter(visible);
   const lightText=buttons.filter(e=>!e.disabled&&e.textContent.trim()).filter(e=>{const rgb=getComputedStyle(e).color.match(/[\d.]+/g)?.map(Number);return rgb&&rgb.slice(0,3).every(c=>c>190)}).map(e=>e.textContent.trim());
   return {buttons:buttons.length,filled,lightText,icons:icons.length,roundIcons:icons.every(e=>e.dataset.icon&&getComputedStyle(e).fill===getComputedStyle(e).color&&getComputedStyle(e).stroke==='none'&&e.querySelector('path')),overflow:document.documentElement.scrollWidth>innerWidth};
  });
  assert.deepEqual(errors,[],`${route}/${screen} runtime`);assert.deepEqual(state.filled,[],`${route}/${screen} resting button fills`);assert.deepEqual(state.lightText,[],`${route}/${screen} readable button text after removing fills`);assert.ok(state.roundIcons,`${route}/${screen} official round icons`);assert.equal(state.overflow,false,`${route}/${screen} overflow`);
  const selected=page.locator('nav.workspace-section-tabs > button[aria-pressed=true]').first();if(await selected.count())assert.equal(await selected.evaluate(e=>getComputedStyle(e).textDecorationLine),'underline','selected tabs remain identifiable');
  if(route==='home')await page.screenshot({path:out+`home-round-clear-${screen}.png`});
  receipts.push({route,screen,width,height,...state,errors});await page.close();
 }
 writeFileSync(out+'ui-controls-verification.json',JSON.stringify(receipts,null,2));console.log(JSON.stringify({passed:receipts.length,profiles:['814x839','413x896'],reference:'Nanfengji v1.0.20 2026-10-21',errors:0}));
}finally{await browser?.close();await server.close();}
