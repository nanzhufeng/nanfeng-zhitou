import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const actual=JSON.parse(readFileSync(process.env.NANFENG_ORDINARY_RESEARCH_FIXTURE??'../../.runtime/android-identity-qa/research-ordinary-native.json','utf8'));
const window=new Window({url:'http://ordinary-draft.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const k of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node'])globalThis[k]=k==='window'?window:window[k];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;globalThis.isTauri=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {OrdinaryResearch}=await server.ssrLoadModule('/src/OrdinaryResearch.tsx');
const {ordinaryResearchDraftClient}=await server.ssrLoadModule('/src/OrdinaryResearchDraft.ts');
const {prepareCandidateDraft}=await server.ssrLoadModule('/src/researchCandidateDraft.ts');
after(async()=>{await server.close();await window.happyDOM.close()});
const security={id:'US:SYNRESEARCH:USD:stock',symbol:'SYNRESEARCH',name:'Isolated ordinary research',venue:'US',currency:'USD',kind:'stock'};
async function tick(){await act(async()=>{await new Promise(r=>setTimeout(r,15))})}
async function reveal(host,get){
 if(get()?.closest('[hidden]')&&host.querySelector('.research-index-workspace'))await click(host,'新建研究');
 if(get()?.closest('.research-editor-layer[hidden]'))await click(host,'按需编辑');
 const ancestors=[];for(let node=get()?.closest('details');node;node=node.parentElement?.closest('details'))ancestors.unshift(node);
 for(const details of ancestors)if(!details.open){await act(async()=>details.querySelector(':scope > summary').click());assert.equal(details.open,true);}
 assert.ok(get()&&!get().closest('[hidden]'),'control must be in the visible workbench');
}
async function change(host,label,value){const get=()=>host.querySelector(`[aria-label="${label}"]`);assert.ok(get(),label);await reveal(host,get);const e=get();await act(async()=>{const p=e.tagName==='SELECT'?window.HTMLSelectElement.prototype:e.tagName==='TEXTAREA'?window.HTMLTextAreaElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(p,'value').set.call(e,value);e.dispatchEvent(new Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}))});await tick()}
async function click(host,label){const get=()=>{const all=[...host.querySelectorAll('button')].filter(e=>e.textContent===label);return all.find(e=>!e.closest('[hidden]'))??all[0]};assert.ok(get(),label);await reveal(host,get);const e=get();assert.equal(e.disabled,false);await act(async()=>e.click());await tick()}
test('ordinary research candidate survives page rebuild with no identity or automatic business save',async()=>{
 window.localStorage.clear();let writes=0;const calls=[];
 window.__TAURI_INTERNALS__={invoke:async(command,args)=>{assert.equal(command,'ordinary_research_action');const op=args.request.operation;calls.push(op.action);assert.ok(calls.length<80);if(op.action==='accounts')return args.request.security?actual.boot:{ordinary_securities:[security]};if(op.action==='research_view')return {research_view:actual.ready.research_view};writes++;throw Error('No business write expected');}};
 const host=document.createElement('div');document.body.append(host);let root=createRoot(host);const render=()=>root.render(h(OrdinaryResearch,{namespace:'guest',entries:[security],onDraftChange:()=>{},onWatchlist:()=>{}}));
 try{
  await act(async()=>render());await tick();await enterResearch(host);await change(host,'研究证券',actual.ready.research_view.scope.entity);const candidate=actual.preview.research_preview.publication.frozen_candidate;await change(host,'已有研究',`${candidate.thesis_id}:${candidate.branch}`);
  await change(host,'候选研究标题','Unsubmitted ordinary title');await change(host,'候选研究正文','Public ordinary body must survive rebuilding');
  await act(async()=>root.unmount());root=createRoot(host);await act(async()=>render());await tick();await tick();
  assert.equal(host.querySelector('[aria-label="候选研究标题"]')?.value,'Unsubmitted ordinary title','ordinary consumer must restore the original unsubmitted candidate');
  assert.equal(host.querySelector('[aria-label="候选研究正文"]').value,'Public ordinary body must survive rebuilding');assert.equal(writes,0);
  await click(host,'丢弃普通候选草稿');assert.equal(host.querySelector('[aria-label="候选研究标题"]').value,'');
  await act(async()=>root.unmount());root=createRoot(host);await act(async()=>render());await tick();await tick();assert.equal(host.querySelector('[aria-label="候选研究标题"]')?.value,'');assert.equal(writes,0);
 }finally{await act(async()=>root.unmount());host.remove();window.localStorage.clear();}
});
test('ordinary draft slots recycle only confirmed clears and old writers cannot resurrect or cross namespaces',async()=>{
 window.localStorage.clear();const client=ordinaryResearchDraftClient('guest'),other=ordinaryResearchDraftClient('other');
 const input={title:'Lifecycle title',body:'Public body',timeHorizon:'30 days',valueDrivers:'driver',assumptions:'assumption',risks:'risk',invalidationConditions:'invalidation',catalysts:'catalyst',monitoringMetrics:'metric',links:[]};
 const scopes=Array.from({length:40},(_,n)=>({...actual.ready.research_view.scope,thesis_id:(n+1).toString(16).padStart(32,'0'),branch:'main'}));
 const save=async(scope,snapshot)=>{const before=await client.request({action:'read',scope});return client.request({action:'save',scope,expected_revision:before.revision,snapshot});};
 const snapshot={version:1,input,pending_fact:null};
 try{
  // More historical scopes than the live limit must remain usable.
  for(const scope of scopes){const stored=await save(scope,snapshot);await save(scope,null);await assert.rejects(client.request({action:'save',scope,expected_revision:stored.revision,snapshot}),/版本冲突/);}
  assert.equal((await client.list()).length,0);
  for(const scope of scopes.slice(0,32))await save(scope,snapshot);
  const before=window.localStorage.getItem('nanfeng.ordinary-research-drafts.v1:guest');await assert.rejects(save(scopes[32],snapshot),/数量已达/);assert.equal(window.localStorage.getItem('nanfeng.ordinary-research-drafts.v1:guest'),before);
  await save(scopes[0],null);await save(scopes[32],snapshot);assert.equal((await client.list()).length,32);assert.equal((await other.list()).length,0);
  const foreign=await other.request({action:'read',scope:scopes[32]});assert.equal(foreign.snapshot,null);assert.equal(foreign.revision,0);
 }finally{window.localStorage.clear();}
});
test('ordinary pending schema/input consistency and corrupt storage fail without changing old records',async()=>{
 window.localStorage.clear();const client=ordinaryResearchDraftClient('guest'),scope={...actual.ready.research_view.scope,thesis_id:'d'.repeat(32),branch:'main'};
 const evidence=actual.ready.research_view.facts.filter(r=>r.kind==='evidence').map(r=>({...r.fact,reference_fingerprint:actual.ready.research_view.evidence_fingerprints[r.fact.id]}));
 const input={title:'Typed pending title',body:'Public pending body',timeHorizon:'30 days',valueDrivers:'driver',assumptions:'assumption',risks:'risk',invalidationConditions:'invalidation',catalysts:'catalyst',monitoringMetrics:'metric',links:[{id:evidence[0].id,stance:'neutral'}]};
 const fact=await prepareCandidateDraft(input,{scope:actual.ready.research_view.scope,thesisId:scope.thesis_id,branch:'main',basePublication:null,evidence},'e'.repeat(32),1800000000000);
 const snapshot={version:1,input,pending_fact:fact};const first=await client.request({action:'save',scope,expected_revision:0,snapshot});const storageKey='nanfeng.ordinary-research-drafts.v1:guest',baseline=window.localStorage.getItem(storageKey);
 try{
  for(const mutate of [v=>v.pending_fact.fact.created_ms='bad',v=>v.pending_fact.fact.base_publication='invalid',v=>v.pending_fact.fact.title='Different title',v=>v.pending_fact.fact.evidence[0].stance='support',v=>v.pending_fact.fact.evidence[0].anchor.token='unwanted',v=>v.input.access_id='unwanted',v=>v.input.body='x'.repeat(32769),v=>v.input.links.push(v.input.links[0])]){
   const invalid=structuredClone(snapshot);mutate(invalid);await assert.rejects(client.request({action:'save',scope,expected_revision:first.revision,snapshot:invalid}));assert.equal(window.localStorage.getItem(storageKey),baseline);
  }
  for(const raw of ['{',JSON.stringify({...JSON.parse(baseline),namespace:'other'}),JSON.stringify({...JSON.parse(baseline),version:2}),'x'.repeat(1048577)]){window.localStorage.setItem(storageKey,raw);await assert.rejects(client.request({action:'read',scope}));assert.equal(window.localStorage.getItem(storageKey),raw);}
 }finally{window.localStorage.clear();}
});
async function enterResearch(host){if(host.querySelector('.research-index-workspace'))await click(host,'新建研究');}

