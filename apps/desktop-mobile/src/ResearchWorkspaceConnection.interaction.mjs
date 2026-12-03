import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
// Explicit synthetic Native boundary: no real account, database, market or private assets.
const browser=new Window({url:'http://research-workspace.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const n of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','HTMLDialogElement','Event','Node','ResizeObserver','MutationObserver'])globalThis[n]=n==='window'?browser:browser[n];
globalThis.innerWidth=browser.innerWidth;globalThis.innerHeight=browser.innerHeight;globalThis.getComputedStyle=browser.getComputedStyle.bind(browser);globalThis.requestAnimationFrame=callback=>browser.requestAnimationFrame(callback);globalThis.IS_REACT_ACT_ENVIRONMENT=true;
browser.HTMLElement.prototype.scrollIntoView=function(){};
const{createElement:h,act}=await import('react');const{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const{InvestmentWorkspace}=await server.ssrLoadModule('/src/InvestmentWorkspace.tsx');
after(async()=>{await server.close();await browser.happyDOM.close()});
const a={catalog:'1'.repeat(32),instrument:'2'.repeat(32),symbol:'MSFT',name:'贯通公司甲',venue:'US',currency:'USD',kind:'stock',listing:'',timezone:'America/New_York',from_ms:0,revision:1};
const b={...a,instrument:'5'.repeat(32),symbol:'AAPL',name:'贯通公司乙'};
const entry=s=>({id:`US:${s.symbol}:USD:stock`,symbol:s.symbol,name:s.name,venue:s.venue,currency:s.currency,kind:s.kind});
function research(s){return {scope:{owner:'3'.repeat(32),catalog:s.catalog,entity:s.instrument},facts:[],questions:[],report:{publications:[],latest_publication:null,candidates_pending:[],pending_evidence_ids:[],evidence_sets:[],decisions:[],input_fingerprint:'4'.repeat(64)}};}
const props={guest:true,profile:{username:'访客',email:'',device_id:''},busy:false,devices:[],sample:'',sampleEnabled:false,onCheck(){},onDevices(){},onLogout(){},onRevoke(){},onSampleChange(){},onSaveSample(){}};
async function click(host,label){const buttons=[...host.querySelectorAll('button')].filter(e=>!e.closest('[hidden]')&&(e.getAttribute('aria-label')===label||e.textContent.trim()===label));assert.equal(buttons.length,1,'one visible '+label);assert.ok(!buttons[0].disabled);await act(async()=>{buttons[0].click();await new Promise(r=>setTimeout(r,25))});}
async function navigateResearch(host,label){const tabs=[...host.querySelectorAll('.research-primary-tabs')].filter(e=>!e.closest('[hidden]'));assert.equal(tabs.length,1,'one active research navigation');await click(tabs[0],label);}
test('actual ordinary workspace keeps the directory company when opening valuation, opportunities, and its stored journal list',async()=>{
 browser.localStorage.clear();globalThis.isTauri=true;browser.__TAURI_EVENT_PLUGIN_INTERNALS__={unregisterListener(){}};const calls=[];let holdB=false,releaseB;const waitB=new Promise(r=>releaseB=r);
 browser.__TAURI_INTERNALS__={metadata:{currentWindow:{label:'main'},currentWebview:{label:'main'}},transformCallback(){return 1},invoke:async(command,args)=>{
  if(command.startsWith('plugin:event|'))return 1;
  if(command==='ordinary_backup_action')return {namespace:args.request.namespace,readonly:false,active:null,pending:false,workspaces:[]};
  if(command==='ordinary_security_overview'){const s=args.request.security.symbol==='MSFT'?a:b;return {securities:[s],research_view:research(s)};}
  if(command==='ordinary_research_action'){
   assert.equal(args.request.namespace,'guest');const op=args.request.operation;calls.push(op);
   if(op.action==='accounts')return args.request.security?{securities:[args.request.security.symbol==='MSFT'?a:b]}:{ordinary_securities:[entry(a),entry(b)]};
   if(op.action==='research_view')return {research_view:research(op.selection.entity===a.instrument?a:b)};
   if(op.action==='valuation_view'){if(holdB&&op.selection.entity===b.instrument)await waitB;return {valuation_view:{scope:{owner:'3'.repeat(32),catalog:a.catalog,entity:op.selection.entity},research:[],facts:[],calculations:[],reports:[]}};}
   if(op.action==='typed_decision_view')return {typed_decision_view:{decisions:[a,b].map((s,i)=>({id:String(i+6).repeat(32),root:String(i+6).repeat(32),version:1,created_ms:1700000000000,author:'human',draft:{catalog:s.catalog,instrument:s.instrument,body:{title:s===a?'甲的已存日志':'乙的已存日志',stage:'plan',action:'watch'}},sources:{financial:null,listing:null,position:null,trades:[],research:[],valuations:[],fingerprint:'f'.repeat(64)}})),links:[],summaries:[],coverage:[]}};
   if(op.action==='ordinary_review_view')return {ordinary_review_view:{history:[]}};
   throw Error('Unexpected synthetic ordinary action '+op.action);
  }
  throw Error('Synthetic boundary excludes '+command);
 }};
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 try{
  await act(async()=>{root.render(h(InvestmentWorkspace,props));await new Promise(r=>setTimeout(r,30))});
  await click(host.querySelector('.mobile-bottom-nav'),'研究');await click(host,'查看贯通公司甲研究');assert.ok(calls.some(o=>o.action==='research_view'&&o.selection.entity===a.instrument));
  await navigateResearch(host,'估值');assert.equal(calls.filter(o=>o.action==='valuation_view'&&o.selection.entity===a.instrument).length,1,'the selected directory company is read by the valuation page automatically');
  await navigateResearch(host,'机会观察');assert.match(host.querySelector('.opportunity-page')?.textContent??host.textContent,/贯通公司甲/);
  await navigateResearch(host,'日志与会议');assert.ok(calls.some(o=>o.action==='typed_decision_view'),'the related list reads stored records automatically');
  const index=host.querySelector('[aria-label="日志与会议工作台"]');assert.ok(index,'actual journal index');assert.match(index.textContent,/甲的已存日志/);assert.doesNotMatch(index.textContent,/乙的已存日志/);
  await navigateResearch(host,'估值');await click(host,'选择估值公司');
  const option=[...document.querySelectorAll('[role="option"]')].find(e=>e.textContent.includes('贯通公司乙'));assert.ok(option,'a company already in ordinary research remains selectable without being in watchlist');
  holdB=true;await act(async()=>{option.click();await new Promise(r=>setTimeout(r,25))});
  await navigateResearch(host,'公司研究');
  await navigateResearch(host,'日志与会议');assert.match(host.querySelector('[aria-label="日志与会议工作台"]').textContent,/甲的已存日志/,'a pending valuation read cannot replace the active research company');
  await navigateResearch(host,'估值');await act(async()=>{holdB=false;releaseB();await new Promise(r=>setTimeout(r,25))});assert.match(host.querySelector('.valuation-confirmed-page').textContent,/贯通公司甲/,'returning to valuation realigns the shared company after its older inactive result');
  await click(host,'选择估值公司');const currentOption=[...document.querySelectorAll('[role="option"]')].find(e=>e.textContent.includes('贯通公司乙'));assert.ok(currentOption);await act(async()=>{currentOption.click();await new Promise(r=>setTimeout(r,25))});assert.ok(calls.some(o=>o.action==='valuation_view'&&o.selection.entity===b.instrument));
  await navigateResearch(host,'公司研究');assert.ok(calls.some(o=>o.action==='research_view'&&o.selection.entity===b.instrument),'valuation selection returns through the same company owner to research');
  await navigateResearch(host,'日志与会议');const changedIndex=host.querySelector('[aria-label="日志与会议工作台"]');assert.match(changedIndex.textContent,/乙的已存日志/);assert.doesNotMatch(changedIndex.textContent,/甲的已存日志/);

 }finally{releaseB();await act(async()=>root.unmount());host.remove();globalThis.isTauri=false;delete browser.__TAURI_INTERNALS__;browser.localStorage.clear();}
});

test('a company selection cannot cross an ordinary owner/source change or return through an older callback',async()=>{
 const {OrdinaryResearchCompanyProvider:Provider,useOrdinaryResearchCompany:useCompany}=await server.ssrLoadModule('/src/OrdinaryResearchCompanyContext.tsx');
 let publish;function Consumer(){const state=useCompany();publish=state.publish;return h('output',null,state.target?.name??'未选择公司')}
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);const render=scope=>act(async()=>root.render(h(Provider,{scope},h(Consumer))));
 try{await render('ordinary-owner-A:current');const oldPublish=publish;await act(async()=>publish(a));assert.equal(host.textContent,'贯通公司甲');await render('ordinary-owner-B:readonly-source');assert.equal(host.textContent,'未选择公司');await act(async()=>oldPublish(a));assert.equal(host.textContent,'未选择公司');await act(async()=>publish(b));assert.equal(host.textContent,'贯通公司乙');await act(async()=>oldPublish(a));assert.equal(host.textContent,'贯通公司乙');}finally{await act(async()=>root.unmount());host.remove()}
});


