import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://resume.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const key of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','HTMLTextAreaElement','Event','MouseEvent','Node'])globalThis[key]=key==='window'?window:window[key];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {ResearchPanel}=await server.ssrLoadModule('/src/ResearchPanel.tsx');
const {PrivateDraftContext}=await server.ssrLoadModule('/src/PrivateCandidateCheckpoint.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const scope={owner:'1'.repeat(32),catalog:'2'.repeat(32),entity:'3'.repeat(32),thesis_id:'4'.repeat(32),branch:'main'};
const security={catalog:scope.catalog,instrument:scope.entity,listing:'5'.repeat(32),listing_revision:1,symbol:'SYNRESUME',label:'Synthetic resume fixture',currency:'USD'};
const input={title:'Unsubmitted synthetic resume title',body:'Encrypted draft, never submit automatically',timeHorizon:'30 days',valueDrivers:'',assumptions:'',risks:'',invalidationConditions:'',catalysts:'',monitoringMetrics:'',links:[]};
const receipt={scope,revision:2,snapshot:{version:1,input,pending_fact:null}};
function response(){return{research_view:{scope:{owner:scope.owner,catalog:scope.catalog,entity:scope.entity},facts:[],questions:[],evidence_fingerprints:{},report:{publications:[],latest_publication:null,candidates_pending:[],pending_evidence_ids:[],evidence_sets:[],decisions:[],input_fingerprint:'0'.repeat(64)}}}}
async function settle(){await act(async()=>{await new Promise(resolve=>setTimeout(resolve,0))})}
test('reauthorized private research resumes the only encrypted draft scope and restores its input without any domain write',async()=>{
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);const calls=[];
 const client={scope:'signed-session',owner:scope.owner,list:async()=>[{scope,revision:2,title:input.title,pending:false}],request:async operation=>{calls.push('checkpoint:'+operation.action);assert.equal(operation.action,'read');assert.deepEqual(operation.scope,scope);return receipt}};
 const request=async operation=>{calls.push(operation.action);assert.equal(operation.action,'research_view');assert.deepEqual(operation.selection,{catalog:scope.catalog,entity:scope.entity,thesis_id:scope.thesis_id,branch:'main'});return response()};
 try{
  await act(async()=>root.render(h(PrivateDraftContext.Provider,{value:client},h(ResearchPanel,{readonly:false,resumeActive:true,securities:[security],request}))));await settle();await settle();
  assert.equal(host.querySelector('[aria-label="研究证券"]').value,scope.entity,'the actual company research page restores its prior security');
  assert.equal(host.querySelector('[aria-label="Thesis ID"]').value,scope.thesis_id);assert.equal(host.querySelector('[aria-label="当前研究分支"]').value,'main');
  assert.equal(host.querySelector('[aria-label="候选研究标题"]').value,input.title);assert.equal(host.querySelector('[aria-label="候选研究正文"]').value,input.body);
  assert.ok(calls.includes('checkpoint:read'));assert.ok(calls.every(action=>action==='research_view'||action==='checkpoint:read'));
  const permission=[...host.querySelectorAll('label')].find(label=>label.textContent.includes('确认有本地存储展示权限'));assert.equal(permission.querySelector('input').checked,false);
 }finally{await act(async()=>root.unmount());host.remove()}
});

test('multiple encrypted drafts remain a choice in the existing research index',async()=>{
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);const other={...scope,thesis_id:'6'.repeat(32)};const requests=[];
 const client={scope:'multiple-session',owner:scope.owner,list:async()=>[{scope,revision:2,title:input.title,pending:false},{scope:other,revision:1,title:'Other unsubmitted synthetic study',pending:false}],request:async operation=>{assert.equal(operation.action,'read');assert.deepEqual(operation.scope,scope);return receipt}};
 const request=async operation=>{requests.push(operation);assert.equal(operation.action,'research_view');return response()};
 const change=async(label,value)=>{const select=host.querySelector(`[aria-label="${label}"]`);await act(async()=>{Object.getOwnPropertyDescriptor(window.HTMLSelectElement.prototype,'value').set.call(select,value);select.dispatchEvent(new window.Event('change',{bubbles:true}))})};
 try{
  await act(async()=>root.render(h(PrivateDraftContext.Provider,{value:client},h(ResearchPanel,{readonly:false,resumeActive:true,securities:[security],request}))));await settle();assert.equal(host.querySelector('[aria-label="研究证券"]').value,'');assert.equal(requests.length,0);
  await change('研究证券',scope.entity);await settle();const index=host.querySelector('[aria-label="已有研究"]');assert.ok([...index.options].some(option=>option.value===`${scope.thesis_id}:main`));assert.ok([...index.options].some(option=>option.value===`${other.thesis_id}:main`));
  await change('已有研究',`${scope.thesis_id}:main`);await settle();await settle();assert.equal(host.querySelector('[aria-label="候选研究标题"]').value,input.title);assert.ok(requests.every(operation=>operation.action==='research_view'));
 }finally{await act(async()=>root.unmount());host.remove()}
});

