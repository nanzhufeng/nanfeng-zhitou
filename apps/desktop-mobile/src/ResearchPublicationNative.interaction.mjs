import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const actual=JSON.parse(readFileSync('../../.runtime/g11-publication-native-actual-01.json','utf8'));
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {ResearchPanel}=await server.ssrLoadModule('/src/ResearchPanel.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
async function change(c,label,value){const e=c.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);await act(async()=>{const proto=e.tagName==='SELECT'?window.HTMLSelectElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(e,value);e.dispatchEvent(new window.Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}))})}
async function click(c,text,index=0){const b=[...c.querySelectorAll('button')].filter(b=>b.textContent===text)[index];assert.ok(b,text);assert.equal(b.disabled,false);await act(async()=>{b.click();await new Promise(resolve=>setTimeout(resolve,10))})}
test('original research UI consumes actual Native preview, publishes v2 and preserves both version references after reopen',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);let finished=false,reopened=false,writes=0;const refs=[];
 const candidate=actual.preview.publication.frozen_candidate,scope=actual.ready.scope;
 const request=async o=>{
  if(o.action==='research_view')return {research_view:reopened?actual.reopened:finished?actual.published:actual.ready};
  if(o.action==='research_prepare'){assert.equal(o.candidate_id,candidate.id);return {research_preview:actual.preview}}
  if(o.action==='research_finish'){assert.equal(o.token,actual.preview.token);assert.equal(o.publish,true);assert.equal(o.confirmed,true);finished=true;writes++;return {research_publication:actual.publication}}
  throw Error('unexpected '+o.action);
 };
 try{
  await act(async()=>root.render(createElement(ResearchPanel,{readonly:false,securities:[{instrument:scope.entity,catalog:scope.catalog,symbol:'G11 Native'}],request,onDecisionHandoff:value=>refs.push(value)})));
  await change(c,'研究证券',scope.entity);await change(c,'已有研究',`${candidate.thesis_id}:${candidate.branch}`);await click(c,'按需编辑');await change(c,'研究理由',actual.publication.reason);
  await click(c,'预览人工发布');await act(async()=>c.querySelector('[aria-label="确认人工研究发布"]').click());await click(c,'确认发布研究版本');
  assert.equal(writes,1);assert.equal(/正式研究版本已发布并重新读取/.test(c.textContent),true);
  const old=actual.before.report.publications[0];
  assert.equal(c.querySelector(`[aria-label="正式研究正文 ${old.id}"]`).textContent.includes(old.frozen_candidate.body),true);
  assert.equal(c.querySelector(`[aria-label="正式研究正文 ${actual.publication.id}"]`).textContent.includes('Revenue needs a cost countercheck'),true);
  const editor=c.querySelector('.research-editor-layer');assert.equal(editor.hidden,false);assert.equal(editor.querySelectorAll('[aria-label^="正式版本引用来源 "]').length,2);assert.equal(c.querySelector('.research-reader').querySelectorAll('[aria-label^="正式版本引用来源 "]').length,2);
  await click(editor,'引用此正式版本写入投资日志',0);await click(editor,'引用此正式版本写入投资日志',1);
  assert.deepEqual(refs.map(x=>x.publicationId),[old.id,actual.publication.id]);
  reopened=true;await click(c,'读取研究报告');assert.equal(writes,1);assert.equal(c.querySelector('.research-editor-layer').querySelectorAll('[aria-label^="正式研究正文 "]').length,2);
  assert.equal(actual.reopened.report.decisions.length,2);
 }finally{await act(async()=>root.unmount());c.remove()}
});
