import assert from 'node:assert/strict';
import {createServer} from 'vite';
import {writeFileSync,mkdirSync} from 'node:fs';
const {chromium}=await import(process.env.NANFENG_PLAYWRIGHT_MODULE??'playwright');
const out=process.env.NANFENG_APPEARANCE_OUTPUT;
if(out)mkdirSync(out,{recursive:true});
const entry=`import React from 'react';import{createRoot}from'react-dom/client';import{AppearanceSettings,readDisplayPreferences}from'/src/SettingsIndex';import{appSkin,skinStyle}from'/src/appSkins';import{IndexQuote}from'/src/IndexQuote';import'/src/styles.css';import'/src/InvestmentWorkspace';
function App(){const[value,setValue]=React.useState(readDisplayPreferences);return <main className="investment-workspace workspace-product" data-chrome-layout="safe-viewport" data-page="settings" data-workspace-depth="detail" data-skin={appSkin(value.skin).id} data-up={value.up} style={skinStyle(value.skin)}><section className="investment-main"><header className="investment-topbar"><h1>外观与显示</h1></header><div className="confirmed-settings-page"><AppearanceSettings value={value} onChange={setValue}/></div><div aria-label="隔离指数配色"><IndexQuote quote={{name:"上涨参考",value:"100.00",change:"+1.00%",tone:"up"}}/><IndexQuote quote={{name:"下跌参考",value:"99.00",change:"-1.00%",tone:"down"}}/></div></section></main>}createRoot(document.getElementById('root')).render(<App/>);`;
const server=await createServer({logLevel:'error',server:{host:'127.0.0.1',port:0,watch:null,hmr:false},plugins:[{name:'appearance-dark',configureServer(s){s.middlewares.use(async(req,res,next)=>{if(req.url!=='/__appearance_dark')return next();res.setHeader('Content-Type','text/html;charset=utf-8');res.end(await s.transformIndexHtml(req.url,'<!doctype html><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><div id="root"></div><script type="module" src="/@appearance-dark.tsx"></script>'))})},resolveId(id){if(id==='/@appearance-dark.tsx')return id},load(id){if(id==='/@appearance-dark.tsx')return entry}}]});
let browser;const results=[],errors=[];
try{
 await server.listen();browser=await chromium.launch({channel:process.env.NANFENG_BROWSER_CHANNEL??'chrome',headless:true});
 for(const width of [360,413,842]){
  const page=await browser.newPage({viewport:{width,height:1000},reducedMotion:'reduce'});
  page.on('pageerror',e=>errors.push(e.message));
  await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/__appearance_dark`);
  await page.getByRole('button',{name:'皮肤：浅金',exact:true}).click();
  const wheel=page.getByRole('listbox',{name:'皮肤滚轮'});
  assert.equal(await page.getByRole('option',{name:/原版暗色/}).count(),1,'dark appearance must be selectable from the real skin picker');
  await wheel.press('End');await page.waitForFunction(()=>document.querySelector('main').dataset.skin==='dark');
  assert.equal(await page.getByRole('option',{selected:true}).getAttribute('id'),'skin-dark');
  await page.keyboard.press('Escape');
  assert.equal(await page.getByRole('button',{name:'皮肤：原版暗色'}).evaluate(e=>e===document.activeElement),true);
  await page.getByRole('button',{name:/绿涨红跌/}).click();
  const read=()=>page.evaluate(()=>({skin:document.querySelector('main').dataset.skin,up:document.querySelector('main').dataset.up,stored:JSON.parse(localStorage.getItem('nanfeng.display.v1')),canvas:getComputedStyle(document.querySelector('main')).backgroundColor,surface:getComputedStyle(document.querySelector('.appearance-setting-surface')).backgroundColor,ink:getComputedStyle(document.querySelector('.app-skin-entry')).color,scrollWidth:document.documentElement.scrollWidth,quotes:[...document.querySelectorAll('.index-quote')].map(e=>getComputedStyle(e).color)}));
  const before=await read();assert.equal(before.canvas,'rgb(30, 30, 30)');assert.equal(before.surface,'rgb(56, 56, 56)');assert.equal(before.ink,'rgb(242, 242, 242)');assert.equal(before.up,'green');assert.equal(before.stored.skin,'dark');assert.deepEqual(before.quotes,['rgb(122, 203, 179)','rgb(242, 142, 151)'],'index quote signs follow the same selected green-up preference');assert.ok(before.scrollWidth<=width);
  if(out)await page.screenshot({path:`${out}/appearance-${width}.jpg`,fullPage:true});
  await page.reload();assert.deepEqual(await read(),before,'reopening restores dark and quote-color independently');
  await page.getByRole('button',{name:'皮肤：原版暗色'}).click();await wheel.press('ArrowUp');await page.getByRole('button',{name:'完成',exact:true}).click();
  assert.equal((await read()).skin,'classic');assert.equal((await read()).up,'green');
  await page.getByRole('button',{name:'恢复默认外观',exact:true}).click();assert.equal((await read()).skin,'copper');assert.equal((await read()).up,'red');
  results.push({width,before,reopened:true,independentUp:true,reset:true});await page.close();
 }
 assert.deepEqual(errors,[]);if(out)writeFileSync(`${out}/appearance-results.json`,JSON.stringify({results,errors,scope:'Production appearance picker and preference persistence in Chrome; no native/financial claims.'},null,2));console.log(JSON.stringify({passed:results.length,errors}));
}finally{await browser?.close();await server.close()}
