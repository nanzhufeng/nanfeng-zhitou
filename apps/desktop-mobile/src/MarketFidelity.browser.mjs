import assert from 'node:assert/strict';
import {writeFileSync,readFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {createServer} from 'vite';
import {createHash} from 'node:crypto';
const require=createRequire('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json');
const {chromium}=require('playwright');
const output='../../.runtime/ui-implementation-20261014/';
const approved=JSON.parse(readFileSync('../../docs/design-previews/20261014/approved-main-native-v1-manifest.json','utf8'));
for(const name of ['market-native-v1.png','market-native-v1.svg'])assert.equal(createHash('sha256').update(readFileSync('../../docs/design-previews/20261014/'+name)).digest('hex').toUpperCase(),approved.files[name]);
const server=await createServer({server:{host:'127.0.0.1',port:0,watch:null,hmr:false}});let browser;
try{
 await server.listen();browser=await chromium.launch({headless:true,executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe'});
 for(const [profile,width,height] of [['reference-size',1306,1205],['find-n5-inner',857,885],['find-n5-outer',435,945]]){
  const page=await browser.newPage({viewport:{width,height},isMobile:true,hasTouch:true,deviceScaleFactor:1});const errors=[];page.on('pageerror',e=>errors.push(e.message));
  await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/design/market.html`);
  await page.locator('.market-chart-plot svg').waitFor();await page.evaluate(()=>document.fonts.ready);
  const state=await page.evaluate(()=>{
   const rect=e=>{const r=e.getBoundingClientRect(),c=getComputedStyle(e);return {x:r.x,y:r.y,w:r.width,h:r.height,font:c.fontSize,weight:c.fontWeight,radius:c.borderRadius}};
   const one=s=>rect(document.querySelector(s)),all=s=>[...document.querySelectorAll(s)].map(rect);
   return {viewport:[innerWidth,innerHeight],surface:one('.market-confirmed-page'),heading:one('.market-page-heading'),title:one('.market-page-heading h1'),tabs:one('.market-page-heading nav'),quotes:all('.market-quote-cards article'),session:one('.market-session-tabs'),trend:one('.market-trend-heading'),legend:one('.market-chart-legend'),period:one('.market-period-tabs'),chart:one('.market-volatility-chart'),plot:one('.market-chart-plot'),bottom:one('.market-bottom-metrics'),actions:all('.market-bottom-actions > button'),selected:one('.mobile-bottom-nav button[aria-current]'),nav:one('.mobile-bottom-nav'),overflow:document.documentElement.scrollWidth>innerWidth};
  });
  writeFileSync(output+`market-fidelity-${profile}.json`,JSON.stringify(state,null,2));await page.screenshot({path:output+`market-fidelity-${profile}.png`});
  assert.deepEqual(errors,[]);assert.equal(state.overflow,false);
  if(profile==='reference-size'){
   const near=(actual,expected,label)=>{for(const [key,value] of Object.entries(expected))assert.ok(Math.abs(actual[key]-value)<=2,`${label}.${key}: ${actual[key]} != ${value}`)};
   near(state.surface,{x:34,y:99,w:1238,h:953},'surface');
   near(state.tabs,{x:169,y:123,w:456.25,h:35},'categories');
   state.quotes.forEach((r,i)=>near(r,{x:i?674:55,y:188,w:576,h:142},`quote ${i}`));
   near(state.session,{x:55,y:350,w:104,h:26},'session');
   near(state.period,{x:996,y:397,w:136.25,h:26},'period');
   near(state.plot,{x:107,y:455,w:1127,h:294},'chart plot');
   near(state.bottom,{x:55,y:812},'metrics');
   state.actions.forEach((r,i)=>near(r,{x:i?288:55,y:949,w:i?158:210,h:34},`action ${i}`));
   near(state.selected,{x:485,y:1093,w:106,h:66},'selected');
  }
  const actionLayout=await page.locator('.market-bottom-actions > button').evaluateAll(rows=>rows.map(e=>({height:e.getBoundingClientRect().height,nowrap:getComputedStyle(e).whiteSpace,icon:e.querySelector('svg')?.getBoundingClientRect().width})));
  assert.ok(actionLayout.every(r=>r.nowrap==='nowrap'&&r.icon>=17),'source/rules labels remain single line with readable original icons');
  if(width<=600){
   assert.ok(state.actions.every(r=>r.h>=44),'outer source and rules targets support touch');
   assert.ok((await page.locator('.market-confirmed-page nav.workspace-section-tabs > button').evaluateAll(rows=>rows.map(e=>e.getBoundingClientRect().height))).every(h=>h>=44),'outer tabs support touch');
   await page.locator('.investment-main').evaluate(e=>e.scrollTop=e.scrollHeight);
   assert.ok((await page.locator('.market-bottom-actions').boundingBox()).y+(await page.locator('.market-bottom-actions').boundingBox()).height<state.nav.y-12,'outer final actions remain reachable above the dock');
  }
  // Selected series and range controls must retain the original chart component.
  const chart=page.locator('.market-volatility-chart');await chart.evaluate(e=>e.dataset.fidelityRetained='yes');
  await page.getByRole('navigation',{name:'波动序列',exact:true}).getByRole('button',{name:'VIX',exact:true}).click();assert.equal(await page.locator('.market-chart-plot svg polyline').count(),1);
  await page.getByRole('navigation',{name:'波动趋势期间',exact:true}).getByRole('button',{name:'3月',exact:true}).click();assert.equal(await chart.getAttribute('data-fidelity-retained'),'yes');
  assert.equal(await page.getByRole('navigation',{name:'波动趋势期间',exact:true}).getByRole('button',{name:'3月',exact:true}).getAttribute('aria-pressed'),'true');
  console.log(JSON.stringify({profile,...state}));await page.close();
 }
}finally{await browser?.close();await server.close();}
