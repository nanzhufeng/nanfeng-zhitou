import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { Window } from 'happy-dom';
import { createServer } from 'vite';
const window = new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for (const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','HTMLTextAreaElement','Event','MouseEvent','Node']) globalThis[name] = name === 'window' ? window : window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
const {createElement:h,act} = await import('react');
const {createRoot} = await import('react-dom/client');
const server = await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {InvestmentWorkspace} = await server.ssrLoadModule('/src/InvestmentWorkspace.tsx');
const {Identity} = await server.ssrLoadModule('/src/Identity.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const preferences = {revision:4,feature_review:{funds:'keep'},report_currency:'CNY',hide_financial_data:false,ai_execution_enabled:false};
async function fixture() {
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 let closeHandler,logout=0,destroyed=0;
 const props={profile:{username:'设置草稿',email:'settings@local.invalid',device_id:'fixture',verified_ms:1000},busy:false,preferences,devices:[],onCheck(){},onDevices(){},onLogout(){logout++},onRevoke(){},sample:'',sampleEnabled:true,onSampleChange(){},onSaveSample(){},onSavePreferences:async value=>({...value,revision:5}),windowLifecycle:{async onCloseRequested(handler){closeHandler=handler;return()=>{}},async destroy(){destroyed++}}};
 const render=async overrides=>act(async()=>root.render(h(InvestmentWorkspace,{...props,...overrides})));
 const click=async label=>act(async()=>{const b=[...host.querySelectorAll('button')].find(b=>b.textContent===label||b.getAttribute('aria-label')===label);assert.ok(b,label);assert.equal(b.disabled,false,label);b.click()});
 const select=async(label,value)=>act(async()=>{const el=host.querySelector(`select[aria-label="${label}"]`);assert.ok(el,label);el.value=value;el.dispatchEvent(new Event('change',{bubbles:true}))});
 await render();await click('设置');
 return {host,render,click,select,logout:()=>logout,destroyed:()=>destroyed,requestClose:async()=>{let prevented=false;await act(async()=>closeHandler({preventDefault(){prevented=true}}));return prevented},close:async()=>{await act(async()=>root.unmount());host.remove()}};
}
for(const [label,value] of [['基金的审阅决定','defer'],['默认报告币','USD']]) test(`${label}: unsaved settings block close and logout, and continue editing returns to settings`,async()=>{
 const f=await fixture();try{
  await f.select(label,value);await f.click('首页');
  assert.equal(await f.requestClose(),true,'unsaved settings must prevent native close');assert.equal(f.destroyed(),0);
  await f.click('继续编辑');await f.click('设置');await f.click('注销当前身份');assert.equal(f.logout(),0,'logout needs explicit draft discard');
  await f.click('继续编辑当前工作区');assert.equal(f.host.querySelector('button[aria-label="设置"]').getAttribute('aria-current'),'page');
  assert.equal(f.host.querySelector(`select[aria-label="${label}"]`).value,value);
 }finally{await f.close()}
});
test('report currency draft survives same-owner reread and requires explicit adoption of newer settings',async()=>{
 const f=await fixture();try{
  await f.select('默认报告币','USD');await f.render({preferences:{...preferences,revision:5,report_currency:'HKD'}});
  assert.equal(f.host.querySelector('[aria-label="默认报告币"]').value,'USD','reread must not overwrite unsaved report currency');
  assert.equal([...f.host.querySelectorAll('button')].find(b=>b.textContent==='保存报告币偏好').disabled,true,'stale draft cannot overwrite newer preferences');
  await f.click('放弃报告币修改，使用最新已读设置');assert.equal(f.host.querySelector('[aria-label="默认报告币"]').value,'HKD');
  assert.equal(await f.requestClose(),false);
 }finally{await f.close()}
});
test('logout requires explicit discard and cancelling retains both settings drafts',async()=>{
 const f=await fixture();try{
  await f.select('基金的审阅决定','defer');await f.select('默认报告币','USD');
  await f.click('注销当前身份');assert.equal(f.logout(),0);assert.match(f.host.textContent,/设置草稿尚未保存/);
  await f.click('继续编辑当前工作区');assert.equal(f.logout(),0);
  assert.equal(f.host.querySelector('[aria-label="默认报告币"]').value,'USD');assert.equal(f.host.querySelector('[aria-label="基金的审阅决定"]').value,'defer');
  await f.click('注销当前身份');await f.click('仍要注销并丢弃未保存输入');assert.equal(f.logout(),1);
 }finally{await f.close()}
});
test('saving one settings draft does not remove the other close guard; explicit discard clears it',async()=>{
 const f=await fixture();try{
  await f.select('基金的审阅决定','defer');await f.select('默认报告币','USD');
  await f.click('保存功能审阅');assert.equal(await f.requestClose(),true);await f.click('继续编辑');
  await f.click('放弃报告币修改，使用最新已读设置');assert.equal(await f.requestClose(),false);
  await f.select('默认报告币','USD');await f.click('保存报告币偏好');assert.equal(await f.requestClose(),false);
  assert.equal(f.host.querySelector('[aria-label="默认报告币"]').value,'USD','older parent props cannot replace the confirmed save receipt');
  await f.select('基金的审阅决定','adjust_entry');assert.equal(await f.requestClose(),true);await f.click('确认退出');assert.equal(f.destroyed(),1);
 }finally{await f.close()}
});
test('financial uncertainty remains the recovery target while settings are dirty',async()=>{
 const f=await fixture();let report;try{
  await f.render({ledger:(_page,_navigate,sink)=>{report=sink;return null}});
  await f.select('默认报告币','USD');await act(async()=>report({dirty:true,uncertain:true,label:'行情快照草稿',recoveryLabel:'行情快照草稿',recoveryPage:'journal'}));
  assert.equal(await f.requestClose(),true);assert.match(f.host.textContent,/行情快照草稿结果尚未核实/);
  await f.click('返回核对回执');assert.equal(f.host.querySelector('button[aria-label="投资日志与会议"]').getAttribute('aria-current'),'page');
  await f.click('设置');await f.click('放弃报告币修改，使用最新已读设置');await f.click('注销当前身份');assert.equal(f.logout(),0);assert.match(f.host.textContent,/行情快照草稿结果尚未核实/);
 }finally{await f.close()}
});
test('Identity same-owner session reread retains settings; owner change and authoritative lock clear them',async()=>{
 const profile={authority:'fixture',user_id:'owner-a',username:'设置草稿',email:'a@local.invalid',device_id:'device',verified_ms:1000,expires_ms:Date.now()+60000};
 const result={profile,preferences,profiles:[],devices:[],access_id:'',finance:null,sample:null,mode:'online',message:'',error:null};
 let mode='same';let active=result;const actions=[];let configurationReads=0;
 const bridge={isAvailable:()=>true,invoke:async(command,args)=>{
  if(command==='build_capabilities')return {identity:true,foundationProbe:false};
  if(command==='identity_service_status')return 'ready';
  assert.equal(command,'identity_action');actions.push(args.request.action);
  if(args.request.action==='boot')return result;
  if(args.request.action==='configuration_backup'){
   assert.deepEqual(args.request.operation,{action:'status'});assert.equal(args.request.key,`${active.profile.authority}-${active.profile.user_id}`);assert.equal(args.request.access_id,active.access_id);configurationReads++;
   return {...active,configuration:{current:{version:1,authority:active.profile.authority,principal:active.profile.user_id,preferences:active.preferences,ai:{revision:0,services:[]}},current_pending_bindings:[],packages:[],unknown_exports:[],workspaces:[],active:null,pending:false,apply_pending:false}};
  }
  assert.equal(args.request.action,'check');
  if(mode==='lock')return active={...result,profile:null,preferences:null,error:'DEVICE_REVOKED'};
  if(mode==='owner')return active={...result,profile:{...profile,user_id:'owner-b'},preferences:{...preferences,revision:9,report_currency:'EUR',feature_review:{funds:'adjust_entry'}}};
  return active={...result,preferences:{...preferences,revision:5,report_currency:'HKD'}};
 }};
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 const click=async label=>act(async()=>{const b=[...host.querySelectorAll('button')].find(b=>b.textContent===label||b.getAttribute('aria-label')===label);assert.ok(b,label);assert.equal(b.disabled,false);b.click()});
 const select=async(label,value)=>act(async()=>{const e=host.querySelector(`select[aria-label="${label}"]`);e.value=value;e.dispatchEvent(new Event('change',{bubbles:true}))});
 try{
  await act(async()=>{root.render(h(Identity,{bridge}));await new Promise(resolve=>setTimeout(resolve,30))});await click('设置');
  await select('默认报告币','USD');await select('基金的审阅决定','defer');await click('检查在线会话');
  assert.equal(host.querySelector('[aria-label="默认报告币"]').value,'USD');assert.equal(host.querySelector('[aria-label="基金的审阅决定"]').value,'defer');
  assert.match(host.textContent,/设置已被另一操作更新/);
  mode='owner';await click('检查在线会话');await click('设置');
  assert.equal(host.querySelector('[aria-label="默认报告币"]').value,'EUR');assert.equal(host.querySelector('[aria-label="基金的审阅决定"]').value,'adjust_entry');
  await select('默认报告币','JPY');await select('基金的审阅决定','keep');mode='lock';await click('检查在线会话');await click('设置');
  assert.equal(host.querySelector('[aria-label="默认报告币"]'),null);assert.equal(host.querySelector('[aria-label="基金的审阅决定"]'),null);
  assert.deepEqual(actions.filter(action=>action!=='configuration_backup'),['boot','check','check','check']);assert.equal(configurationReads,2,'only normal settings entry and new owner settings entry read configuration; all operations were status');
 }finally{await act(async()=>root.unmount());host.remove()}
});

test('missing close lifecycle reports an actionable failure and preserves the current unsaved settings',async()=>{
 const f=await fixture();try{
  await f.select('默认报告币','USD');await f.render({windowLifecycle:null});
  await act(async()=>window.dispatchEvent(new Event('nanfeng:android-back',{cancelable:true})));
  assert.ok(f.host.querySelector('[role="dialog"][aria-label="退出南枫智投"]'));
  await f.click('确认退出');
  assert.equal(Boolean(f.host.querySelector('.workspace-close-warning[role="alert"]')),true,'missing close capability must show a failure instead of silent success');
  assert.ok(f.host.querySelector('.workspace-close-warning').textContent.includes('继续编辑'));
  assert.equal(f.host.querySelector('select[aria-label="默认报告币"]').value,'USD');
  assert.equal(f.destroyed(),0);assert.equal(f.logout(),0);
 }finally{await f.close()}
});
