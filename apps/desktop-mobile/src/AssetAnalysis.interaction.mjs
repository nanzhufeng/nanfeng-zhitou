import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://fixture.invalid',settings:{enableJavaScriptEvaluation:false}});
for(const key of ['window','document','HTMLElement','Event','MouseEvent','Node'])globalThis[key]=key==='window'?window:window[key];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');
const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {AssetOverview}=await server.ssrLoadModule('/src/AssetOverview.tsx');
const {InvestmentWorkspace}=await server.ssrLoadModule('/src/InvestmentWorkspace.tsx');
after(async()=>{await server.close();await window.happyDOM.close();});
const now=Date.UTC(2026,9,5);
const report={query:{currency:'USD',at_ms:now,known_ms:now,valuation_policy:'trade_date_v2',market_offset:480,market_max_age:300000,fx_max_age:300000},fingerprint:'current-source',total:'123.45',status:'complete_estimate',rows:[{account:'a',label:'隔离账户',currency:'USD',cash:'123.45',holdings:null,issues:['missing_quote']}]};
const freeze=(id,currency,at)=>({id,created_ms:now,report:{...report,query:{...report.query,currency,at_ms:at},fingerprint:id}});
const press=async(host,text)=>{const button=[...(host.querySelector('[role="dialog"]')??host).querySelectorAll('button')].find(b=>(b.getAttribute('aria-label')??b.textContent).includes(text));assert.ok(button,text);await act(async()=>button.click());};
async function openAnalysis(host,entry='收益分析'){const more=host.querySelector('.asset-more-actions');assert.ok(more);await act(async()=>{more.open=true});await press(host,entry);}
let fixtureOwner=0;
async function fixture(request,run,owner='isolated-'+(++fixtureOwner)){const host=document.createElement('div');document.body.append(host);host.dataset.analysisOwner=owner??'';const root=createRoot(host);const read=operation=>operation.action==='read'?Promise.resolve({snapshot:{account:{id:'a',currency:'USD'},as_of_ms:now,securities:[],view:{cash:'123.45',cash_fact_balance:'123.45',positions:[]}}}):request(operation);const props={currency:'USD',assets:'123.45',netAssets:null,liabilities:null,sourceStatus:'已确认',current:report,owner,revision:1,request:read};try{await act(async()=>root.render(h(AssetOverview,props)));await run(host,root,props);}finally{await act(async()=>root.unmount());host.remove();}}

