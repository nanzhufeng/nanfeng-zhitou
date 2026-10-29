import assert from 'node:assert/strict';
import {readFileSync,mkdirSync,writeFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {createServer} from 'vite';
const require=createRequire(import.meta.url);
const {chromium}=require('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/node_modules/playwright');
const actual=JSON.parse(readFileSync('../../.runtime/android-identity-qa/decision-native-actual.json','utf8'));
const output='../../.runtime/android-identity-qa/mobile-decision-01a13526';mkdirSync(output,{recursive:true});
const entry=`import React from 'react';
import {createRoot} from 'react-dom/client';
import {InvestmentWorkspace} from '/src/InvestmentWorkspace.tsx';
import '/src/styles.css';import '/src/compact-navigation.css';
const actual=${JSON.stringify(actual)};
const security=actual.preview.typed_decision_preview.sources.ordinary.security;
window.calls=[];window.isTauri=true;
window.__TAURI_INTERNALS__={invoke:async(command,args)=>{
 window.calls.push({command,args});
 if(command==='ordinary_backup_action')return {namespace:'guest',readonly:false,active:null,pending:false,workspaces:[],source_blocked:false};
 if(command==='build_capabilities')return {platform:'android',assetAccess:true};
 if(command==='asset_access_action')return {supported:true,deviceSecure:true,unlocked:false,generation:'1',scopeGeneration:'1',authenticating:false,method:'strong_biometric_or_device_credential',reason:'locked'};
 if(command!=='ordinary_research_action')throw Error('Unexpected command '+command);
 const op=args.request.operation;
 if(op.action==='accounts')return args.request.security?actual.boot:{ordinary_securities:[security]};
 if(op.action==='typed_decision_view')return actual.reopened;
 if(op.action==='valuation_view')return actual.references;
 throw Error('Unexpected business operation '+op.action);
}};
createRoot(document.getElementById('root')).render(React.createElement(InvestmentWorkspace,{guest:true,profile:{username:'guest',email:'',device_id:'',verified_ms:0},busy:false,devices:[],onCheck(){},onDevices(){},onLogout(){},onRevoke(){},sample:'',onSampleChange(){},onSaveSample(){},sampleEnabled:false,windowLifecycle:{onCloseRequested:async()=>()=>{},destroy:async()=>{throw Error('unexpected close')}}}));`;
const server=await createServer({server:{host:'127.0.0.1',port:0,watch:null},plugins:[{name:'decision-reading-qa',configureServer(s){s.middlewares.use(async(req,res,next)=>{if(req.url==='/decision-reading-qa'){res.setHeader('Content-Type','text/html; charset=utf-8');res.end(await s.transformIndexHtml(req.url,'<!doctype html><html lang="zh-CN"><head><meta name="viewport" content="width=device-width,initial-scale=1"><title>南枫智投 · 日志阅读验证</title></head><body><div id="root"></div><script type="module" src="/@decision-reading.jsx"></script></body></html>'));return;}next();});},resolveId(id){if(id==='/@decision-reading.jsx')return '\0decision-reading-qa.jsx';},load(id){if(id==='\0decision-reading-qa.jsx')return entry;}}]});
let browser;const errors=[];const checks=[];
try{
 await server.listen();const address=server.httpServer.address();browser=await chromium.launch({executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
 const page=await browser.newPage({viewport:{width:842,height:900}});page.on('pageerror',e=>errors.push(e.message));
 await page.goto(`http://127.0.0.1:${address.port}/decision-reading-qa`);assert.match(await page.title(),/日志阅读验证/);
 await page.getByRole('button',{name:'打开个人菜单',exact:true}).click();await page.getByRole('button',{name:/全部功能/}).click();
 const functions=page.locator('.all-functions-grid');assert.equal(await functions.locator('button').count(),11);
 await functions.getByRole('button',{name:'投资日志与会议',exact:true}).click();
 const panel=page.locator('section[aria-label="普通投资日志"]');await panel.getByRole('button',{name:'读取决定与执行关联',exact:true}).click();
 const saved=actual.reopened.typed_decision_view.decisions[0];
 await panel.getByRole('button',{name:new RegExp('阅读第 '+saved.version+' 版')}).click();
 assert.ok(await panel.locator(`[aria-label="决定版本 ${saved.id}"]`).isVisible());
 assert.ok(await panel.locator('[aria-label="程序估值与敏感性"]').isVisible());
 assert.equal(await panel.locator('[aria-label="投资决定编辑"]').getAttribute('open'),null);
 const dimensions=async()=>page.evaluate(()=>{const layout=document.querySelector('.decision-reading-layout');return{width:innerWidth,columns:getComputedStyle(layout).gridTemplateColumns.split(' ').length,overflow:document.documentElement.scrollWidth>innerWidth,buttons:[...document.querySelectorAll('.mobile-bottom-nav button')].map(e=>e.textContent),privateTrees:document.querySelectorAll('.private-research-workbench').length};});
 const inner=await dimensions();assert.equal(inner.columns,2);assert.equal(inner.overflow,false);assert.equal(inner.buttons.length,5);assert.equal(inner.privateTrees,0);checks.push('842: 原五底与11入口、列表详情分栏、冻结阅读');
 await page.screenshot({path:output+'/reading-842.png'});
 await panel.getByRole('button',{name:'基于此版修订决定',exact:true}).click();
 const reason=panel.getByLabel('决定理由',{exact:true});const text='本人未保存决定理由\n保留原证券、冻结来源与版本。';await reason.fill(text);
 const fields=()=>panel.locator('[aria-label="投资决定编辑"] input,[aria-label="投资决定编辑"] select,[aria-label="投资决定编辑"] textarea').evaluateAll(nodes=>nodes.map(node=>({label:node.getAttribute('aria-label'),value:node.value,checked:node.type==='checkbox'?node.checked:null})));
 const before=await fields();
 await page.setViewportSize({width:412,height:900});const outer=await dimensions();assert.equal(outer.columns,1);assert.equal(outer.overflow,false);assert.equal(await reason.inputValue(),text);checks.push('412: 单列、无横溢出、原草稿逐字保持');
 assert.deepEqual(await fields(),before);await panel.locator('[aria-label="投资决定编辑"] > summary').click();await panel.locator('.decision-reading > h3').scrollIntoViewIfNeeded();await page.screenshot({path:output+'/reading-412.png'});
 await page.setViewportSize({width:842,height:900});assert.equal(await reason.inputValue(),text);assert.deepEqual(await fields(),before);assert.equal((await dimensions()).columns,2);checks.push('842→412→842: 同挂载全部'+before.length+'项编辑字段、草稿和折叠状态保持');
 await panel.locator('[aria-label="投资决定编辑"] > summary').click();await panel.getByRole('button',{name:'开始新的投资决定',exact:true}).click();
 assert.ok(await panel.locator('[aria-label="确认替换决定草稿"]').isVisible());await panel.getByRole('button',{name:'保留当前草稿',exact:true}).click();assert.equal(await reason.inputValue(),text);checks.push('替换草稿明确确认、取消保留输入');
 const calls=await page.evaluate(()=>window.calls);assert.equal(calls.some(c=>/prepare|finish/.test(c.args?.request?.operation?.action??'')),false);assert.equal(errors.length,0);assert.equal(await page.locator('vite-error-overlay').count(),0);
 writeFileSync(output+'/browser-receipt.json',JSON.stringify({ok:true,checks,pageErrors:errors,noBusinessWrites:true,fixture:'synthetic archived Native ordinary decision',nativeVerified:false,realFinancialDataVerified:false,browserPath:'Browser plugin not available; existing bundled Playwright',calls:calls.map(c=>({command:c.command,action:c.args?.request?.operation?.action}))},null,2));
 console.log(JSON.stringify({ok:true,checks,pageErrors:errors,noBusinessWrites:true}));
}catch(error){console.log(JSON.stringify({pageErrors:errors,message:String(error)}));throw error;}finally{await browser?.close();await server.close();}