test('a searched company outside watchlist is read from the ordinary catalog after entering a retained workspace',async()=>{
 const {OrdinaryResearch}=await server.ssrLoadModule('/src/OrdinaryResearch.tsx');
 const {OrdinaryResearchCompanyProvider:Provider,useOrdinaryResearchCompany:useCompany}=await server.ssrLoadModule('/src/OrdinaryResearchCompanyContext.tsx');
 let published;function Observer(){published=useCompany()?.target;return null}
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);let stored=[];const reads=[];
 globalThis.isTauri=true;
 browser.__TAURI_INTERNALS__={invoke:async(command,args)=>{
  if(command==='ordinary_security_overview')return {securities:[a],research_view:research(a)};
  assert.equal(command,'ordinary_research_action','public stored research only');const op=args.request.operation;
  if(op.action==='accounts')return args.request.security?{securities:[a]}:{ordinary_securities:stored};
  if(op.action==='research_view'){reads.push(args.request);return {research_view:research(a)};}
  if(['ordinary_research_resume_get','ordinary_research_material_get','ordinary_research_draft_get','ordinary_research_resume_set'].includes(op.action))return {};
  throw Error('Unexpected write '+op.action);
 }};
 const render=target=>act(async()=>{root.render(h(Provider,{scope:'searched-company'},h(Observer),h(OrdinaryResearch,{namespace:'isolated-search-handoff',entries:[],watchlistTarget:target,onDraftChange(){},onWatchlist(){}})));await new Promise(r=>setTimeout(r,25));});
 try{
  await render(null);assert.equal(reads.length,0);
  stored=[entry(a)];await render({security:entry(a),revision:1,origin:'security'});
  assert.ok(reads.length>0,'the stored searched company must read without joining watchlist');
  assert.equal(published?.instrument,a.instrument,'the successfully read company is shared with the journal and valuation');
  assert.deepEqual(reads[0].security,entry(a));assert.equal(reads[0].operation.selection.entity,a.instrument);
  assert.match(host.querySelector('[aria-label="公司研究选择"]').textContent,/贯通公司甲/);
  const count=reads.length;await render({security:{...entry(a),currency:'HKD'},revision:2,origin:'security'});assert.equal(reads.length,count,'inconsistent declaration cannot reuse the USD company');
 }finally{await act(async()=>root.unmount());host.remove();delete browser.__TAURI_INTERNALS__;globalThis.isTauri=false;browser.localStorage.clear();}
});


