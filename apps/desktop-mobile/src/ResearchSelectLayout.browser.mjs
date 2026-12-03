import assert from 'node:assert/strict';
import {writeFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {createServer} from 'vite';
const require=createRequire(process.env.PLAYWRIGHT_PACKAGE??'/Users/nanzhufeng/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/node_modules/playwright/package.json'),{chromium}=require('playwright');
const entry=`import React,{useState} from 'react';import {createRoot} from 'react-dom/client';import {ResearchSelect} from '/src/ResearchSelect.tsx';import '/src/styles.css';const h=React.createElement;
function App(){const [count,setCount]=useState(2),[value,setValue]=useState('0');window.loadOptions=()=>setCount(24);window.selection=value;return h('div',{className:'investment-workspace workspace-product'},h('main',{className:'investment-main',style:{height:'100dvh',overflow:'auto'}},h('div',{style:{height:190,flexShrink:0}}),h('div',{style:{flexShrink:0,margin:'0 24px',width:'min(300px,calc(100% - 48px))'}},h(ResearchSelect,{label:'研究范围',value,onValueChange:setValue},Array.from({length:count},(_,i)=>h('option',{key:i,value:String(i)},i===23?'最后一个研究范围':'研究范围 '+(i+1))))),h('div',{style:{height:1400,flexShrink:0}})))};createRoot(document.getElementById('root')).render(h(App));`;
const server=await createServer({server:{host:'127.0.0.1',port:0,watch:null,hmr:false},plugins:[{name:'select-layout',configureServer(s){s.middlewares.use(async(req,res,next)=>{if(req.url!=='/select-layout')return next();res.setHeader('Content-Type','text/html; charset=utf-8');res.end(await s.transformIndexHtml(req.url,'<!doctype html><html lang="zh-CN"><head><meta name="viewport" content="width=device-width,initial-scale=1"></head><body><div id="root"></div><script type="module" src="/@select-layout.js"></script></body></html>'));});},resolveId(id){if(id==='/@select-layout.js')return '\0select-layout.js'},load(id){if(id==='\0select-layout.js')return entry}}]});
let browser;const receipts=[],errors=[];
try{
 await server.listen();browser=await chromium.launch({headless:true,executablePath:process.env.CHROME_BIN??'/Applications/Google Chrome.app/Contents/MacOS/Google Chrome'});
 for(const [screen,width,height] of [['inner',842,641],['outer',412,732],['short',412,480]]){
  const page=await browser.newPage({viewport:{width,height}});page.on('pageerror',e=>errors.push(e.message));await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/select-layout`);
  const trigger=page.getByRole('button',{name:'研究范围',exact:true});await trigger.click();const dialog=page.getByRole('dialog',{name:'研究范围选项'});await dialog.waitFor();
  const rect=()=>dialog.evaluate(e=>{const r=e.getBoundingClientRect();return {x:r.x,y:r.y,w:r.width,h:r.height,bottom:r.bottom,scroll:e.scrollHeight>e.clientHeight}});
  assert.equal(await dialog.getByRole('button',{name:'取消选择',exact:true}).count(),0);await page.mouse.click(2,2);await dialog.waitFor({state:'detached'});assert.equal(await page.evaluate(()=>window.selection),'0');await trigger.click();await dialog.waitFor();
  const before=await rect();await page.evaluate(()=>window.loadOptions());await dialog.getByRole('option').nth(23).waitFor();await page.waitForTimeout(100);const expanded=await rect();
  assert.ok(expanded.y>=16&&expanded.bottom<=height-16,`${screen} asynchronous options escaped viewport: ${JSON.stringify(expanded)}`);
  assert.ok(expanded.scroll,'long options must scroll within the popup');
  await page.keyboard.press('End');assert.equal(await page.evaluate(()=>document.activeElement?.textContent),'最后一个研究范围');await page.keyboard.press('Enter');await dialog.waitFor({state:'detached'});assert.equal(await page.evaluate(()=>window.selection),'23');assert.equal(await trigger.evaluate(e=>document.activeElement===e),true);
  await trigger.click();await dialog.waitFor();await page.evaluate(()=>document.querySelector('.investment-main').scrollTop=500);assert.equal(await page.locator('.investment-main').evaluate(e=>e.scrollTop),500,'test must establish a real background scroll offset');await page.keyboard.press('Escape');await dialog.waitFor({state:'detached'});assert.equal(await page.locator('.investment-main').evaluate(e=>e.scrollTop),500,`${screen} returning focus changed background scroll`);
  // A real tap near the lower edge must still open a fully reachable option list.
  await trigger.scrollIntoViewIfNeeded();await trigger.click();await dialog.waitFor();await page.keyboard.press('Home');await page.screenshot({path:`../../.runtime/ui-implementation-20261014/research-select-layout-${screen}.png`});await page.keyboard.press('Escape');
  assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth),false);receipts.push({screen,before,expanded,keyboardSelection:true,focusAndScrollPreserved:true});await page.close();
 }
 assert.deepEqual(errors,[]);writeFileSync('../../.runtime/ui-implementation-20261014/research-select-layout-browser.json',JSON.stringify(receipts,null,2));console.log('PASS three-screen shared selector resize, bounded popup, keyboard selection and focus return');
}finally{await browser?.close();await server.close();}
