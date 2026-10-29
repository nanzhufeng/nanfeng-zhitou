import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const actual=JSON.parse(readFileSync('../../.runtime/android-identity-qa/research-ordinary-native.json','utf8'));
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {OrdinaryResearch}=await server.ssrLoadModule('/src/OrdinaryResearch.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
async function change(c,label,value){const e=c.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);await act(async()=>{const proto=e.tagName==='SELECT'?window.HTMLSelectElement.prototype:e.tagName==='TEXTAREA'?window.HTMLTextAreaElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(e,value);e.dispatchEvent(new window.Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}));await new Promise(r=>setTimeout(r,10));});}
async function click(c,text){const b=[...c.querySelectorAll('button')].find(b=>b.textContent===text&&!b.closest('[hidden]'));assert.ok(b,text);assert.equal(b.disabled,false);await act(async()=>{b.click();await new Promise(r=>setTimeout(r,10));});}
test('normal ordinary research reads Native evidence and counterevidence, cancels, explicitly publishes and restores without any identity request',async()=>{
 const security={id:'US:SYNRESEARCH:USD:stock',symbol:'SYNRESEARCH',name:'Isolated ordinary research',venue:'US',currency:'USD',kind:'stock'};
 const host=document.createElement('div');document.body.append(host);let root=createRoot(host);let finished=false,writes=0,cancels=0;const calls=[];
 globalThis.isTauri=true;
 window.__TAURI_INTERNALS__={invoke:async(command,args)=>{
  if(command==='ordinary_security_overview')return {...actual.reopened,securities:actual.boot.securities};
  assert.equal(command,'ordinary_research_action');assert.equal(args.request.namespace,'guest');calls.push(args.request.operation.action);
  const op=args.request.operation;
  if(op.action==='accounts')return args.request.security?actual.boot:{ordinary_securities:[security]};
  if(op.action==='research_view')return {research_view:finished?actual.reopened.research_view:actual.ready.research_view};
  if(op.action==='research_prepare')return actual.preview;
  if(op.action==='research_finish'){assert.equal(op.token,actual.preview.research_preview.token);if(!op.publish){cancels++;return {};};assert.equal(op.confirmed,true);writes++;finished=true;return actual.published;}
  throw Error('Unexpected ordinary action');
 }};
 const render=async()=>{await act(async()=>{root.render(h(OrdinaryResearch,{namespace:'guest',entries:[],onDraftChange(){},onWatchlist(){}}));await new Promise(r=>setTimeout(r,15));});};
 const candidate=actual.preview.research_preview.publication.frozen_candidate;
 try{
  await render();await click(host,'新建研究');await change(host,'研究证券',actual.ready.research_view.scope.entity);await change(host,'已有研究',`${candidate.thesis_id}:${candidate.branch}`);
  assert.match(host.textContent,/公开或普通资料保存在本机/);
  assert.ok(host.querySelector('[aria-label="本人研究问题"]'),'ordinary research must expose the shared question form');
  assert.equal(host.querySelector('[aria-label="原成交表归档"]'),null);
  assert.doesNotMatch(host.textContent,/关联决策、复盘与会议/);
  assert.equal(actual.ready.research_view.facts.filter(f=>f.kind==='evidence').length,2);
  await click(host,'按需编辑');await change(host,'研究理由','本人核对合成原证据、支持与成本反证');await click(host,'预览人工发布');await click(host,'取消研究发布');
  assert.equal(cancels,1);assert.equal(writes,0);
  await click(host,'预览人工发布');await act(async()=>host.querySelector('[aria-label="确认人工研究发布"]').click());await click(host,'确认发布研究版本');
  assert.equal(writes,1);assert.match(host.textContent,/正式研究版本已发布并重新读取/);
  assert.ok(host.querySelector(`[aria-label="正式研究正文 ${actual.published.research_publication.id}"]`));
  await change(host,'筛选已有研究',candidate.title);
  const beforeResumeWrites=writes;
  await act(async()=>root.unmount());root=createRoot(host);await render();
  assert.equal(host.querySelector('[aria-label="研究证券"]').value,actual.ready.research_view.scope.entity,'rebuild must resume the selected ordinary security');
  assert.equal(host.querySelector('[aria-label="已有研究"]').value,`${candidate.thesis_id}:${candidate.branch}`,'rebuild must revalidate and resume the saved study');
  assert.equal(host.querySelector('[aria-label="筛选已有研究"]').value,candidate.title);
  assert.equal(writes,beforeResumeWrites,'reading-position recovery must never republish');
  assert.ok(host.querySelector(`[aria-label="正式研究正文 ${actual.published.research_publication.id}"]`));assert.equal(writes,1);
  assert.ok(!calls.some(action=>/identity|financial|summary/.test(action)));
 }finally{await act(async()=>root.unmount());host.remove();delete window.__TAURI_INTERNALS__;delete globalThis.isTauri;}
});

