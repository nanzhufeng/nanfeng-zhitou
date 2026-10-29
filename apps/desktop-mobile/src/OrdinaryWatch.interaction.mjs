import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const actual=JSON.parse(readFileSync('../../.runtime/android-identity-qa/watch-native-actual.json','utf8'));
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
globalThis.requestAnimationFrame=window.requestAnimationFrame.bind(window);
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {InvestmentWorkspace}=await server.ssrLoadModule('/src/InvestmentWorkspace.tsx');
const {WatchPanel}=await server.ssrLoadModule('/src/WatchPanel.tsx');
const {JournalDraftContext}=await server.ssrLoadModule('/src/JournalDraftState.tsx');
after(async()=>{await server.close();await window.happyDOM.close();});
test('nonempty restored ordinary reminders stay readable and expose no writable workflow',async()=>{
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host),calls=[];
 const request=async operation=>{calls.push(operation.action);if(operation.action==='watch_view')return actual.final;throw Error('Readonly restoration must never prepare or confirm '+operation.action);};
 try{
  await act(async()=>{root.render(h(WatchPanel,{storageKind:'ordinary',readonly:true,securities:actual.boot.securities,request,inbox:true}));await new Promise(r=>setTimeout(r,20));});
  await change(host,'公开跟踪任务',actual.final.watch_view.reports[0].job.id);
  assert.ok(/只读.*恢复/.test(host.textContent),'readonly restoration status is visible');
  for(const text of ['预览确认已读','预览执行本次本地跟踪','预览取消跟踪任务','预览建立本地跟踪','确认本地观察动作']){
   const button=[...host.querySelectorAll('button')].find(b=>b.textContent===text);assert.ok(!button||button.disabled,'readonly '+text);
  }
  assert.equal([...host.querySelectorAll('summary')].some(e=>e.textContent==='创建本地观察任务'),false);
  await click(host,'查看冻结详情');assert.equal(host.querySelector('[aria-label="本地跟踪详情"]').hidden,false);
  const history=host.querySelector('[aria-label="提醒人工处理历史"]');assert.ok(history);
  assert.match(history.textContent,/确认已读/);
  assert.match(history.textContent,new RegExp(String(actual.final.watch_view.handling[0].handled_ms)));
  await click(host,'返回提醒记录');assert.equal(host.querySelector('[aria-label="本地跟踪详情"]').hidden,true);
  await click(host,'读取任务与提醒');assert.equal(calls.every(action=>action==='watch_view'),true);
 }finally{await act(async()=>root.unmount());host.remove();}
});
test('switching to a readonly source discards a late ordinary watch preview',async()=>{
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host),calls=[];let release;
 const request=async operation=>{calls.push(operation.action);if(operation.action==='watch_view')return actual.final;if(operation.action==='watch_prepare')return new Promise(resolve=>{release=resolve;});throw Error('Unexpected writer '+operation.action);};
 const render=readonly=>h(WatchPanel,{storageKind:'ordinary',readonly,securities:actual.boot.securities,request,inbox:true});
 try{
  await act(async()=>{root.render(render(false));await new Promise(r=>setTimeout(r,20));});
  await click(host,'预览确认已读');assert.equal(typeof release,'function');
  await act(async()=>root.render(render(true)));
  await act(async()=>{release(actual.handled);await new Promise(r=>setTimeout(r,10));});
  assert.equal(Boolean(host.querySelector('[aria-label="观察动作预览"]')),false);
  assert.equal(calls.filter(action=>action==='watch_confirm').length,0);
  assert.equal([...host.querySelectorAll('summary')].some(e=>e.textContent==='创建本地观察任务'),false);
 }finally{await act(async()=>root.unmount());host.remove();}
});
async function change(c,label,value){const el=c.querySelector(`[aria-label="${label}"]`);assert.ok(el,label);await act(async()=>{const proto=el.tagName==='SELECT'?window.HTMLSelectElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(el,value);el.dispatchEvent(new window.Event(el.tagName==='SELECT'?'change':'input',{bubbles:true}));});}
async function click(c,text){const el=[...c.querySelectorAll('button')].find(el=>el.textContent===text);assert.ok(el,text);assert.equal(el.disabled,false,text);await act(async()=>{el.click();await new Promise(r=>setTimeout(r,10));});}
async function check(c,label){await act(async()=>c.querySelector(`[aria-label="${label}"]`).click());}
test('original public watch entry preserves wrong cancellation and reconciles a lost exact save without resubmission',async()=>{
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);const security=actual.boot.securities[0];let state,persisted=false,cancelMode='wrong';const calls=[];
 const request=async o=>{calls.push(o.action);if(o.action==='watch_view')return {watch_view:persisted?actual.read.watch_view:{reports:[],facts:[],handling:[]}};if(o.action==='valuation_view')return actual.values;if(o.action==='typed_decision_view')return {typed_decision_view:{decisions:[]}};if(o.action==='watch_prepare')return actual.create;if(o.action==='watch_confirm'){if(!o.publish)return {watch_cancelled_token:cancelMode==='wrong'?'wrong':o.token};persisted=true;throw Error('isolated lost response');}throw Error(o.action);};
 try{
  await act(async()=>root.render(h(JournalDraftContext.Provider,{value:(_id,s)=>{state=s;}},h(WatchPanel,{storageKind:'ordinary',readonly:false,securities:[security],request,inbox:false}))));
  await change(host,'公开跟踪证券',security.instrument);await click(host,'读取正式估值与观察');await change(host,'公开跟踪估值',actual.create.watch_preview.command.valuation_id);await change(host,'公开跟踪观察',actual.create.watch_preview.command.opportunity_observation);await check(host,'同意公开资料本地评估');
  await click(host,'预览建立本地跟踪');await click(host,'取消观察预览');assert.ok(host.querySelector('[aria-label="观察动作预览"]'));assert.equal(persisted,false);
  cancelMode='correct';await click(host,'取消观察预览');assert.equal(Boolean(host.querySelector('[aria-label="观察动作预览"]')),false);
  assert.equal(host.querySelector('[aria-label="同意公开资料本地评估"]').checked,true);await click(host,'预览建立本地跟踪');await check(host,'确认冻结观察动作');await click(host,'确认本地观察动作');assert.equal(state.uncertain,true);assert.ok(host.querySelector('[aria-label="观察保存结果未知"]'));
  await click(host,'读取保存结果');assert.equal(state.uncertain,false);assert.equal(Boolean(host.querySelector('[aria-label="观察保存结果未知"]')),false);assert.equal(calls.filter(x=>x==='watch_confirm').length,3);assert.equal(calls.some(x=>x==='watch_scheduler'||x==='watch_notification_control'),false);
  assert.match(host.textContent,/手机休眠、退出或未打开时不保证执行/);assert.ok(host.querySelector('[aria-label="本地跟踪详情"]'));
 }finally{await act(async()=>root.unmount());host.remove();}
});