test('readonly or inactive private research never reads the current writable draft index',async()=>{
 for(const options of [{readonly:true,resumeActive:true},{readonly:false,resumeActive:false}]){
  const host=document.createElement('div');document.body.append(host);const root=createRoot(host);let reads=0;
  const client={scope:'protected-session',owner:scope.owner,list:async()=>{reads++;return[{scope,revision:2,title:input.title,pending:false}]},request:async()=>{throw Error('Unexpected draft read')}};
  try{await act(async()=>root.render(h(PrivateDraftContext.Provider,{value:client},h(ResearchPanel,{...options,securities:[security],request:async()=>{throw Error('Unexpected domain call')}}))));await settle();assert.equal(reads,0);assert.equal(host.querySelector('[aria-label="研究证券"]').value,'');}
  finally{await act(async()=>root.unmount());host.remove()}
 }
});

test('foreign draft scope is rejected without changing private research or issuing a domain request',async()=>{
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);let domain=0;
 const client={scope:'same-session',owner:scope.owner,list:async()=>[{scope:{...scope,owner:'9'.repeat(32)},revision:2,title:'Foreign private text',pending:false}],request:async()=>{throw Error('Foreign read forbidden')}};
 try{await act(async()=>root.render(h(PrivateDraftContext.Provider,{value:client},h(ResearchPanel,{readonly:false,resumeActive:true,securities:[security],request:async()=>{domain++;throw Error('Domain must remain untouched')}}))));await settle();assert.equal(host.querySelector('[aria-label="研究证券"]').value,'');assert.equal(domain,0);assert.match(host.textContent,/索引身份或格式不匹配/);assert.ok(!host.textContent.includes('Foreign private text'));}
 finally{await act(async()=>root.unmount());host.remove()}
});

test('a draft index arriving before the security directory resumes after that directory becomes available',async()=>{
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);let indexReads=0;const calls=[];
 const client={scope:'delayed-directory',owner:scope.owner,list:async()=>{indexReads++;return[{scope,revision:2,title:input.title,pending:false}]},request:async operation=>{assert.equal(operation.action,'read');return receipt}};
 const render=securities=>root.render(h(PrivateDraftContext.Provider,{value:client},h(ResearchPanel,{readonly:false,resumeActive:true,securities,request:async operation=>{calls.push(operation.action);assert.equal(operation.action,'research_view');return response()}})));
 try{await act(async()=>render([]));await settle();assert.equal(host.querySelector('[aria-label="研究证券"]').value,'');await act(async()=>render([security]));await settle();await settle();assert.equal(host.querySelector('[aria-label="研究证券"]').value,scope.entity);assert.equal(host.querySelector('[aria-label="候选研究标题"]').value,input.title);assert.equal(indexReads,1);assert.ok(calls.every(action=>action==='research_view'));}
 finally{await act(async()=>root.unmount());host.remove()}
});

