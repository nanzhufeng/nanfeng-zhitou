import assert from 'node:assert/strict';
import {createServer} from 'vite';
import {createRequire} from 'node:module';
import {mkdir,writeFile} from 'node:fs/promises';
import {resolve} from 'node:path';
const require=createRequire(import.meta.url);
const {chromium}=require('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/node_modules/playwright');
const root=resolve('apps/desktop-mobile').replaceAll('\\','/');
const output=resolve('.runtime/android-identity-qa/mobile-watchlist-01a1346c');
await mkdir(output,{recursive:true});
// Real production workspace and ordinary store, in a fresh headless browser profile.
// These declarations are isolated synthetic QA inputs, never account holdings.
const entry=`import '/src/styles.css';import '/src/compact-navigation.css';import React from 'react';import {createRoot} from 'react-dom/client';import {InvestmentWorkspace} from '/src/InvestmentWorkspace';
createRoot(document.getElementById('root')).render(<InvestmentWorkspace guest profile={{username:'SYNTHETIC',email:'fixture@local.invalid',device_id:'synthetic'}} busy={false} devices={[]} sample='' sampleEnabled={false} onCheck={()=>{}} onDevices={()=>{}} onLogout={()=>{}} onRevoke={()=>{}} onSampleChange={()=>{}} onSaveSample={()=>{}}/>);`;
const server=await createServer({root,logLevel:'error',server:{host:'127.0.0.1',port:0},plugins:[{name:'isolated-watchlist-qa',configureServer(s){s.middlewares.use(async(req,res,next)=>{if(req.url==='/'){res.setHeader('Content-Type','text/html');res.end(await s.transformIndexHtml('/',`<html><meta charset="UTF-8"><meta name="viewport" content="width=device-width,initial-scale=1"><style>html,body,#root{margin:0;height:100%;}</style><div id="root"></div><script type="module" src="/qa-watchlist.tsx"></script></html>`));return;}next();});},resolveId(id){if(id==='/qa-watchlist.tsx')return root+'/__qa_watchlist.tsx';},load(id){if(id===root+'/__qa_watchlist.tsx')return entry;}}]});
let browser;const errors=[],checks=[];
try{
 await server.listen();browser=await chromium.launch({executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
 const page=await browser.newPage({viewport:{width:412,height:915}});page.on('pageerror',e=>errors.push(e.message));
 await page.goto(server.resolvedUrls.local[0]);
 const nav=page.getByRole('navigation',{name:'常用功能导航'}),watch=page.getByRole('region',{name:'证券自选',exact:true});
 await nav.getByRole('button',{name:'自选',exact:true}).click();
 assert.equal(await watch.locator('.ordinary-watchlist-add').evaluate(e=>e.open),false);
 await watch.getByText('添加证券',{exact:true}).click();
 for(const [venue,name,kind] of [['US','合成同代码美股公司','stock'],['HK','合成同代码港股公司，长名称用于真实布局检查','stock'],['HK','合成同代码港股 ETF','etf']]){
  await watch.getByRole('textbox',{name:'自选证券代码',exact:true}).fill('SYNSAME');await watch.getByRole('textbox',{name:'自选证券名称',exact:true}).fill(name);
  await watch.getByLabel('自选证券市场',{exact:true}).selectOption(venue);await watch.getByLabel('自选证券类别',{exact:true}).selectOption(kind);
  await watch.getByRole('button',{name:'加入自选',exact:true}).click();await page.waitForFunction(()=>document.querySelector('[aria-label="自选证券代码"]').value==='');
 }
 await watch.locator('.ordinary-watchlist-add summary').click();
 for(const width of [412,842]){
  await page.setViewportSize({width,height:915});
  assert.deepEqual(await nav.getByRole('button').allTextContents(),['首页','市场','自选','研究','资产']);
  assert.equal(await watch.locator('.ordinary-watchlist-list article').count(),3);
  assert.equal(await watch.getByRole('button',{name:/^移出自选 /}).count(),0);
  const geometry=await watch.evaluate(e=>({overflow:document.documentElement.scrollWidth>innerWidth,columns:getComputedStyle(e.querySelector('.ordinary-watchlist-list')).gridTemplateColumns,addOpen:e.querySelector('details').open,first:e.querySelector('article').getBoundingClientRect().top}));
  assert.equal(geometry.overflow,false);assert.equal(geometry.addOpen,false);assert.ok(geometry.first<500);checks.push({width,geometry});
  await page.screenshot({path:resolve(output,'watchlist-'+width+'.png')});
 }
 await watch.getByRole('textbox',{name:'搜索自选证券',exact:true}).fill('港股 ETF');assert.equal(await watch.locator('article').count(),1);
 await watch.getByRole('button',{name:'研究 SYNSAME · 合成同代码港股 ETF · HK · ETF',exact:true}).click();
 const target=page.getByRole('region',{name:'来自自选的查询上下文'});await target.waitFor();assert.match(await target.innerText(),/HK · HKD · ETF/);assert.match(await target.innerText(),/尚未核实/);
 assert.equal(await page.getByRole('button',{name:'读取此自选研究',exact:true}).count(),0);
 await target.getByRole('button',{name:'返回自选',exact:true}).click();assert.equal(await watch.getByRole('textbox',{name:'搜索自选证券',exact:true}).inputValue(),'港股 ETF');
 await watch.getByRole('textbox',{name:'搜索自选证券',exact:true}).fill('');await watch.locator('.ordinary-watchlist-add summary').click();
 await watch.getByRole('textbox',{name:'自选证券代码',exact:true}).fill('DRAFT');await watch.getByRole('textbox',{name:'自选证券名称',exact:true}).fill('未保存合成输入');
 await nav.getByRole('button',{name:'市场',exact:true}).click();
 const registry=page.getByRole('region',{name:'市场工具登记',exact:true});await registry.waitFor();
 const urls=['https://multi-asset-comparison.pages.dev','https://tech-analysis.pages.dev','https://earnings-image.pages.dev','https://dca-lab1.pages.dev','https://us-valuation-monitor.pages.dev','https://13f-632.pages.dev/'];
 assert.deepEqual(await registry.locator('a').evaluateAll(links=>links.map(a=>a.getAttribute('href'))),urls);
 assert.doesNotMatch(await registry.innerText(),/Level 0|总控登记/);assert.equal(await registry.locator('details[open]').count(),0);
 for(const width of [412,842]){
  await page.setViewportSize({width,height:915});
  const geometry=await registry.evaluate(e=>({overflow:document.documentElement.scrollWidth>innerWidth,columns:getComputedStyle(e.querySelector('.market-tool-grid')).gridTemplateColumns}));assert.equal(geometry.overflow,false);checks.push({marketWidth:width,geometry});
  await page.screenshot({path:resolve(output,'market-'+width+'.png')});
 }
 const firstLink=registry.locator('a').first();await firstLink.focus();assert.equal(await firstLink.evaluate(e=>document.activeElement===e),true);
 // Activate the actual hyperlink with Enter. Only external navigation is intercepted.
 const opened=[];await page.context().route('https://multi-asset-comparison.pages.dev/**',route=>{opened.push(route.request().url());return route.fulfill({status:200,contentType:'text/html',body:'<title>Isolated navigation boundary</title>'});});
 const popup=page.waitForEvent('popup');await page.keyboard.press('Enter');const openedPage=await popup;await openedPage.waitForLoadState();assert.equal(new URL(openedPage.url()).origin,urls[0]);await openedPage.close();assert.ok(opened.length);
 await nav.getByRole('button',{name:'自选',exact:true}).click();assert.equal(await watch.getByRole('textbox',{name:'自选证券名称',exact:true}).inputValue(),'未保存合成输入');
 await page.setViewportSize({width:412,height:915});assert.equal(await watch.getByRole('textbox',{name:'自选证券代码',exact:true}).inputValue(),'DRAFT');
 await watch.getByRole('button',{name:'管理自选',exact:true}).click();await watch.getByRole('button',{name:'移出自选 SYNSAME · HK · etf',exact:true}).click();await page.waitForFunction(()=>document.querySelectorAll('.ordinary-watchlist-list article').length===2);assert.equal(await watch.locator('article').count(),2);
 const saved=await page.evaluate(()=>JSON.parse(localStorage.getItem('nanfeng.ordinary-watchlist.v1:guest')));assert.deepEqual(saved.entries.map(e=>e.id),['US:SYNSAME:USD:stock','HK:SYNSAME:HKD:stock']);
 assert.deepEqual(errors,[]);
 const receipt={ok:true,checks,errors,ordinaryStore:true,exactHandoffContext:true,unverifiedMappingBlocksRead:true,draftSurvivesNavigationAndFold:true,removalKeepsOtherMarkets:true,allSixUrls:true,keyboardHyperlink:true,externalNavigationIntercepted:true,native:false,realWebsiteHealth:false};
 await writeFile(resolve(output,'receipt.json'),JSON.stringify(receipt,null,2));console.log(JSON.stringify(receipt));
}finally{await browser?.close();await server.close();}