test('ordinary reading recovery isolates namespaces and preserves manual work on missing, malformed, late or unavailable metadata',async()=>{
 const security={id:'US:SYNRESEARCH:USD:stock',symbol:'SYNRESEARCH',name:'Isolated ordinary research',venue:'US',currency:'USD',kind:'stock'};
 const candidate=actual.preview.research_preview.publication.frozen_candidate;
 const key='nanfeng.ordinary-research-position.v1:guest';
 const saved={version:1,catalog:actual.ready.research_view.scope.catalog,entity:actual.ready.research_view.scope.entity,thesisId:candidate.thesis_id,branch:candidate.branch,query:candidate.title,source:''};
 const host=document.createElement('div');document.body.append(host);let root;let reads=0,namespace='guest',hold=false,release;
 globalThis.isTauri=true;
 window.__TAURI_INTERNALS__={invoke:async(command,args)=>{
  if(command==='ordinary_security_overview')return {...actual.reopened,securities:actual.boot.securities};
  assert.equal(command,'ordinary_research_action');assert.equal(args.request.namespace,namespace);
  const op=args.request.operation;
  if(op.action==='accounts')return args.request.security?actual.boot:{ordinary_securities:[security]};
  assert.equal(op.action,'research_view','recovery may only read, never submit or authorize');reads++;
  if(hold&&reads===1)return new Promise(resolve=>{release=()=>resolve(actual.reopened)});
  return actual.reopened;
 }};
 const mount=async()=>{reads=0;root=createRoot(host);await act(async()=>{root.render(h(OrdinaryResearch,{namespace,entries:[],onDraftChange(){},onWatchlist(){}}));await new Promise(r=>setTimeout(r,25));});await click(host,'新建研究');};
 const unmount=async()=>{await act(async()=>root.unmount());root=null;};
 try{
  window.localStorage.setItem(key,JSON.stringify(saved));namespace='another-ordinary-owner';await mount();
  assert.equal(host.querySelector('[aria-label="研究证券"]').value,'');assert.equal(reads,0,'another namespace must not read the guest locator');await unmount();namespace='guest';
  const removed=JSON.stringify({...saved,thesisId:'1'.repeat(32)});window.localStorage.setItem(key,removed);await mount();
  assert.equal(host.querySelector('[aria-label="研究证券"]').value,'');assert.match(host.textContent,/原研究分支已无法核对/);assert.equal(window.localStorage.getItem(key),removed);await unmount();
  const malformed=JSON.stringify({...saved,version:2});window.localStorage.setItem(key,malformed);await mount();
  assert.equal(reads,0);assert.match(host.textContent,/格式无法核实/);assert.equal(window.localStorage.getItem(key),malformed);await unmount();
  const missing=JSON.stringify({...saved,entity:'2'.repeat(32)});window.localStorage.setItem(key,missing);await mount();
  assert.equal(reads,0);assert.match(host.textContent,/原证券身份不在当前普通资料范围/);assert.equal(window.localStorage.getItem(key),missing);await unmount();
  window.localStorage.setItem(key,JSON.stringify(saved));hold=true;await mount();assert.ok(release);
  await change(host,'研究证券',saved.entity);await change(host,'筛选已有研究','本轮手动筛选');
  await act(async()=>{release();await new Promise(r=>setTimeout(r,20));});
  assert.equal(host.querySelector('[aria-label="筛选已有研究"]').value,'本轮手动筛选');assert.equal(host.querySelector('[aria-label="已有研究"]').value,'');await unmount();hold=false;
  const originalStorage=Object.getOwnPropertyDescriptor(window,'localStorage');assert.ok(originalStorage?.configurable);
  Object.defineProperty(window,'localStorage',{configurable:true,value:{getItem(){throw Error('Synthetic storage unavailable')},setItem(){throw Error('Synthetic storage unavailable')}}});
  try{
   await mount();assert.ok(host.textContent.includes('阅读位置未恢复'));
   await change(host,'研究证券',saved.entity);await change(host,'已有研究',`${candidate.thesis_id}:${candidate.branch}`);
   assert.ok(host.querySelector(`[aria-label="正式研究正文 ${actual.published.research_publication.id}"]`));assert.ok(reads>0);
   assert.ok(host.textContent.includes('阅读位置保存失败'));
  }finally{Object.defineProperty(window,'localStorage',originalStorage);}
 }finally{if(root)await unmount();host.remove();delete window.__TAURI_INTERNALS__;delete globalThis.isTauri;window.localStorage.removeItem(key);}
});


