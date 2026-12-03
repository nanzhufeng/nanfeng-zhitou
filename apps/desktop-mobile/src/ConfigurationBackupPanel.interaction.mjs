import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://fixture.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','navigator','HTMLElement','Event','MouseEvent','Node'])Object.defineProperty(globalThis,name,{configurable:true,value:name==='window'?window:window[name]});
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
after(async()=>{await server.close();await window.happyDOM.close()});
const {ConfigurationBackupPanel,ConfigurationBackupContext}=await server.ssrLoadModule('/src/ConfigurationBackupPanel.tsx');
const snapshot={version:1,authority:'a'.repeat(32),principal:'1'.repeat(32),preferences:{revision:0,feature_review:{},hide_financial_data:false,report_currency:null,ai_execution_enabled:false},ai:{revision:0,services:[]}};
const state={current:snapshot,current_pending_bindings:[],packages:[],unknown_exports:[],workspaces:[],active:null,pending:false,apply_pending:false};
async function fixture(request,file,work,initiallyBlocked=false){const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 const button=text=>[...host.querySelectorAll('button')].find(e=>e.textContent===text);
 const click=async text=>{assert.ok(button(text),text);assert.equal(button(text).disabled,false,text);await act(async()=>{button(text).click();await new Promise(r=>setTimeout(r,0))})};
 const render=async blocked=>act(async()=>{root.render(h(ConfigurationBackupContext.Provider,{value:{scope:'fixture',owner:'owner',authority:snapshot.authority,principal:snapshot.principal,request,file,android:true}},h(ConfigurationBackupPanel,{blocked})));await new Promise(r=>setTimeout(r,0))});await render(initiallyBlocked);
 try{await work({host,button,click,render,unmount:async()=>act(async()=>root.render(null)),input:async(label,value)=>act(async()=>{const e=host.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(e,value);e.dispatchEvent(new Event('input',{bubbles:true}));await new Promise(r=>setTimeout(r,0))})})}finally{await act(async()=>root.unmount());host.remove()}
}
test('package generation requires explicit material custody; malformed completed SAVE stays uncertain',async()=>{
 let id,saved=0;await fixture(async op=>op.action==='status'?state:op.action==='export'?{status:'completed',export:{owner:'owner',id:id=op.id,backup_id:'b'.repeat(32),bytes:100,sha256:'a'.repeat(64)},material:'NFZR1-synthetic-material'}:state,async op=>op.action==='status'?{status:'empty'}:(saved++,{status:'completed',id,bytes:100,sha256:'c'.repeat(64)}),async({click,button,host})=>{
  await click('创建配置备份');assert.equal(button('保存配置备份文件').disabled,true);const check=host.querySelector('[aria-label="配置恢复材料已单独保管"]');await act(async()=>check.click());await click('保存配置备份文件');assert.equal(saved,1);assert.equal(button('保存配置备份文件').disabled,true);assert.match(host.textContent,/未核实/);
 });
});
test('system choose cancellation never invokes configuration preflight',async()=>{
 const calls=[];await fixture(async op=>(calls.push(op),state),async op=>({status:op.action==='choose'?'cancelled':'empty'}),async({click,host})=>{await click('选择配置备份文件');assert.deepEqual(calls,[{action:'status'}]);assert.match(host.textContent,/已取消/)});
});

test('delayed file read after scope unmount clears raw and never enters Native preflight',async()=>{
 let resolveRead;const delayed=new Promise(resolve=>resolveRead=resolve);const calls=[];const raw=[1,2,3];
 await fixture(async op=>(calls.push(op),state),async op=>op.action==='read'?delayed:{status:'empty',candidate_id:'c'.repeat(32)},async({click,input,unmount})=>{
  await input('配置包恢复材料','NFZR1-synthetic');await click('预检所选配置包');await unmount();await act(async()=>{resolveRead({status:'ready',raw});await new Promise(r=>setTimeout(r,0))});assert.deepEqual(calls,[{action:'status'}]);assert.deepEqual(raw,[0,0,0]);
 });
});

test('cold completed file receipt is reconciled against original Native package metadata',async()=>{
 const p={owner:'owner',id:'d'.repeat(32),backup_id:'e'.repeat(32),bytes:40,sha256:'f'.repeat(64)};
 await fixture(async()=>({...state,packages:[p]}),async()=>({status:'completed',id:p.id,bytes:p.bytes,sha256:p.sha256}),async({button})=>{assert.equal(button('创建配置备份').disabled,false)});
});

