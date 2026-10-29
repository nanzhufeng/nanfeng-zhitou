import assert from 'node:assert/strict';
import {writeFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {createServer} from 'vite';
const require=createRequire('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json'),{chromium}=require('playwright');
const entry=`import React from 'react';import {createRoot} from 'react-dom/client';import {FundAssetWorkspace} from '/src/FundAssetWorkspace.tsx';import {FundSummaryPanel} from '/src/FundSummaryPanel.tsx';import {PreviewShell} from '/design/PreviewShell.tsx';const h=React.createElement;window.calls=[];
async function request(operation){window.calls.push(operation);if(operation.action==='summary_scope_view')return {summary_scope_inventory:{cash:[],groups:[],scopes:[]}};if(operation.action==='summary_history')return {summary_history:[]};if(operation.action==='portfolio_return_history_page')return {portfolio_return_history:[]};throw Error('unexpected write or read '+operation.action)};
createRoot(document.getElementById('root')).render(h(PreviewShell,{page:'funds'},h(FundAssetWorkspace,{active:true,summary:(showSources,onBack)=>h(FundSummaryPanel,{owner:'isolated-fund-return',active:true,readonly:true,revision:1,request,showSources,onBack}),holdings:h('div',{style:{minHeight:900}},'基金持仓来源待读取'),confirmation:h('label',null,'交易草稿',h('input',{'aria-label':'基金交易草稿',defaultValue:''})),reconciliation:null,exposure:null})));`;
const plugin={name:'fund-analysis-return',configureServer(s){s.middlewares.use(async(req,res,next)=>{if(req.url!=='/fund-analysis-return')return next();res.setHeader('Content-Type','text/html; charset=utf-8');res.end(await s.transformIndexHtml(req.url,'<!doctype html><meta name="viewport" content="width=device-width,initial-scale=1"><div id="root"></div><script type="module" src="/@fund-analysis-return.js"></script>'));});},resolveId(id){if(id==='/@fund-analysis-return.js')return '\0fund-analysis-return.js'},load(id){if(id==='\0fund-analysis-return.js')return entry}};
const server=await createServer({server:{host:'127.0.0.1',port:0,watch:null,hmr:false},plugins:[plugin]});let browser;const receipts=[];
try{
 await server.listen();browser=await chromium.launch({headless:true,executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe'});
 for(const [screen,width,height] of [['inner',814,839],['outer',413,896]]){
  const page=await browser.newPage({viewport:{width,height}}),errors=[];page.setDefaultTimeout(10000);page.on('pageerror',e=>errors.push(e.message));await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/fund-analysis-return`);
  await page.getByRole('navigation',{name:'基金业务',exact:true}).getByRole('button',{name:'交易确认',exact:true}).click();const draft=page.getByRole('textbox',{name:'基金交易草稿',exact:true});await draft.fill('保留原交易草稿');
  const trigger=page.locator('.confirmed-asset-actions').getByRole('button',{name:'更多',exact:true}),menu=page.getByRole('navigation',{name:'基金更多',exact:true});
  for(const label of ['收益分析','配置分析','风险分析']){
   await trigger.scrollIntoViewIfNeeded();const offset=await page.locator('.investment-main').evaluate(e=>e.scrollTop);await trigger.click();await menu.waitFor();
   await menu.getByRole('button',{name:label,exact:true}).click();const dialog=page.getByRole('dialog',{name:'资产分析',exact:true});await dialog.waitFor();assert.equal(await dialog.locator('h1').innerText(),label);
   assert.equal(await page.locator('.asset-more-page:visible').count(),0);await dialog.getByRole('button',{name:'返回资产',exact:true}).click();await dialog.waitFor({state:'detached'});
   assert.equal(await page.locator('.investment-main').evaluate(e=>e.scrollTop),offset,`${screen}/${label} lost original fund position`);
   assert.equal(await trigger.evaluate(e=>document.activeElement===e),true,`${screen}/${label} lost original fund trigger focus`);
   assert.equal(await draft.inputValue(),'保留原交易草稿');assert.equal(await page.getByRole('navigation',{name:'基金业务',exact:true}).getByRole('button',{name:'交易确认',exact:true}).getAttribute('aria-current'),'page');receipts.push({screen,label,offset,draftPreserved:true});
  }
  await trigger.scrollIntoViewIfNeeded();const sourceOrigin=await page.locator('.investment-main').evaluate(e=>e.scrollTop);await trigger.click();await menu.waitFor();await menu.getByRole('button',{name:'来源与口径',exact:true}).click();
  assert.equal(await page.locator('.fund-asset-business').isVisible(),false,'source reading must not mix in another business panel');
  assert.equal(await page.locator('.fund-summary-reading > .workspace-section-heading h2').innerText(),'来源与口径');assert.equal(await page.locator('.confirmed-asset-actions').isVisible(),false);assert.equal(await page.locator('.investment-main').evaluate(e=>e.scrollTop),0);const heights=await page.locator('.fund-summary-scope select').evaluateAll(items=>items.map(e=>e.getBoundingClientRect().height));assert.ok(heights.every(h=>h===(width>600?38:44)),JSON.stringify(heights));await page.screenshot({path:`../../.runtime/ui-implementation-20261014/fund-source-reading-${screen}.png`});
  await page.getByRole('button',{name:'返回基金汇总',exact:true}).click();assert.equal(await page.locator('.investment-main').evaluate(e=>e.scrollTop),sourceOrigin);assert.equal(await trigger.evaluate(e=>document.activeElement===e),true);
  assert.equal(await page.getByRole('navigation',{name:'基金业务',exact:true}).getByRole('button',{name:'交易确认',exact:true}).getAttribute('aria-current'),'page','source return must preserve the original business tab');assert.equal(await draft.inputValue(),'保留原交易草稿');
  assert.deepEqual(errors,[]);assert.ok(await page.evaluate(()=>window.calls.every(o=>['summary_scope_view','summary_history','portfolio_return_history_page'].includes(o.action))));await page.screenshot({path:`../../.runtime/ui-implementation-20261014/fund-analysis-return-${screen}.png`});await page.close();
 }
 writeFileSync('../../.runtime/ui-implementation-20261014/fund-analysis-return-browser.json',JSON.stringify(receipts,null,2));console.log('PASS six fund secondary-more → analysis → return paths and source return; isolated readonly transport and mounted input continuity');
}finally{await browser?.close();await server.close();}
