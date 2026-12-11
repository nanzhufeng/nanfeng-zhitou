import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://overview-fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','ResizeObserver','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
globalThis.getComputedStyle=window.getComputedStyle.bind(window);
globalThis.requestAnimationFrame=window.requestAnimationFrame.bind(window);
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,ws:false},appType:'custom'});
const {OrdinaryWatchlist}=await server.ssrLoadModule('/src/OrdinaryWatchlist.tsx');
const {SecurityOverview}=await server.ssrLoadModule('/src/SecurityOverview.tsx');
const {ValuationPanel}=await server.ssrLoadModule('/src/ValuationPanel.tsx');
const {OrdinaryResearch}=await server.ssrLoadModule('/src/OrdinaryResearch.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const actual=JSON.parse(readFileSync(process.env.NANFENG_RESEARCH_NATIVE_RECEIPT??new URL('../tests/fixtures/research-ordinary-native.json',import.meta.url),'utf8'));
const entry={...actual.security,changed_ms:1};
const publication=actual.reopened.research_view.report.latest_publication;
assert.ok(publication?.frozen_candidate?.title, 'the archived receipt contains a frozen published study');
const watchlist={state:{view:{revision:1,entries:[entry]},busy:false,error:'',notice:''},readonly:false,refresh(){},async setFollowed(){throw Error('overview must not follow/unfollow')}};
async function click(host,text){const b=[...host.querySelectorAll('button')].find(b=>b.textContent===text||b.getAttribute('aria-label')===text);assert.ok(b,text);await act(async()=>{b.click();await new Promise(r=>setTimeout(r,20))});}

test('system back closes the current source before the owning security detail and then releases the list',async()=>{
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 globalThis.isTauri=true;window.__TAURI_INTERNALS__={invoke:async command=>{assert.equal(command,'ordinary_security_overview');return {...actual.boot,...actual.reopened};}};
 async function back(){let consumed;await act(async()=>{const event=new Event('nanfeng:android-back',{cancelable:true});window.dispatchEvent(event);consumed=event.defaultPrevented;await new Promise(resolve=>setTimeout(resolve,20));});return consumed;}
 try{
  await act(async()=>root.render(h(OrdinaryWatchlist,{namespace:'guest',watchlist,onResearch(){}})));
  await click(host,`查看 ${entry.symbol} · ${entry.name} · ${entry.venue} · 股票`);
  await click(host,'公司资料与数据来源');assert.equal(host.querySelector('[aria-label="证券资料来源"]').hidden,false);
  assert.equal(await back(),true);assert.equal(Boolean(host.querySelector('[aria-label="个股概览"]')),true,'source back must keep its owning security open');assert.equal(host.querySelector('[aria-label="证券资料来源"]').hidden,true);assert.equal(document.activeElement?.textContent==='公司资料与数据来源',true,'source back restores the actual triggering control');
  assert.equal(await back(),true);assert.equal(Boolean(host.querySelector('[aria-label="个股概览"]')),false);
  assert.equal(await back(),false,'closed source and detail must not retain a back handler');
 }finally{await act(async()=>root.unmount());host.remove();delete globalThis.isTauri;delete window.__TAURI_INTERNALS__}
});
test('watchlist keeps all six tabs on the same security and only hands off through the workbench actions',async()=>{
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host),calls=[],handoffs=[];
 globalThis.isTauri=true;
 window.__TAURI_INTERNALS__={invoke:async(command,{request})=>{
  assert.equal(command,'ordinary_security_overview');assert.equal(request.namespace,'guest');assert.equal(request.security.id,entry.id);assert.equal(request.operation,undefined);calls.push(command);
  return {...actual.boot,...actual.reopened,valuation_view:{scope:actual.reopened.research_view.scope,research:[],facts:[],calculations:[],reports:[]}};
 }};
 try{
  await act(async()=>root.render(h(OrdinaryWatchlist,{namespace:'guest',watchlist,onResearch:s=>handoffs.push(['research',s]),onOpenModule:(mode,s)=>handoffs.push([mode,s])})));
  await click(host,`查看 ${entry.symbol} · ${entry.name} · ${entry.venue} · 股票`);
  const overview=host.querySelector('[aria-label="个股概览"]');assert.ok(overview);
  await click(overview,'公司资料与数据来源');assert.equal(overview.querySelector('[aria-label="证券资料来源"]').hidden,false);assert.match(overview.textContent,/资料来自本机自选声明/);assert.match(overview.textContent,/行情.*未知/s);assert.match(overview.textContent,/财报.*未知/s);
  assert.ok(overview.textContent.includes(publication.frozen_candidate.title));
  for(const fact of actual.reopened.research_view.facts.filter(f=>f.kind==='original'||f.kind==='evidence')){
   assert.ok(overview.textContent.includes(fact.fact.document_sha256));assert.ok(overview.textContent.includes(new Date(fact.fact.collected_ms).toISOString()));assert.ok(overview.textContent.includes(new Date(fact.fact.published_ms).toISOString()));
   const source=fact.fact.canonical_source??fact.fact.source;assert.ok(overview.textContent.includes(source.archive??source.url));
  }
  assert.match(overview.textContent,/尚无正式估值/);assert.match(overview.textContent,/个人仓位.*未知/s);
  await click(overview,'返回原位置');
  assert.equal(overview.querySelector('[aria-label="证券资料来源"]').hidden,true);
  const tabs=overview.querySelector('[aria-label="证券分类"]');
  for(const [tab,content] of [['财务','盈利预期'],['研究',publication.frozen_candidate.title],['估值','尚无正式估值'],['机会','尚无已保存机会观察'],['AI分析','普通研究AI任务记录'],['概览','行情走势']]){
   await click(tabs,tab);
   assert.deepEqual([...tabs.querySelectorAll('[aria-pressed="true"]')].map(button=>button.textContent),[tab]);
   assert.equal(host.querySelector('[aria-label="个股概览"]'),overview);
   assert.equal(overview.querySelector('h1').textContent,entry.name);
   assert.ok([...overview.querySelectorAll('section, nav')].some(element=>!element.closest('[hidden]')&&(element.getAttribute('aria-label')===content||element.textContent.includes(content))),tab);
  }
  assert.deepEqual(handoffs,[]);
  for(const [tab,action] of [['研究','进入同证券研究'],['估值','查看同证券估值'],['机会','查看同证券机会']]){
   await click(tabs,tab);
   await click(overview,action);
  }
  assert.deepEqual(handoffs.map(([m])=>m),['research','valuation','opportunities']);assert.ok(handoffs.every(([,s])=>s.id===entry.id&&s.venue==='US'));
  assert.deepEqual(calls,['ordinary_security_overview']);
  await click(overview,'返回自选列表');assert.equal(host.querySelector('[aria-label="个股概览"]'),null);
 }finally{await act(async()=>root.unmount());host.remove();delete globalThis.isTauri;delete window.__TAURI_INTERNALS__}
});
test('overview rejects mismatched scopes, ignores late old-market results and reads archived research while drafts remain',async()=>{
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);let release,calls=0;
 const hk={...entry,id:`HK:${entry.symbol}:HKD:stock`,venue:'HK',currency:'HKD'};
 globalThis.isTauri=true;
 window.__TAURI_INTERNALS__={invoke:async(command,{request})=>{
  assert.equal(command,'ordinary_security_overview');assert.equal(request.operation,undefined);calls++;
  if(request.security.venue==='US')return new Promise(resolve=>{release=()=>resolve({...actual.boot,...actual.reopened})});
  const mapped={...actual.boot.securities[0],...hk,catalog:'hk-public',instrument:'hk-native'};
  return {securities:[mapped],research_view:{...actual.reopened.research_view,scope:{...actual.reopened.research_view.scope,catalog:'wrong-market',entity:'hk-native'}},valuation_error:'unavailable valuation'};
 }};
 const render=async (security,extra={})=>act(async()=>{root.render(h(SecurityOverview,{namespace:'guest',entry:security,onBack(){},onResearch(){},...extra}));await new Promise(r=>setTimeout(r,20))});
 try{
  await render(entry);assert.ok(release);await render(hk);await act(async()=>{release();await new Promise(r=>setTimeout(r,20))});
  assert.match(host.textContent,/HK.*HKD/s);assert.match(host.textContent,/研究资料读取失败或范围无法核实/);assert.doesNotMatch(host.textContent,/尚无已保存研究/);
  assert.ok(!host.textContent.includes(publication.frozen_candidate.title));
  window.__TAURI_INTERNALS__.invoke=async(command,{request})=>{calls++;assert.equal(command,'ordinary_security_overview');assert.equal(request.security.venue,'HK');return {securities:[{...actual.boot.securities[0],...hk,catalog:'hk-public',instrument:'hk-native'}],research_view:{...actual.reopened.research_view,scope:{...actual.reopened.research_view.scope,catalog:'hk-public',entity:'hk-native'}},valuation_view:{scope:{owner:'wrong-owner',catalog:'hk-public',entity:'hk-native'},research:[],facts:[],calculations:[],reports:[]}}};
  await render(hk,{namespace:'account:child-mismatch'});assert.ok(!host.textContent.includes(publication.frozen_candidate.title),'matching outer scope must not admit US frozen facts into HK');assert.match(host.textContent,/研究资料读取失败或范围无法核实/);
  window.__TAURI_INTERNALS__.invoke=async(command,{request})=>{calls++;assert.equal(command,'ordinary_security_overview');assert.equal(request.security.venue,'US');return {...actual.boot,...actual.reopened,valuation_view:{scope:{...actual.reopened.research_view.scope,owner:'wrong-owner'},research:[],facts:[],calculations:[],reports:[]}}};
  await render(entry,{namespace:'account:other'});assert.ok(host.textContent.includes(publication.frozen_candidate.title));assert.match(host.textContent,/估值与机会读取失败/);
  const before=calls;await render(entry,{namespace:'account:other',readBlocked:true});assert.equal(calls,before);
  assert.ok(host.textContent.includes(publication.frozen_candidate.title));
  const refresh=[...host.querySelectorAll('button')].find(b=>b.textContent==='重新核对本机资料');assert.equal(refresh.disabled,false);
  await click(host,'重新核对本机资料');assert.equal(calls,before+1);
 }finally{await act(async()=>root.unmount());host.remove();delete globalThis.isTauri;delete window.__TAURI_INTERNALS__}
});
test('valuation handoff retains current draft until explicit replacement and can cancel without a read or write',async()=>{
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host),requests=[];
 const securities=[actual.boot.securities[0],{...actual.boot.securities[0],catalog:'hk-public',instrument:'hk-native',venue:'HK',currency:'HKD'}];
 const props={readonly:false,securities,storageKind:'ordinary',request:async op=>{requests.push(op);assert.equal(op.action,'valuation_view');return {valuation_view:{scope:{owner:'synthetic-owner',catalog:securities[0].catalog,entity:securities[0].instrument},research:[],facts:[],calculations:[],reports:[]}}}};
 const render=async target=>act(async()=>root.render(h(ValuationPanel,{...props,ordinarySecurityTarget:target})));
 try{
  await render({catalog:securities[0].catalog,instrument:securities[0].instrument,revision:1});await click(host,'选用此证券核对估值与机会');
  assert.equal(host.querySelector('[aria-label="估值证券"]').value,securities[0].instrument);
  await click(host,'读取估值与机会');const before=structuredClone(requests);
  const input=host.querySelector('[aria-label="估值发布理由"]');assert.ok(input);
  await act(async()=>{Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(input,'本人未保存估值理由');input.dispatchEvent(new Event('input',{bubbles:true}))});
  await render({catalog:'hk-public',instrument:'hk-native',revision:2});await click(host,'选用此证券核对估值与机会');
  assert.match(host.querySelector('[role="alert"]').textContent,/切换到.*会丢弃当前输入/);assert.equal(input.value,'本人未保存估值理由');
  await click(host,'继续编辑估值与机会');assert.equal(host.querySelector('[aria-label="估值证券"]').value,securities[0].instrument);assert.equal(input.value,'本人未保存估值理由');assert.deepEqual(requests,before);
 }finally{await act(async()=>root.unmount());host.remove()}
});


