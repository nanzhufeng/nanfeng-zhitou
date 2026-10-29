import assert from 'node:assert/strict';
import {createServer} from 'vite';
import {createRequire} from 'node:module';
import {mkdir,readFile,writeFile} from 'node:fs/promises';
import {resolve} from 'node:path';
const require=createRequire(import.meta.url);
const {chromium}=require('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/node_modules/playwright');
const root=resolve('apps/desktop-mobile').replaceAll('\\','/'),output=resolve('.runtime/android-identity-qa/mobile-readonly-root-20261013');
await mkdir(output,{recursive:true});
const actual=JSON.parse(await readFile('.runtime/android-identity-qa/research-ordinary-native.json','utf8'));
const security={id:'US:SYNRESEARCH:USD:stock',symbol:'SYNRESEARCH',name:'Isolated ordinary research',venue:'US',currency:'USD',kind:'stock',changed_ms:1700000000000};
const valuation={scope:actual.reopened.research_view.scope,research:[],facts:[],calculations:[],reports:[],price_comparisons:[]};
const entry=`import '/src/styles.css';import React from 'react';import {createRoot} from 'react-dom/client';import {InvestmentWorkspace} from '/src/InvestmentWorkspace';
const actual=${JSON.stringify(actual)},security=${JSON.stringify(security)},valuation=${JSON.stringify(valuation)};
window.isTauri=true;window.qaCalls=[];
window.__TAURI_INTERNALS__={invoke:async(command,args)=>{window.qaCalls.push({command,namespace:args?.request?.namespace,action:args?.request?.operation?.action,security:args?.request?.security});
 if(command==='build_capabilities')return {platform:'android',assetAccess:true};
 if(command==='asset_access_action')return {supported:true,deviceSecure:true,unlocked:false,generation:'1',scopeGeneration:'1',authenticating:false,method:'strong_biometric_or_device_credential',reason:'locked'};
 if(command==='ordinary_backup_action')return {namespace:'guest',readonly:false,active:null,pending:false,workspaces:null};
 if(command==='ordinary_security_overview')return {...actual.boot,...actual.reopened,valuation_view:valuation};
 if(command==='ordinary_research_action'){const op=args.request.operation;if(op.action==='accounts')return args.request.security?actual.boot:{ordinary_securities:[security]};if(op.action==='research_view')return actual.reopened;if(op.action==='valuation_view')return {valuation_view:valuation};if(op.action==='watch_view')return {watch_view:{reports:[],facts:[],handling:[]}};}
 throw Error('Unexpected QA action '+command);}};
localStorage.setItem('nanfeng.ordinary-watchlist.v1:guest',JSON.stringify({version:1,revision:1,entries:[security]}));
createRoot(document.getElementById('root')).render(<InvestmentWorkspace guest profile={{username:'guest',email:'',device_id:'',verified_ms:0}} busy={false} devices={[]} onCheck={()=>{}} onDevices={()=>{}} onLogout={()=>{}} onRevoke={()=>{}} sample="" onSampleChange={()=>{}} onSaveSample={()=>{}} sampleEnabled={false} windowLifecycle={{onCloseRequested:async()=>()=>{},destroy:async()=>{}}}/>);`;
const server=await createServer({root,logLevel:'error',server:{host:'127.0.0.1',port:0},plugins:[{name:'security-overview-qa',configureServer(s){s.middlewares.use(async(req,res,next)=>{if(req.url==='/'){res.setHeader('Content-Type','text/html');res.end(await s.transformIndexHtml('/',`<html><meta charset="UTF-8"><meta name="viewport" content="width=device-width,initial-scale=1"><div id="root"></div><script type="module" src="/qa-security.tsx"></script></html>`));return;}next();});},resolveId(id){if(id==='/qa-security.tsx')return root+'/__qa_security.tsx';},load(id){if(id===root+'/__qa_security.tsx')return entry;}}]});
let browser;const errors=[],checks=[];
try{
 await server.listen();browser=await chromium.launch({executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
 const page=await browser.newPage({viewport:{width:412,height:915}});page.on('pageerror',e=>errors.push(e.message));await page.goto(server.resolvedUrls.local[0]);
 const nav=page.getByRole('navigation',{name:'常用功能导航',exact:true});
 await nav.getByRole('button',{name:'自选',exact:true}).click();await page.getByRole('button',{name:'查看 SYNRESEARCH · Isolated ordinary research · US · 股票',exact:true}).click();
 const overview=page.getByRole('region',{name:'个股概览',exact:true});await overview.getByText('尚无正式估值，合理价格与空间未知。',{exact:true}).waitFor();
 assert.match(await overview.innerText(),/行情.*未知.*财报.*未知/s);assert.ok((await overview.innerText()).includes(actual.preview.research_preview.publication.frozen_candidate.title));
 for(const width of [412,842]){
  await page.setViewportSize({width,height:915});
  const headingGeometry=await overview.locator(':scope > header').evaluate(e=>({top:e.getBoundingClientRect().top,bottom:e.getBoundingClientRect().bottom,barBottom:document.querySelector('.investment-topbar').getBoundingClientRect().bottom}));
  assert.ok(headingGeometry.top>=headingGeometry.barBottom);assert.ok(headingGeometry.bottom<915);
  const geometry=await page.locator('.ordinary-watchlist').evaluate(e=>({overflow:document.documentElement.scrollWidth>innerWidth,columns:getComputedStyle(e).gridTemplateColumns,listVisible:getComputedStyle(e.querySelector('.ordinary-watchlist-directory')).display!=='none',detailsWidth:e.querySelector('.security-overview').getBoundingClientRect().width}));
  assert.equal(geometry.overflow,false);assert.equal(geometry.listVisible,width===842);assert.ok(geometry.detailsWidth>280);
  assert.equal(await nav.getByRole('button').count(),5);checks.push({width,geometry});await page.screenshot({path:resolve(output,'overview-'+width+'.png')});
 }
 const sources=overview.locator('.security-overview-sources');await sources.locator('summary').first().click();assert.ok((await sources.innerText()).includes(actual.reopened.research_view.facts.find(f=>f.kind==='original').fact.document_sha256));checks.push('known source metadata and unknown data visible');
 await page.setViewportSize({width:412,height:915});await overview.getByRole('button',{name:'进入同证券研究',exact:true}).click();
 const research=page.getByRole('region',{name:'普通本地研究',exact:true});await research.getByRole('button',{name:'读取此自选研究',exact:true}).click();
 await research.getByRole('button',{name:'研究目录',exact:true}).click();await research.getByLabel('已保存研究目录').getByRole('button').first().click();await research.getByRole('region',{name:'研究阅读',exact:true}).waitFor();checks.push('watchlist overview -> same-security research -> saved study reader');
 await nav.getByRole('button',{name:'自选',exact:true}).click();await overview.getByRole('button',{name:'查看同证券估值',exact:true}).click();
 const valuePage=page.getByRole('region',{name:'普通本地估值',exact:true});await valuePage.getByRole('button',{name:'选用此证券核对估值与机会',exact:true}).click();assert.equal(await valuePage.getByLabel('估值证券',{exact:true}).inputValue(),actual.boot.securities[0].instrument);await valuePage.getByRole('button',{name:'读取估值与机会',exact:true}).click();
 await valuePage.getByRole('textbox',{name:'估值发布理由',exact:true}).fill('合成未保存估值理由');checks.push('same-security valuation selection');
 const beforeReadonly=await page.evaluate(()=>window.qaCalls.length);
 await nav.getByRole('button',{name:'自选',exact:true}).click();await overview.getByText('尚无正式估值，合理价格与空间未知。',{exact:true}).waitFor();
 assert.ok((await overview.innerText()).includes(actual.preview.research_preview.publication.frozen_candidate.title));assert.doesNotMatch(await overview.innerText(),/概览暂不读取/);
 await overview.getByRole('button',{name:'重新核对本机资料',exact:true}).click();
 await page.waitForFunction(before=>window.qaCalls.slice(before).some(c=>c.command==='ordinary_security_overview'),beforeReadonly);
 checks.push('overview reads archived research while valuation draft remains');
 await overview.getByRole('button',{name:'查看同证券机会',exact:true}).click();
 const opportunity=page.getByRole('region',{name:'普通本地机会观察',exact:true});await opportunity.getByRole('button',{name:'选用此证券核对估值与机会',exact:true}).click();assert.equal(await opportunity.getByRole('textbox',{name:'估值发布理由',exact:true}).inputValue(),'合成未保存估值理由');assert.equal(await opportunity.getByLabel('估值证券',{exact:true}).inputValue(),actual.boot.securities[0].instrument);checks.push('same-security opportunity retains valuation draft');
 assert.deepEqual(errors,[]);const calls=await page.evaluate(()=>window.qaCalls);assert.ok(calls.filter(c=>c.command==='ordinary_research_action').every(c=>['accounts','research_view','valuation_view','watch_view'].includes(c.action)));assert.ok(calls.filter(c=>c.security).every(c=>c.security.id===security.id));
 await writeFile(resolve(output,'browser-receipt.json'),JSON.stringify({ok:true,checks,pageErrors:errors,noBusinessWrites:true,boundary:'production InvestmentWorkspace and children; synthetic read IPC; no Native/real data'},null,2));console.log(JSON.stringify({ok:true,checks:checks.length,pageErrors:errors.length,noBusinessWrites:true}));
}finally{await browser?.close();await server.close();}
