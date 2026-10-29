import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const actual=JSON.parse(readFileSync('../../.runtime/g16-research-actual-02.json','utf8'));
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {ResearchPanel}=await server.ssrLoadModule('/src/ResearchPanel.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
async function change(c,label,value){const e=c.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);await act(async()=>{Object.getOwnPropertyDescriptor(window.HTMLSelectElement.prototype,'value').set.call(e,value);e.dispatchEvent(new window.Event('change',{bubbles:true}));await new Promise(r=>setTimeout(r,20))})}
test('normal published research read displays actual safe native rejection and rereads only on explicit action',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);const calls=[];
 const selection=actual.selection;
 const inventory={action:'research_view',selection:actual.inventorySelection};
 const read={action:'research_view',selection};
 const request=async operation=>{
  calls.push(operation);
  if(calls.length===1){assert.deepEqual(operation,inventory);return actual.inventoryResponse}
  assert.deepEqual(operation,read);throw actual.error;
 };
 try{
  await act(async()=>root.render(createElement(ResearchPanel,{readonly:false,securities:[{instrument:selection.entity,catalog:selection.catalog,symbol:'Synthetic research'}],request})));
  await change(c,'研究证券',selection.entity);
  assert.ok(c.querySelector('[aria-label="已有研究"]'));
  await change(c,'已有研究',`${selection.thesis_id}:${selection.branch}`);
  assert.deepEqual(calls,[inventory,read]);
  const status=c.querySelector('[role="status"]');assert.ok(status);assert.equal(status.textContent,actual.error);
  assert.match(status.textContent,/第\d+行，第\d+列/);assert.doesNotMatch(status.textContent,/synthetic-private|C:\/private|token-account/);
  assert.equal(c.querySelector('[aria-label^="正式研究正文 "]'),null,'failed read cannot present an adopted publication');
  const button=[...c.querySelectorAll('button')].find(b=>b.textContent==='读取研究报告');assert.ok(button);assert.equal(button.disabled,false);
  await act(async()=>{button.click();await new Promise(r=>setTimeout(r,20))});
  assert.deepEqual(calls,[inventory,read,read]);assert.equal(c.querySelector('[role="status"]').textContent,actual.error);
 }finally{await act(async()=>root.unmount());c.remove()}
});