test('each indicator entry opens its matching page and comprehensive review uses the original readonly source scope',async()=>{
 const calls=[];globalThis.isTauri=true;window.__TAURI_INTERNALS__={invoke:async(command,{request})=>{assert.equal(command,'ordinary_security_overview');assert.equal(request.namespace,'guest');assert.equal(request.security.id,entry.id);assert.equal(request.operation,undefined);calls.push(command);return {...actual.boot,...actual.reopened,valuation_view:{scope:actual.reopened.research_view.scope,research:[],facts:[],calculations:[],reports:[]}};}};
 try{for(const [page,selector] of [['盈利预期','.earnings-confirmed-view'],['每股现金质量','.cash-quality-confirmed-view'],['综合复核','[aria-label="综合复核资料"]']]){
  const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
  try{await act(async()=>root.render(h(SecurityOverview,{namespace:'guest',entry,initialPage:page,onBack(){},onResearch(){}})));assert.ok(Boolean(host.querySelector(selector)),page);assert.equal(Boolean(host.querySelector('.stock-overview-confirmed')),false,'indicator entry must not silently open the overview');if(page==='综合复核'){const review=host.querySelector(selector);assert.equal(review.hidden,false);assert.match(review.textContent,/风险资料/);assert.ok(review.textContent.includes(publication.frozen_candidate.title));}}
  finally{await act(async()=>root.unmount());host.remove();}
 }assert.deepEqual(calls,Array(3).fill('ordinary_security_overview'));}
 finally{delete globalThis.isTauri;delete window.__TAURI_INTERNALS__;}
});

