import assert from 'node:assert/strict';
import {writeFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {createServer} from 'vite';
const require=createRequire('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json');
const {chromium}=require('playwright');
const output='../../.runtime/ui-implementation-20261014/';
const server=await createServer({server:{host:'127.0.0.1',port:0,watch:null,hmr:false}});
let browser;
try{
 await server.listen();
 browser=await chromium.launch({headless:true,executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe'});
 for(const [profile,width,height] of [['reference-size',1306,1205],['find-n5-inner',857,885],['find-n5-outer',435,945]]){
 const page=await browser.newPage({viewport:{width,height},isMobile:true,hasTouch:true,deviceScaleFactor:1});
 const errors=[];page.on('pageerror',e=>errors.push(e.message));
 await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/design/home.html`);
 await page.locator('.home-followed-row').last().waitFor();
 await page.evaluate(()=>document.fonts.ready);
 const state=await page.evaluate(()=>{
  const rect=e=>{const r=e.getBoundingClientRect(),c=getComputedStyle(e);return {x:r.x,y:r.y,w:r.width,h:r.height,family:c.fontFamily,font:c.fontSize,weight:c.fontWeight,radius:c.borderRadius,align:c.alignItems,self:c.alignSelf,width:c.width,maxWidth:c.maxWidth}};
  const one=s=>rect(document.querySelector(s));
  return {viewport:[innerWidth,innerHeight],overview:one('.home-market-overview'),metrics:one('.home-market-values'),surface:one('.home-confirmed-page'),search:one('.workspace-search'),nav:one('.mobile-bottom-nav'),selected:one('.mobile-bottom-nav button[aria-current]'),researchActions:[...document.querySelectorAll('.home-open-research')].map(rect),topics:[...document.querySelectorAll('.home-research-topic')].map(rect),columns:one('.home-workspace-columns'),headers:[...document.querySelectorAll('.home-confirmed-page section > header')].map(rect),tools:[...document.querySelectorAll('.home-market-tools > div > button')].map(rect),wave:one('.home-market-overview > header > button'),manage:one('.home-followed > header > button'),allReminders:one('.home-todo-reminders > header > button'),titles:[...document.querySelectorAll('.home-confirmed-page h2')].map(rect),companies:[...document.querySelectorAll('.home-confirmed-page .research-company-identity strong')].map(rect),scroll:document.querySelector('.investment-main').scrollTop,scrollHeight:document.querySelector('.investment-main').scrollHeight,overflow:document.documentElement.scrollWidth>innerWidth};
 });
 writeFileSync(output+`home-fidelity-${profile}.json`,JSON.stringify(state,null,2));
 await page.screenshot({path:output+`home-fidelity-${profile}.png`});
 console.log(JSON.stringify({profile,...state}));
 assert.deepEqual(errors,[]);assert.equal(state.overflow,false);
 assert.ok(Math.abs(state.overview.w-state.columns.w)<=1,`${profile}: home modules must share the full content width`);
 assert.ok(state.surface.w-state.overview.w<=44,`${profile}: no inherited shrink-to-content alignment`);
 // Authority: immutable docs/design-previews/20261014/home-native-v1.svg, 1306x1205.
 if(profile==='reference-size'){
  const near=(actual,expected,label,tolerance=2)=>{for(const [key,value] of Object.entries(expected))assert.ok(Math.abs(actual[key]-value)<=tolerance,`${label}.${key}: ${actual[key]} != ${value}`)};
  near(state.surface,{x:34,y:99,w:1238,h:953},'surface');
  near(state.search,{x:398,y:30,w:472,h:42},'search');
  near(state.columns,{x:55,y:303,w:1197,h:705},'columns');
  near(state.wave,{x:1100,y:121,w:142,h:34},'wave');
  near(state.manage,{x:464,y:572,w:143,h:34},'manage');
  near(state.allReminders,{x:1100,y:572,w:142,h:34},'reminders');
  near(state.nav,{x:359,y:1086,w:588,h:79},'dock');
  near(state.selected,{x:373,y:1093,w:106,h:66},'selected');
  state.tools.forEach((r,i)=>near(r,{x:i%2?337:55,y:355+Math.floor(i/2)*61,w:263,h:34},`tool ${i}`));
  state.researchActions.forEach((r,i)=>near(r,{x:454,y:638+i*85,w:152,h:34},`research ${i}`));
  assert.ok(state.titles.every(r=>r.font==='21px'&&r.weight==='700'));
  assert.ok(state.companies.every(r=>r.font==='18px'&&r.weight==='700'));
 }
 if(width<=600){assert.ok(state.tools.every(r=>r.h>=44));assert.ok(state.researchActions.every(r=>r.h>=44));}
 await page.close();
 }
}finally{await browser?.close();await server.close();}
