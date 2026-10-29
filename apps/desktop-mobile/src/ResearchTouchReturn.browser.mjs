import assert from 'node:assert/strict';
import {readFileSync,writeFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {createServer} from 'vite';
const require=createRequire('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json'),{chromium}=require('playwright');
const fixture=JSON.parse(readFileSync('../../.runtime/android-identity-qa/research-ordinary-native.json','utf8'));
const entry=`import React from 'react';import {createRoot} from 'react-dom/client';import {ResearchPanel} from '/src/ResearchPanel.tsx';import '/src/InvestmentWorkspace.tsx';import '/src/styles.css';import '/src/compact-navigation.css';
const actual=${JSON.stringify(fixture)},security=actual.boot.securities[0];
window.calls=[];const request=async op=>{window.calls.push(op.action);if(op.action==='accounts')return actual.boot;if(op.action==='research_view'){if(window.readMode==='delay'){window.readMode='normal';return new Promise(resolve=>window.resolveRead=()=>resolve(actual.reopened));}if(window.readMode==='error'){window.readMode='normal';throw Error('本地读取暂不可用，请重试');}return actual.reopened;}throw Error('Unexpected operation '+op.action)};
createRoot(document.getElementById('root')).render(React.createElement('div',{className:'investment-workspace workspace-product','data-page':'research'},React.createElement('main',{className:'investment-main',style:{height:'100dvh',overflow:'auto'}},React.createElement('div',{className:'research-page-content',style:{padding:'24px'}},React.createElement(ResearchPanel,{readonly:location.search.includes('readonly'),storageKind:'ordinary',securities:actual.boot.securities,request,ordinaryResearchTarget:{instrument:security.instrument,catalog:security.catalog,revision:1,origin:'directory'}})))));`;
const server=await createServer({server:{host:'127.0.0.1',port:0,watch:null,hmr:false},plugins:[{name:'research-reading-layout',configureServer(s){s.middlewares.use(async(req,res,next)=>{if(!req.url?.startsWith('/reading-layout'))return next();res.setHeader('Content-Type','text/html; charset=utf-8');res.end(await s.transformIndexHtml(req.url,'<!doctype html><html lang="zh-CN"><head><meta name="viewport" content="width=device-width,initial-scale=1"></head><body><div id="root"></div><script type="module" src="/@reading-layout.jsx"></script></body></html>'));});},resolveId(id){if(id==='/@reading-layout.jsx')return '\0reading-layout.jsx';},load(id){if(id==='\0reading-layout.jsx')return entry;}}]});
let browser;const checks=[],errors=[];
try{
 await server.listen();browser=await chromium.launch({headless:true,executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe'});
 for(const width of [842,412,320])for(const readonly of [false,true]){
  const page=await browser.newPage({viewport:{width,height:732}});page.on('pageerror',e=>errors.push(e.message));
  await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/reading-layout${readonly?'?readonly=1':''}`);
  await page.getByRole('button',{name:'读取此公司研究',exact:true}).click();
  const nav=page.getByRole('navigation',{name:'研究阅读章节'});await nav.waitFor();
  await page.locator('.research-scope-fields label:nth-child(2) .research-choice-trigger').click();await page.getByRole('option').nth(1).click();
  for(const [chapter,label] of [['问题',readonly?'查看研究问题':'编辑研究问题'],['日志',readonly?'查看关联日志':'查看关联日志与编辑'],['正文',readonly?'查看资料':'按需编辑']])for(const backKind of ['button','system']){
   await nav.getByRole('button',{name:chapter,exact:true}).click();
   const trigger=chapter==='正文'?page.locator('.research-detail-heading').getByRole('button',{name:label,exact:true}):page.getByRole('button',{name:label,exact:true});await trigger.scrollIntoViewIfNeeded();
   await trigger.evaluate(e=>{e.addEventListener('pointerdown',event=>{event.preventDefault();document.activeElement?.blur();},{once:true});e.addEventListener('click',()=>window.readingOrigin=document.querySelector('.investment-main').scrollTop,{once:true,capture:true});});
   await trigger.click();const back=page.getByRole('button',{name:'返回阅读',exact:true});await back.waitFor();
   if(backKind==='button')await back.click();else assert.equal(await page.evaluate(()=>window.dispatchEvent(new Event('nanfeng:android-back',{cancelable:true}))),false,'editor must handle Android Back before directory navigation');
   await trigger.waitFor();
   try{await page.waitForFunction(element=>document.activeElement===element,await trigger.elementHandle(),{timeout:1500});}catch(error){console.log(JSON.stringify({width,readonly,chapter,backKind,active:await page.evaluate(()=>({tag:document.activeElement?.tagName,text:document.activeElement?.textContent?.slice(0,90),scroll:document.querySelector('.investment-main')?.scrollTop,origin:window.readingOrigin,heading:[...document.querySelectorAll('.research-detail-heading button')].map(e=>e.textContent),readerHidden:document.querySelector('.research-reader')?.parentElement.hidden,editorHidden:document.querySelector('.research-editor-layer')?.hidden,busy:document.querySelector('.research-workbench')?.getAttribute('aria-busy')}))}));throw error;}

   assert.equal(await trigger.evaluate(e=>document.activeElement===e),true,`${width}/${readonly}/${chapter}/${backKind}: restore actual touch target`);
   assert.ok(Math.abs(await page.locator('.investment-main').evaluate(e=>e.scrollTop)-await page.evaluate(()=>window.readingOrigin))<=2,'restore original scroll');
   assert.equal(await nav.getByRole('button',{name:chapter,exact:true}).getAttribute('aria-pressed'),'true');
   await page.mouse.move(1,1);
   const style=await trigger.evaluate(e=>{const s=getComputedStyle(e);return {background:s.backgroundColor,color:s.color,radius:parseFloat(s.borderRadius),height:e.getBoundingClientRect().height}});
   assert.equal(style.background,'rgb(238, 238, 238)');assert.equal(style.color,'rgb(36, 36, 36)');assert.ok(style.radius>=style.height/2);
   assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth+1),false);
   checks.push({width,readonly,chapter,backKind,actualTouchTarget:true,scopeAndScroll:true,neutralSurface:true});
  }
  assert.ok((await page.evaluate(()=>window.calls)).every(action=>['accounts','research_view'].includes(action)));
  await page.close();
 }
 assert.deepEqual(errors,[]);writeFileSync('../../.runtime/ui-implementation-20261014/research-touch-return-browser.json',JSON.stringify(checks,null,2));console.log(JSON.stringify({passed:checks.length,errors:0,noBusinessWrites:true}));
}finally{await browser?.close();await server.close();}
