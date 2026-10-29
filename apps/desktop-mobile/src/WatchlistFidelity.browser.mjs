import assert from 'node:assert/strict';
import {readFileSync,writeFileSync} from 'node:fs';
import {createHash} from 'node:crypto';
import {createRequire} from 'node:module';
import {createServer} from 'vite';
const require=createRequire('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json');
const {chromium}=require('playwright'),output='../../.runtime/ui-implementation-20261014/';
const approved=JSON.parse(readFileSync('../../docs/design-previews/20261014/approved-native-v1-manifest.json','utf8'));
for(const name of ['watchlist-gray-capsule-native-v1.png','watchlist-gray-capsule-native-v1.svg'])assert.equal(createHash('sha256').update(readFileSync('../../docs/design-previews/20261014/'+name)).digest('hex').toUpperCase(),approved.files[name]);
const server=await createServer({server:{host:'127.0.0.1',port:0,watch:null,hmr:false}});let browser;
try{
 await server.listen();browser=await chromium.launch({headless:true,executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe'});
 for(const [profile,width,height] of [['reference-size',1306,1205],['find-n5-inner',814,839],['find-n5-outer',413,896],['narrow',320,640]]){
  const page=await browser.newPage({viewport:{width,height},isMobile:true,hasTouch:true,deviceScaleFactor:1}),errors=[];page.on('pageerror',e=>errors.push(e.message));
  await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/design/watchlist.html`);await page.locator('.watchlist-quote-row').last().waitFor();await page.evaluate(()=>document.fonts.ready);
  const read=()=>page.evaluate(()=>{
   const rect=e=>{const r=e.getBoundingClientRect(),c=getComputedStyle(e);return {x:r.x,y:r.y,w:r.width,h:r.height,font:c.fontSize,weight:c.fontWeight}};
   const one=s=>rect(document.querySelector(s)),all=s=>[...document.querySelectorAll(s)].map(rect);
   return {viewport:[innerWidth,innerHeight],surface:one('.watchlist-confirmed-page'),heading:one('.workspace-module-heading'),primary:one('.watchlist-primary-toolbar'),market:one('[aria-label="自选市场"]'),actions:all('.watchlist-toolbar-actions > button'),columns:one('.watchlist-quotes-columns'),rows:all('.watchlist-quote-row'),names:all('.watchlist-quote-row .research-company-identity strong'),prices:all('.watchlist-row-price'),changes:all('.watchlist-change-pill'),notes:one('.watchlist-notes-entry'),selected:one('.mobile-bottom-nav button[aria-current]'),nav:one('.mobile-bottom-nav'),overflow:document.documentElement.scrollWidth>innerWidth};
  });
  const state=await read();writeFileSync(output+`watchlist-fidelity-${profile}.json`,JSON.stringify(state,null,2));await page.screenshot({path:output+`watchlist-fidelity-${profile}.png`});
  assert.deepEqual(errors,[]);assert.equal(state.overflow,false);assert.equal(state.rows.length,6);
  assert.equal(await page.getByRole('navigation',{name:'自选指标',exact:true}).count(),0);
  // The user removed type/metric entrances; retain the approved canvas, typography and quote-cell geometry.
  if(profile==='reference-size'){
   const near=(actual,expected,label)=>{for(const [key,value] of Object.entries(expected))assert.ok(Math.abs(actual[key]-value)<=2,`${label}.${key}: ${actual[key]} != ${value}`)};
   near(state.surface,{x:34,y:99,w:1238,h:953},'surface');
   state.actions.forEach((r,i)=>near(r,{x:i?1144:1046,y:174,w:83,h:30},`action ${i}`));
   near(state.selected,{x:597,y:1093,w:106,h:66},'selected');
   near(state.market,{x:55,y:175,h:28},'merged market');
   assert.ok(state.names.every(r=>r.font==='19px'&&r.weight==='700'));
   assert.ok(state.prices.every(r=>r.font==='20px'&&r.weight==='700'));
   state.changes.forEach((r,i)=>near(r,{w:131,h:37},`change ${i}`));
  }
  if(width<=600){
   assert.ok(state.actions.every(r=>r.h>=44));
   assert.ok(state.actions.every(r=>Math.abs(r.y+r.h/2-state.market.y-state.market.h/2)<1),'market filters and actions stay on one row');
   const actionFill=await page.locator('.watchlist-toolbar-actions > button').evaluateAll(nodes=>nodes.map(e=>[getComputedStyle(e).backgroundColor,getComputedStyle(e,'::before').backgroundColor]));assert.ok(actionFill.flat().every(c=>c==='rgba(0, 0, 0, 0)'),'toolbar actions have no resting gray backplate');
   assert.ok((await page.locator('.watchlist-primary-toolbar nav > button').evaluateAll(es=>es.map(e=>e.getBoundingClientRect().height))).every(h=>h>=44));
   await page.locator('.investment-main').evaluate(e=>e.scrollTop=e.scrollHeight);
   const note=await page.locator('.watchlist-notes-entry').boundingBox();assert.ok(note.y+note.height<state.nav.y-12,'notes remain reachable above the dock');
  }

  assert.equal(await page.getByRole('navigation',{name:'自选类别',exact:true}).count(),0);
  const markets=page.getByRole('navigation',{name:'自选市场',exact:true});assert.deepEqual(await markets.locator('button').allTextContents(),['全部','港股','美股','A股']);
  await markets.getByRole('button',{name:'美股',exact:true}).click();assert.equal(await page.locator('.watchlist-quote-row').count(),3);
  await markets.getByRole('button',{name:'全部',exact:true}).click();assert.equal(await page.locator('.watchlist-quote-row').count(),6);
  const manage=page.locator('.watchlist-toolbar-actions > button').last(),before=await manage.boundingBox();await manage.click();assert.equal(await manage.getAttribute('aria-pressed'),'true');assert.deepEqual(await manage.boundingBox(),before,'management toggling keeps its trigger stationary');await manage.click();
  await page.getByRole('button',{name:'最新价',exact:true}).click();assert.equal(await page.locator('.watchlist-quotes-columns [aria-sort="descending"]').count(),1);
  assert.equal(await page.locator('.watchlist-quote-row').first().getAttribute('data-security-id'),'vanguard');
  console.log(JSON.stringify({profile,...state}));await page.close();
 }
}finally{await browser?.close();await server.close();}
