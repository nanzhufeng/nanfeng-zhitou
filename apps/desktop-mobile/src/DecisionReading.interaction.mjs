import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const actual=JSON.parse(readFileSync('../../.runtime/android-identity-qa/decision-native-actual.json','utf8'));
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {TypedDecisionPanel}=await server.ssrLoadModule('/src/TypedDecisionPanel.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
test('history reads frozen reasons and valuation before optional editing; selecting a version preserves the mounted draft',async()=>{
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 const first=structuredClone(actual.reopened.typed_decision_view.decisions[0]);
 const second=structuredClone(first);second.id='synthetic-revision';second.version=first.version+1;second.draft.parent=first.id;second.draft.body.title='后续本人决定';second.draft.body.reason='后续理由不覆盖旧版';
 const history={...actual.reopened.typed_decision_view,decisions:[first,second]};const calls=[];
 const request=async o=>{calls.push(o);assert.equal(o.action,'typed_decision_view');return {typed_decision_view:history};};
 const click=async text=>{const button=[...host.querySelectorAll('button')].find(b=>b.textContent===text||b.querySelector('strong')?.textContent===text);assert.ok(button,text);await act(async()=>button.click());};
 try{
  await act(async()=>root.render(h(TypedDecisionPanel,{storageKind:'ordinary',readonly:false,securities:actual.boot.securities,request,journal:true})));
  await click('读取投资日志');
  const editor=host.querySelector('[aria-label="投资决定编辑"]');assert.ok(editor,'an optional editor must follow the reading surface');assert.equal(editor.open,false);
  const reading=host.querySelector('[aria-label="类型化决定历史"]');assert.ok(reading.compareDocumentPosition(editor)&window.Node.DOCUMENT_POSITION_FOLLOWING);
  await click(`阅读第 ${first.version} 版 · ${first.draft.body.title}`);
  const detail=host.querySelector(`[aria-label="决定版本 ${first.id}"]`);assert.equal(detail.hidden,false);assert.equal(detail.open,true);
  assert.ok(detail.textContent.includes(first.draft.body.reason));assert.ok(detail.querySelector('[aria-label="程序估值与敏感性"]'),'read the frozen domain calculation without JSON');
  const frozen=JSON.stringify(first);
  await click(`阅读第 ${second.version} 版 · ${second.draft.body.title}`);await click('基于此版修订决定');assert.equal(editor.open,true);
  const input=host.querySelector('[aria-label="决定理由"]');await act(async()=>{Object.getOwnPropertyDescriptor(window.HTMLTextAreaElement.prototype,'value').set.call(input,'未保存本人理由\n第二行');input.dispatchEvent(new window.Event('input',{bubbles:true}));});
  await click(`阅读第 ${first.version} 版 · ${first.draft.body.title}`);assert.equal(input.value,'未保存本人理由\n第二行');assert.equal(JSON.stringify(first),frozen);
  await click('开始新的投资决定');assert.ok(host.querySelector('[aria-label="确认替换决定草稿"]'));assert.equal(input.value,'未保存本人理由\n第二行');
  await click('保留当前草稿');assert.equal(input.value,'未保存本人理由\n第二行');
  await click('开始新的投资决定');await click('确认放弃草稿并继续');assert.equal(input.value,'');assert.equal(JSON.stringify(first),frozen);
  assert.equal(calls.length,1,'reading and editing locally must not save or reselect a scope');
 }finally{await act(async()=>root.unmount());host.remove()}
});
