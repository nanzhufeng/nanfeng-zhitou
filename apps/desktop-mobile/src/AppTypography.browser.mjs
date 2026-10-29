import assert from 'node:assert/strict';
import {mkdirSync,writeFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {createServer} from 'vite';
const {chromium}=createRequire('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json')('playwright');
const out='../../.runtime/asset-feedback/typography';mkdirSync(out,{recursive:true});
const server=await createServer({server:{host:'127.0.0.1',port:0,watch:null,hmr:false}});let browser;const results=[];
try{
 await server.listen();browser=await chromium.launch({headless:true,executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe'});
 for(const width of [360,814])for(const [route,selector] of [['home','.index-quote-price'],['watchlist','.watchlist-row-price'],['settings','.confirmed-settings-page']]){
  const page=await browser.newPage({viewport:{width,height:1050}});const errors=[];page.on('pageerror',e=>errors.push(e.message));
  await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/design/${route}.html`);
  await page.locator(selector).first().waitFor();await page.evaluate(()=>document.fonts.ready);
  assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth),false,`${route} horizontal page overflow at ${width}`);
  assert((await page.locator(selector).first().evaluate(e=>getComputedStyle(e).fontFamily)).includes('Nanfeng Numeric'));
  let fonts=[];
  if(route!=='settings'){
   const cdp=await page.context().newCDPSession(page);await cdp.send('DOM.enable');await cdp.send('CSS.enable');
   const {root}=await cdp.send('DOM.getDocument');const {nodeId}=await cdp.send('DOM.querySelector',{nodeId:root.nodeId,selector});
   ({fonts}=await cdp.send('CSS.getPlatformFontsForNode',{nodeId}));
   assert(fonts.some(f=>f.isCustomFont&&f.glyphCount>0),`${route} must actually render bundled numeric glyphs`);
   await cdp.detach();
  }
  assert.deepEqual(errors,[]);await page.screenshot({path:`${out}/${route}-${width}.png`});results.push({route,width,fonts,overflow:false});await page.close();
 }
 writeFileSync(out+'/verification.json',JSON.stringify(results,null,2));console.log(`PASS typography: ${results.length} page/width cases, rendered numeric font and page overflow`);
}finally{await browser?.close();await server.close();}
