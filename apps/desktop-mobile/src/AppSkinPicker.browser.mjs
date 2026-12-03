import assert from 'node:assert/strict';
import {createRequire} from 'node:module';
import {createServer} from 'vite';
const {chromium}=createRequire('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json')('playwright');
const entry=`import React from'react';import{createRoot}from'react-dom/client';import{AppearanceSettings,readDisplayPreferences}from'/src/SettingsIndex';import{appSkin,skinStyle}from'/src/appSkins';import'/src/styles.css';import'/src/InvestmentWorkspace';
window.ticks=0;window.NanfengSkinHaptics={tick:()=>window.ticks++};function App(){const[value,setValue]=React.useState(readDisplayPreferences);return <main className="investment-workspace workspace-product" data-skin={appSkin(value.skin).id} style={skinStyle(value.skin)}><section className="investment-main"><AppearanceSettings value={value} onChange={setValue}/></section></main>}createRoot(document.getElementById('root')).render(<App/>);`;
const plugin={name:'skin-fixture',configureServer(s){s.middlewares.use(async(req,res,next)=>{if(!req.url.startsWith('/skin-fixture'))return next();res.setHeader('Content-Type','text/html');res.end(await s.transformIndexHtml(req.url,'<!doctype html><meta name="viewport" content="width=device-width,initial-scale=1"><div id="root"></div><script type="module" src="/@skins.tsx"></script>'))})},resolveId(id){if(id==='/@skins.tsx')return id},load(id){if(id==='/@skins.tsx')return entry}};
const server=await createServer({plugins:[plugin],server:{host:'127.0.0.1',port:0,watch:null,hmr:false}});let browser;
try{
 await server.listen();browser=await chromium.launch({headless:true,executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe'});
 for(const width of [320,413,814]){
  const page=await browser.newPage({viewport:{width,height:947},reducedMotion:'reduce'});page.setDefaultTimeout(5000);
  await page.goto('http://127.0.0.1:'+server.httpServer.address().port+'/skin-fixture');
  await page.getByRole('button',{name:'皮肤：浅金',exact:true}).click();
  const wheel=page.getByRole('listbox',{name:'皮肤滚轮'});await wheel.waitFor();
  assert.equal(await page.evaluate(()=>window.ticks),0,'opening does not vibrate');
  await wheel.press('ArrowDown');await page.waitForFunction(()=>document.querySelector('main').dataset.skin==='jade');
  assert.equal(await page.evaluate(()=>window.ticks),1,'one CLOCK_TICK intent per newly centered option');
  await wheel.press('ArrowDown');await page.waitForFunction(()=>document.querySelector('main').dataset.skin==='pearl');
  assert.equal(await page.evaluate(()=>JSON.parse(localStorage.getItem('nanfeng.display.v1')).skin),'pearl');
  await page.keyboard.press('Escape');assert.equal(await page.getByRole('dialog').count(),0);
  assert.equal(await page.getByRole('button',{name:'皮肤：素瓷'}).evaluate(el=>el===document.activeElement),true,'focus returns to setting');
  await page.reload();await page.getByRole('button',{name:'皮肤：素瓷'}).click();
  assert.equal(await page.getByRole('option',{selected:true}).innerText(),'素瓷\n珍珠白 · 微浮雕\n✓');
  await wheel.press('End');await page.waitForFunction(()=>document.querySelector('main').dataset.skin==='dark');
  await wheel.press('ArrowUp');await page.waitForFunction(()=>document.querySelector('main').dataset.skin==='classic');
  const dialog=await page.getByRole('dialog').boundingBox();assert.ok(dialog.x>=0&&dialog.x+dialog.width<=width&&dialog.y>=0&&dialog.y+dialog.height<=947,'dialog remains within viewport');
  await page.mouse.click(2,2);assert.equal(await page.getByRole('dialog').count(),0,'outside dismisses without a cancel selection row');
  await page.getByRole('button',{name:'皮肤：原版浅色'}).click();await page.evaluate(()=>window.dispatchEvent(new CustomEvent('nanfeng:android-back',{cancelable:true})));await page.getByRole('dialog').waitFor({state:'detached'});
  assert.equal(await page.locator('body').evaluate(el=>el.scrollWidth>innerWidth),false);
  await page.getByRole('button',{name:'皮肤：原版浅色'}).click();
  const box=await wheel.boundingBox();await page.mouse.move(box.x+box.width/2,box.y+box.height/2);await page.mouse.wheel(0,-500);await page.waitForFunction(()=>document.querySelector('main').dataset.skin==='copper');
  await page.getByRole('button',{name:'完成',exact:true}).click();
  assert.equal(await page.getByRole('dialog').count(),0);
  console.log('PASS skin scroll/keys, one tick per center, persistence, outside/Escape/Android Back and geometry '+width+'px');
  await page.close();
 }
}finally{await browser?.close();await server.close()}
