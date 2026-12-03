import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://private-recovery.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const key of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node'])globalThis[key]=key==='window'?window:window[key];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {ResearchPanel}=await server.ssrLoadModule('/src/ResearchPanel.tsx');const {PrivateDraftContext}=await server.ssrLoadModule('/src/PrivateCandidateCheckpoint.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
async function tick(){await act(async()=>{await new Promise(r=>setTimeout(r,0))})}
async function change(host,label,value){const e=host.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);await act(async()=>{const p=e.tagName==='SELECT'?window.HTMLSelectElement.prototype:e.tagName==='TEXTAREA'?window.HTMLTextAreaElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(p,'value').set.call(e,value);e.dispatchEvent(new Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}))});await tick()}
async function click(host,label){const e=[...host.querySelectorAll('button')].find(e=>e.textContent===label);assert.ok(e,label);assert.equal(e.disabled,false);await act(async()=>e.click());await tick()}

test('original private research panel persists pending identity before save and reconciles exact content after remount without replay',async()=>{
 const scope={owner:'1'.repeat(32),catalog:'2'.repeat(32),entity:'3'.repeat(32)},evidence={kind:'evidence',fact:{id:'5'.repeat(32),title:'Synthetic evidence',scope,collected_ms:1000}};
 const view={scope,facts:[evidence],questions:[],evidence_fingerprints:{[evidence.fact.id]:'a'.repeat(64)},report:{publications:[],latest_publication:null,candidates_pending:[],pending_evidence_ids:[],evidence_sets:[],decisions:[]}};
 const records=new Map(),draftWrites=[],business=[];let pendingScope,committed;
 const client={scope:'private-authorized-session',request:async op=>{const key=JSON.stringify(op.scope);const before=records.get(key)??{scope:op.scope,revision:0,snapshot:null};if(op.action==='save'){assert.equal(op.expected_revision,before.revision);const value={scope:op.scope,revision:before.revision+1,snapshot:structuredClone(op.snapshot)};records.set(key,value);draftWrites.push(value);if(op.snapshot?.pending_fact)pendingScope=key;return value}assert.equal(op.action,'read');return structuredClone(before)}};
 const request=async op=>{assert.ok(business.length<40,'Bounded original panel request fixture');business.push(op.action);if(op.action==='research_save'){const checkpoint=records.get(pendingScope);assert.deepEqual(checkpoint.snapshot.pending_fact,op.fact,'Pending identity must be acknowledged before original research save');committed=structuredClone(op.fact);view.facts.push(committed);view.report.candidates_pending=[committed.fact];throw Error('Isolated reply lost after commit')}assert.equal(op.action,'research_view');return {research_view:view}};
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host),props={readonly:false,securities:[{instrument:scope.entity,catalog:scope.catalog,symbol:'SYNPRIVATE'}],request};
 const render=()=>root.render(h(PrivateDraftContext.Provider,{value:client},h(ResearchPanel,props)));
 try{
  await act(async()=>render());await change(host,'研究证券',scope.entity);await click(host,'新建研究');await tick();
  for(const [label,value] of Object.entries({'候选研究标题':'Synthetic recovery title','候选研究正文':'Private unsubmitted synthetic body','候选研究时间范围':'30 days','候选价值驱动':'Synthetic driver','候选关键假设':'Synthetic assumption','候选风险':'Synthetic risk','候选失效条件':'Synthetic invalidation','候选催化剂':'Synthetic catalyst','候选监控指标':'Synthetic metric'}))await change(host,label,value);
  await change(host,'候选证据立场 '+evidence.fact.id,'neutral');await click(host,'生成研究候选待核对内容');
  assert.ok(host.querySelector('[aria-label="研究事实 JSON"]').value,[...host.querySelectorAll('[role=status]')].map(e=>e.textContent).join('\n').slice(0,1000));
  await act(async()=>[...host.querySelectorAll('input[type=checkbox]')].find(e=>e.closest('label')?.textContent.includes('确认有本地存储展示权限')).click());await click(host,'保存研究事实');
  assert.equal(business.filter(x=>x==='research_save').length,1);assert.ok(records.get(pendingScope).snapshot.pending_fact);assert.equal(host.querySelector('[aria-label="候选研究标题"]').value,'Synthetic recovery title');
  await act(async()=>root.render(null));await act(async()=>render());await change(host,'研究证券',scope.entity);await change(host,'已有研究',committed.fact.thesis_id+':main');await tick();
  assert.equal(business.filter(x=>x==='research_save').length,1);assert.equal(host.querySelector('[aria-label="候选研究标题"]').value,'Synthetic recovery title');
  assert.equal([...host.querySelectorAll('input[type=checkbox]')].find(e=>e.closest('label')?.textContent.includes('确认有本地存储展示权限')).checked,false,'Confirmation is never restored');
  committed.fact.title='Same ID with unexpected content';await click(host,'核对研究事实保存状态');assert.ok(records.get(pendingScope).snapshot);assert.equal(host.querySelector('[aria-label="候选研究标题"]').value,'Synthetic recovery title');
  committed.fact.title='Synthetic recovery title';await click(host,'核对研究事实保存状态');assert.equal(records.get(pendingScope).snapshot,null);assert.equal(host.querySelector('[aria-label="候选研究标题"]').value,'');assert.equal(business.filter(x=>x==='research_save').length,1);assert.ok(draftWrites.length>1);assert.equal(window.localStorage.length,0);assert.equal(window.sessionStorage.length,0);
 }finally{await act(async()=>root.unmount());host.remove()}
});

