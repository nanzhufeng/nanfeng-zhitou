import assert from 'node:assert/strict';
import {createRequire} from 'node:module';
import {mkdirSync,writeFileSync} from 'node:fs';
import {createServer} from 'vite';
const require=createRequire(process.env.PLAYWRIGHT_PACKAGE??'C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json');
const {chromium}=require('playwright');
const out=process.env.NANFENG_CONTROLS_EVIDENCE??'../../.runtime/nanfengji-ui-reference-20261021/';
mkdirSync(out,{recursive:true});
const server=await createServer({server:{host:'127.0.0.1',port:0,watch:null,hmr:false}});
let browser;const receipts=[];
const selector='button,select,summary,[role=button],a.workspace-menu-tile,input[role=switch]';
try {
 await server.listen();browser=await chromium.launch({headless:true,executablePath:process.env.CHROME_BIN??'C:/Program Files/Google/Chrome/Application/chrome.exe'});
 for(const route of ['home','market','watchlist','research','assets-ibkr','assets-eastmoney','assets-fund','asset-analysis','account-security','appearance','earnings','cash-quality','valuation','settings','personal','data-sync','monitoring','notifications','stock','opportunities','journal','security-layout','all-functions'])for(const [screen,width,height] of [['inner',814,839],['outer',413,896],['desktop',1280,900]]) {
  const page=await browser.newPage({viewport:{width,height},isMobile:screen!=='desktop',hasTouch:screen!=='desktop',reducedMotion:'reduce'});const errors=[];page.on('pageerror',e=>errors.push(e.message));
  await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/design/${route}.html`);await page.locator('.workspace-product').waitFor({timeout:10000}).catch(e=>{throw new Error(`${route}/${screen}: ${errors.join(';')} ${e.message}`)});await page.evaluate(()=>document.fonts.ready);
  await page.keyboard.press('Tab');
  const readControls=mode=>page.evaluate(({selectors,mode})=>{
   const controls=[...document.querySelectorAll(selectors)].filter(node=>node.checkVisibility());
   const frames=[];
   let focusChecks=0;
   const transparent=value=>value==='transparent'||/rgba\([^)]*,\s*0\)$/.test(value);
   const label=node=>node.getAttribute('aria-label')||node.querySelector('strong')?.textContent||node.textContent.trim().slice(0,36)||node.className;
   function inspect(node,mode,pseudo){
    const css=getComputedStyle(node,pseudo);
    if(pseudo&&['none','normal'].includes(css.content))return;
    const sides=['Top','Right','Bottom','Left'];
    const border=sides.every(side=>parseFloat(css['border'+side+'Width'])>0&&!transparent(css['border'+side+'Color']));
    const outline=css.outlineStyle!=='none'&&parseFloat(css.outlineWidth)>0&&!transparent(css.outlineColor);
    const ring=/rgba?\(([^)]*)\) 0px 0px 0px ([1-6](?:\.\d+)?px)(?: inset)?(?:,|$)/g;
    const shadow=[...css.boxShadow.matchAll(ring)].some(([match])=>!/^rgba\([^)]*,\s*0\)/.test(match));
    if(border||outline||shadow)frames.push({control:label(node),mode,pseudo,kind:[border&&'border',outline&&'outline',shadow&&'shadow'].filter(Boolean)});
   }
   for(const node of controls){
    if(mode==='disabled'){
     if(!node.matches('button,select,input[role=switch]'))continue;
     const wasDisabled=node.disabled;
     node.disabled=true;
     for(const pseudo of [null,'::before','::after'])inspect(node,mode,pseudo);
     node.disabled=wasDisabled;
     continue;
    }
    if(mode==='selected'){
     const attr=['aria-pressed','aria-checked','aria-selected','aria-current'].find(name=>node.hasAttribute(name));
     if(!attr)continue;
     const before=node.getAttribute(attr);
     node.setAttribute(attr,attr==='aria-current'?'page':'true');
     for(const pseudo of [null,'::before','::after'])inspect(node,mode,pseudo);
     node.setAttribute(attr,before);
     continue;
    }
    for(const pseudo of [null,'::before','::after'])inspect(node,node.matches(':disabled')?'disabled':mode,pseudo);
    if(mode!=='rest'||node.matches(':disabled'))continue;
    node.focus({preventScroll:true});
    if(document.activeElement===node&&node.matches(':focus-visible')){
     focusChecks++;
     for(const pseudo of [null,'::before','::after'])inspect(node,'focus',pseudo);
    }
    node.blur();
   }
   return {controls:controls.length,focusChecks,frames};
  },{selectors:selector,mode});
  const state=await readControls('rest');
  assert.ok(state.focusChecks>0,`${route}/${screen} keyboard focus coverage`);
  for(const mode of ['disabled','selected'])state.frames.push(...(await readControls(mode)).frames);
  const cdp=await page.context().newCDPSession(page);
  await cdp.send('DOM.enable');
  await cdp.send('CSS.enable');
  const {root}=await cdp.send('DOM.getDocument');
  const {nodeIds}=await cdp.send('DOM.querySelectorAll',{nodeId:root.nodeId,selector});
  for(const mode of screen==='desktop'?['hover','active']:['active']){
   await Promise.all(nodeIds.map(nodeId=>cdp.send('CSS.forcePseudoState',{nodeId,forcedPseudoClasses:[mode]})));
   const current=await readControls(mode);
   state.frames.push(...current.frames.filter(row=>row.mode===mode));
  }
  await cdp.detach();
  receipts.push({route,screen,width,height,...state,errors});await page.close();
 }
 writeFileSync(out+'controls.json',JSON.stringify(receipts,null,2));
 const failures=receipts.filter(row=>row.frames.length||row.errors.length);
 console.log(JSON.stringify({scenes:receipts.length,controls:receipts.reduce((count,row)=>count+row.controls,0),frames:receipts.reduce((count,row)=>count+row.frames.length,0),failedRoutes:[...new Set(failures.map(row=>row.route))]}));
 assert.deepEqual(failures.map(row=>({route:row.route,screen:row.screen,frames:row.frames.slice(0,2),errors:row.errors.slice(0,2)})),[]);
}finally{await browser?.close();await server.close();}
