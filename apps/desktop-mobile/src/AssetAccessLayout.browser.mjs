import assert from 'node:assert/strict';
import {writeFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {createServer} from 'vite';
const require=createRequire('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json'),{chromium}=require('playwright');
const entry=`import React from 'react';import {createRoot} from 'react-dom/client';import {InvestmentWorkspace} from '/src/InvestmentWorkspace.tsx';import '/src/styles.css';import '/src/compact-navigation.css';
const mode=new URLSearchParams(location.search).get('mode'),profile={username:'隔离访问核对',email:'access@local.invalid',device_id:'access-fixture',verified_ms:1};window.calls=[];window.checks=0;
let status={supported:true,deviceSecure:mode!=='insecure',unlocked:false,generation:'1',scopeGeneration:'1',authenticating:false,method:'strong_biometric_or_device_credential',reason:'locked'};
window.isTauri=true;window.__TAURI_INTERNALS__={invoke:async(command,args)=>{if(command==='build_capabilities')return {platform:'android',assetAccess:true};if(command==='ordinary_research_action')return {ordinary_securities:[]};if(command!=='asset_access_action')throw Error('Unexpected command '+command);const action=args.request.action;window.calls.push(action);if(action==='unlock'){if(mode==='error')throw Error('isolated transport failure');status={...status,unlocked:mode!=='cancelled'&&mode!=='insecure',reason:mode==='cancelled'?'cancelled':mode==='insecure'?'device_not_secure':'authenticated'};}if(action==='lock')status={...status,unlocked:false};return {...status};}};
createRoot(document.getElementById('root')).render(<InvestmentWorkspace profile={profile} guest={mode==='guest'} busy={false} devices={[]} preferences={{revision:1,feature_review:{},hide_financial_data:mode==='hidden'}} onCheck={()=>window.checks++} onDevices={()=>{}} onLogout={()=>{}} onRevoke={()=>{}} windowLifecycle={{onCloseRequested:async()=>()=>{},destroy:async()=>{}}} sample='' sampleEnabled={false} onSampleChange={()=>{}} onSaveSample={()=>{}} ledger={mode==='notready'||mode==='guest'?undefined:()=> <div data-private-content>isolated private content</div>}/>);`;
const plugin={name:'asset-access-parent-layout',configureServer(server){server.middlewares.use(async(req,res,next)=>{if(!req.url?.startsWith('/asset-access-layout'))return next();res.setHeader('Content-Type','text/html; charset=utf-8');res.end(await server.transformIndexHtml(req.url,'<!doctype html><meta name="viewport" content="width=device-width,initial-scale=1"><div id="root"></div><script type="module" src="/@asset-access-layout.tsx"></script>'));});},resolveId(id){if(id==='/@asset-access-layout.tsx')return id},load(id){if(id==='/@asset-access-layout.tsx')return entry}};
const server=await createServer({server:{host:'127.0.0.1',port:0,watch:null,hmr:false},plugins:[plugin]});let browser;const receipts=[],out='../../.runtime/ui-implementation-20261014/';
try{
 await server.listen();browser=await chromium.launch({headless:true,executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe'});
 for(const [screen,width,height] of [['inner',842,641],['outer',412,732],['narrow',320,732]])for(const mode of ['guest','locked','notready','hidden','insecure','cancelled','error']){
  const page=await browser.newPage({viewport:{width,height}}),errors=[];page.setDefaultTimeout(10000);page.on('pageerror',e=>errors.push(e.message));await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/asset-access-layout?mode=${mode}`);
  await page.locator('.mobile-avatar').click().catch(e=>{throw Error(JSON.stringify({screen,mode,errors,cause:e.message}))});await page.getByRole('button',{name:'全部功能',exact:true}).click();await page.getByRole('button',{name:'投资终端',exact:true}).click();
  const panel=page.locator('.asset-access-panel');assert.equal(await page.locator('[data-private-content]').count(),0,'no private tree before verification');
  if(mode==='guest'){
   await page.locator('.terminal-locked').waitFor();assert.equal(await panel.count(),0,'guest page has one existing access entry, no appended system panel');assert.equal(await page.getByRole('button',{name:'验证私人资料',exact:true}).count(),1);
   if(screen!=='narrow')await page.screenshot({path:out+`asset-access-guest-${screen}.png`});await page.getByRole('button',{name:'验证私人资料',exact:true}).click();await page.getByRole('heading',{name:'登录与账号管理',exact:true}).waitFor();assert.equal(await page.evaluate(()=>window.calls.filter(a=>a==='unlock').length),0);
  }else{
   await panel.waitFor();assert.equal(await panel.count(),1);assert.equal(await page.getByRole('region',{name:'财务访问状态',exact:true}).count(),0,'prerequisites are shown one at a time');
   const geometry=await panel.evaluate(e=>{const r=e.getBoundingClientRect(),s=getComputedStyle(e),button=e.querySelector('.workspace-form-actions > button'),b=button.getBoundingClientRect();return {x:r.x,w:r.width,border:s.borderTopWidth,fill:s.backgroundColor,color:s.color,buttonHeight:b.height,buttonFill:getComputedStyle(button).backgroundColor}});assert.equal(geometry.border,'0px');assert.equal(geometry.fill,'rgb(255, 255, 255)');assert.equal(geometry.color,'rgb(36, 36, 36)');assert.ok(geometry.x>0&&geometry.x+geometry.w<width);assert.ok(geometry.buttonHeight>=(width>600?36:44));assert.equal(geometry.buttonFill,'rgb(241, 241, 241)');
   if(mode==='locked'&&screen!=='narrow')await page.screenshot({path:out+`asset-access-locked-${screen}.png`});
   if(mode==='insecure'){await page.getByText('设备未设置安全锁',{exact:false}).waitFor();await page.getByRole('button',{name:'打开系统安全设置',exact:true}).click();assert.ok(await page.evaluate(()=>window.calls.includes('configure')));}
   else{
    await page.getByRole('button',{name:'验证系统资产访问',exact:true}).click();await page.waitForFunction(()=>window.calls.includes('unlock'));
    if(mode==='locked'){await page.locator('[data-private-content]').waitFor();assert.equal(await panel.count(),0);}
    if(mode==='notready'){await page.getByRole('region',{name:'财务访问状态',exact:true}).waitFor();assert.equal(await panel.count(),1);await page.getByRole('button',{name:'检查当前会话',exact:true}).click();assert.equal(await page.evaluate(()=>window.checks),1);await page.getByRole('button',{name:'打开账户设置',exact:true}).click();await page.getByRole('heading',{name:'登录与账号管理',exact:true}).waitFor();}
    if(mode==='hidden'){await page.getByRole('region',{name:'财务内容已隐藏',exact:true}).waitFor();assert.equal(await panel.count(),1);assert.equal(await page.locator('[data-private-content]').count(),0);await page.getByRole('button',{name:'打开隐私设置',exact:true}).click();await page.getByRole('heading',{name:'隐私与授权',exact:true}).waitFor();}
    if(mode==='cancelled'){await page.getByText('验证未完成，私人资料仍锁定，可再次验证。',{exact:true}).waitFor();assert.equal(await page.locator('[data-private-content]').count(),0);}
    if(mode==='error'){await page.getByRole('alert').filter({hasText:'系统资产验证未完成'}).waitFor();assert.equal(await page.locator('[data-private-content]').count(),0);}
   }
  }
  assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth),false);assert.deepEqual(errors,[]);receipts.push({screen,mode,originalAccessRequests:true,parentPrerequisiteIsolation:true,noOverflow:true});await page.close();
 }
 writeFileSync(out+'asset-access-layout-browser.json',JSON.stringify(receipts,null,2));console.log(JSON.stringify({passed:receipts.length,widths:3,states:7,originalParent:true,privateWrites:0}));
}finally{await browser?.close();await server.close();}
