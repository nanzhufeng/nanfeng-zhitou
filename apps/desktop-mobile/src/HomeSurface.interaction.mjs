import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { readFileSync } from 'node:fs';
import { Window } from 'happy-dom';
import { createServer } from 'vite';
const window = new Window({ url: 'http://fixture.local.invalid', settings: { enableJavaScriptEvaluation: false, disableJavaScriptFileLoading: true, disableCSSFileLoading: true, enableImageFileLoading: false } });
for (const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','HTMLTextAreaElement','Event','MouseEvent','Node']) globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {Ledger}=await server.ssrLoadModule('/src/Ledger.tsx');const {InvestmentWorkspace}=await server.ssrLoadModule('/src/InvestmentWorkspace.tsx');
const {stages:actual,inputs}=JSON.parse(readFileSync(new URL('../../../.runtime/g01-normal-write-actual-02.json',import.meta.url),'utf8'));
after(async()=>{await server.close();await window.happyDOM.close();});
const presentation=()=>h('section',{'aria-label':'投资首页'},'原来源内容');
const button=(host,text)=>{const result=[...host.querySelectorAll('button')].find(b=>b.textContent.trim()===text);assert.ok(Boolean(result),`button ${text}`);return result;};
const click=async(host,text)=>{await act(async()=>button(host,text).click());};
async function fill(host,prefix,value){const label=[...host.querySelectorAll('label')].find(l=>l.textContent.startsWith(prefix));const input=label?.querySelector('input');assert.ok(Boolean(input),`field ${prefix}`);await act(async()=>{Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(input,value);input.dispatchEvent(new window.Event('input',{bubbles:true}));});}

test('normal home removes account maintenance and historical receipts while original assets retains them and errors remain visible',async()=>{
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);let opens=0;
 const transport=async operation=>{if(operation.action==='open'){opens++;return actual.current_open;}if(operation.action==='read')return actual.current_read;if(operation.action==='terminal')return actual.current_terminal;return actual.current_open;};
 const props={identity:'surface-fixture',transport,renderHome:presentation};
 try{
  await act(async()=>{root.render(h(Ledger,{...props,page:'overview'}));await new Promise(r=>setTimeout(r,30));});
  assert.equal(Boolean(host.querySelector('[aria-label="账户与录入管理"]')),false);
  assert.equal(Boolean(host.querySelector('.ledger-receipt')),false);
  assert.ok(!host.textContent.includes('财务库已打开，请选择或建立账户'));
  await act(async()=>root.render(h(Ledger,{...props,page:'holdings'})));
  assert.ok(Boolean(host.querySelector('[aria-label="账户与录入管理"]')));assert.ok(Boolean(host.querySelector('.ledger-receipt')));assert.equal(opens,1);
  const workspace={profile:{username:'fixture',email:'fixture@local.invalid',device_id:'fixture'},busy:false,devices:[],sample:'',sampleEnabled:true,onCheck(){},onDevices(){},onLogout(){},onRevoke(){},onSampleChange(){},onSaveSample(){},ledger:(page,navigate,draft,render)=>page==='overview'?render({locked:false}):null};
  await act(async()=>root.render(h(InvestmentWorkspace,{...workspace,feedback:{message:'普通读取完成'}})));
  assert.ok(!host.textContent.includes('普通读取完成'));
  const ordinary=host.querySelector('.workspace-ordinary-page');
  assert.ok(!ordinary||Boolean(ordinary.closest('[hidden]')),'private home must not show an empty ordinary-home card');
  await act(async()=>root.render(h(InvestmentWorkspace,{...workspace,feedback:{error:'原私人来源读取失败'}})));
  assert.ok(host.textContent.includes('原私人来源读取失败'));
 }finally{await act(async()=>root.unmount());host.remove();}
});

test('a lost normal confirmation stays visible on home and exact receipt recovery never resends it',async()=>{
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);let confirms=0;const calls=[];
 const transport=async operation=>{calls.push(operation.action);if(operation.action==='open')return {...actual.before_cash_read,snapshot:null};if(operation.action==='read')return actual.before_cash_read;if(operation.action==='preview'){assert.deepEqual(operation,inputs.cash_preview);return actual.cash_preview;}if(operation.action==='confirm'){confirms++;assert.deepEqual(operation,inputs.cash_confirm);throw Error('已提交但回包未知');}if(operation.action==='receipt'){assert.deepEqual(operation,inputs.receipt);return actual.receipt;}if(operation.action==='terminal')return actual.current_terminal;return actual.before_cash_read;};
 const props={identity:'uncertain-surface-fixture',transport,renderHome:presentation};
 try{
  await act(async()=>{root.render(h(Ledger,{...props,page:'holdings'}));await new Promise(r=>setTimeout(r,30));});
  const cash=inputs.cash_preview.input,date=new Date(cash.effective_ms);const local=`${date.getFullYear()}-${String(date.getMonth()+1).padStart(2,'0')}-${String(date.getDate()).padStart(2,'0')}T${String(date.getHours()).padStart(2,'0')}:${String(date.getMinutes()).padStart(2,'0')}`;
  await fill(host,'现金变化',cash.amount);await fill(host,'事件时点',local);await fill(host,'同一时点的明确顺序',String(cash.order));await fill(host,'来源依据',cash.evidence);await click(host,'生成预览');
  const check=host.querySelector('.review-check input');assert.ok(Boolean(check));await act(async()=>check.click());await click(host,'确认写入');assert.equal(confirms,1);
  await act(async()=>root.render(h(Ledger,{...props,page:'overview'})));
  assert.ok(host.textContent.includes('确认结果待核对'));assert.equal(button(host,'取消预览').disabled,true);assert.equal(button(host,'读取上次确认回执').disabled,false);
  await click(host,'读取上次确认回执');assert.equal(confirms,1);assert.equal(calls.filter(a=>a==='receipt').length,1);assert.equal(Boolean(host.querySelector('.ledger-preview')),false);
 }finally{await act(async()=>root.unmount());host.remove();}
});