test('public security handoff keeps the current company question until discard and does not accept a late catalog from a previous source',async()=>{
 const {OrdinaryResearch}=await server.ssrLoadModule('/src/OrdinaryResearch.tsx');
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);const reads=[];let hold=false,release;
 globalThis.isTauri=true;
 browser.__TAURI_INTERNALS__={invoke:async(command,args)=>{
  const {namespace,security,operation:op}=args.request;
  if(command==='ordinary_security_overview'){const s=security.symbol===a.symbol?a:b;return {securities:[s],research_view:research(s)};}
  assert.equal(command,'ordinary_research_action');
  if(op.action==='accounts'){
   if(!security){if(hold&&namespace==='source-A'){await new Promise(r=>release=r);}return {ordinary_securities:namespace==='source-A'?[entry(a),entry(b)]:[]};}
   return {securities:[security.symbol===a.symbol?a:b]};
  }
  if(op.action==='research_view'){reads.push({namespace,entity:op.selection.entity});return {research_view:research(op.selection.entity===a.instrument?a:b)};}
  if(['ordinary_research_resume_get','ordinary_research_material_get','ordinary_research_draft_get','ordinary_research_resume_set'].includes(op.action))return {};
  throw Error('Unexpected write '+op.action);
 }};
 const render=(s,revision,namespace='source-A')=>act(async()=>{root.render(h(OrdinaryResearch,{namespace,entries:[],watchlistTarget:{security:entry(s),revision,origin:'security'},onDraftChange(){},onWatchlist(){}}));await new Promise(r=>setTimeout(r,25));});
 try{
  await render(a,1);assert.deepEqual(reads,[{namespace:'source-A',entity:a.instrument}]);
  const question=host.querySelector('[aria-label="研究问题正文"]');assert.ok(question);
  await act(async()=>{Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype,'value').set.call(question,'保留甲公司的未保存问题');question.dispatchEvent(new Event('input',{bubbles:true}));});
  await render(b,2);assert.equal(reads.length,1);assert.equal(question.value,'保留甲公司的未保存问题');assert.ok(host.querySelector('[aria-label="研究草稿替换确认"]'));
  await click(host,'继续编辑当前研究');assert.equal(reads.length,1);
  await render(b,3);await click(host,'丢弃研究草稿并读取');assert.equal(reads.at(-1).entity,b.instrument);assert.equal(host.querySelector('[aria-label="研究问题正文"]').value,'');
  hold=true;await render(a,4);assert.ok(release);await render(a,5,'source-B');const count=reads.length;
  await act(async()=>{hold=false;release();await new Promise(r=>setTimeout(r,25));});
  assert.equal(reads.length,count,'a late previous-source catalog cannot create a company read');assert.doesNotMatch(host.querySelector('[aria-label="公司研究选择"]')?.textContent??'',/贯通公司甲|贯通公司乙/);
 }finally{release?.();await act(async()=>root.unmount());host.remove();delete browser.__TAURI_INTERNALS__;globalThis.isTauri=false;browser.localStorage.clear();}
});
