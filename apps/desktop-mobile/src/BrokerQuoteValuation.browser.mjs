import assert from 'node:assert/strict';
import {readFileSync,writeFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {createServer} from 'vite';
const {chromium}=createRequire('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json')('playwright');
const fixture=JSON.parse(readFileSync('../../.runtime/ibkr-read/display-fixture.json','utf8'));
fixture.display.source.positions[0]={...fixture.display.source.positions[0],symbol:'MSFT',description:'微软',listing_exchange:'NASDAQ'};
const entry=`import React from'react';import{createRoot}from'react-dom/client';import{BrokerStatementAssets}from'/src/BrokerStatementAssets.tsx';import{BrokerCredentialsContext}from'/src/BrokerTokenSettings.tsx';import{AssetLiveContext}from'/src/AssetSourceContext.ts';
const f=${JSON.stringify(fixture).replaceAll('<','\\u003c')};window.ops=[];window.calls=[];window.price='130';window.failQuotes=false;window.isTauri=true;
window.__TAURI_INTERNALS__={invoke:async(command,{request})=>{if(command!=='public_market_request'||request.action!=='quotes')throw Error('Unexpected command');window.calls.push(structuredClone(request));if(window.failQuotes)throw Error('行情连接暂不可用');const v=Array(50).fill('');v[0]='200';v[1]='Microsoft';v[2]='MSFT';v[3]=window.price;v[4]='129';v[5]='129';v[30]='20261022160000';v[32]='0.78';v[33]='150';v[34]='120';return{body:'v_usMSFT="'+v.join('~')+'";',fetchedMs:Date.now()}}};
const channel={scope:'owner-one',owner:'1'.repeat(32),month:async()=>({view:{source:'a'.repeat(64),jobs:[],raw:[f.raw],has_more:false},status:'read'})};
const read=async operation=>{window.ops.push(operation);if(operation.action!=='broker_month_statement_read')throw Error('Unexpected private mutation');return{broker_statement:f.display}};
const root=createRoot(document.getElementById('root'));window.render=(active=true,scope='owner-one')=>root.render(React.createElement(AssetLiveContext.Provider,{value:active},React.createElement(BrokerCredentialsContext.Provider,{value:{...channel,scope}},React.createElement(BrokerStatementAssets,{request:read}))));window.render();`;
const plugin={name:'broker-quote-replay',configureServer(s){s.middlewares.use(async(req,res,next)=>{if(req.url!=='/broker-quotes')return next();res.setHeader('Content-Type','text/html; charset=utf-8');res.end(await s.transformIndexHtml(req.url,'<!doctype html><meta name="viewport" content="width=device-width,initial-scale=1"><div id="root"></div><script type="module" src="/@broker-quotes.js"></script>'));});},resolveId(id){if(id==='/@broker-quotes.js')return '\0broker-quotes.js'},load(id){if(id==='\0broker-quotes.js')return entry}};
const server=await createServer({server:{host:'127.0.0.1',port:0,watch:null,hmr:false},plugins:[plugin]});let browser;const results=[];
try{
 await server.listen();browser=await chromium.launch({headless:true,executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe'});
 for(const width of [413,814]){
  const page=await browser.newPage({viewport:{width,height:900}}),errors=[];page.on('pageerror',e=>errors.push(e.message));
  await page.clock.install({time:new Date('2026-10-23T04:00:00Z')});await page.goto('http://127.0.0.1:'+server.httpServer.address().port+'/broker-quotes');
  await page.getByRole('heading',{name:'参考资产估算',exact:true}).waitFor();await page.getByText('1112.96',{exact:true}).waitFor();
  assert.equal(await page.getByText('260.00 USD',{exact:true}).count(),1);assert.equal(await page.getByText('130 USD',{exact:true}).count(),1);
  assert.equal(await page.getByText('报表期末现金',{exact:true}).count(),1);assert.equal(await page.getByText('20261022160000 · 腾讯财经 · 参考报价',{exact:true}).count(),1);
  assert.equal(await page.getByText('价格变动估算',{exact:true}).count(),1);assert.equal(await page.getByText('今日盈亏',{exact:true}).count(),0);
  await page.getByRole('button',{name:'报表原值',exact:true}).click();await page.getByText('246.913578 USD',{exact:true}).waitFor();await page.getByRole('heading',{name:'报表期末净值',exact:true}).waitFor();
  let calls=await page.evaluate(()=>window.calls.length);await page.clock.fastForward(16000);assert.equal(await page.evaluate(()=>window.calls.length),calls,'Report-only mode stops quote requests');
  await page.evaluate(()=>window.price='140');await page.getByRole('button',{name:'行情估值',exact:true}).click();await page.getByText('280.00 USD',{exact:true}).waitFor();await page.getByText('1132.96',{exact:true}).waitFor();
  await page.getByRole('button',{name:'隐藏金额',exact:true}).click();assert.equal(await page.getByText('280.00 USD',{exact:true}).count(),0);assert.equal(await page.getByText('140 USD',{exact:true}).count(),0);await page.getByRole('button',{name:'显示金额',exact:true}).click();
  await page.evaluate(()=>window.render(false));await page.getByRole('heading',{name:'报表期末净值',exact:true}).waitFor();calls=await page.evaluate(()=>window.calls.length);await page.clock.fastForward(16000);assert.equal(await page.evaluate(()=>window.calls.length),calls,'Hidden asset surface stops quote requests');
  await page.evaluate(()=>window.render(true));await page.getByText('280.00 USD',{exact:true}).waitFor();
  await page.evaluate(()=>window.failQuotes=true);await page.clock.fastForward(100000);await page.getByRole('heading',{name:'报表期末净值',exact:true}).waitFor();await page.getByText('246.913578 USD（报表）',{exact:true}).waitFor();
  assert.equal(await page.getByText('280.00 USD',{exact:true}).count(),0,'Expired quote cannot appear as a current valuation');
  const payloads=await page.evaluate(()=>window.calls);for(const request of payloads)assert.deepEqual(request,{action:'quotes',symbols:['usMSFT']},'Quote providers receive only public instrument symbols');
  const privateOps=await page.evaluate(()=>window.ops);assert.ok(privateOps.length>0);assert.ok(privateOps.every(o=>o.action==='broker_month_statement_read'),'No finance mutation');
  assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth),false);assert.deepEqual(errors,[]);
  results.push({width,quoteValuation:true,reportedCash:true,exactDecimals:true,masking:true,inactivePause:true,staleFallback:true,privateDataNotSent:true,readOnly:true});await page.close();
 }
 writeFileSync('../../.runtime/ibkr-read/quote-browser.json',JSON.stringify(results,null,2));console.log('PASS broker quote estimates/report comparison, exact amounts, masking, stale/visibility guards and no private outbound data at two widths');
}finally{await browser?.close();await server.close();}