test('verified ordinary draft transition preserves both material and candidate inputs and rejects an unreadable checkpoint',async()=>{
 window.localStorage.clear();const view=structuredClone(actual.ready.research_view),calls=[];
 window.__TAURI_INTERNALS__={invoke:async(command,args)=>{assert.equal(command,'ordinary_research_action');const op=args.request.operation;calls.push(op);if(op.action==='accounts')return args.request.security?actual.boot:{ordinary_securities:[security]};assert.equal(op.action,'research_view','transition must not write business facts');return {research_view:view};}};
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 const {ordinaryResearchMaterialClient}=await server.ssrLoadModule('/src/OrdinaryResearchMaterialDraft.tsx');
 const descriptor=Object.getOwnPropertyDescriptor(window,'localStorage'),storage=window.localStorage;
 try{
  await act(async()=>root.render(h(OrdinaryResearch,{namespace:'guest',entries:[security],onDraftChange(){},onWatchlist(){}})));await tick();
  await enterResearch(host);await change(host,'研究证券',view.scope.entity);const c=actual.preview.research_preview.publication.frozen_candidate;await change(host,'已有研究',`${c.thesis_id}:${c.branch}`);
  await change(host,'原报告来源','https://example.com/keep-original');await change(host,'原报告正文','Keep existing original input');
  await change(host,'候选研究标题','Keep existing candidate');await change(host,'候选研究正文','Keep existing candidate input');await change(host,'候选研究时间范围','Year');await tick();
  const client=ordinaryResearchDraftClient('guest'),refs=await client.list();assert.equal(refs.length,1);
  const candidateBefore=await client.request({action:'read',scope:refs[0].scope});
  const material=ordinaryResearchMaterialClient('guest'),materialBefore=await material.request(view.scope,'original');
  await click(host,'新建研究');assert.ok(host.querySelector('[aria-label="研究草稿替换确认"]'));
  const count=calls.filter(op=>op.action==='research_view').length;
  Object.defineProperty(window,'localStorage',{configurable:true,value:{getItem:key=>{if(key.includes('ordinary-research-drafts'))throw Error('Synthetic checkpoint unavailable');return storage.getItem(key)},setItem:(key,value)=>storage.setItem(key,value)}});
  await click(host,'保留草稿并读取');assert.equal(calls.filter(op=>op.action==='research_view').length,count);assert.match(host.textContent,/未切换/);
  if(descriptor)Object.defineProperty(window,'localStorage',descriptor);else delete window.localStorage;
  await click(host,'保留草稿并读取');assert.equal(host.querySelector('[aria-label="候选研究标题"]').value,'');assert.equal(host.querySelector('[aria-label="原报告正文"]').value,'Keep existing original input');
  assert.deepEqual(await client.request({action:'read',scope:refs[0].scope}),candidateBefore);
  assert.deepEqual(await material.request(view.scope,'original'),materialBefore);
  assert.notEqual(calls.filter(op=>op.action==='research_view').at(-1).selection.thesis_id,c.thesis_id);
 }finally{if(descriptor)Object.defineProperty(window,'localStorage',descriptor);else delete window.localStorage;await act(async()=>root.unmount());host.remove();storage.clear();}
});