test('watchlist handoff maps full declarations, waits for consent and protects dirty research across same-symbol markets',async()=>{
 const us={id:'US:SYNSAME:USD:stock',symbol:'SYNSAME',name:'合成美股',venue:'US',currency:'USD',kind:'stock'};
 const hk={id:'HK:SYNSAME:HKD:etf',symbol:'SYNSAME',name:'合成港股 ETF',venue:'HK',currency:'HKD',kind:'etf'};
 const entries=[us,hk],reads=[],host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 globalThis.isTauri=true;
 window.__TAURI_INTERNALS__={invoke:async(command,args)=>{
  if(command==='ordinary_security_overview')return {...actual.reopened,securities:actual.boot.securities};
  assert.equal(command,'ordinary_research_action');const op=args.request.operation;
  if(op.action==='accounts')return args.request.security?{...actual.boot,securities:[{...actual.boot.securities[0],...args.request.security,instrument:'native-'+args.request.security.venue,listing:'listing-'+args.request.security.venue}]}:{ordinary_securities:entries};
  if(op.action==='research_view'){reads.push({security:args.request.security,selection:op.selection});return {...actual.ready,research_view:{...actual.ready.research_view,scope:{...actual.ready.research_view.scope,...op.selection},facts:[]}};}
  if(op.action==='ordinary_research_resume_get'||op.action==='ordinary_research_draft_get'||op.action==='ordinary_research_material_get')return {};
  if(op.action.endsWith('_set'))return {};
  throw Error('Unexpected handoff action '+op.action);
 }};
 const render=async(target)=>act(async()=>{root.render(h(OrdinaryResearch,{namespace:'isolated-handoff',entries,onDraftChange(){},onWatchlist(){},watchlistTarget:target}));await new Promise(r=>setTimeout(r,20));});
 try{
  await render({security:hk,revision:1});assert.equal(reads.length,0);assert.ok(host.querySelector('[aria-label="自选研究交接"]'));
  await click(host,'读取此自选研究');assert.equal(reads.length,1);assert.equal(reads[0].selection.entity,'native-HK');assert.deepEqual(reads[0].security,hk);
  await click(host,'新建研究');const beforeSwitch=reads.length;await change(host,'原报告正文','未保存的本人研究理由');await render({security:us,revision:2});await click(host,'读取此自选研究');
  assert.ok(host.querySelector('[aria-label="研究草稿替换确认"]'));assert.equal(reads.length,beforeSwitch);assert.equal(host.querySelector('[aria-label="原报告正文"]').value,'未保存的本人研究理由');
  await click(host,'继续编辑当前研究');assert.equal(host.querySelector('[aria-label="研究证券"]').value,'native-HK');assert.equal(reads.length,beforeSwitch);
  await render({security:{...us,currency:'HKD'},revision:3});assert.match(host.querySelector('[aria-label="来自自选的查询上下文"]').textContent,/尚未核实/);assert.equal(host.querySelector('[aria-label="自选研究交接"]'),null);assert.equal(reads.length,beforeSwitch);
 }finally{await act(async()=>root.unmount());host.remove();delete window.__TAURI_INTERNALS__;delete globalThis.isTauri;}
});