test('a late index cannot replace a security already chosen by the user',async()=>{
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);let release;
 const otherScope={...scope,entity:'7'.repeat(32)},otherSecurity={...security,instrument:otherScope.entity,symbol:'SYNOTHER'};
 const client={scope:'user-selection',owner:scope.owner,list:()=>new Promise(resolve=>{release=resolve}),request:async()=>{throw Error('No automatic draft read allowed')}};
 try{await act(async()=>root.render(h(PrivateDraftContext.Provider,{value:client},h(ResearchPanel,{readonly:false,resumeActive:true,securities:[security,otherSecurity],request:async()=>response()}))));const select=host.querySelector('[aria-label="研究证券"]');await act(async()=>{Object.getOwnPropertyDescriptor(window.HTMLSelectElement.prototype,'value').set.call(select,scope.entity);select.dispatchEvent(new window.Event('change',{bubbles:true}))});await act(async()=>release([{scope:otherScope,revision:2,title:'Other task',pending:false}]));await settle();assert.equal(select.value,scope.entity);assert.equal(host.querySelector('[aria-label="Thesis ID"]').value,'');}
 finally{await act(async()=>root.unmount());host.remove()}
});

test('branch or filter edits while the private index is pending preserve user navigation intent',async()=>{
 for(const [label,value] of [['当前研究分支','user-branch'],['筛选已有研究','user-filter']]){
  const host=document.createElement('div');document.body.append(host);const root=createRoot(host);let release,reads=0;
  const client={scope:'intent-session',owner:scope.owner,list:()=>new Promise(resolve=>{release=resolve}),request:async()=>{throw Error('No draft read permitted after user edit')}};
  try{await act(async()=>root.render(h(PrivateDraftContext.Provider,{value:client},h(ResearchPanel,{readonly:false,resumeActive:true,securities:[security],request:async()=>{reads++;return response()}}))));const control=host.querySelector(`[aria-label="${label}"]`);await act(async()=>{Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(control,value);control.dispatchEvent(new window.Event('input',{bubbles:true}))});await act(async()=>release([{scope,revision:2,title:input.title,pending:false}]));await settle();assert.equal(control.value,value);assert.equal(host.querySelector('[aria-label="研究证券"]').value,'');assert.equal(reads,0);}
  finally{await act(async()=>root.unmount());host.remove()}
 }
});

test('a late previous-identity index cannot populate a newly authorized private research page',async()=>{
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);let release,reads=0;
 const a={scope:'old-identity',owner:scope.owner,list:()=>new Promise(resolve=>{release=resolve}),request:async()=>{throw Error('No stale draft read')}};
 const b={scope:'new-identity',owner:'9'.repeat(32),list:async()=>[],request:async()=>{throw Error('No draft read')}};
 const render=client=>root.render(h(PrivateDraftContext.Provider,{value:client},h(ResearchPanel,{readonly:false,resumeActive:true,securities:[security],request:async()=>{reads++;return response()}})));
 try{await act(async()=>render(a));await act(async()=>render(b));await act(async()=>release([{scope,revision:2,title:'Old private index title',pending:false}]));await settle();assert.equal(host.querySelector('[aria-label="研究证券"]').value,'');assert.equal(reads,0);assert.ok(!host.textContent.includes('Old private index title'));}
 finally{await act(async()=>root.unmount());host.remove()}
});

test('an in-flight private index is discarded when research becomes inactive or readonly',async()=>{
 for(const next of [{readonly:false,resumeActive:false},{readonly:true,resumeActive:true}]){
  const host=document.createElement('div');document.body.append(host);const root=createRoot(host);let release,domainReads=0,draftReads=0;
  const client={scope:'deactivated-session',owner:scope.owner,list:()=>new Promise(resolve=>{release=resolve}),request:async()=>{draftReads++;throw Error('A deactivated private checkpoint must not be read')}};
  const request=async()=>{domainReads++;throw Error('A deactivated research page must not issue a domain request')};
  const render=options=>root.render(h(PrivateDraftContext.Provider,{value:client},h(ResearchPanel,{...options,securities:[security],request})));
  try{
   await act(async()=>render({readonly:false,resumeActive:true}));assert.equal(typeof release,'function');
   await act(async()=>render(next));await act(async()=>release([{scope,revision:2,title:'Private late index title',pending:false}]));await settle();
   assert.equal(host.querySelector('[aria-label="研究证券"]').value,'');assert.equal(host.querySelector('[aria-label="Thesis ID"]').value,'');
   assert.equal(domainReads,0);assert.equal(draftReads,0);assert.ok(!host.textContent.includes('Private late index title'));
  }finally{await act(async()=>root.unmount());host.remove()}
 }
});
