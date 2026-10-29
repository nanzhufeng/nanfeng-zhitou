import assert from 'node:assert/strict';
import {writeFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {createServer} from 'vite';
const require=createRequire('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json'),{chromium}=require('playwright');
const entry=`import '/src/styles.css';import '/src/compact-navigation.css';import React from 'react';import{createRoot}from'react-dom/client';import{Identity}from'/src/Identity';
const route=new URLSearchParams(location.search).get('route');
localStorage.clear();localStorage.setItem('nanfeng.workspace-navigation.v1:guest',JSON.stringify({version:1,view:'portfolio'}));
localStorage.setItem('nanfeng.workspace-navigation.v1:account:startup:device',JSON.stringify({version:1,view:route}));
window.framesSeen=[];window.calls=[];window.isTauri=true;window.assetStatus={supported:true,deviceSecure:true,unlocked:false,generation:'1',scopeGeneration:'1',authenticating:false,method:'device_credential',reason:'locked'};
window.__TAURI_EVENT_PLUGIN_INTERNALS__={unregisterListener(){}};window.__TAURI_INTERNALS__={metadata:{currentWindow:{label:'main'},currentWebview:{label:'main'}},transformCallback:()=>1,unregisterCallback(){},invoke:async(command,args)=>{window.calls.push([command,args?.request?.action]);if(command.startsWith('plugin:event|'))return 1;if(command==='build_capabilities')return{platform:'android',assetAccess:true};if(command==='asset_access_action')return window.assetStatus;if(command==='ordinary_research_action')return{ordinary_securities:[]};throw Error('unsupported fixture request');}};
const bridge={isAvailable:()=>true,invoke:async(command,args)=>{if(command==='build_capabilities')return{platform:'android',identity:true,foundationProbe:false};if(command==='identity_service_status')return'ready';if(command==='identity_action'&&args.request.action==='boot')return new Promise(resolve=>{window.finishBoot=()=>resolve({mode:'remembered',profile:{authority:'fixture',user_id:'startup',username:'startup',device_id:'device',email:'fixture@invalid',verified_ms:1},profiles:[],devices:[],access_id:'',finance:null,preferences:null,sample:null,message:''})});throw Error('unsupported identity fixture request')}};
function track(){const route=document.querySelector('.investment-workspace')?.dataset.page;if(route)window.framesSeen.push(route);requestAnimationFrame(track)}track();createRoot(document.getElementById('root')).render(<Identity bridge={bridge}/>);`;
const plugin={name:'startup-routing',configureServer(s){s.middlewares.use(async(req,res,next)=>{if(!req.url.startsWith('/startup-routing'))return next();res.setHeader('Content-Type','text/html;charset=utf-8');res.end(await s.transformIndexHtml(req.url,'<!doctype html><meta name="viewport" content="width=device-width,initial-scale=1"><div id="root"></div><script type="module" src="/@startup.tsx"></script>'))})},resolveId(id){if(id==='/@startup.tsx')return id},load(id){if(id==='/@startup.tsx')return entry}};
const server=await createServer({plugins:[plugin],server:{host:'127.0.0.1',port:0,hmr:false,watch:null}});let browser;const results=[];
try{await server.listen();browser=await chromium.launch({headless:true,executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe'});
for(const width of [413,814])for(const route of ['overview','portfolio','funds','watchlist']){
 console.log('Check',width,route);const page=await browser.newPage({viewport:{width,height:947}});page.setDefaultTimeout(6000);const errors=[];page.on('pageerror',e=>errors.push(e.message));await page.goto('http://127.0.0.1:'+server.httpServer.address().port+'/startup-routing?route='+route);
 await page.waitForFunction(()=>typeof window.finishBoot==='function');await page.waitForTimeout(80);assert.deepEqual(await page.evaluate(()=>window.framesSeen),[]);
 await page.evaluate(()=>window.finishBoot());await page.locator('.investment-workspace[data-page="'+route+'"]').waitFor({timeout:6000}).catch(async e=>{console.log(JSON.stringify({errors,text:(await page.locator('body').innerText()).slice(0,1400),frames:await page.evaluate(()=>window.framesSeen)}));throw e});await page.waitForTimeout(80);
 assert.deepEqual(await page.evaluate(()=>[...new Set(window.framesSeen)]),[route]);
 await page.evaluate(()=>{dispatchEvent(new Event('blur'));dispatchEvent(new Event('focus'))});await page.waitForTimeout(60);
 assert.equal(await page.evaluate(()=>window.calls.filter(([command,action])=>command==='asset_access_action'&&action==='unlock').length),0);
 if(route==='portfolio'||route==='funds'){await page.getByRole('button',{name:'解锁资产',exact:true}).waitFor();await page.locator('button[aria-label="首页"]:visible').click();await page.waitForTimeout(60);assert.equal(await page.locator('.investment-workspace').getAttribute('data-page'),'overview');}
 assert.deepEqual(errors,[]);results.push({width,route,onlyFinalRouteBeforeUserNavigation:true,noAutomaticBiometric:true});await page.close();
}
writeFileSync('../../.runtime/eastmoney-assets/startup-browser-verification.json',JSON.stringify({passed:true,synthetic:true,results},null,2));console.log('PASS startup routing: 8 width/route cases, no intermediate frame or automatic biometric');
}finally{await browser?.close();await server.close();}