test('private parent discard clears persisted candidate and failed clear keeps the original scope',async()=>{
 const scope={owner:'1'.repeat(32),catalog:'2'.repeat(32),entity:'3'.repeat(32)},evidence={kind:'evidence',fact:{id:'5'.repeat(32),title:'Synthetic evidence',scope,collected_ms:1000}};
 const view={scope,facts:[evidence],questions:[],evidence_fingerprints:{[evidence.fact.id]:'a'.repeat(64)},report:{publications:[],latest_publication:null,candidates_pending:[],pending_evidence_ids:[],evidence_sets:[],decisions:[]}};
 const records=new Map(),draftWrites=[],business=[];let pendingScope,committed;
 const client={scope:'private-authorized-session',request:async op=>{const key=JSON.stringify(op.scope);const before=records.get(key)??{scope:op.scope,revision:0,snapshot:null};if(op.action==='save'){assert.equal(op.expected_revision,before.revision);const value={scope:op.scope,revision:before.revision+1,snapshot:structuredClone(op.snapshot)};records.set(key,value);draftWrites.push(value);if(op.snapshot?.pending_fact)pendingScope=key;return value}assert.equal(op.action,'read');return structuredClone(before)}};

 let failClear=false;
 const originalRequest=client.request;client.request=op=>{if(failClear&&op.action==='save'&&op.snapshot===null)throw Error('Synthetic encrypted store unavailable');return originalRequest(op)};
 const request=async op=>{business.push(op);assert.equal(op.action,'research_view');return {research_view:structuredClone(view)}};
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host),props={readonly:false,securities:[{instrument:scope.entity,catalog:scope.catalog,symbol:'SYNPRIVATE'}],request};
 const render=()=>root.render(h(PrivateDraftContext.Provider,{value:client},h(ResearchPanel,props)));
 try{
  await act(async()=>render());await change(host,'研究证券',scope.entity);await click(host,'新建研究');await tick();
  const thesis=host.querySelector('[aria-label="Thesis ID"]').value;
  await change(host,'候选研究标题','Private draft to discard');await change(host,'候选研究正文','Private unsubmitted body');await tick();
  const key=JSON.stringify({...scope,thesis_id:thesis,branch:'main'});assert.ok(records.get(key)?.snapshot);
  await click(host,'新建研究');failClear=true;await click(host,'丢弃研究草稿并读取');
  assert.equal(host.querySelector('[aria-label="Thesis ID"]').value,thesis,'failed clear must not switch research');assert.ok(records.get(key).snapshot);
  // A failed encrypted checkpoint is intentionally not retried through a stale
  // writer. Remount to reread its revision, then explicitly discard again.
  failClear=false;await act(async()=>root.render(null));await act(async()=>render());await change(host,'研究证券',scope.entity);await change(host,'Thesis ID',thesis);await click(host,'读取研究报告');await tick();
  assert.equal(host.querySelector('[aria-label="候选研究标题"]').value,'Private draft to discard');
  await click(host,'新建研究');await click(host,'丢弃研究草稿并读取');assert.equal(records.get(key).snapshot,null,'explicit private discard must clear encrypted checkpoint');
  await act(async()=>root.render(null));await act(async()=>render());await change(host,'研究证券',scope.entity);await change(host,'Thesis ID',thesis);await click(host,'读取研究报告');await tick();
  assert.equal(host.querySelector('[aria-label="候选研究标题"]').value,'');assert.equal(window.localStorage.length,0);assert.ok(business.every(op=>op.action==='research_view'));
 }finally{await act(async()=>root.unmount());host.remove()}
});