test('original completed save is reconciled by its package after selecting another backup',async()=>{
 const first={owner:'owner',id:'7'.repeat(32),backup_id:'8'.repeat(32),bytes:40,sha256:'a'.repeat(64)};
 const second={owner:'owner',id:'9'.repeat(32),backup_id:'0'.repeat(32),bytes:80,sha256:'b'.repeat(64)};
 let saved=false;const writes=[];
 await fixture(async op=>{assert.equal(op.action,'status');return {...state,packages:[first,second]}},async op=>{
  if(op.action==='save'){writes.push(op);saved=true;throw Error('lost original save reply')}
  assert.equal(op.action,'status');return saved?{status:'completed',id:first.id,bytes:first.bytes,sha256:first.sha256}:{status:'empty'};
 },async({click,button,host})=>{
  await click('选择配置包 77777777');await act(async()=>host.querySelector('[aria-label="配置恢复材料已单独保管"]').click());await click('保存配置备份文件');
  assert.equal(button('保存配置备份文件').disabled,true);
  await click('选择配置包 99999999');await act(async()=>host.querySelector('[aria-label="配置恢复材料已单独保管"]').click());
  await click('核对配置与文件回执');
  assert.equal(button('保存配置备份文件').disabled,false,'matching original receipt must resolve the saved package independently of the currently selected package');
  assert.match(host.textContent,new RegExp(`选中配置包：${second.id}`));
  assert.deepEqual(writes,[{action:'save',id:first.id,materials_saved:true}]);
 });
});

test('changing the selected package cannot resolve an unrelated or damaged original save receipt',async()=>{
 const first={owner:'owner',id:'7'.repeat(32),backup_id:'8'.repeat(32),bytes:40,sha256:'a'.repeat(64)};
 const second={owner:'owner',id:'9'.repeat(32),backup_id:'0'.repeat(32),bytes:80,sha256:'b'.repeat(64)};
 let saved=false,read=0;const writes=[];
 await fixture(async()=>({...state,packages:[first,second]}),async op=>{
  if(op.action==='save'){saved=true;writes.push(op);throw Error('lost original save reply')}
  if(!saved)return {status:'empty'};
  assert.equal(op.id,first.id);
  return [{status:'completed',id:second.id,bytes:second.bytes,sha256:second.sha256},
   {status:'completed',id:first.id,bytes:first.bytes,sha256:second.sha256},
   {status:'completed',id:first.id,bytes:second.bytes,sha256:first.sha256},
   {status:'empty'},
   {status:'completed',id:first.id,bytes:first.bytes,sha256:first.sha256}][read++];
 },async({click,button,host})=>{
  await click('选择配置包 77777777');await act(async()=>host.querySelector('[aria-label="配置恢复材料已单独保管"]').click());await click('保存配置备份文件');
  await click('选择配置包 99999999');await act(async()=>host.querySelector('[aria-label="配置恢复材料已单独保管"]').click());
  for(let i=0;i<4;i++){await click('核对配置与文件回执');assert.equal(button('保存配置备份文件').disabled,true)}
  await click('核对配置与文件回执');assert.equal(button('保存配置备份文件').disabled,false);
  assert.deepEqual(writes,[{action:'save',id:first.id,materials_saved:true}]);
 });
});

test('file receipt uses Chinese outcomes and never presents damaged completion as saved',async()=>{
 const p={owner:'owner',id:'d'.repeat(32),backup_id:'e'.repeat(32),bytes:40,sha256:'f'.repeat(64)};
 for(const [receipt,label] of [[{status:'completed',id:p.id,bytes:p.bytes,sha256:p.sha256},'已保存'],[{status:'completed',id:p.id,bytes:p.bytes,sha256:'a'.repeat(64)},'待核对'],[{status:'empty'},'尚未选择']]){
  await fixture(async()=>({...state,packages:[p]}),async()=>receipt,async({host})=>{
   const detail=host.querySelector('.configuration-file-receipt');assert.ok(Boolean(detail),'file receipt should expose a Chinese summary with original metadata in details');
   assert.equal(detail.querySelector('summary').textContent,'文件状态：'+label);
   assert.doesNotMatch(detail.textContent,/completed|empty/);
   if(receipt.id)assert.match(detail.textContent,new RegExp(receipt.id));
  });
 }
});

