import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://broker-fixture.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','Event','MouseEvent','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {BrokerTokenSettings,BrokerCredentialsContext}=await server.ssrLoadModule('/src/BrokerTokenSettings.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const owner='1'.repeat(32);
async function input(c,label,value){const f=c.querySelector(`[aria-label="${label}"]`);assert.ok(f);await act(async()=>{Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(f,value);f.dispatchEvent(new window.Event('input',{bubbles:true}))})}
async function click(c,text){const b=[...c.querySelectorAll('button')].find(b=>b.textContent===text);assert.ok(b,text);assert.equal(b.disabled,false);await act(async()=>{b.click();await new Promise(r=>setTimeout(r,0))})}
async function check(c){await act(async()=>c.querySelector('[aria-label="确认IBKR密钥操作"]').click())}
function mount(channel){const c=document.createElement('div');document.body.append(c);const root=createRoot(c);return {c,root,render:value=>root.render(h(BrokerCredentialsContext.Provider,{value},h(BrokerTokenSettings)))};}
test('normal token setting requires explicit read and consent, clears secret and never claims IBKR connected',async()=>{
 const commands=[];let references=[];let revision=0;
 const channel={scope:'owner-lease',owner,request:async command=>{commands.push(command);if(command.action==='set'){references=[{reference:command.reference,state:'stored'}];revision++}if(command.action==='delete'){references=[{reference:command.reference,state:'deleted'}];revision++}return {revision,references:structuredClone(references),configured:command.reference?command.action!=='delete':null}}};
 const {c,root,render}=mount(channel);try{
  await act(async()=>render(channel));assert.equal(commands.length,0);assert.equal(c.querySelector('[aria-label="IBKR Token"]'),null);
  await click(c,'读取令牌状态');await input(c,'IBKR Token','SYNTHETIC_UI_TOKEN_NOT_REAL');assert.equal([...c.querySelectorAll('button')].find(b=>b.textContent==='保存新令牌版本').disabled,true);
  await check(c);await click(c,'保存新令牌版本');assert.equal(commands.filter(r=>r.action==='set').length,1);assert.equal(c.querySelector('[aria-label="IBKR Token"]').value,'');assert.match(c.textContent,/等待报表连接验证/);assert.ok(!c.textContent.includes('SYNTHETIC_UI_TOKEN'));
  await check(c);await click(c,'删除选定令牌版本');assert.equal(commands.filter(r=>r.action==='delete').length,1);assert.match(c.textContent,/尚未保存访问令牌/);
 }finally{await act(async()=>root.unmount());c.remove()}
});
test('lost save is read without resending and explicit retry uses the same durable reference',async()=>{
 const commands=[];let reference=null;let first=true;
 const channel={scope:'owner-lease',owner,request:async command=>{commands.push(command);if(command.action==='set'){reference=command.reference;if(first){first=false;throw Error('lost result')}}return {revision:1,references:reference?[{reference,state:command.action==='set'?'stored':'pending'}]:[],configured:reference?true:null}}};
 const {c,root,render}=mount(channel);try{
  await act(async()=>render(channel));await click(c,'读取令牌状态');await input(c,'IBKR Token','SYNTHETIC_UI_TOKEN_NOT_REAL');await check(c);await click(c,'保存新令牌版本');const firstRef=reference;
  assert.equal(c.querySelector('[aria-label="IBKR Token"]').value,'');await click(c,'读取令牌状态');assert.equal(commands.filter(r=>r.action==='set').length,1);assert.match(c.textContent,/本次保存结果待核对/);assert.ok(!c.textContent.includes('Token版本已保存'));
  await input(c,'IBKR Token','SYNTHETIC_UI_TOKEN_NOT_REAL');await check(c);await click(c,'核对并保存同一令牌引用');assert.equal(commands.filter(r=>r.action==='set').length,2);assert.deepEqual(reference,firstRef);
 }finally{await act(async()=>root.unmount());c.remove()}
});
test('late result after scope switch cannot report success',async()=>{
 let finish;const a={scope:'A',owner,request:()=>new Promise(r=>{finish=r})};const b={scope:'B',owner:'2'.repeat(32),request:async()=>({revision:0,references:[],configured:null})};
 const {c,root,render}=mount(a);try{await act(async()=>render(a));const read=[...c.querySelectorAll('button')][0];await act(async()=>read.click());await act(async()=>render(b));await act(async()=>finish({revision:1,references:[{reference:{owner,id:'3'.repeat(32),version:1},state:'stored'}],configured:true}));assert.equal(c.querySelector('[aria-label="IBKR Token"]'),null);assert.ok(!c.textContent.includes('33333333'));}
 finally{await act(async()=>root.unmount());c.remove()}
});
test('lost delete revokes consent and requires a read before explicit same-reference retry',async()=>{
 const reference={owner,id:'4'.repeat(32),version:1};let state='stored',first=true;const commands=[];
 const channel={scope:'owner-lease',owner,request:async command=>{commands.push(command);if(command.action==='delete'){state='deleting';if(first){first=false;throw Error('unknown deletion')}state='deleted'}return {revision:1,references:[{reference,state}],configured:command.reference?state==='stored':null}}};
 const {c,root,render}=mount(channel);try{
  await act(async()=>render(channel));await click(c,'读取令牌状态');await check(c);await click(c,'删除选定令牌版本');assert.equal(c.querySelector('[aria-label="确认IBKR密钥操作"]').checked,false);
  assert.equal(commands.filter(r=>r.action==='delete').length,1);assert.equal([...c.querySelectorAll('button')].find(b=>b.textContent==='删除选定令牌版本').disabled,true);
  await click(c,'读取令牌状态');assert.match(c.textContent,/本次删除结果待核对/);await check(c);await click(c,'删除选定令牌版本');assert.equal(commands.filter(r=>r.action==='delete').length,2);assert.deepEqual(commands.filter(r=>r.action==='delete').map(r=>r.reference),[reference,reference]);
 }finally{await act(async()=>root.unmount());c.remove()}
});
test('failure before durable reserve is reconciled by the complete reference list without automatic saving',async()=>{
 let writes=0;const channel={scope:'owner-lease',owner,request:async command=>{if(command.action==='set'){writes++;throw Error('rejected before reservation')}if(command.reference)throw Error('BROKER_REFERENCE_UNKNOWN');return {revision:0,references:[],configured:null}}};
 const {c,root,render}=mount(channel);try{await act(async()=>render(channel));await click(c,'读取令牌状态');await input(c,'IBKR Token','SYNTHETIC_UI_TOKEN_NOT_REAL');await check(c);await click(c,'保存新令牌版本');await click(c,'读取令牌状态');assert.equal(writes,1);assert.match(c.textContent,/未找到本次引用/);assert.ok([...c.querySelectorAll('button')].some(b=>b.textContent==='保存新令牌版本'));assert.equal(c.querySelector('[aria-label="IBKR Token"]').value,'');}
 finally{await act(async()=>root.unmount());c.remove()}
});
async function visibility(c,label){const b=c.querySelector(`button[aria-label="${label}"]`);assert.ok(b,label);assert.equal(b.disabled,false);await act(async()=>b.click())}
test('token visibility uses the same key field, preserves consent and remasks after an explicit save',async()=>{
 const commands=[];const channel={scope:'visibility-A',owner,request:async command=>{commands.push(command);return {revision:1,references:command.action==='set'?[{reference:command.reference,state:'stored'}]:[],configured:command.action==='set'?true:null}}};
 const {c,root,render}=mount(channel);try{
  await act(async()=>render(channel));await click(c,'读取令牌状态');await input(c,'IBKR Token','SYNTHETIC_VISIBILITY_ONLY');await check(c);
  const field=c.querySelector('[aria-label="IBKR Token"]').closest('.broker-token-secret');assert.ok(field,'key icon, input and visibility share one field');assert.ok(field.querySelector('[data-icon="key"]'));
  await visibility(c,'显示盈透令牌');assert.equal(c.querySelector('[aria-label="IBKR Token"]').type,'text');assert.equal(c.querySelector('[aria-label="IBKR Token"]').value,'SYNTHETIC_VISIBILITY_ONLY');assert.equal(c.querySelector('[aria-label="确认IBKR密钥操作"]').checked,true);assert.equal(commands.filter(x=>x.action==='set').length,0);
  await visibility(c,'隐藏盈透令牌');assert.equal(c.querySelector('[aria-label="IBKR Token"]').type,'password');await visibility(c,'显示盈透令牌');await click(c,'保存新令牌版本');
  assert.equal(c.querySelector('[aria-label="IBKR Token"]').value,'');assert.equal(c.querySelector('[aria-label="IBKR Token"]').type,'password');assert.equal(commands.filter(x=>x.action==='set').length,1);
 }finally{await act(async()=>root.unmount());c.remove()}
});
test('changing credential scope clears the visible draft and starts the new field masked',async()=>{
 const a={scope:'visibility-A',owner,request:async()=>({revision:0,references:[],configured:null})},b={scope:'visibility-B',owner:'2'.repeat(32),request:async()=>({revision:0,references:[],configured:null})};
 const {c,root,render}=mount(a);try{
  await act(async()=>render(a));await click(c,'读取令牌状态');await input(c,'IBKR Token','SYNTHETIC_OLD_VISIBLE_DRAFT');await visibility(c,'显示盈透令牌');await act(async()=>render(b));assert.equal(c.querySelector('[aria-label="IBKR Token"]'),null);await click(c,'读取令牌状态');assert.equal(c.querySelector('[aria-label="IBKR Token"]').value,'');assert.equal(c.querySelector('[aria-label="IBKR Token"]').type,'password');assert.equal(c.querySelector('[aria-label="确认IBKR密钥操作"]').checked,false);
 }finally{await act(async()=>root.unmount());c.remove()}
});
