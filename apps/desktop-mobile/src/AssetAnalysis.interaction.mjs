// Current public AssetOverview -> more menu -> formal account workspace.
import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://fixture.invalid',settings:{enableJavaScriptEvaluation:false}});
for(const key of ['window','document','HTMLElement','Event','MouseEvent','Node','MutationObserver'])globalThis[key]=key==='window'?window:window[key];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {AssetOverview}=await server.ssrLoadModule('/src/AssetOverview.tsx');
const {InvestmentWorkspace}=await server.ssrLoadModule('/src/InvestmentWorkspace.tsx');
const {AssetDisplaySession}=await server.ssrLoadModule('/src/AssetDisplaySession.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const now=Date.UTC(2026,9,5);
const report={query:{currency:'USD',at_ms:now,known_ms:now,valuation_policy:'trade_date_v2',market_offset:480,market_max_age:300000,fx_max_age:300000},fingerprint:'current-source',total:'123.45',status:'complete_estimate',rows:[{account:'a',label:'隔离账户',currency:'USD',cash:'123.45',holdings:null,issues:['missing_quote']}]};
const result=(accounts=['a'],name='独立正式证券')=>({version:'ledger-security-analysis-v1',accounts,rows:[{account:accounts[0],conid:'a:catalog:instrument',symbol:'SYN',name,currency:'USD',category:'STK',closed:false,profit:null,dividends:'0',fees:'1',taxes:'0',value:null,quantity:'2',rate:null,issues:['行情缺失'],records:[]}],from_date:null,to_date:null,issues:[],allocation:null,principal_return:{principal:null,net_profit:null,rate:null,issue:'缺少已确认本金'}});
let ownerNumber=0;
const press=async(host,label)=>{const b=[...(host.querySelector('[role="dialog"]')??host).querySelectorAll('button')].find(b=>b.getAttribute('aria-label')===label||b.textContent.trim()===label);assert.ok(b,label);await act(async()=>b.click())};
async function openAnalysis(host,entry='收益分析'){
 await press(host,'更多');const menu=host.querySelector('nav[aria-label="更多"]');assert.ok(menu&&!menu.closest('[hidden]'));
 const action=[...menu.querySelectorAll('button')].find(b=>b.getAttribute('aria-label')===entry);assert.ok(action);await act(async()=>action.click());
 assert.ok(host.querySelector('[role="dialog"][aria-label="账户分析"]'),'formal source opens the unified account page');
 assert.equal(host.querySelector('[role="dialog"][aria-label="资产分析"]'),null);
}
async function fixture(request,run,owner='formal-entry-'+(++ownerNumber),cache=new Map()){
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 const props={currency:'USD',assets:'123.45',netAssets:null,liabilities:null,sourceStatus:'已确认',current:report,owner:owner??undefined,revision:1,request:request??(async r=>({ledger_security_account_analysis:result(r.accounts)}))};
 const render=async p=>{const read=p.request;return act(async()=>root.render(h(AssetDisplaySession.Provider,{value:cache},h(AssetOverview,{...p,request:read?operation=>operation.action==='read'?Promise.resolve({snapshot:{account:{id:'a',currency:'USD'},as_of_ms:now,securities:[],view:{cash:'123.45',cash_fact_balance:'123.45',positions:[]}}}):read(operation):undefined}))))};
 try{await render(props);await run(host,render,props,cache)}finally{await act(async()=>root.unmount());host.remove()}
}

test('formal entry binds the exact immutable source and never reads legacy history',async()=>{
 const calls=[],before=JSON.stringify(report);
 await fixture(async r=>{calls.push(r);return {ledger_security_account_analysis:result(r.accounts)}},async host=>{await openAnalysis(host);assert.deepEqual(calls.map(r=>r.action),['ledger_security_account_analysis']);assert.equal(calls[0].summary,report);assert.deepEqual(calls[0].accounts,['a']);await press(host,'个股盈亏');assert.match(host.textContent,/独立正式证券/);assert.match(host.textContent,/—/);assert.doesNotMatch(host.textContent,/收益金额 0/)});
 assert.equal(JSON.stringify(report),before);
});
test('formal reading restores from its identity session without opening or reading after back',async()=>{
 const cache=new Map(),owner='formal-session';let count=0;const read=async r=>{count++;return {ledger_security_account_analysis:result(r.accounts)}};
 await fixture(read,async host=>{await openAnalysis(host);await press(host,'个股盈亏');await press(host,'返回资产')},owner,cache);
 const before=count;await fixture(read,async host=>{assert.equal(host.querySelector('[role="dialog"]'),null);assert.equal(count,before);await openAnalysis(host);assert.equal(host.querySelector('[aria-label="账户分析页签"] [aria-pressed="true"]').textContent,'收益情况')},owner,cache);
});
test('an open formal account page resumes but explicit back clears the location',async()=>{
 const owner='formal-resume';await fixture(null,async host=>{await openAnalysis(host)},owner);
 await fixture(null,async host=>{assert.ok(host.querySelector('[role="dialog"][aria-label="账户分析"]'));await press(host,'返回资产')},owner);
 await fixture(null,async host=>assert.equal(host.querySelector('[role="dialog"]'),null),owner);
});
test('formal owner switch closes private readers and discards prior responses',async()=>{
 let release;const pending=new Promise(r=>{release=r});await fixture(async()=>pending,async(host,render,props)=>{await openAnalysis(host);await render({...props,owner:'other-formal-owner',current:null});assert.equal(host.querySelector('[role="dialog"]'),null);await act(async()=>release({ledger_security_account_analysis:result(['a'],'迟到私密持仓')}));assert.doesNotMatch(host.textContent,/迟到私密持仓/);await render(props);assert.equal(host.querySelector('[role="dialog"]'),null)});
});
test('corrupt page storage cannot open a formal reader or trigger finance',async()=>{
 for(const [i,value] of ['{',JSON.stringify({version:2,page:'analysis'}),JSON.stringify({version:1,page:'analysis',confirmed:true}),JSON.stringify({version:1,page:'settings'}),'x'.repeat(129)].entries()){
  const owner='formal-invalid-'+i;window.localStorage.setItem('nanfeng.asset-analysis-page.v1:'+owner,value);let calls=0;
  await fixture(async r=>{calls++;return {ledger_security_account_analysis:result(r.accounts)}},async host=>{assert.equal(host.querySelector('[role="dialog"]'),null);assert.equal(calls,0);await openAnalysis(host);assert.equal(calls,1)},owner);
 }
});
test('formal page remains usable when browser preference storage is unavailable',async()=>{
 const storage=window.localStorage,get=storage.getItem.bind(storage),set=storage.setItem.bind(storage);
 Object.defineProperty(storage,'getItem',{configurable:true,value:()=>{throw Error('isolated read failure')}});Object.defineProperty(storage,'setItem',{configurable:true,value:()=>{throw Error('isolated write failure')}});
 try{await fixture(null,async host=>{await openAnalysis(host);await press(host,'个股盈亏');assert.match(host.textContent,/独立正式证券/);await press(host,'返回资产')})}finally{Object.defineProperty(storage,'getItem',{configurable:true,value:get});Object.defineProperty(storage,'setItem',{configurable:true,value:set})}
});
test('formal entry with no preference owner persists no browser choices',async()=>{
 const before=window.localStorage.length;await fixture(null,async host=>{await openAnalysis(host);await press(host,'个股盈亏');await press(host,'返回资产');assert.equal(window.localStorage.length,before)},null);
});
test('closing the formal page discards a late private response',async()=>{
 let release;await fixture(async()=>new Promise(r=>{release=r}),async host=>{await openAnalysis(host);await press(host,'返回资产');await act(async()=>release({ledger_security_account_analysis:result(['a'],'关闭后私密持仓')}));assert.equal(host.querySelector('[role="dialog"]'),null);assert.doesNotMatch(host.textContent,/关闭后私密持仓/)});
});
test('missing formal response stays a visible failure and public retry reloads',async()=>{
 let calls=0;await fixture(async r=>++calls===1?{}:{ledger_security_account_analysis:result(r.accounts)},async host=>{await openAnalysis(host);assert.match(host.querySelector('[role="alert"]').textContent,/账户分析读取失败/);await press(host,'重试');await press(host,'个股盈亏');assert.match(host.textContent,/独立正式证券/);assert.equal(host.querySelector('[role="alert"]'),null)});
});
test('a foreign account result cannot be displayed as the requested formal scope',async()=>{
 await fixture(async()=>({ledger_security_account_analysis:result(['foreign'],'错误账户秘密')}),async host=>{await openAnalysis(host);assert.ok(host.querySelector('[role="alert"]'));assert.doesNotMatch(host.textContent,/错误账户秘密/)});
});
test('renderer refresh does not restart a pending formal read',async()=>{
 let release,calls=0;const request=async()=>{calls++;return new Promise(r=>{release=r})};await fixture(request,async(host,render,props)=>{await openAnalysis(host);await render({...props,request:r=>request(r)});assert.equal(calls,1);await act(async()=>release({ledger_security_account_analysis:result()}));await press(host,'个股盈亏');assert.match(host.textContent,/独立正式证券/);assert.equal(calls,1)});
});
test('a newer source fingerprint rejects stale private analysis while refreshing',async()=>{
 let release;await fixture(async r=>r.summary.fingerprint==='current-source'?{ledger_security_account_analysis:result(r.accounts,'旧源私密持仓')}:new Promise(resolve=>{release=resolve}),async(host,render,props)=>{await openAnalysis(host);await press(host,'个股盈亏');assert.match(host.textContent,/旧源私密持仓/);await render({...props,current:{...report,fingerprint:'new-source'}});assert.doesNotMatch(host.querySelector('[role="dialog"]').textContent,/旧源私密持仓/);await act(async()=>release({ledger_security_account_analysis:result(['a'],'新源私密持仓')}));assert.match(host.textContent,/新源私密持仓/)});
});
test('formal privacy follows tabs and sharing without fabricating unknown amounts',async()=>{
 await fixture(null,async host=>{await openAnalysis(host);await press(host,'隐藏分析金额');assert.match(host.querySelector('.analysis-return-summary .analysis-metrics dd').textContent,/••••/);await press(host,'个股盈亏');assert.match(host.querySelector('.analysis-profit-row').textContent,/••••/);await press(host,'分享账户分析');await press(host,'查看文字摘要');const text=host.querySelector('[aria-label="账户分析分享文本"]').value;assert.match(text,/••••/);assert.doesNotMatch(text,/收益 0/);await press(host,'返回图片预览');await press(host,'关闭分享内容');await press(host,'显示分析金额');assert.match(host.querySelector('.analysis-profit-row').textContent,/—/)});
});

test('restored analysis page metadata cannot bypass the actual Android asset consumer gate',async()=>{
 const owner='locked-analysis-consumer';await fixture(null,async host=>{await openAnalysis(host);},owner);
 const props={profile:{username:'analysis-guard',email:'fixture@local.invalid',device_id:'fixture-device',verified_ms:1},guest:false,busy:false,devices:[],sample:'',sampleEnabled:false,onCheck(){},onDevices(){},onLogout(){},onRevoke(){},onSampleChange(){},onSaveSample(){},windowLifecycle:{onCloseRequested:async()=>()=>{},destroy:async()=>{}}};
 const mount=async extra=>{const host=document.createElement('div');document.body.append(host);const root=createRoot(host);await act(async()=>{root.render(h(InvestmentWorkspace,{...props,...extra}));await new Promise(r=>setTimeout(r,0));});return {host,root,close:async()=>{await act(async()=>root.unmount());host.remove();}};};
 let app=await mount({});const calls=[];let privateConsumerRenders=0;
 try{
  const asset=app.host.querySelector('.mobile-bottom-nav button[aria-label="资产"]');assert.ok(asset);await act(async()=>asset.dispatchEvent(new MouseEvent('click',{bubbles:true})));await app.close();
  globalThis.isTauri=true;window.__TAURI_INTERNALS__={invoke:async(command,args)=>{calls.push({command,action:args?.request?.action});if(command==='build_capabilities')return {platform:'android',assetAccess:true};if(command==='asset_access_action')return {supported:true,deviceSecure:true,unlocked:false,generation:'1',scopeGeneration:'1',authenticating:false,method:'device_credential',reason:'native_auto_cancelled'};if(command==='ordinary_research_action')return {ordinary_securities:[]};throw Error('Unsupported fixture command');}};
  app=await mount({ledger:()=>{privateConsumerRenders++;return h(AssetOverview,{owner,assets:null,netAssets:null,liabilities:null,sourceStatus:'未读取',current:null});}});
  assert.ok(app.host.querySelector('[aria-label="资产访问入口"]'));assert.match(app.host.textContent,/解锁资产/);assert.equal(privateConsumerRenders,0);assert.equal(app.host.querySelector('[role="dialog"][aria-label="账户分析"]'),null);assert.ok(!calls.some(c=>c.command==='identity_action'||c.action==='unlock'));
 }finally{if(app.host.isConnected)await app.close();delete window.__TAURI_INTERNALS__;delete globalThis.isTauri;}
});
