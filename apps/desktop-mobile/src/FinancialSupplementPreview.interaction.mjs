import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
import {after,test} from 'node:test';
const app=process.cwd();
const browser=new Window({url:'http://financial-preview.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const n of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','Event','Node','MutationObserver'])globalThis[n]=n==='window'?browser:browser[n];
globalThis.localStorage=window.localStorage;globalThis.IS_REACT_ACT_ENVIRONMENT=true;globalThis.isTauri=true;
globalThis.fetch=async()=>{throw Error('No external calls in archived editor replay')};
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({root:app,server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {FinancialSupplementEditor}=await server.ssrLoadModule('/src/FinancialSupplementEditor.tsx');
const {checkedOrdinaryOverview}=await server.ssrLoadModule('/src/ordinaryOverviewRead.ts');
const {readOrdinaryOverview}=await server.ssrLoadModule('/src/ordinaryOverviewTransport.ts');
const fixture=JSON.parse(readFileSync(process.env.NANFENG_FINANCIAL_EDITOR_RECEIPT,'utf8'));
const reply=await readOrdinaryOverview({},async()=>structuredClone(fixture.base));
const entry=fixture.request.security,data=checkedOrdinaryOverview('guest',entry,reply);
data.financialCaptureAllowed=true;
const parent=data.cash.snapshots.find(p=>p.period.kind==='independent_quarter');
assert.ok(parent&&data.financial);
const before=JSON.stringify(data),calls=[];
window.__TAURI_INTERNALS__={invoke:async(command,args)=>{calls.push({command,args});throw Error('No real capture allowed in preview lifecycle test')}};
after(async()=>{await server.close();await browser.happyDOM.close()});
async function settle(fn){await act(async()=>{await fn?.();await new Promise(r=>setTimeout(r,25))})}
function button(host,label){return [...host.querySelectorAll('button')].find(b=>b.textContent===label)}
async function mount(){const host=document.createElement('div');document.body.append(host);const root=createRoot(host);await settle(()=>root.render(h(FinancialSupplementEditor,{parent,data,namespace:'guest',entry,active:true,onSaved(){}})));host.querySelector('details').open=true;return {host,async close(){await settle(()=>root.unmount());host.remove()}}}
test('an unsubmitted financial preview reopens as an unchecked editable preview',async()=>{
 localStorage.clear();calls.length=0;
 let view=await mount();try{
  await settle(()=>button(view.host,'核对补充财报').click());
  assert.ok(button(view.host,'返回修改补充内容'));
  assert.equal(view.host.querySelector('input[type=checkbox]').checked,false);
  await settle(()=>view.host.querySelector('input[type=checkbox]').click());
  assert.equal(view.host.querySelector('input[type=checkbox]').checked,true);
 }finally{await view.close()}
 view=await mount();try{
  assert.ok(button(view.host,'返回修改补充内容'),'a never-submitted preview must still permit editing after reopening');
  assert.equal(view.host.querySelector('input[type=checkbox]').checked,false);
  await settle(()=>button(view.host,'返回修改补充内容').click());
  assert.equal(view.host.querySelector('input[aria-label="资产总计"]').value,'1962109000000');
  assert.deepEqual(calls,[],'preview, close, restore and return-to-edit do not capture or reread');
  assert.equal(JSON.stringify(data),before,'archived source is unchanged');
 }finally{await view.close()}
});
test('a submitted capture with a lost reply remains uncertain and never replays automatically',async()=>{
 localStorage.clear();calls.length=0;let view=await mount();
 try{
  await settle(()=>button(view.host,'核对补充财报').click());
  await settle(()=>view.host.querySelector('input[type=checkbox]').click());
  await settle(()=>button(view.host,'确认保存补充财报').click());
  assert.equal(calls.length,1);assert.equal(calls[0].command,'ordinary_financial_capture');
  assert.ok(button(view.host,'核对补充保存结果'));
 }finally{await view.close()}
 view=await mount();try{
  assert.ok(button(view.host,'核对补充保存结果'));
  assert.equal(button(view.host,'返回修改补充内容'),undefined);
  assert.equal(view.host.querySelector('input[type=checkbox]').checked,false);
  assert.equal(calls.length,1,'reopening never retries a possibly submitted command');
  assert.equal(JSON.stringify(data),before);
 }finally{await view.close()}
});