test('preflight cancel publishes nothing; explicit readonly confirmation and zero no-op apply preserve current revisions',async()=>{
 let current=structuredClone(state),confirmed=0,applied=0;const token='2'.repeat(32),applyToken='3'.repeat(32),raw=[7,8,9];const calls=[];
 const request=async op=>{calls.push(op.action);
  if(op.action==='prepare'){current.pending=true;return {preview:{token,source:structuredClone(snapshot),current:structuredClone(snapshot)}}}
  if(op.action==='cancel'){current.pending=false;current.apply_pending=false}
  if(op.action==='confirm'){assert.equal(op.confirmed,true);confirmed++;current.pending=false;current.active={origin:{id:token,backup_id:'4'.repeat(32)},snapshot:structuredClone(snapshot),readonly:true};current.workspaces=[current.active]}
  if(op.action==='apply_prepare'){current.apply_pending=true;return {apply_preview:{token:applyToken,source:structuredClone(snapshot),current:structuredClone(snapshot)}}}
  if(op.action==='apply_confirm'){assert.equal(op.token,applyToken);assert.equal(op.confirmed,true);applied++;current.apply_pending=false;return {apply_receipt:{id:applyToken,status:'completed',result:{changed:false,preferences_revision:0,ai_revision:0,ai_execution_enabled:false,unbound_services:0}},current:structuredClone(snapshot)}}
  if(op.action==='apply_receipt')return {apply_receipt:{id:applyToken,status:'completed',result:{changed:false,preferences_revision:0,ai_revision:0,ai_execution_enabled:false,unbound_services:0}},current:structuredClone(snapshot),historical_receipt_not_current_state:true};
  if(op.action==='open')current.active=null;
  return structuredClone(current);
 };
 await fixture(request,async op=>op.action==='read'?{status:'ready',raw:[...raw]}:{status:'empty',candidate_id:'5'.repeat(32)},async({input,click,host,button})=>{
  await input('配置包恢复材料','NFZR1-fixture');await click('预检所选配置包');await click('取消配置恢复预检');assert.equal(confirmed,0);assert.deepEqual(current.workspaces,[]);assert.deepEqual(current.current,snapshot);
  await input('配置包恢复材料','NFZR1-fixture');await click('预检所选配置包');await click('确认新只读配置目录');assert.equal(confirmed,1);assert.equal(button('创建配置备份').disabled,true);
  await click('预检应用到当前设置');await click('确认应用配置并关闭 AI');assert.equal(applied,1);assert.match(host.textContent,/无变更，原版本保留/);assert.deepEqual(current.current,snapshot);
  await click('核对配置与文件回执');assert.equal(applied,1);assert.ok(calls.includes('apply_receipt'));await click('返回当前配置');assert.equal(current.active,null);
 });
});

test('initial blocked mount reads status once when the original work queue becomes available',async()=>{
 const calls=[];await fixture(async op=>(calls.push(op),state),async()=>({status:'empty'}),async({render,host})=>{assert.equal(calls.length,0);await render(false);assert.deepEqual(calls,[{action:'status'}]);assert.match(host.textContent,/当前偏好版本 0/);await render(true);await render(false);assert.equal(calls.length,1)},true);
});

test('cold original receipt lookup is a historical read and does not apply or infer current state',async()=>{
 const originalId='6'.repeat(32),calls=[],current={...snapshot,preferences:{...snapshot.preferences,revision:4},ai:{revision:3,services:[]}};
 await fixture(async op=>{calls.push(op);if(op.action==='apply_receipt'){assert.equal(op.id,originalId);return {apply_receipt:{id:originalId,status:'completed',result:{changed:false,preferences_revision:0,ai_revision:0,ai_execution_enabled:false,unbound_services:0}},current,historical_receipt_not_current_state:true}}return {...state,current}},async()=>({status:'empty'}),async({input,click,host})=>{
  const details=[...host.querySelectorAll('details')].find(e=>e.querySelector('summary')?.textContent==='核对原配置应用回执');assert.ok(details);details.open=true;await input('原配置应用回执 ID',originalId);await click('查询原配置应用回执');assert.match(host.textContent,/无变更，原版本保留/);assert.match(host.textContent,/当前偏好版本 4/);assert.match(host.textContent,/AI 配置版本 3/);assert.deepEqual(calls.map(c=>c.action),['status','apply_receipt','status']);
 });
});
