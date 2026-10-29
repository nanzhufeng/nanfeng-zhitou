import assert from 'node:assert/strict';
import {mkdirSync,writeFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {createServer} from 'vite';
const require=createRequire('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json');
const {chromium}=require('playwright');
const entry=`
import React from 'react';import {createRoot} from 'react-dom/client';
import {Identity} from '/src/Identity.tsx';import '/src/styles.css';import '/src/compact-navigation.css';
window.isTauri=true;window.calls=[];window.boots=0;window.rejectAssetOnce=true;
const profile={authority:'a'.repeat(32),user_id:'b'.repeat(32),username:'账号保持隔离样本',email:'persistent@example.invalid',device_id:'c'.repeat(32),verified_ms:1000,expires_ms:9000000000000};
const owner=profile.authority+'-'+profile.user_id;
localStorage.setItem('nanfeng.workspace-navigation.v1:guest',JSON.stringify({version:1,view:'settings'}));
localStorage.setItem('nanfeng.workspace-navigation.v1:account:'+profile.username+':'+profile.device_id,JSON.stringify({version:1,view:'portfolio'}));
const result=(remembered=false)=>({google_account:true,google_avatar:null,mode:remembered?'remembered':'online',profile,profiles:[],sample:null,preferences:remembered?null:{revision:0,feature_review:{},hide_financial_data:false,report_currency:null,ai_execution_enabled:false},devices:[],message:'',error:null,access_id:remembered?'':'fresh-grant-'+window.boots,finance:null});
const finance={readonly:false,unlocked:true,location:'isolated-original-vault',accounts:[],securities:[],files:[],receipt:null,snapshot:null,holding_reports:[],cash_reports:[],recovery_workspaces:[]};
const invoke=async(command,args)=>{
 if(command==='build_capabilities')return {identity:true,platform:'android',assetAccess:true,foundationProbe:false};
 if(command==='identity_service_status')return 'ready';
 if(command==='asset_access_action')return {supported:true,deviceSecure:true,unlocked:true,generation:'1',scopeGeneration:'1',authenticating:false,method:'strong_biometric_or_device_credential',reason:'authenticated'};
 if(command==='identity_action'){
  const r=args.request;window.calls.push(r.action);
  if(r.action==='boot'){window.boots++;return result(window.boots===1);}
  if(r.action==='finance'){
   if(r.key!==owner||r.access_id!=='fresh-grant-'+window.boots)throw Error('stale request escaped frontend barrier');
   if(window.rejectAssetOnce){window.rejectAssetOnce=false;if(new URLSearchParams(location.search).get('failure')==='throw')throw Error('IDENTITY_MISMATCH');return {...result(),mode:'locked',profile:null,access_id:'',error:'IDENTITY_MISMATCH'};}
   return {...result(),finance};
  }
  if(r.action==='private_task_draft')return {...result(),private_economic_pending:{owner:profile.user_id,revision:0,pending:null}};
  if(r.action==='configuration_backup')return {...result(),configuration:{current_pending_bindings:[]}};
  throw Error('Unexpected identity action '+r.action);
 }
 if(command==='identity_broker_credentials')return {revision:0,references:[],configured:false};
 if(command.startsWith('plugin:'))return null;
 throw Error('Isolated unavailable: '+command);
};
window.__TAURI_INTERNALS__={invoke,metadata:{currentWindow:{label:'main'},currentWebview:{label:'main'}},transformCallback:()=>1,unregisterCallback(){}};window.__TAURI_EVENT_PLUGIN_INTERNALS__={unregisterListener(){}};
createRoot(document.getElementById('root')).render(React.createElement(Identity,{bridge:{isAvailable:()=>true,invoke}}));
`;
const plugin={name:'account-persistence',configureServer(s){s.middlewares.use(async(req,res,next)=>{
 if(!req.url?.startsWith('/account-persistence'))return next();
 res.setHeader('Content-Type','text/html;charset=utf-8');res.end(await s.transformIndexHtml(req.url,'<!doctype html><meta name="viewport" content="width=device-width,initial-scale=1"><div id="root"></div><script type="module" src="/@account-persistence.js"></script>'));
});},resolveId(id){if(id==='/@account-persistence.js')return '\0account-persistence.js';},load(id){if(id==='\0account-persistence.js')return entry;}};
const server=await createServer({plugins:[plugin],server:{host:'127.0.0.1',port:0,watch:null,hmr:false}});
let browser;const receipts=[];mkdirSync('../../.runtime/ai-service/session',{recursive:true});
try{
 await server.listen();browser=await chromium.launch({headless:true,executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe'});
 for(const [screen,width,height] of [['outer',413,896],['inner',814,839]])for(const failure of ['response','throw']){
  const page=await browser.newPage({viewport:{width,height}});page.setDefaultTimeout(12000);const errors=[];page.on('pageerror',e=>errors.push(e.message));
  await page.goto('http://127.0.0.1:'+server.httpServer.address().port+'/account-persistence?failure='+failure);
  await page.locator('.investment-workspace[data-page="portfolio"]').waitFor();
  assert.equal(await page.getByRole('heading',{name:'登录后查看资产',exact:true}).count(),0,'a remembered email account must never be shown as logged out');
  await page.getByRole('button',{name:'重新打开资产',exact:true}).click();
  await page.waitForFunction(()=>window.rejectAssetOnce===false);
  await page.getByRole('button',{name:'重新打开资产',exact:true}).waitFor();
  assert.equal(await page.locator('.investment-workspace.is-guest').count(),0,'asset rejection must not replace the account with a guest');
  assert.equal(await page.locator('.investment-workspace').getAttribute('data-page'),'portfolio','asset rejection must not jump to saved guest Settings');
  assert.equal(await page.getByRole('heading',{name:'登录后查看资产',exact:true}).count(),0);
  await page.getByRole('button',{name:'重新打开资产',exact:true}).click();
  await page.locator('.workspace-ledger').waitFor();await page.waitForFunction(()=>!document.querySelector('.asset-entry-gate'));
  for(const name of ['首页','市场','自选','研究','资产']){await page.locator('.mobile-bottom-nav').getByRole('button',{name,exact:true}).click();}
  assert.equal(await page.locator('.investment-workspace').getAttribute('data-page'),'portfolio');
  assert.equal(await page.getByRole('heading',{name:'登录后查看资产',exact:true}).count(),0);
  assert.equal(await page.evaluate(()=>window.calls.filter(a=>a==='google_login'||a==='login'||a==='logout').length),0);
  assert.deepEqual(errors,[]);receipts.push({screen,failure,rememberedIsNotGuest:true,staleAssetKeepsAccountAndRoute:true,reopenWithoutLogin:true,errors});await page.close();
 }
 writeFileSync('../../.runtime/ai-service/session/browser.json',JSON.stringify({passed:receipts.length,receipts},null,2));console.log(JSON.stringify({passed:receipts.length,failed:0}));
}finally{await browser?.close();await server.close();}
