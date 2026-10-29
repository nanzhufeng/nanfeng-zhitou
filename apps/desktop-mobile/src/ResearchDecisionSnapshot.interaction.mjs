import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const actual=JSON.parse(readFileSync('../../.runtime/g11-publication-native-actual-01.json','utf8')),view=actual.reopened;
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'}),{ResearchPanel}=await server.ssrLoadModule('/src/ResearchPanel.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
async function change(c,label,value){const e=c.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);await act(async()=>{const proto=e.tagName==='SELECT'?window.HTMLSelectElement.prototype:e.tagName==='TEXTAREA'?window.HTMLTextAreaElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(e,value);e.dispatchEvent(new window.Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}))})}
async function click(c,text){const b=[...c.querySelectorAll('button')].find(b=>b.textContent===text);assert.ok(b,text);assert.equal(b.disabled,false);await act(async()=>{b.click();await new Promise(r=>setTimeout(r,5))})}
for(const mode of ['private','private-readonly','ordinary'])test(`decision snapshot original scope and save boundary ${mode}`,async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c),writes=[];
 const request=async operation=>{if(operation.action==='research_view')return {research_view:structuredClone(view)};if(operation.action==='research_decision'){writes.push(structuredClone(operation));return {research_view:structuredClone(view)}}throw Error('Unexpected operation '+operation.action)};
 try{
  await act(async()=>root.render(createElement(ResearchPanel,{readonly:mode==='private-readonly',storageKind:mode==='ordinary'?'ordinary':'private',securities:[{instrument:view.scope.entity,catalog:view.scope.catalog,symbol:'G11',name:'隔离研究公司',venue:'NASDAQ',currency:'USD',kind:'stock'}],request})));
  await change(c,'研究证券',view.scope.entity);const candidate=actual.preview.publication.frozen_candidate;await change(c,'已有研究',`${candidate.thesis_id}:${candidate.branch}`);
  await click(c,'按需编辑');
  const form=c.querySelector('.research-decision-snapshot-form');
  if(mode!=='private'){assert.equal(form,null);assert.equal(writes.length,0);return;}
  assert.ok(form);const button=form.querySelector('button'),checkbox=form.querySelector('[aria-label="确认研究决策快照"]');assert.equal(button.disabled,true);
  await change(c,'研究理由','保留原版本的本人理由');await change(c,'研究决策上下文','保存当时的完整上下文');
  await act(async()=>checkbox.click());assert.equal(button.disabled,false);
  await change(c,'研究快照阶段','decision');assert.equal(checkbox.checked,false);assert.equal(button.disabled,true);
  await act(async()=>checkbox.click());await click(form,'保存研究决策快照');
  assert.deepEqual(writes,[{action:'research_decision',publication_id:view.report.latest_publication.id,stage:'decision',rationale:'保留原版本的本人理由',context:'保存当时的完整上下文',confirmed:true}]);
  assert.equal(checkbox.checked,false);assert.equal(form.querySelector('[aria-label="研究决策上下文"]').value,'保存当时的完整上下文');
 }finally{await act(async()=>root.unmount());c.remove()}
});
