import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {readFileSync} from 'node:fs';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const actual=JSON.parse(readFileSync('../../.runtime/g16-template-actual-01.json','utf8'));
const window=new Window({settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {ResearchArchiveTradeTable}=await server.ssrLoadModule('/src/ResearchArchiveTradeTable.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
test('actual independent template read failure preserves selected rules and current-instance draft without automatic write or retry',async()=>{
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host),calls=[];
 const bad=actual.errors.find(([request])=>request.action==='archive_mapping_templates');assert.deepEqual(bad[0],actual.listRequest);
 const request=async operation=>{calls.push(operation);assert.deepEqual(operation,actual.listRequest);if(calls.length===1)return actual.normalList;throw new Error(bad[1]);};
 const button=text=>[...host.querySelectorAll('button')].find(e=>e.textContent===text);
 async function change(label,value){const e=host.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);await act(async()=>{const proto=e.tagName==='SELECT'?window.HTMLSelectElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(e,value);e.dispatchEvent(new window.Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}));});}
 try{
  await act(async()=>root.render(createElement(ResearchArchiveTradeTable,{view:{scope:actual.scope,facts:[{kind:'original',fact:actual.original}]},request,disabled:false})));
  assert.equal(calls.length,0);await change('表行原报告',actual.original.id);
  await act(async()=>button('读取本人已保存模板').click());assert.deepEqual(calls,[actual.listRequest]);
  const rule=actual.normalList.archive_mapping_templates[0];await change('已保存本人模板',rule.id);
  await act(async()=>button('复用所选列规则').click());await change('表行原文行号','2');
  const draft=()=>['表行原报告','表行声明来源标识','表行模板名称','表行模板版本','表行原文行号','已保存本人模板'].map(label=>[label,host.querySelector(`[aria-label="${label}"]`).value]);
  const before=draft();assert.equal(before.at(-2)[1],'2');
  for(let i=0;i<2;i++){
   await act(async()=>button('读取本人已保存模板').click());assert.deepEqual(draft(),before);
   assert.equal(host.querySelector('[role="alert"]').textContent,'Error: '+bad[1]);
   assert.ok(!host.textContent.includes('synthetic-private-independent'));assert.equal(host.querySelector('[aria-label="已保存本人模板"]').options.length,2);
   assert.equal(host.querySelectorAll('input[type="checkbox"]:checked').length,0);
   assert.ok(!button('保存已核对派生来源')||button('保存已核对派生来源').disabled);
  }
  assert.deepEqual(calls,[actual.listRequest,actual.listRequest,actual.listRequest]);
 }finally{await act(async()=>root.unmount());host.remove();}
});
