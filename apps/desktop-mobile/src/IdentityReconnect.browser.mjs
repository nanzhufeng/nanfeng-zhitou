import assert from 'node:assert/strict';
import {writeFileSync,readFileSync} from 'node:fs';
const f=JSON.parse(readFileSync('../../.runtime/ibkr-read/display-fixture.json','utf8'));
// One complete, isolated account state for visual acceptance; never user data.
const snapshot={version:1,broker:'ibkr',account:f.raw.account,currency:'USD',captured_ms:1000,source_date:null,source_time:'12:34',source_hashes:['a'.repeat(64)],securities_value:'240.00',holding_profit:'40.00',principal:{amount:'210.00',opening:'10.00',net_inflows:'200.00'},positions:[{symbol:'SYN',name:'合成证券',quantity:'2',market_value:'240.00',price:'120',average_cost:'100',profit:'40',profit_percent:'20'}],account_summary:{source_hash:'a'.repeat(64),source_date:null,source_time:'13:01',net_asset:'200.00',cash_balance:'-40.00',day_profit:'8.20',day_percent:'4.1',floating_profit:'40.00',securities_value:'240.00',available_funds:'50.00',liquidation_risk_value:'80.00',financing:'40.00',buying_power:'200.00',leverage:'1.20',risk_status:'中等',remaining_t0:'无限次'}};
const fund={id:'synthetic-fund',account:'synthetic-account',profile:'synthetic-profile',collected:1,sha256:'d'.repeat(64),snapshot:{version:'fund-assets-screenshot-v1',channel:'合成渠道',asOf:'2026-10-10',unchanged:true,total:'200.00',sources:[{name:'synthetic-only',sha256:'d'.repeat(64)}],rows:[{code:'000001',name:'合成基金',amount:'200.00',navDate:'2026-10-10'}]}};
const east={id:'synthetic-east',snapshot:{version:1,broker:'eastmoney',captured_ms:Date.parse('2026-10-28T12:00:00Z'),source_hashes:['e'.repeat(64)],total_wan:'0.07',securities_wan:'0',available_cny:'700',profit_cny:'40',daily_cny:'-2',withdrawal_cny:'300',positions:[]}};
import {createRequire} from 'node:module';
import {createServer} from 'vite';
const require=createRequire(process.env.NANFENG_TEST_PLAYWRIGHT??import.meta.url),{chromium}=require('playwright');
const entry=`import '/src/styles.css';import '/src/compact-navigation.css';import React from 'react';import{createRoot}from'react-dom/client';import{Identity}from'/src/Identity';
const f=${JSON.stringify(f)};const route='portfolio';const base={unlocked:true,readonly:false,location:'fixture-vault',accounts:[],securities:[],files:[],holding_reports:[],cash_reports:[],recovery_workspaces:[],snapshot:null,receipt:null,broker_display_bootstrap:{raw:f.raw,data:f.display}};const who={authority:'11111111111111111111111111111111',user_id:'22222222222222222222222222222222',username:'startup',device_id:'device',email:'fixture@invalid',verified_ms:1};const ready={mode:'offline',profile:who,profiles:[],devices:[],access_id:'authorized-grant',finance:null,preferences:null,sample:null,error:null,message:'',google_account:true};
if(location.search.includes('summary')){ready.mode='online';Object.assign(base,{ibkr_screenshot:{id:'synthetic-snapshot',snapshot:${JSON.stringify(snapshot)}},fund_display_bootstrap:[${JSON.stringify(fund)}],broker_asset_snapshot:${JSON.stringify(east)}});}
localStorage.clear();localStorage.setItem('nanfeng.workspace-navigation.v1:guest',JSON.stringify({version:1,view:'portfolio'}));
localStorage.setItem('nanfeng.workspace-navigation.v1:account:startup:device',JSON.stringify({version:1,view:route}));
window.framesSeen=[];window.badFrames=[];new MutationObserver(()=>{for(const t of ['进入加密工作区','首次使用：明确创建身份账本','正在打开盈透资产…','正在处理…'])if(document.body.textContent.includes(t))window.badFrames.push(t)}).observe(document.body,{childList:true,subtree:true,characterData:true});window.calls=[];window.isTauri=true;window.assetStatus={supported:true,deviceSecure:true,unlocked:true,generation:'1',scopeGeneration:'1',authenticating:false,method:'device_credential',reason:'locked'};
window.__TAURI_EVENT_PLUGIN_INTERNALS__={unregisterListener(){}};window.__TAURI_INTERNALS__={metadata:{currentWindow:{label:'main'},currentWebview:{label:'main'}},transformCallback:()=>1,unregisterCallback(){},invoke:async(command,args)=>{window.calls.push([command,args?.request?.action]);if(command.startsWith('plugin:event|'))return 1;if(command==='build_capabilities')return{platform:'android',assetAccess:true};if(command==='asset_access_action')return window.assetStatus;if(command==='public_market_request'){const symbol=args.request.symbol;return{body:JSON.stringify({chart:{result:[{meta:{symbol,currency:symbol==='CNY=X'?'CNY':'HKD',instrumentType:'CURRENCY',regularMarketPrice:symbol==='CNY=X'?7:7.8,regularMarketTime:Math.floor(Date.now()/1000)}}]}}),fetchedMs:Date.now()};}if(command==='ordinary_research_action')return{ordinary_securities:[]};throw Error('unsupported fixture request');}};
const bridge={isAvailable:()=>true,invoke:async(command,args)=>{if(command==='build_capabilities')return{platform:'android',identity:true,foundationProbe:false};if(command==='identity_service_status')return'ready';if(command==='identity_action'){const active=window.bootReply??ready;const r=args.request;window.calls.push([command,r.action,r.operation?.action]);if(r.action==='boot')return window.bootReply??ready;if(r.action==='check'){window.checkCalls=(window.checkCalls??0)+1;return new Promise(resolve=>window.finishCheck=(online=true,overrides={})=>resolve({...ready,mode:online?'online':'offline',finance:null,...overrides}));}if(r.action==='finance'&&r.operation.action==='open')return new Promise(resolve=>window.finishOpen=()=>resolve({...active,finance:base}));if(r.action==='finance')return {...active,finance:{...base,summary_scope_inventory:{scopes:[],cash:[],groups:[]},fund_view:{accounts:[],files:[],platforms:[]}}};if(r.action==='private_task_draft')return {...active,private_economic_pending:{owner:active.profile?.user_id,revision:0,pending:null}};}if(command==='identity_broker_month')return new Promise((resolve,reject)=>{window.finishCatalog=()=>resolve({view:{source:'a'.repeat(64),jobs:[],raw:[f.raw],has_more:false}});window.failCatalog=()=>reject(Error('CancelledOrStale'));});throw Error('unexpected identity fixture '+command);}};createRoot(document.getElementById('root')).render(<Identity bridge={bridge}/>);`;
const plugin={name:'startup-routing',configureServer(s){s.middlewares.use(async(req,res,next)=>{if(!req.url.startsWith('/startup-routing'))return next();res.setHeader('Content-Type','text/html;charset=utf-8');res.end(await s.transformIndexHtml(req.url,'<!doctype html><meta name="viewport" content="width=device-width,initial-scale=1"><div id="root"></div><script type="module" src="/@startup.tsx"></script>'))})},resolveId(id){if(id==='/@startup.tsx')return id},load(id){if(id==='/@startup.tsx')return entry}};
const server=await createServer({plugins:[plugin],server:{host:'127.0.0.1',port:0,hmr:false,watch:null}});let browser;const results=[];
try{await server.listen();browser=await chromium.launch({headless:true,executablePath:process.env.NANFENG_CHROME});
const page=await browser.newPage({viewport:{width:413,height:947}});page.setDefaultTimeout(8000);await page.goto('http://127.0.0.1:'+server.httpServer.address().port+'/startup-routing?route=portfolio');await page.waitForFunction(()=>typeof window.finishOpen==='function');assert.equal(await page.locator('.ledger-shell').count(),0,'do not mount an unprepared ledger');await page.evaluate(()=>window.finishOpen());await page.getByText('1099.88',{exact:true}).first().waitFor().catch(async e=>{console.log(JSON.stringify({text:(await page.locator('body').innerText()).slice(0,1300),calls:await page.evaluate(()=>window.calls)}));throw e;});assert.deepEqual(await page.evaluate(()=>window.badFrames),[]);assert.equal(await page.evaluate(()=>window.calls.filter(c=>c[0]==='identity_action'&&c[1]==='finance'&&c[2]==='open').length),1);assert.equal(await page.evaluate(()=>window.calls.filter(c=>c[0]==='asset_access_action'&&c[1]==='unlock').length),0);assert.equal(await page.locator('.workspace-session-status').count(),0);assert.equal(await page.getByText('账号服务暂不可用，本机资产可用',{exact:true}).count(),0);const body=await page.locator('.broker-holdings-grid').elementHandle();await page.waitForFunction(()=>typeof window.finishCheck==='function');await page.getByText('1099.88',{exact:true}).first().waitFor();assert.equal(await body.evaluate(node=>node.isConnected),true,'background reconnect retains the actual holdings tree');assert.equal(await page.evaluate(()=>window.checkCalls),1);await page.clock.install();await page.evaluate(()=>window.finishCheck(false));await page.waitForTimeout(50);await page.clock.fastForward(29000);assert.equal(await page.evaluate(()=>window.checkCalls),1,'temporary failure backs off instead of spinning');await page.clock.fastForward(2000);await page.waitForFunction(()=>window.checkCalls===2);assert.equal(await body.evaluate(node=>node.isConnected),true);await page.evaluate(()=>window.finishCheck());await page.locator('.workspace-session-status').waitFor({state:'detached'});await page.getByText('1099.88',{exact:true}).first().waitFor();assert.equal(await page.evaluate(()=>window.calls.filter(c=>c[0]==='identity_action'&&c[1]==='finance'&&c[2]==='open').length),1,'reconnect does not reopen the vault');assert.deepEqual(await page.evaluate(()=>window.badFrames),[]);console.log('PASS offline Google identity reconnects automatically without clearing holdings, duplicate boot or finance reopen');
await page.close();
// An automatic account-page session check returns identity only, without a finance body.
// Returning from the background must still use the last authorized display.
const manual=await browser.newPage({viewport:{width:413,height:947}});
manual.setDefaultTimeout(8000);
await manual.goto('http://127.0.0.1:'+server.httpServer.address().port+'/startup-routing');
await manual.waitForFunction(()=>typeof window.finishOpen==='function');
await manual.evaluate(()=>window.finishOpen());
await manual.getByText('1099.88',{exact:true}).first().waitFor();
await manual.getByRole('button',{name:'打开个人中心',exact:true}).click();await manual.getByRole('button',{name:'账号管理',exact:true}).click();assert.equal(await manual.getByRole('button',{name:'检查连接',exact:true}).count(),0);
await manual.waitForFunction(()=>typeof window.finishCheck==='function');
await manual.evaluate(()=>window.finishCheck());
await manual.locator('.workspace-session-status').waitFor({state:'detached'});
assert.ok(await manual.getByRole('button',{name:'退出登录',exact:true}).isVisible());
await manual.getByRole('button',{name:'切换 Google 账号',exact:true}).click();
const switchDialog=manual.getByRole('dialog',{name:'切换 Google 账号',exact:true});
await switchDialog.getByRole('button',{name:'取消',exact:true}).click();
await switchDialog.waitFor({state:'detached'});
assert.equal(await manual.evaluate(()=>window.calls.some(c=>c[0]==='identity_action'&&['login','google_login','logout'].includes(c[1]))),false);
await manual.getByRole('button',{name:'返回设置',exact:true}).click();await manual.getByRole('button',{name:'返回上一页',exact:true}).click();
await manual.evaluate(()=>window.dispatchEvent(new Event('blur')));
await manual.waitForFunction(()=>!document.querySelector('.broker-holdings-grid'));
await manual.evaluate(()=>window.dispatchEvent(new Event('focus')));
await manual.getByText('1099.88',{exact:true}).first().waitFor();
assert.equal(await manual.evaluate(()=>window.calls.filter(c=>c[0]==='identity_action'&&c[1]==='finance'&&c[2]==='open').length),1,'account-page reconnect retains authorized finance for foreground restore');
console.log('PASS automatic account-page check and foreground return retain the authorized asset display');
if(process.env.NANFENG_ACCOUNT_PAGE_ONLY!=='1'){
for(const width of [320,413,814]){
 await manual.setViewportSize({width,height:947});
 const total=manual.getByRole('region',{name:'全部平台总资产'});
 await total.waitFor();
 assert.equal(await total.locator('.research-choice-trigger').evaluate(button=>{const outer=button.getBoundingClientRect();const title=button.querySelector('span').getBoundingClientRect();return title.left>=outer.left-1&&title.right<=outer.right+1}),true,'global total title is not forced into the eye-button width');
 assert.ok((await total.boundingBox()).y<(await manual.locator('.broker-summary-flat').boundingBox()).y,'global portfolio total is above broker-only summary');
}
await manual.setViewportSize({width:413,height:947});
for(const source of ['基金','东方财富','盈透']){
 await manual.getByRole('button',{name:'资产平台',exact:true}).click();
 await manual.getByRole('option',{name:source,exact:true}).click();
 await manual.getByRole('region',{name:'全部平台总资产'}).waitFor();
 assert.equal(await manual.locator('.portfolio-total-summary').count(),1,'every asset page has one shared portfolio total');
}
// Monthly report fixture is diagnostic only, not a UI presentation.
console.log('PASS full Identity workspace shows one unclipped global total above each of the three asset pages');
await manual.close();
const cancelled=await browser.newPage({viewport:{width:413,height:947}});
cancelled.setDefaultTimeout(8000);
await cancelled.goto('http://127.0.0.1:'+server.httpServer.address().port+'/startup-routing');
await cancelled.waitForFunction(()=>typeof window.finishOpen==='function');
await cancelled.evaluate(()=>window.finishOpen());
await cancelled.getByText('1099.88',{exact:true}).first().waitFor();
await cancelled.waitForFunction(()=>typeof window.failCatalog==='function');
const retained=await cancelled.locator('.broker-holdings-grid').elementHandle();
await cancelled.evaluate(()=>window.failCatalog());
await cancelled.waitForTimeout(100);
assert.equal(await retained.evaluate(node=>node.isConnected),true,'a cancelled broker read must not tear down the authenticated holdings');
assert.equal(await cancelled.evaluate(()=>window.calls.filter(c=>c[0]==='identity_action'&&c[1]==='boot').length),1,'CancelledOrStale is not proof of identity revocation');
await cancelled.waitForFunction(()=>typeof window.finishCheck==='function');
await cancelled.evaluate(()=>window.finishCheck());
await cancelled.locator('.workspace-session-status').waitFor({state:'detached'});
assert.equal(await retained.evaluate(node=>node.isConnected),true,'confirmed same-owner grant keeps the holdings tree');
assert.equal(await cancelled.evaluate(()=>window.calls.filter(c=>c[0]==='identity_action'&&c[1]==='finance'&&c[2]==='open').length),1,'cancelled reads never reopen the vault');
console.log('PASS cancelled broker catalog read retains identity and successful holdings');
await cancelled.close();
const switched=await browser.newPage({viewport:{width:413,height:947}});
switched.setDefaultTimeout(8000);
await switched.goto('http://127.0.0.1:'+server.httpServer.address().port+'/startup-routing');
await switched.waitForFunction(()=>typeof window.finishOpen==='function');
await switched.evaluate(()=>window.finishOpen());
await switched.getByText('1099.88',{exact:true}).first().waitFor();
await switched.waitForFunction(()=>typeof window.failCatalog==='function');
await switched.evaluate(()=>{
 window.previousOwnerFailure=window.failCatalog;window.finishOpen=null;
 window.bootReply={mode:'online',profile:{authority:'11111111111111111111111111111111',user_id:'33333333333333333333333333333333',username:'next-owner',device_id:'device',email:'fixture2@invalid',verified_ms:2},profiles:[],devices:[],access_id:'next-owner-grant',finance:null,preferences:null,sample:null,error:null,message:'',google_account:true};
 localStorage.setItem('nanfeng.workspace-navigation.v1:account:next-owner:device',JSON.stringify({version:1,view:'portfolio'}));
 window.dispatchEvent(new Event('nanfeng-asset-unlocked'));
});
await switched.waitForFunction(()=>typeof window.finishOpen==='function');
await switched.evaluate(()=>window.finishOpen());
await switched.getByText('1099.88',{exact:true}).first().waitFor();
const currentOwnerTree=await switched.locator('.broker-holdings-grid').elementHandle();
const checksBeforeLateReply=await switched.evaluate(()=>window.checkCalls??0);
await switched.evaluate(()=>window.previousOwnerFailure());
await switched.waitForTimeout(100);
assert.equal(await currentOwnerTree.evaluate(node=>node.isConnected),true,'old-owner callbacks cannot unmount the current account');
assert.equal(await switched.evaluate(()=>window.checkCalls??0),checksBeforeLateReply,'old-owner cancelled read cannot operate on the new identity');
console.log('PASS late broker cancellation from a previous owner cannot restart or check the current owner');
await switched.close();
for(const width of [413,814]){
 const locked=await browser.newPage({viewport:{width,height:947}});
 locked.setDefaultTimeout(8000);
 await locked.goto('http://127.0.0.1:'+server.httpServer.address().port+'/startup-routing');
 await locked.waitForFunction(()=>typeof window.finishOpen==='function');
 await locked.evaluate(()=>window.finishOpen());
 await locked.getByText('1099.88',{exact:true}).first().waitFor();
 if(width===814){await locked.waitForFunction(()=>typeof window.failCatalog==='function');await locked.evaluate(()=>window.failCatalog());}
 await locked.waitForFunction(()=>typeof window.finishCheck==='function');
 await locked.evaluate(()=>{
  window.assetStatus={...window.assetStatus,unlocked:false,reason:'native_auto_cancelled',generation:'2'};
  window.bootReply={mode:'locked',profile:null,profiles:[],devices:[],access_id:'',finance:null,preferences:null,sample:null,error:'DEVICE_REVOKED',message:'',google_account:false};
  window.finishCheck(false,window.bootReply);
 });
 await locked.locator('.broker-holdings-grid').waitFor({state:'detached'});
 assert.equal(await locked.getByText('1099.88',{exact:true}).count(),0,'an authoritative denial clears displayed balances');
 await locked.evaluate(()=>{window.dispatchEvent(new Event('blur'));window.dispatchEvent(new Event('focus'));});
 await locked.waitForTimeout(100);
 assert.equal(await locked.getByText('1099.88',{exact:true}).count(),0,'foreground must not recover the revoked grant display');
 console.log(`PASS authoritative revocation hides assets on reconnect and foreground at ${width}px`);
 await locked.close();
}
const current=await browser.newPage({viewport:{width:413,height:947}});
current.setDefaultTimeout(8000);
await current.goto('http://127.0.0.1:'+server.httpServer.address().port+'/startup-routing?summary');
await current.waitForFunction(()=>typeof window.finishOpen==='function');
await current.evaluate(()=>window.finishOpen());
await current.getByText('合成证券',{exact:true}).waitFor();
await current.getByRole('region',{name:'全部平台总资产'}).getByText(/328\.57/).waitFor();
for(const width of [320,360,413,814]){
 await current.setViewportSize({width,height:947});
 const summary=current.getByRole('region',{name:'全部平台总资产'});
 assert.equal(await summary.evaluate(el=>el.children.length),2,'global total has exactly title and amount');
 assert.equal(await summary.evaluate(el=>getComputedStyle(el).backgroundColor),'rgba(0, 0, 0, 0)','global total has no card');
 const text=await current.locator('.broker-summary-flat').innerText();
 for(const removed of ['剩余T+0次数','风险状态','融资金额','最大购买力','平仓风控值','截图日期未提供','持仓截图'])assert.ok(!text.includes(removed),'removed '+removed);
 assert.ok(text.includes('-40.00')&&text.includes('+8.20'),'same full page contains sourced cash and account day profit');
 const surface=await current.locator('.confirmed-asset-holdings').evaluate(el=>{const r=el.getBoundingClientRect(),main=el.closest('.investment-main');return {left:r.left,right:r.right,width:main.clientWidth,background:getComputedStyle(el).backgroundColor,canvas:getComputedStyle(main).backgroundColor,overflow:document.documentElement.scrollWidth>innerWidth};});
 assert.ok(Math.abs(surface.left)<1&&Math.abs(surface.right-surface.width)<1,'holdings white surface reaches both content edges');
 assert.equal(surface.background,'rgb(255, 255, 255)');
 assert.equal(surface.canvas,'rgb(255, 255, 255)','remaining viewport below holdings stays white');
 assert.equal(surface.overflow,false,'no page-wide horizontal overflow');
 await current.locator('.investment-main').evaluate(el=>el.scrollTop=el.scrollHeight);
 const nav=await current.locator('.mobile-bottom-nav').boundingBox();
 const last=await current.locator('.broker-holdings-grid tbody tr').last().boundingBox();
 assert.ok(last.y+last.height<=nav.y,'last holding can scroll fully above the bottom navigation');
 await current.locator('.investment-main').evaluate(el=>el.scrollTop=0);
 console.log('PASS unified full asset page: flat total, cash/day, removed labels, edge-to-edge white and bottom clearance at '+width+'px');
}
await current.setViewportSize({width:413,height:947});
for(const source of ['基金','东方财富','盈透']){
 await current.getByRole('button',{name:'资产平台',exact:true}).click();
 await current.getByRole('option',{name:source,exact:true}).click();
 await current.getByRole('region',{name:'全部平台总资产'}).getByText(/328\.57/).waitFor();
}
assert.equal(await current.locator('.broker-summary-flat').evaluate(el=>getComputedStyle(el).borderTopWidth),'0px','asset cards have no outline');
const accountBefore=await current.locator('.broker-summary-flat').innerText();
for(const [name,key] of [['青瓷','jade'],['素瓷','pearl'],['晴雾','sky'],['藕雾','blush'],['原版浅色','classic'],['浅金','copper']]){
 await current.getByRole('button',{name:'打开个人中心',exact:true}).click();
 await current.getByRole('button',{name:'设置',exact:true}).click();
 await current.getByRole('button',{name:'外观与行情',exact:true}).click();
 assert.equal(await current.locator('.app-skin-entry strong').evaluate(el=>getComputedStyle(el).color),'rgb(36, 36, 36)','settings entry remains readable under the global clear-button rule');
 await current.getByRole('button',{name:/^皮肤：/}).click();
 const option=current.getByRole('option').filter({hasText:name});
 await option.click();
 await current.waitForFunction(key=>document.querySelector('main.workspace-product').dataset.skin===key,key);
 await current.getByRole('button',{name:'完成',exact:true}).click();
 await current.getByRole('button',{name:'返回设置',exact:true}).click();
 await current.getByRole('button',{name:'返回个人中心',exact:true}).click();
 await current.getByRole('button',{name:'返回上一页',exact:true}).click();
 await current.getByRole('region',{name:'全部平台总资产'}).getByText(/328\.57/).waitFor();
 assert.equal(await current.locator('.broker-summary-flat').innerText(),accountBefore,'changing appearance does not alter account data');
 assert.equal(await current.locator('.confirmed-asset-holdings').evaluate(el=>getComputedStyle(el).backgroundColor),'rgb(255, 255, 255)','holdings stay white in every skin');
 for(const width of [320,413,814]){
  await current.setViewportSize({width,height:947});
  for(const y of [0,180]){
   await current.locator('.investment-main').evaluate((el,y)=>el.scrollTop=y,y);
   const bar=await current.locator('.investment-topbar').evaluate(el=>{
    const r=el.getBoundingClientRect();
    return {top:r.top,bottom:r.bottom,left:r.left,right:r.right,art:getComputedStyle(el).backgroundImage,
     children:[...el.querySelectorAll('.mobile-avatar,.mobile-brand,.mobile-search-toggle,.topbar-meta')].map(c=>{
      const b=c.getBoundingClientRect();return {top:b.top,bottom:b.bottom,left:b.left,right:b.right};})};
   });
   assert.equal(bar.art,'none','sticky navigation never restarts or crops the artwork');
   for(const box of bar.children){assert.ok(box.top>=bar.top&&box.bottom<=bar.bottom&&box.left>=bar.left&&box.right<=bar.right,'navigation controls stay fully inside the bar at '+width);}
  }
  await current.locator('.investment-main').evaluate(el=>el.scrollTop=0);
 }
 await current.setViewportSize({width:413,height:947});
 if(key!=='classic')await current.screenshot({path:'../../.runtime/asset-feedback/investment-skin-'+key+'-413.png'});
}
console.log('PASS real personal/settings skin entry returns to the same asset data across skins');
await current.locator('.mobile-bottom-nav').getByRole('button',{name:'首页',exact:true}).click();
await current.waitForFunction(()=>document.querySelector('main.workspace-product').dataset.page==='overview');
assert.equal(await current.locator('main.workspace-product').getAttribute('data-skin'),'classic');
for(const selector of ['.investment-topbar','.investment-main']){
 assert.equal(await current.locator(selector).evaluate(el=>getComputedStyle(el).backgroundImage),'none','home has no skin artwork or gradient');
}
assert.notEqual(await current.locator('.investment-topbar .mobile-brand>strong').evaluate(el=>getComputedStyle(el).color),'rgb(255, 250, 244)','home title uses readable original ink');
await current.locator('.mobile-bottom-nav').getByRole('button',{name:'资产',exact:true}).click();
await current.waitForFunction(()=>document.querySelector('main.workspace-product').dataset.page==='portfolio');
assert.equal(await current.locator('main.workspace-product').getAttribute('data-skin'),'copper','home override does not erase saved asset skin');
console.log('PASS home keeps plain original surface while assets retain the selected skin');
await current.screenshot({path:'../../.runtime/asset-feedback/current-assets-full-413.png'});
await current.close();
}
}finally{await browser?.close();await server.close();}