test('analysis classification and period survive remount without reopening or reading another owner',async()=>{
 const calls=[];const read=async r=>{calls.push(r.action);return r.action==='summary_history'?{summary_history:[]}:{portfolio_return_history:[]};};
 const originalReport=JSON.stringify(report);
 await fixture(read,async host=>{await openAnalysis(host);await press(host,'配置分析');await press(host,'全部');await press(host,'返回资产');},'analysis-owner-a');
 assert.deepEqual(JSON.parse(window.localStorage.getItem('nanfeng.asset-analysis-display.v1:analysis-owner-a')),{version:1,section:'资产情况',period:'全部'});
 assert.equal(JSON.stringify(report),originalReport);
 const before=calls.length;
 await fixture(read,async host=>{
  assert.equal(host.querySelector('[role="dialog"]'),null);assert.equal(calls.length,before,'restored display choices must not read frozen analysis history');
  await openAnalysis(host,'配置分析');const dialog=host.querySelector('[role="dialog"]');
  assert.equal(dialog.querySelector('[aria-label="资产分析分类"] [aria-pressed="true"]').textContent,'配置分析');
  assert.equal(dialog.querySelector('[aria-label="分析时间范围"] [aria-pressed="true"]').textContent,'全部');
 },'analysis-owner-a');
 await fixture(read,async host=>{await openAnalysis(host);const dialog=host.querySelector('[role="dialog"]');assert.equal(dialog.querySelector('[aria-label="资产分析分类"] [aria-pressed="true"]').textContent,'收益分析');assert.equal(dialog.querySelector('[aria-label="分析时间范围"] [aria-pressed="true"]').textContent,'今年以来');},'analysis-owner-b');
});
test('analysis display rejects corrupt or expanded storage without restoring a dialog',async()=>{
 const values=['{',JSON.stringify({version:2,section:'资产情况',period:'全部'}),JSON.stringify({version:1,section:'资产情况',period:'全部',confirmed:true}),JSON.stringify({version:1,section:'UNKNOWN',period:'全部'}),'x'.repeat(513)];
 for(let i=0;i<values.length;i++){
  const owner='invalid-analysis-'+i;window.localStorage.setItem('nanfeng.asset-analysis-display.v1:'+owner,values[i]);
  await fixture(async r=>r.action==='summary_history'?{summary_history:[]}:{portfolio_return_history:[]},async host=>{assert.equal(host.querySelector('[role="dialog"]'),null);await openAnalysis(host);const dialog=host.querySelector('[role="dialog"]');assert.equal(dialog.querySelector('[aria-label="资产分析分类"] [aria-pressed="true"]').textContent,'收益分析');assert.equal(dialog.querySelector('[aria-label="分析时间范围"] [aria-pressed="true"]').textContent,'今年以来');},owner);
 }
});
test('the normal analysis page resumes only when it was left open and explicit back restores the asset overview',async()=>{
 const read=async r=>r.action==='summary_history'?{summary_history:[]}:{portfolio_return_history:[]};
 await fixture(read,async host=>{await openAnalysis(host);await press(host,'风险分析');await press(host,'近3月');},'analysis-page-owner');
 await fixture(read,async host=>{
  const dialog=host.querySelector('[role="dialog"][aria-label="资产分析"]');assert.ok(dialog,'an already mounted asset consumer resumes its normal reading page');
  assert.equal(dialog.querySelector('[aria-label="资产分析分类"] [aria-pressed="true"]').textContent,'风险分析');assert.equal(dialog.querySelector('[aria-label="分析时间范围"] [aria-pressed="true"]').textContent,'近3月');
  assert.match(dialog.textContent,/风险评分保持未知/);await press(host,'返回资产');
 },'analysis-page-owner');
 await fixture(read,async host=>{assert.equal(host.querySelector('[role="dialog"]'),null);},'analysis-page-owner');
});
test('analysis display remains usable when storage get and set fail',async()=>{
 const storage=window.localStorage,get=storage.getItem.bind(storage),set=storage.setItem.bind(storage);
 Object.defineProperty(storage,'getItem',{configurable:true,value:key=>{if(key.startsWith('nanfeng.asset-analysis-'))throw Error('fixture get failure');return get(key);}});
 Object.defineProperty(storage,'setItem',{configurable:true,value:(key,value)=>{if(key.startsWith('nanfeng.asset-analysis-'))throw Error('fixture set failure');return set(key,value);}});
 try{await fixture(async r=>r.action==='summary_history'?{summary_history:[]}:{portfolio_return_history:[]},async host=>{await openAnalysis(host);await press(host,'配置分析');await press(host,'全部');assert.equal(host.querySelector('[aria-label="资产分析分类"] [aria-pressed="true"]').textContent,'配置分析');assert.equal(host.querySelector('[aria-label="分析时间范围"] [aria-pressed="true"]').textContent,'全部');},'unavailable-analysis');}
 finally{Object.defineProperty(storage,'getItem',{configurable:true,value:get});Object.defineProperty(storage,'setItem',{configurable:true,value:set});}
});
test('owner switching closes analysis and never revives the previous open dialog',async()=>{
 await fixture(async r=>r.action==='summary_history'?{summary_history:[]}:{portfolio_return_history:[]},async(host,root,props)=>{
  await openAnalysis(host);await press(host,'风险分析');await press(host,'近3月');
  await act(async()=>root.render(h(AssetOverview,{...props,owner:'switch-analysis-b',current:null})));assert.equal(host.querySelector('[role="dialog"]'),null);
  await act(async()=>root.render(h(AssetOverview,props)));assert.equal(host.querySelector('[role="dialog"]'),null);
  await openAnalysis(host,'风险分析');assert.equal(host.querySelector('[aria-label="资产分析分类"] [aria-pressed="true"]').textContent,'风险分析');assert.equal(host.querySelector('[aria-label="分析时间范围"] [aria-pressed="true"]').textContent,'近3月');
 },'switch-analysis-a');
});
test('invalid analysis page records cannot resume an arbitrary page or confirmation',async()=>{
 const read=async r=>r.action==='summary_history'?{summary_history:[]}:{portfolio_return_history:[]};
 for(const [i,value] of ['{',JSON.stringify({version:2,page:'analysis'}),JSON.stringify({version:1,page:'analysis',confirmed:true}),JSON.stringify({version:1,page:'settings'}),'x'.repeat(129)].entries()){
  const owner='invalid-page-'+i;window.localStorage.setItem('nanfeng.asset-analysis-page.v1:'+owner,value);
  await fixture(read,async host=>{assert.equal(host.querySelector('[role="dialog"]'),null);await openAnalysis(host);assert.ok(host.querySelector('[role="dialog"]'));},owner);
 }
});
test('restored analysis page metadata cannot bypass the actual Android asset consumer gate',async()=>{
 const owner='locked-analysis-consumer';await fixture(async r=>r.action==='summary_history'?{summary_history:[]}:{portfolio_return_history:[]},async host=>{await openAnalysis(host);},owner);
 const props={profile:{username:'analysis-guard',email:'fixture@local.invalid',device_id:'fixture-device',verified_ms:1},guest:false,busy:false,devices:[],sample:'',sampleEnabled:false,onCheck(){},onDevices(){},onLogout(){},onRevoke(){},onSampleChange(){},onSaveSample(){},windowLifecycle:{onCloseRequested:async()=>()=>{},destroy:async()=>{}}};
 const mount=async extra=>{const host=document.createElement('div');document.body.append(host);const root=createRoot(host);await act(async()=>{root.render(h(InvestmentWorkspace,{...props,...extra}));await new Promise(r=>setTimeout(r,0));});return {host,root,close:async()=>{await act(async()=>root.unmount());host.remove();}};};
 let app=await mount({});const calls=[];let privateConsumerRenders=0;
 try{
  const asset=app.host.querySelector('.mobile-bottom-nav button[aria-label="资产"]');assert.ok(asset);await act(async()=>asset.dispatchEvent(new MouseEvent('click',{bubbles:true})));await app.close();
  globalThis.isTauri=true;window.__TAURI_INTERNALS__={invoke:async(command,args)=>{calls.push({command,action:args?.request?.action});if(command==='build_capabilities')return {platform:'android',assetAccess:true};if(command==='asset_access_action')return {supported:true,deviceSecure:true,unlocked:false,generation:'1',scopeGeneration:'1',authenticating:false,method:'device_credential',reason:'locked'};if(command==='ordinary_research_action')return {ordinary_securities:[]};throw Error('Unsupported fixture command');}};
  app=await mount({ledger:()=>{privateConsumerRenders++;return h(AssetOverview,{owner,assets:null,netAssets:null,liabilities:null,sourceStatus:'未读取',current:null});}});
  assert.ok(app.host.querySelector('[aria-label="系统资产保护"]'));assert.equal(privateConsumerRenders,0);assert.equal(app.host.querySelector('[role="dialog"][aria-label="资产分析"]'),null);assert.ok(!calls.some(c=>c.command==='identity_action'||c.action==='unlock'));
 }finally{if(app.host.isConnected)await app.close();delete window.__TAURI_INTERNALS__;delete globalThis.isTauri;}
});
test('analysis without an owner keeps choices ephemeral',async()=>{
 const before=window.localStorage.length;
 await fixture(async r=>r.action==='summary_history'?{summary_history:[]}:{portfolio_return_history:[]},async(host,root,props)=>{
  await act(async()=>root.render(h(AssetOverview,{...props,owner:undefined})));await openAnalysis(host);await press(host,'风险分析');await press(host,'全部');await press(host,'返回资产');await openAnalysis(host);
  assert.equal(host.querySelector('[aria-label="资产分析分类"] [aria-pressed="true"]').textContent,'收益分析');assert.equal(window.localStorage.length,before);
 });
});
test('analysis reads frozen sources and filters currency and period without inventing a curve',async()=>{
 const calls=[];await fixture(async r=>{calls.push(r.action);return r.action==='summary_history'?{summary_history:[freeze('included','USD',now-86400000),freeze('wrong-currency','CNY',now),freeze('old-source','USD',Date.UTC(2025,0,1))]}:{portfolio_return_history:[]};},async host=>{
  await openAnalysis(host);await press(host,'配置分析');
  assert.ok(calls.includes('summary_history'));assert.ok(calls.includes('portfolio_return_history_page'));
  const dialog=host.querySelector('[role="dialog"]');assert.match(dialog.textContent,/included/);assert.doesNotMatch(dialog.textContent,/wrong-currency|old-source/);
  assert.match(dialog.textContent,/持仓估值.*未知/);assert.equal(Boolean(dialog.querySelector('.asset-analysis-canvas svg,.asset-analysis-canvas canvas')),false,'analysis does not fabricate a chart; the navigation back icon is allowed');
  await press(host,'全部');assert.match(dialog.textContent,/old-source/);
 });
});
test('closing analysis discards late private responses',async()=>{
 let resolve;const pending=new Promise(r=>{resolve=r;});await fixture(async()=>pending,async host=>{
  await openAnalysis(host);await press(host,'返回资产');
  await act(async()=>resolve({summary_history:[freeze('late-private-source','USD',now)]}));
  assert.doesNotMatch(host.textContent,/late-private-source/);assert.equal(host.querySelector('[role="dialog"]'),null);
});
});
test('frozen return amount comes from the original report and pages without changing its result',async()=>{
 const returnItem=id=>({id,created_ms:now,report:{fingerprint:id,draft:{query:{from_ms:now-86400000,summary:report.query}},sources:{opening:{...report,query:{...report.query,at_ms:now-86400000}},closing:report},result:{money_pnl:'7.25',twr:{status:'unknown'},xirr:{status:{status:'unknown'}}}}});
 const offsets=[];await fixture(async r=>{if(r.action==='summary_history')return {summary_history:[]};offsets.push(r.offset);return {portfolio_return_history:r.offset===0?Array.from({length:20},(_,i)=>returnItem('source-'+i)):[returnItem('older-source')]};},async host=>{
  await openAnalysis(host);assert.match(host.querySelector('[role="dialog"]').textContent,/收益金额 7.25 USD/);
  await press(host,'读取更多冻结收益');assert.deepEqual(offsets,[0,20]);assert.match(host.textContent,/older-source/);
 });
});
test('missing native history is an explicit failure instead of an empty successful analysis',async()=>{
 await fixture(async()=>({}),async host=>{await openAnalysis(host);assert.match(host.querySelector('[role="alert"]').textContent,/分析读取未完成/);assert.equal(Boolean(host.querySelector('.asset-analysis-empty')),false,'unread history is not a successful empty result');});
});
test('identity renderer refresh does not restart a pending history read',async()=>{
 let release;let calls=0;const pending=new Promise(resolve=>{release=resolve;});
 const request=async r=>{calls++;return r.action==='summary_history'?pending:{portfolio_return_history:[]};};
 await fixture(request,async(host,root,props)=>{
  await openAnalysis(host);
  await act(async()=>root.render(h(AssetOverview,{...props,request:operation=>request(operation)})));
  await act(async()=>release({summary_history:[]}));
  assert.equal(calls,2);assert.doesNotMatch(host.querySelector('[role="dialog"]').textContent,/正在读取冻结来源/);
 });
});
