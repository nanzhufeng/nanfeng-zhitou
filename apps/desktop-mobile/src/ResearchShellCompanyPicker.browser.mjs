import assert from 'node:assert/strict';
import {createRequire} from 'node:module';
import {mkdirSync,writeFileSync} from 'node:fs';
import {createServer} from 'vite';
const require=createRequire('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json'),{chromium}=require('playwright');
const output='../../.runtime/research-market-ui/';mkdirSync(output,{recursive:true});
const entry=`import React from'react';import{createRoot}from'react-dom/client';import{PreviewShell}from'/design/PreviewShell';import{ValuationPanel}from'/src/ValuationPanel';import'/src/research-workspace-shell.css';
const securities=[{catalog:'us',instrument:'msft',symbol:'MSFT',name:'微软'},{catalog:'us',instrument:'v',symbol:'V',name:'维萨'},{catalog:'us',instrument:'old',symbol:'OLD',name:'旧研究公司'}];window.requests=[];window.mode='ok';window.empty=false;
const request=async r=>{window.requests.push(r);if(r.action!=='valuation_view')throw Error('禁止写入');if(window.mode==='fail')throw Error('断网');return{valuation_view:{scope:{owner:'fixture',catalog:r.selection.catalog,entity:window.mode==='mismatch'?'old':r.selection.entity},research:[],facts:[],calculations:[],reports:[]}}};
const root=createRoot(document.getElementById('root'));window.render=()=>root.render(<PreviewShell page="research"><ValuationPanel readonly={false} confirmedLayout securities={securities} selectableSecurities={window.empty?[]:securities.slice(0,2)} request={request}/></PreviewShell>);window.render();`;
const plugin={name:'picker-check',configureServer(s){s.middlewares.use(async(req,res,next)=>{if(req.url!=='/picker-check'){next();return}res.setHeader('Content-Type','text/html;charset=utf-8');res.end(await s.transformIndexHtml('/picker-check','<!doctype html><html><head><meta name="viewport" content="width=device-width,initial-scale=1"></head><body><div id="root"></div><script type="module" src="/__picker.tsx"></script></body></html>'))})},resolveId(id){if(id==='/__picker.tsx')return id},load(id){if(id==='/__picker.tsx')return entry}};
const server=await createServer({server:{host:'127.0.0.1',port:0,watch:null,hmr:false},plugins:[plugin]});let browser;const receipts=[];
try{
 await server.listen();browser=await chromium.launch({headless:true,executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe'});const url='http://127.0.0.1:'+server.httpServer.address().port;
 for(const [name,width,height] of [['outer',413,947],['inner',814,898],['desktop',1280,900],['narrow',320,740]]){
  const page=await browser.newPage({viewport:{width,height}});page.setDefaultTimeout(10000);const errors=[];page.on('pageerror',e=>errors.push(e.message));
  await page.goto(url+'/design/layout-regression.html');const nav=page.locator('.mobile-bottom-nav');await nav.getByRole('button',{name:'研究',exact:true}).click();const geometries=[];
  for(const tab of ['公司研究','估值','机会观察','日志与会议','公司研究']){
   await page.getByRole('navigation',{name:'研究分类',exact:true}).getByRole('button',{name:tab,exact:true}).click();
   await page.waitForFunction(()=>document.querySelector('.investment-workspace')?.getAttribute('data-bottom-navigation')==='visible');
   const tabs=page.getByRole('navigation',{name:'研究分类',exact:true});geometries.push(await tabs.boundingBox());
   assert.equal(await page.locator('.investment-topbar').getByText('研究',{exact:true}).isVisible(),true);assert.equal(await nav.isVisible(),true);
  }
  for(const box of geometries)for(const key of ['x','y','width','height'])assert.ok(Math.abs(box[key]-geometries[0][key])<.5,`${name}: tab ${key} stable`);
  await page.getByRole('navigation',{name:'研究分类',exact:true}).getByRole('button',{name:'估值',exact:true}).click();
  await page.getByRole('button',{name:'版本对比',exact:true}).click();await page.waitForFunction(()=>document.querySelector('.investment-workspace')?.dataset.bottomNavigation==='hidden');assert.equal(await nav.isVisible(),false);
  await page.getByRole('button',{name:'返回估值概览',exact:true}).click();await page.waitForFunction(()=>document.querySelector('.investment-workspace')?.dataset.bottomNavigation==='visible');
  await page.getByRole('navigation',{name:'研究分类',exact:true}).getByRole('button',{name:'日志与会议',exact:true}).click();
  const newLog=page.getByRole('button',{name:'记录日志',exact:true});assert.equal(await newLog.isEnabled(),true);{await newLog.click();await page.waitForFunction(()=>document.querySelector('.investment-workspace')?.dataset.bottomNavigation==='hidden');await page.getByRole('button',{name:'返回日志与会议',exact:true}).click();}
  await page.goto(url+'/picker-check');const picker=page.getByRole('button',{name:'选择估值公司',exact:true});await picker.waitFor();
  assert.equal(await page.getByRole('button',{name:'切换公司',exact:true}).count(),0);assert.equal(await page.getByRole('button',{name:'从自选选择公司',exact:true}).count(),0);
  assert.ok((await picker.textContent()).includes('未选择公司'));await picker.click();const popup=page.getByRole('dialog',{name:'选择估值公司选项',exact:true});await popup.waitFor();
  assert.deepEqual(await popup.getByRole('option').allTextContents(),['微软 · MSFT','维萨 · V']);const box=await popup.boundingBox();assert.ok(box.x>=0&&box.y>=0&&box.x+box.width<=width&&box.y+box.height<=height);
  if(['outer','inner'].includes(name))await page.screenshot({path:output+name+'-company-picker.png'});
  await popup.getByRole('option',{name:'微软 · MSFT',exact:true}).click();await page.waitForFunction(()=>window.requests.length===1);assert.equal(await popup.count(),0);assert.ok((await picker.textContent()).includes('微软'));await picker.isEnabled();
  assert.deepEqual(await page.evaluate(()=>window.requests[0]),{action:'valuation_view',selection:{catalog:'us',entity:'msft'}});
  await picker.click();await popup.getByRole('option',{name:'维萨 · V',exact:true}).click();await page.waitForFunction(()=>window.requests.length===2);assert.ok((await picker.textContent()).includes('维萨'));
  await picker.click();await page.keyboard.press('Escape');assert.equal(await popup.count(),0);assert.equal(await picker.evaluate(e=>document.activeElement===e),true);
  await page.evaluate(()=>window.mode='mismatch');await picker.click();await popup.getByRole('option',{name:'微软 · MSFT',exact:true}).click();await page.getByRole('alert').filter({hasText:'读取估值失败'}).waitFor();
  await page.evaluate(()=>window.mode='ok');await page.getByRole('button',{name:'重试',exact:true}).click();await page.getByRole('alert').filter({hasText:'读取估值失败'}).waitFor({state:'detached'});
  await page.evaluate(()=>{window.empty=true;window.render()});await picker.click();assert.equal(await popup.getByRole('option').count(),1);assert.equal(await popup.getByRole('option').isDisabled(),true);await page.keyboard.press('Escape');
  assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth),false);assert.deepEqual(errors,[]);
  receipts.push({name,width,height,tabBounds:geometries[0],allFourTabsStable:true,watchlistOnly:true,directApply:true,scopeMismatchRetry:true,emptyList:true,cancelFocus:true});await page.close();
 }
 writeFileSync(output+'research-picker-verification.json',JSON.stringify({passed:receipts.length,failed:0,receipts,scope:'browser geometry and isolated read transport; no device or real account data'},null,2));console.log(JSON.stringify({passed:receipts.length,failed:0,receipt:output+'research-picker-verification.json'}));
}finally{await browser?.close();await server.close()}
