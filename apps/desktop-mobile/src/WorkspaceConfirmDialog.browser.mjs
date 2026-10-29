import assert from 'node:assert/strict';
import {writeFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {createServer} from 'vite';
const require=createRequire('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json');
const {chromium}=require('playwright');
const entry=`import React from 'react';import {createRoot} from 'react-dom/client';import {InvestmentWorkspace} from '/src/InvestmentWorkspace.tsx';import '/src/styles.css';import '/src/compact-navigation.css';
window.destroyed=0;window.saved=0;window.failExit=true;
const preferences={revision:4,feature_review:{funds:'keep'},report_currency:'CNY',hide_financial_data:false,ai_execution_enabled:false};
const profile={username:'布局检查',email:'layout@local.invalid',device_id:'dialog-fixture',verified_ms:1000};
const lifecycle={async onCloseRequested(fn){window.requestClose=()=>{let prevented=false;fn({preventDefault(){prevented=true}});return prevented};return ()=>{}},async destroy(){if(window.failExit)throw Error('隔离退出失败');window.destroyed++}};
createRoot(document.getElementById('root')).render(React.createElement(InvestmentWorkspace,{profile,preferences,busy:false,devices:[],onCheck(){},onDevices(){},onLogout(){throw Error('unexpected logout')},onRevoke(){},sample:'',sampleEnabled:true,onSampleChange(){},onSaveSample(){},onSavePreferences:async value=>{window.saved++;return value},windowLifecycle:lifecycle}));`;
const plugin={name:'workspace-confirm-dialog',configureServer(s){s.middlewares.use(async(req,res,next)=>{if(!req.url?.startsWith('/confirm-dialog-check'))return next();res.setHeader('Content-Type','text/html; charset=utf-8');res.end(await s.transformIndexHtml(req.url,'<!doctype html><link rel="icon" href="data:,"><meta name="viewport" content="width=device-width,initial-scale=1"><div id="root"></div><script type="module" src="/@confirm-dialog-check.jsx"></script>'));});},resolveId(id){if(id==='/@confirm-dialog-check.jsx')return '\0confirm-dialog-check.jsx'},load(id){if(id==='\0confirm-dialog-check.jsx')return entry}};
const server=await createServer({server:{host:'127.0.0.1',port:0,watch:null,hmr:false},plugins:[plugin]});
const out='../../.runtime/ui-implementation-20261014/',receipts=[];let browser;
try{
 await server.listen();browser=await chromium.launch({headless:true,executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe'});
 for(const [screen,width,height] of [['inner',842,641],['outer',412,732],['narrow',320,568]]){
  const page=await browser.newPage({viewport:{width,height},hasTouch:true,isMobile:true});const errors=[];page.on('pageerror',e=>errors.push(e.message));page.setDefaultTimeout(10000);
  await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/confirm-dialog-check`);
  await page.getByRole('button',{name:'打开个人中心',exact:true}).click();await page.getByRole('button',{name:'设置',exact:true}).click();
  await page.getByRole('button',{name:'外观与行情',exact:true}).click();await page.getByRole('button',{name:'报表币种',exact:true}).click();
  const currency=page.locator('select[aria-label="默认报告币"]');
  // Use the real settings field and close boundary; never inject dirty state.
  await currency.selectOption('USD');await currency.focus();
  const before=await page.locator('.investment-main').evaluate(e=>e.scrollTop);
  assert.equal(await page.evaluate(()=>window.requestClose()),true);
  const dialog=page.getByRole('dialog',{name:'退出南枫智投',exact:true});await dialog.waitFor();
  assert.equal(await dialog.evaluate(e=>e instanceof HTMLDialogElement&&e.open),true,'confirmation must own native modal focus/inertness');
  const keep=dialog.getByRole('button',{name:'继续编辑',exact:true}),exit=dialog.getByRole('button',{name:'确认退出',exact:true});await keep.focus();
  await page.keyboard.press('Shift+Tab');assert.equal(await exit.evaluate(e=>e===document.activeElement),true);
  await page.keyboard.press('Tab');assert.equal(await keep.evaluate(e=>e===document.activeElement),true);
  await keep.hover();const geometry=await dialog.evaluate(e=>{const r=e.getBoundingClientRect();return {x:r.x,y:r.y,w:r.width,h:r.height,scroll:e.scrollHeight,client:e.clientHeight}});
  assert.ok(geometry.x>=15&&geometry.y>=15&&geometry.x+geometry.w<=width-15&&geometry.y+geometry.h<=height-15,JSON.stringify(geometry));
  const appearance=await keep.evaluate(e=>{const s=getComputedStyle(e);return {bg:s.backgroundColor,border:s.borderTopWidth,height:e.getBoundingClientRect().height,radius:s.borderRadius}});
  const channels=appearance.bg.match(/\d+/g).slice(0,3).map(Number);assert.equal(new Set(channels).size,1);assert.equal(appearance.border,'0px');assert.ok(appearance.height>=48);
  await page.screenshot({path:out+`workspace-confirm-${screen}.png`});
  await page.keyboard.press('Escape');await dialog.waitFor({state:'hidden'});assert.equal(await currency.inputValue(),'USD');assert.equal(await currency.evaluate(e=>e===document.activeElement),true);assert.ok(Math.abs(await page.locator('.investment-main').evaluate(e=>e.scrollTop)-before)<1);
  assert.equal(await page.evaluate(()=>window.requestClose()),true);await dialog.waitFor();await exit.click();await dialog.getByRole('alert').waitFor();assert.equal(await page.evaluate(()=>window.destroyed),0);assert.equal(await currency.inputValue(),'USD');
  assert.equal(await page.evaluate(()=>{const event=new Event('nanfeng:android-back',{cancelable:true});window.dispatchEvent(event);return event.defaultPrevented}),true);await dialog.waitFor({state:'hidden'});
  assert.equal(await page.evaluate(()=>window.requestClose()),true);await dialog.waitFor();await keep.click();await dialog.waitFor({state:'hidden'});assert.equal(await currency.inputValue(),'USD');
  assert.equal(await page.evaluate(()=>window.requestClose()),true);await dialog.waitFor();await page.evaluate(()=>window.failExit=false);await exit.click();assert.equal(await page.evaluate(()=>window.destroyed),1);assert.equal(await page.evaluate(()=>window.saved),0);assert.deepEqual(errors,[]);
  receipts.push({screen,geometry,appearance,realWorkspaceDraftGuard:true,nativeModalFocus:true,escapeAndAndroidCancelPreserveDraft:true,failedExitPreservesDraft:true,explicitExitOnly:true});await page.close();
 }
 writeFileSync(out+'workspace-confirm-dialog-browser.json',JSON.stringify(receipts,null,2));console.log('PASS 3 widths: original settings dirty/close/cancel/error/explicit exit, modal focus and neutral geometry');
}finally{await browser?.close();await server.close();}