test('new ordinary study recovers a committed unknown candidate by original id without replay or restored permission',async()=>{
 window.localStorage.clear();const view=structuredClone(actual.reopened.research_view),frozen=structuredClone(actual.reopened.research_view.report.publications);let saved=null,writes=0,uncertain=false;
 window.__TAURI_INTERNALS__={invoke:async(command,args)=>{assert.equal(command,'ordinary_research_action');assert.equal(args.request.namespace,'guest');const op=args.request.operation;if(op.action==='accounts')return args.request.security?actual.boot:{ordinary_securities:[security]};if(op.action==='research_view')return {research_view:view};assert.equal(op.action,'research_save');assert.equal(op.authorized,true);writes++;saved=structuredClone(op.fact);view.facts.push(saved);throw Error('Synthetic commit reply lost');}};
 const host=document.createElement('div');document.body.append(host);let root=createRoot(host);const render=()=>root.render(h(OrdinaryResearch,{namespace:'guest',entries:[security],onDraftChange:()=>{},onUncertainChange:value=>{uncertain=value},onWatchlist:()=>{}}));
 try{
  await act(async()=>render());await tick();await enterResearch(host);await change(host,'研究证券',view.scope.entity);await click(host,'新建研究');
  for(const [label,value] of Object.entries({'候选研究标题':'Ordinary pending title','候选研究正文':'Unsubmitted independent public reasoning','候选研究时间范围':'30 days','候选价值驱动':'driver','候选关键假设':'assumption','候选风险':'risk','候选失效条件':'invalidation','候选催化剂':'catalyst','候选监控指标':'metric'}))await change(host,label,value);
  const evidence=view.facts.find(f=>f.kind==='evidence');await change(host,'候选证据立场 '+evidence.fact.id,'neutral');await click(host,'生成研究候选待核对内容');
  assert.ok(host.querySelector('[aria-label="研究事实 JSON"]').value,'typed candidate must be prepared');
  await act(async()=>root.unmount());root=createRoot(host);await act(async()=>render());await tick();await tick();assert.equal(host.querySelector('[aria-label="候选研究标题"]')?.value,'Ordinary pending title');assert.equal(host.querySelector('[aria-label="研究事实 JSON"]').value,'','prepared payload and permission must not be restored');assert.equal(writes,0);await click(host,'生成研究候选待核对内容');
  await act(async()=>[...host.querySelectorAll('input[type=checkbox]')].find(e=>e.closest('label')?.textContent.includes('确认有本地存储展示权限')).click());await click(host,'保存研究事实');assert.equal(writes,1);assert.ok(saved);assert.equal(uncertain,true,'ordinary consumer must expose candidate unknown state to navigation/lifecycle');
  await act(async()=>root.unmount());root=createRoot(host);await act(async()=>render());await tick();await tick();
  assert.equal(host.querySelector('[aria-label="候选研究标题"]')?.value,'Ordinary pending title');assert.equal(writes,1);
  const allowed=[...host.querySelectorAll('input[type=checkbox]')].find(e=>e.closest('label')?.textContent.includes('确认有本地存储展示权限'));assert.equal(allowed.checked,false);
  assert.ok([...host.querySelectorAll('button')].find(e=>e.textContent==='核对研究事实保存状态'));
  saved.fact.title='Mismatched synthetic title';await click(host,'核对研究事实保存状态');assert.equal(host.querySelector('[aria-label="候选研究标题"]').value,'Ordinary pending title');assert.match(host.textContent,/同标识研究事实内容不匹配/);
  saved.fact.title='Ordinary pending title';await click(host,'核对研究事实保存状态');assert.equal(host.querySelector('[aria-label="候选研究标题"]').value,'');assert.equal(writes,1);assert.deepEqual(view.report.publications,frozen);assert.equal(uncertain,false);
  await act(async()=>root.unmount());root=createRoot(host);await act(async()=>render());await tick();await tick();assert.equal(host.querySelector('[aria-label="候选研究标题"]')?.value,'');assert.equal(writes,1);
 }finally{await act(async()=>root.unmount());host.remove();window.localStorage.clear();}
});
test('ordinary storage write/read failure retains dirty input and retry never replaces it with older saved input',async()=>{
 window.localStorage.clear();const storage=window.localStorage,descriptor=Object.getOwnPropertyDescriptor(window,'localStorage');let failing=false,readFailure=false,writes=0;
 Object.defineProperty(window,'localStorage',{configurable:true,value:{getItem:k=>{if(readFailure&&k.includes('ordinary-research-drafts'))throw Error('Synthetic read unavailable');return storage.getItem(k)},setItem:(k,v)=>{if(failing&&k.includes('ordinary-research-drafts'))throw Error('Synthetic disk unavailable');storage.setItem(k,v)}}});
 window.__TAURI_INTERNALS__={invoke:async(command,args)=>{assert.equal(command,'ordinary_research_action');const op=args.request.operation;if(op.action==='accounts')return args.request.security?actual.boot:{ordinary_securities:[security]};if(op.action==='research_view')return {research_view:actual.ready.research_view};writes++;throw Error('Unexpected business save');}};
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 try{
  await act(async()=>root.render(h(OrdinaryResearch,{namespace:'guest',entries:[security],onDraftChange:()=>{},onWatchlist:()=>{}})));await tick();await enterResearch(host);await change(host,'研究证券',actual.ready.research_view.scope.entity);const c=actual.preview.research_preview.publication.frozen_candidate;await change(host,'已有研究',`${c.thesis_id}:${c.branch}`);
  await change(host,'候选研究标题','Older durable title');failing=true;await change(host,'候选研究标题','Latest unsaved title');assert.match(host.textContent,/草稿尚未核实保存/);assert.equal(host.querySelector('[aria-label="候选研究标题"]').value,'Latest unsaved title');
  failing=false;readFailure=true;await click(host,'重读普通候选草稿');assert.match(host.textContent,/编辑检查点未核实/);assert.equal(host.querySelector('[aria-label="候选研究标题"]').value,'Latest unsaved title');readFailure=false;await click(host,'重读普通候选草稿');await tick();assert.equal(host.querySelector('[aria-label="候选研究标题"]').value,'Latest unsaved title');assert.match(host.textContent,/草稿已保存在本机，继续编辑后请重新核对和确认/);assert.equal(writes,0);
  const client=ordinaryResearchDraftClient('guest'),records=await client.list();const receipt=await client.request({action:'read',scope:records[0].scope});assert.equal(receipt.snapshot.input.title,'Latest unsaved title');
 }finally{await act(async()=>root.unmount());host.remove();if(descriptor)Object.defineProperty(window,'localStorage',descriptor);else delete window.localStorage;storage.clear();}
});
test('late ordinary reading restoration cannot overwrite a newer choice/edit or cross namespace',async()=>{
 window.localStorage.clear();let delayed=false,release;
 window.__TAURI_INTERNALS__={invoke:async(command,args)=>{assert.equal(command,'ordinary_research_action');const op=args.request.operation;if(op.action==='accounts')return args.request.security?actual.boot:{ordinary_securities:[security]};assert.equal(op.action,'research_view');if(delayed){delayed=false;return new Promise(resolve=>release=()=>resolve({research_view:actual.ready.research_view}));}return {research_view:actual.ready.research_view};}};
 const host=document.createElement('div');document.body.append(host);let root=createRoot(host);let namespace='guest';const render=()=>root.render(h(OrdinaryResearch,{namespace,entries:[security],onDraftChange:()=>{},onWatchlist:()=>{}}));
 try{
  await act(async()=>render());await tick();await enterResearch(host);await change(host,'研究证券',actual.ready.research_view.scope.entity);const c=actual.preview.research_preview.publication.frozen_candidate;await change(host,'已有研究',`${c.thesis_id}:${c.branch}`);await change(host,'候选研究标题','Original durable draft');
  await act(async()=>root.unmount());root=createRoot(host);delayed=true;await act(async()=>render());await tick();assert.ok(release);
  await enterResearch(host);await change(host,'研究证券',actual.ready.research_view.scope.entity);await click(host,'新建研究');await change(host,'候选研究标题','Newer independent input');await act(async()=>release());await tick();assert.equal(host.querySelector('[aria-label="候选研究标题"]').value,'Newer independent input');
  namespace='other';await act(async()=>render());await tick();assert.equal(host.querySelector('[aria-label="候选研究标题"]'),null);
  await enterResearch(host);await change(host,'研究证券',actual.ready.research_view.scope.entity);await change(host,'已有研究',`${c.thesis_id}:${c.branch}`);assert.equal(host.querySelector('[aria-label="候选研究标题"]').value,'');
 }finally{await act(async()=>root.unmount());host.remove();window.localStorage.clear();}
});
test('unknown candidate absent on exact read retains input, resolves only pending identity and permits explicit discard',async()=>{
 window.localStorage.clear();const view=structuredClone(actual.ready.research_view);let writes=0,uncertain=false;
 window.__TAURI_INTERNALS__={invoke:async(command,args)=>{assert.equal(command,'ordinary_research_action');const op=args.request.operation;if(op.action==='accounts')return args.request.security?actual.boot:{ordinary_securities:[security]};if(op.action==='research_view')return {research_view:view};assert.equal(op.action,'research_save');writes++;throw Error('Synthetic failure before commit');}};
 const host=document.createElement('div');document.body.append(host);let root=createRoot(host);const render=()=>root.render(h(OrdinaryResearch,{namespace:'guest',entries:[security],onDraftChange:()=>{},onUncertainChange:v=>{uncertain=v},onWatchlist:()=>{}}));
 try{
  await act(async()=>render());await tick();await enterResearch(host);await change(host,'研究证券',view.scope.entity);await click(host,'新建研究');
  for(const [label,value] of Object.entries({'候选研究标题':'Absent ordinary title','候选研究正文':'Public body','候选研究时间范围':'30 days','候选价值驱动':'driver','候选关键假设':'assumption','候选风险':'risk','候选失效条件':'invalidation','候选催化剂':'catalyst','候选监控指标':'metric'}))await change(host,label,value);
  await change(host,'候选证据立场 '+view.facts.find(f=>f.kind==='evidence').fact.id,'neutral');await click(host,'生成研究候选待核对内容');const prepared=JSON.parse(host.querySelector('[aria-label="研究事实 JSON"]').value);
  await act(async()=>[...host.querySelectorAll('input[type=checkbox]')].find(e=>e.closest('label')?.textContent.includes('确认有本地存储展示权限')).click());await click(host,'保存研究事实');assert.equal(uncertain,true);assert.equal(writes,1);
  await act(async()=>root.unmount());root=createRoot(host);await act(async()=>render());await tick();await tick();assert.equal(uncertain,true);assert.equal(JSON.parse(host.querySelector('[aria-label="研究事实 JSON"]').value).fact.id,prepared.fact.id);
  await click(host,'核对研究事实保存状态');assert.equal(uncertain,false);assert.equal(host.querySelector('[aria-label="候选研究标题"]').value,'Absent ordinary title');assert.equal(writes,1);
  const client=ordinaryResearchDraftClient('guest'),refs=await client.list();assert.equal((await client.request({action:'read',scope:refs[0].scope})).snapshot.pending_fact,null);
  await click(host,'丢弃普通候选草稿');assert.equal((await client.list()).length,0);assert.equal(writes,1);
 }finally{await act(async()=>root.unmount());host.remove();window.localStorage.clear();}
});
test('existing explicitly reviewed ordinary candidate JSON uses the same checkpoint and single save path',async()=>{
 window.localStorage.clear();const view=structuredClone(actual.ready.research_view);let writes=0;
 window.__TAURI_INTERNALS__={invoke:async(command,args)=>{assert.equal(command,'ordinary_research_action');const op=args.request.operation;if(op.action==='accounts')return args.request.security?actual.boot:{ordinary_securities:[security]};if(op.action==='research_view')return {research_view:view};assert.equal(op.action,'research_save');assert.equal(op.authorized,true);writes++;view.facts.push(structuredClone(op.fact));return {};}};
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 try{
  await act(async()=>root.render(h(OrdinaryResearch,{namespace:'guest',entries:[security],onDraftChange:()=>{},onWatchlist:()=>{}})));await tick();await enterResearch(host);await change(host,'研究证券',view.scope.entity);await click(host,'新建研究');await click(host,'填写人工候选');
  const raw=JSON.parse(host.querySelector('[aria-label="研究事实 JSON"]').value);raw.fact.title='Reviewed JSON candidate';await change(host,'研究事实 JSON',JSON.stringify(raw));
  await act(async()=>[...host.querySelectorAll('input[type=checkbox]')].find(e=>e.closest('label')?.textContent.includes('确认有本地存储展示权限')).click());await click(host,'保存研究事实');
  assert.equal(writes,1);assert.match(host.textContent,/研究事实已保存并精确重新读取/);assert.equal(host.querySelector('[aria-label="候选研究标题"]').value,'');assert.equal((await ordinaryResearchDraftClient('guest').list()).length,0);
 }finally{await act(async()=>root.unmount());host.remove();window.localStorage.clear();}
});
test('failed pending checkpoint sends no business write and exact manual absence read can recover the retained draft',async()=>{
 window.localStorage.clear();const storage=window.localStorage,descriptor=Object.getOwnPropertyDescriptor(window,'localStorage');let rejectPending=true,writes=0,uncertain=false;
 Object.defineProperty(window,'localStorage',{configurable:true,value:{getItem:k=>storage.getItem(k),setItem:(k,v)=>{if(rejectPending&&k.includes('ordinary-research-drafts')&&JSON.parse(v).records.some(r=>r.snapshot?.pending_fact))throw Error('Synthetic pending write unavailable');storage.setItem(k,v)}}});
 const view=structuredClone(actual.ready.research_view);
 window.__TAURI_INTERNALS__={invoke:async(command,args)=>{assert.equal(command,'ordinary_research_action');const op=args.request.operation;if(op.action==='accounts')return args.request.security?actual.boot:{ordinary_securities:[security]};if(op.action==='research_view')return {research_view:view};writes++;throw Error('Business write must not be sent');}};
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 try{
  await act(async()=>root.render(h(OrdinaryResearch,{namespace:'guest',entries:[security],onDraftChange:()=>{},onUncertainChange:v=>{uncertain=v},onWatchlist:()=>{}})));await tick();await enterResearch(host);await change(host,'研究证券',view.scope.entity);await click(host,'新建研究');await click(host,'填写人工候选');
  await act(async()=>[...host.querySelectorAll('input[type=checkbox]')].find(e=>e.closest('label')?.textContent.includes('确认有本地存储展示权限')).click());await click(host,'保存研究事实');assert.equal(writes,0);assert.equal(uncertain,true);
  rejectPending=false;await click(host,'核对研究事实保存状态');assert.equal(uncertain,false,'manual exact absence read must release a failed checkpoint without sending the business save');assert.equal(writes,0);assert.ok(host.querySelector('[aria-label="候选研究标题"]').value);
  await click(host,'丢弃普通候选草稿');assert.equal((await ordinaryResearchDraftClient('guest').list()).length,0);
 }finally{await act(async()=>root.unmount());host.remove();if(descriptor)Object.defineProperty(window,'localStorage',descriptor);else delete window.localStorage;storage.clear();}
});

