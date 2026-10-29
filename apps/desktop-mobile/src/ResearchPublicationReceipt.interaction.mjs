import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement,act}=await import('react');
const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {ResearchPanel}=await server.ssrLoadModule('/src/ResearchPanel.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const id=n=>n.toString(16).padStart(32,'0');
const scope={owner:id(1),catalog:id(2),entity:id(3)};
const candidate={id:id(4),scope,thesis_id:id(5),branch:'main',base_publication:null,title:'本次人工研究',body:'收入和成本应同时复核。',time_horizon:'一年',value_drivers:['收入'],assumptions:['同口径'],risks:['成本'],invalidation_conditions:['亏损'],catalysts:['报告'],monitoring_metrics:['利润'],evidence:[],author:{kind:'human',user_id:scope.owner},created_ms:10};
const publication={id:id(6),frozen_candidate:candidate,version:1,candidate_fingerprint:'a'.repeat(64),evidence_set_fingerprint:'b'.repeat(64),review_fingerprint:'c'.repeat(64),confirmed_by:scope.owner,confirmed_ms:20,reason:'本人审阅'};
const preview={token:id(7),owner:scope.owner,publication,command:{id:publication.id,candidate_id:candidate.id,expected_candidate_fingerprint:publication.candidate_fingerprint,expected_review_fingerprint:publication.review_fingerprint,confirmed_ms:20,reason:publication.reason},prepared_ms:20};
const makeView=(publications=[])=>({scope,facts:[{kind:'candidate',fact:candidate},...publications.map(fact=>({kind:'publication',fact}))],questions:[],evidence_fingerprints:{},publication_fingerprints:{},report:{publications,latest_publication:publications.at(-1)??null,candidates_pending:publications.length?[]:[candidate],pending_evidence_ids:[],evidence_sets:[],decisions:[],input_fingerprint:'d'.repeat(64)}});
async function change(c,label,value){const field=c.querySelector(`[aria-label="${label}"]`);assert.ok(field,label);await act(async()=>{const proto=field.tagName==='SELECT'?window.HTMLSelectElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(field,value);field.dispatchEvent(new window.Event(field.tagName==='SELECT'?'change':'input',{bubbles:true}))})}
async function click(c,text){const b=[...c.querySelectorAll('button')].find(b=>b.textContent===text);assert.ok(b,text);assert.equal(b.disabled,false,text);await act(async()=>{b.click();await new Promise(resolve=>setTimeout(resolve,10))})}
for(const mode of ['normal','foreign-owner','lost-after-commit','uncommitted'])test(`original research publication ${mode} receipt is bound to this preview and persisted history`,async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);let submitted=0,persisted=false;const handoffs=[];
 const foreign=structuredClone(publication);foreign.frozen_candidate.scope.owner=id(99);foreign.confirmed_by=id(99);foreign.frozen_candidate.title='其他身份研究';
 const request=async o=>{
  if(o.action==='research_view')return {research_view:makeView(persisted?[publication]:[])};
  if(o.action==='research_prepare')return {research_preview:structuredClone(preview)};
  if(o.action==='research_finish'){
   submitted++;assert.equal(o.token,preview.token);
   if(!o.publish){assert.equal(o.confirmed,false);return {research_view:makeView()}}
   assert.equal(o.confirmed,true);persisted=mode==='normal'||mode==='lost-after-commit';
   if(mode==='lost-after-commit')throw Error('synthetic response lost after persisted commit');
   return {research_publication:mode==='normal'?structuredClone(publication):foreign,research_view:makeView(persisted?[publication]:[])};
  }
  throw Error('unexpected operation '+o.action);
 };
 try{
  await act(async()=>root.render(createElement(ResearchPanel,{readonly:false,securities:[{instrument:scope.entity,catalog:scope.catalog,symbol:'G11'}],request,onDecisionHandoff:value=>handoffs.push(value)})));
  await change(c,'研究证券',scope.entity);await change(c,'已有研究',`${candidate.thesis_id}:main`);await change(c,'研究理由','本人审阅');await click(c,'预览人工发布');
  assert.equal([...c.querySelectorAll('button')].find(b=>b.textContent==='确认发布研究版本').disabled,true);
  await act(async()=>c.querySelector('[aria-label="确认人工研究发布"]').click());await click(c,'确认发布研究版本');assert.equal(submitted,1);
  if(mode==='normal'||mode==='lost-after-commit'){
   assert.match(c.textContent,mode==='normal'?/正式研究版本已发布并重新读取/:/从当前身份历史精确核对/);assert.match(c.querySelector(`[aria-label="正式研究正文 ${publication.id}"]`).textContent,/收入和成本/);
   await click(c,'引用此正式版本写入投资日志');assert.deepEqual(handoffs,[{catalog:scope.catalog,instrument:scope.entity,publicationId:publication.id}]);
  }else{
   assert.equal(/正式研究版本已发布并重新读取|人工正式版本已保存/.test(c.textContent),false,'foreign receipt and an unrelated readable view must not confirm this publication');
   assert.match(c.textContent,/待核对|未能核对/);assert.doesNotMatch(c.textContent,/其他身份研究/);
   assert.equal([...c.querySelectorAll('button')].find(b=>b.textContent==='预览人工发布').disabled,true,'unconfirmed submit cannot be automatically resubmitted');
   if(mode==='foreign-owner'){
    persisted=true;await click(c,'读取研究报告');assert.equal(submitted,1);assert.match(c.textContent,/精确.*正式版本|正式版本.*核对/);
    await click(c,'引用此正式版本写入投资日志');assert.equal(handoffs[0].publicationId,publication.id);
   }else{
    await click(c,'读取研究报告');assert.equal(submitted,1);assert.match(c.textContent,/完整研究历史未找到本次正式版本/);
    await click(c,'预览人工发布');await click(c,'取消研究发布');assert.equal(submitted,2);assert.match(c.textContent,/已取消，未发布/);assert.equal(handoffs.length,0);
   }
  }
 }finally{await act(async()=>root.unmount());c.remove()}
});