test('an unconfirmed security handoff never shows the ordinary company catalog under that security title',async()=>{
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 const unmatched={id:'US:NVDA:USD:stock',symbol:'NVDA',name:'英伟达',venue:'US',currency:'USD',kind:'stock',changed_ms:1};
 const props={namespace:'guest',embedded:true,entries:[entry],onDraftChange(){},onWatchlist(){}};
 const settle=()=>new Promise(resolve=>setTimeout(resolve,30));
 globalThis.isTauri=true;window.__TAURI_INTERNALS__={invoke:async(command,{request})=>{
  assert.equal(command,'ordinary_research_action');assert.equal(request.operation.action,'accounts');
  return request.security?actual.boot:{ordinary_securities:[entry]};
 }};
 try{
  await act(async()=>{root.render(h(OrdinaryResearch,{...props,watchlistTarget:{security:unmatched,revision:1,fromDetail:true,origin:'security'}}));await settle()});
  assert.ok(host.querySelector('.ordinary-research-target').textContent.includes('NVDA'));
  assert.equal(host.querySelector('.ordinary-research-target header').hasAttribute('data-navigation-depth'),false);
  assert.match(host.textContent,/当前证券的研究资料尚未核对/);
  assert.equal(host.querySelector('.ordinary-research-shell')?.hidden,true);
  await act(async()=>{root.render(h(OrdinaryResearch,props));await settle()});
  assert.equal(host.querySelector('.ordinary-research-target'),null);
  assert.match(host.querySelector('.research-index-workspace').textContent,new RegExp(entry.symbol));
 }finally{await act(async()=>root.unmount());host.remove();delete globalThis.isTauri;delete window.__TAURI_INTERNALS__}
});