test('guest reminders use the public native entry and unknown watch save blocks window close with return to original form',async()=>{
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);let closeRequested,prevented=false;
 const security=JSON.parse(readFileSync('../../.runtime/android-identity-qa/decision-native-actual.json','utf8')).preview.typed_decision_preview.sources.ordinary.security;
 globalThis.isTauri=true;
 window.__TAURI_INTERNALS__={invoke:async(command,args)=>{
  if(command==='ordinary_backup_action'){assert.deepEqual(args.request,{action:'status',namespace:'guest'});return {namespace:'guest',readonly:false,active:null,pending:false,workspaces:[],source_blocked:false};}
  if(command==='build_capabilities')return {platform:'android',assetAccess:true};
  if(command==='asset_access_action')return {supported:true,deviceSecure:true,unlocked:false,generation:'1',scopeGeneration:'1',authenticating:false,method:'strong_biometric_or_device_credential',reason:'locked'};
  assert.equal(command,'ordinary_research_action');assert.equal(args.request.namespace,'guest');const op=args.request.operation;
  if(op.action==='accounts')return args.request.security?actual.boot:{ordinary_securities:[security]};
  if(op.action==='watch_view')return {watch_view:{reports:[],facts:[],handling:[]}};
  if(op.action==='valuation_view')return actual.values;
  if(op.action==='typed_decision_view')return {typed_decision_view:{decisions:[],links:[],summaries:[],coverage:[]}};
  if(op.action==='watch_prepare')return actual.create;
  if(op.action==='watch_confirm')throw Error('isolated unknown save');
  throw Error(op.action);
 }};
 const props={guest:true,profile:{username:'guest',email:'',device_id:'',verified_ms:0},busy:false,devices:[],onCheck(){},onDevices(){},onLogout(){},onRevoke(){},sample:'',onSampleChange(){},onSaveSample(){},sampleEnabled:false,windowLifecycle:{onCloseRequested:async callback=>{closeRequested=callback;return()=>{};},destroy:async()=>{throw Error('Must not destroy unknown watch');}}};
 try{
  await act(async()=>{root.render(h(InvestmentWorkspace,props));await new Promise(r=>setTimeout(r,30));});
  await act(async()=>host.querySelector('[aria-label="打开个人中心"]').click());
  await click(host,'后台任务');
  const panel=host.querySelector('[aria-label="公开资料本地跟踪"]');assert.ok(panel);
  await change(panel,'公开跟踪证券',actual.boot.securities[0].instrument);await click(panel,'读取正式估值与观察');await change(panel,'公开跟踪估值',actual.create.watch_preview.command.valuation_id);await check(panel,'同意公开资料本地评估');await click(panel,'预览建立本地跟踪');await check(panel,'确认冻结观察动作');await click(panel,'确认本地观察动作');
  assert.ok(panel.querySelector('[aria-label="观察保存结果未知"]'));
  await act(async()=>closeRequested({preventDefault(){prevented=true;}}));assert.equal(prevented,true);
  await click(host,'返回核对回执');assert.equal(host.querySelector('.investment-workspace').dataset.page,'tasks');assert.ok(panel.querySelector('[aria-label="观察保存结果未知"]'));assert.equal(panel.querySelector('[aria-label="公开跟踪证券"]').value,actual.boot.securities[0].instrument);
 }finally{await act(async()=>root.unmount());host.remove();delete window.__TAURI_INTERNALS__;delete globalThis.isTauri;}
});