test('ordinary parent preserve and discard navigation owns question drafts without restoring permission',async()=>{
 window.localStorage.clear();const view=structuredClone(actual.ready.research_view),calls=[];
 window.__TAURI_INTERNALS__={invoke:async(command,args)=>{assert.equal(command,'ordinary_research_action');const op=args.request.operation;calls.push(op);if(op.action==='accounts')return args.request.security?actual.boot:{ordinary_securities:[security]};assert.equal(op.action,'research_view');return {research_view:view};}};
 const {ResearchPanel}=await server.ssrLoadModule('/src/ResearchPanel.tsx');const {OrdinaryResearchDraftContext}=await server.ssrLoadModule('/src/OrdinaryResearchDraft.ts');
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 try{
  await act(async()=>root.render(h(OrdinaryResearchDraftContext.Provider,{value:ordinaryResearchDraftClient('guest')},h(ResearchPanel,{storageKind:'ordinary',readonly:false,securities:actual.boot.securities,request:async op=>{calls.push(op);assert.equal(op.action,'research_view');return {research_view:view}}}))));await tick();await enterResearch(host);await change(host,'研究证券',view.scope.entity);const c=actual.preview.research_preview.publication.frozen_candidate;await change(host,'已有研究',`${c.thesis_id}:${c.branch}`);
  await change(host,'研究问题正文','父页面保留的问题草稿');const client=ordinaryResearchDraftClient('guest'),scope={...view.scope,thesis_id:c.thesis_id,branch:c.branch,question_id:null};const saved=await client.questionRequest({action:'read_question',scope});assert.equal(saved.snapshot.input.body,'父页面保留的问题草稿');
  await change(host,'已有研究',`${c.thesis_id}:bear`);await click(host,'保留草稿并读取');assert.equal(host.querySelector('[aria-label="研究问题正文"]').value,'');assert.deepEqual(await client.questionRequest({action:'read_question',scope}),saved);
  await change(host,'已有研究',`${c.thesis_id}:${c.branch}`);assert.equal(host.querySelector('[aria-label="研究问题正文"]').value,'父页面保留的问题草稿');assert.equal(host.querySelector('[aria-label="确认保存研究问题"]').checked,false);
  await change(host,'已有研究',`${c.thesis_id}:bear`);await click(host,'丢弃研究草稿并读取');assert.equal((await client.questionRequest({action:'read_question',scope})).snapshot,null);await change(host,'已有研究',`${c.thesis_id}:${c.branch}`);assert.equal(host.querySelector('[aria-label="研究问题正文"]').value,'');
 }finally{await act(async()=>root.unmount());host.remove();window.localStorage.clear();}
});
