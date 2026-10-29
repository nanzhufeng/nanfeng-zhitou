import assert from 'node:assert/strict';
import {createServer} from 'vite';
import {createRequire} from 'node:module';
import {mkdir,readFile,writeFile} from 'node:fs/promises';
import {resolve} from 'node:path';
const require=createRequire(import.meta.url);
const {chromium}=require('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/node_modules/playwright');
const root=resolve('apps/desktop-mobile').replaceAll('\\','/'),output=resolve('.runtime/android-identity-qa/mobile-valuation-01a134f8');
await mkdir(output,{recursive:true});
const actual=JSON.parse(await readFile('.runtime/android-identity-qa/research-ordinary-native.json','utf8'));
const valuation=JSON.parse(await readFile('.runtime/android-identity-qa/questions-final-facts.json','utf8')).research;
const security={id:'US:SYNRESEARCH:USD:stock',symbol:'SYNRESEARCH',name:'Isolated ordinary research',venue:'US',currency:'USD',kind:'stock',changed_ms:1700000000000};
const entry=`import '/src/styles.css';import React from 'react';import {createRoot} from 'react-dom/client';import {InvestmentWorkspace} from '/src/InvestmentWorkspace';
const actual=${JSON.stringify(actual)},security=${JSON.stringify(security)},valuation=${JSON.stringify(valuation)};
window.isTauri=true;window.qaCalls=[];
window.__TAURI_INTERNALS__={invoke:async(command,args)=>{window.qaCalls.push({command,action:args?.request?.operation?.action,security:args?.request?.security});
 if(command==='build_capabilities')return {platform:'android',assetAccess:true};
 if(command==='asset_access_action')return {supported:true,deviceSecure:true,unlocked:false,generation:'1',scopeGeneration:'1',authenticating:false,method:'strong_biometric_or_device_credential',reason:'locked'};
 if(command==='ordinary_backup_action')return {namespace:'guest',readonly:false,active:null,pending:false,workspaces:null};
 if(command==='ordinary_security_overview')return {...actual.boot,...actual.reopened,valuation_view:valuation};
 if(command==='ordinary_research_action'){const op=args.request.operation;if(op.action==='accounts')return args.request.security?actual.boot:{ordinary_securities:[security]};if(op.action==='research_view')return actual.reopened;if(op.action==='valuation_view')return {valuation_view:valuation};if(op.action==='watch_view')return {watch_view:{reports:[],facts:[],handling:[]}};}
 throw Error('Unexpected QA action '+command);}};
localStorage.setItem('nanfeng.ordinary-watchlist.v1:guest',JSON.stringify({version:1,revision:1,entries:[security]}));
createRoot(document.getElementById('root')).render(<InvestmentWorkspace guest profile={{username:'guest',email:'',device_id:'',verified_ms:0}} busy={false} devices={[]} onCheck={()=>{}} onDevices={()=>{}} onLogout={()=>{}} onRevoke={()=>{}} sample="" onSampleChange={()=>{}} onSaveSample={()=>{}} sampleEnabled={false} windowLifecycle={{onCloseRequested:async()=>()=>{},destroy:async()=>{}}}/>);`;
const server=await createServer({root,server:{host:'127.0.0.1',port:0,strictPort:false,hmr:false,watch:null},plugins:[{name:'valuation-reading-qa',configureServer(s){s.middlewares.use(async(req,res,next)=>{if(req.url==='/'){res.setHeader('Content-Type','text/html');res.end(await s.transformIndexHtml('/',`<html><meta charset="UTF-8"><meta name="viewport" content="width=device-width,initial-scale=1"><div id="root"></div><script type="module" src="/qa-valuation.tsx"></script></html>`));return;}next();});},resolveId(id){if(id==='/qa-valuation.tsx')return root+'/__qa_valuation.tsx';},load(id){if(id===root+'/__qa_valuation.tsx')return entry;}}]});
let browser;const errors=[],checks=[];
try{
 await server.listen();browser=await chromium.launch({executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
 const page=await browser.newPage({viewport:{width:412,height:915}});page.on('pageerror',e=>errors.push(e.message));await page.goto(server.resolvedUrls.local[0]);
 const nav=page.getByRole('navigation',{name:'常用功能导航',exact:true});await nav.getByRole('button',{name:'自选',exact:true}).click();
 await page.getByRole('button',{name:'查看 SYNRESEARCH · Isolated ordinary research · US · 股票',exact:true}).click();
 const overview=page.getByRole('region',{name:'个股概览',exact:true});await overview.getByRole('button',{name:'查看同证券估值',exact:true}).click();
 const valuePage=page.getByRole('region',{name:'普通本地估值',exact:true});await valuePage.getByRole('button',{name:'选用此证券核对估值与机会',exact:true}).click();await valuePage.getByRole('button',{name:'读取估值与机会',exact:true}).click();
 const results=page.getByRole('region',{name:'估值结果与机会条件',exact:true});await results.waitFor();
 assert.match(await results.innerText(),/公允价值区间 10 — 60 USD/);assert.match(await results.innerText(),/极具吸引力价格 6 USD/);assert.match(await results.innerText(),/现金与预留 · 未知/);assert.match(await results.innerText(),/仓位上限 · 未知/);checks.push('same-security frozen values and missing financial gates visible');
 for(const width of [412,842]){
  await page.setViewportSize({width,height:915});await results.scrollIntoViewIfNeeded();
  const geometry=await results.evaluate(e=>({overflow:document.documentElement.scrollWidth>innerWidth,columns:getComputedStyle(e).gridTemplateColumns,preVisible:[...e.querySelectorAll('pre')].some(p=>p.checkVisibility()),width:e.getBoundingClientRect().width}));
  assert.equal(geometry.overflow,false);assert.equal(geometry.preVisible,false);assert.equal(geometry.columns.split(' ').length,width===842?2:1);assert.equal(await nav.getByRole('button').count(),5);checks.push({width,geometry});await page.screenshot({path:resolve(output,'reading-'+width+'.png')});
 }
 const frozen=results.locator('details.valuation-reading-card').first();await frozen.getByText('核对冻结研究与财务来源',{exact:true}).click();assert.match(await frozen.innerText(),/冻结.*财务|财务.*冻结/);checks.push('frozen source drilldown retains exact source readers');
 const editor=valuePage.getByLabel('估值假设编辑',{exact:true});await editor.locator(':scope > summary').click();await valuePage.getByRole('textbox',{name:'估值发布理由',exact:true}).fill('手机未保存假设理由');await editor.locator(':scope > summary').click();
 await page.setViewportSize({width:412,height:915});await nav.getByRole('button',{name:'自选',exact:true}).click();await overview.getByRole('button',{name:'查看同证券机会',exact:true}).click();
 const opportunity=page.getByRole('region',{name:'普通本地机会观察',exact:true});await opportunity.getByRole('button',{name:'选用此证券核对估值与机会',exact:true}).click();await opportunity.getByLabel('估值假设编辑',{exact:true}).locator(':scope > summary').click();assert.equal(await opportunity.getByRole('textbox',{name:'估值发布理由',exact:true}).inputValue(),'手机未保存假设理由');checks.push('412/842 and same-security opportunity keep mounted unsaved editor');
 assert.deepEqual(errors,[]);const calls=await page.evaluate(()=>window.qaCalls);assert.ok(calls.filter(c=>c.command==='ordinary_research_action').every(c=>['accounts','research_view','valuation_view','watch_view'].includes(c.action)));assert.equal(await page.locator('.workspace-ledger-container,.private-research-workbench').count(),0);
 await writeFile(resolve(output,'browser-receipt.json'),JSON.stringify({ok:true,checks,pageErrors:errors,noBusinessWrites:true,boundary:'production shell with archived synthetic IPC; no Native/real sources'},null,2));console.log(JSON.stringify({ok:true,checks:checks.length,pageErrors:errors.length,noBusinessWrites:true}));
}finally{await browser?.close();await server.close();}
