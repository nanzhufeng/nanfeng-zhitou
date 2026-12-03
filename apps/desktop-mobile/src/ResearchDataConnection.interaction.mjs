import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const browser=new Window({url:'http://research-fixture.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','HTMLDialogElement','Event','Node'])globalThis[name]=name==='window'?browser:browser[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const{ResearchPanel}=await server.ssrLoadModule('/src/ResearchPanel.tsx');
const{ValuationPanel}=await server.ssrLoadModule('/src/ValuationPanel.tsx');
after(async()=>{await server.close();await browser.happyDOM.close()});
const security={catalog:'1'.repeat(32),instrument:'2'.repeat(32),symbol:'MSFT',name:'隔离研究公司',venue:'US',currency:'USD',kind:'stock',listing:'',timezone:'America/New_York',from_ms:0,revision:1};
const second={...security,instrument:'5'.repeat(32),symbol:'AAPL',name:'第二隔离公司'};
function savedView(s,publications=[]){return {scope:{owner:'3'.repeat(32),catalog:s.catalog,entity:s.instrument},facts:publications.map(fact=>({kind:'publication',fact})),questions:[],report:{publications:[],latest_publication:null,candidates_pending:[],pending_evidence_ids:[],evidence_sets:[],decisions:[],input_fingerprint:'4'.repeat(64)}}}
function publication(id,thesis,confirmed_ms,body){return {id,version:1,confirmed_ms,reason:'合成边界回归',frozen_candidate:{id:'a'.repeat(32),thesis_id:thesis,branch:'main',title:body,body,time_horizon:'长期',evidence:[]},frozen_evidence:[]}}
async function mounted(request,run){const host=document.createElement('div');document.body.append(host);const root=createRoot(host);const render=async(s,revision)=>{await act(async()=>{root.render(h(ResearchPanel,{storageKind:'ordinary',readonly:false,securities:[security,second],request,ordinaryResearchTarget:{catalog:s.catalog,instrument:s.instrument,revision,origin:'directory'}}));});};try{await run({host,render})}finally{await act(async()=>root.unmount());host.remove()}}
async function input(host,label,value){const el=host.querySelector(`[aria-label="${label}"]`);assert.ok(el,label);await act(async()=>{Object.getOwnPropertyDescriptor(el.tagName==='TEXTAREA'?HTMLTextAreaElement.prototype:HTMLInputElement.prototype,'value').set.call(el,value);el.dispatchEvent(new Event('input',{bubbles:true}));});}
test('directory opens the latest published thesis and displays its saved body instead of the inventory report',async()=>{
 const older=publication('6'.repeat(32),'7'.repeat(32),1000,'旧版本正文'),latest=publication('8'.repeat(32),'9'.repeat(32),2000,'最近正式研究正文');
 await mounted(async o=>{const view=savedView(security,[older,latest]);view.report.publications=[older,latest].filter(p=>p.frozen_candidate.thesis_id===o.selection.thesis_id);view.report.latest_publication=view.report.publications.at(-1)??null;return {research_view:view}},async({host,render})=>{await render(security,1);assert.ok(host.querySelector('[aria-label="研究正文阅读"]').textContent.includes('最近正式研究正文'));});
});
test('a company requested while a read is busy is read after the first result, and only its body remains',async()=>{
 let release;const wait=new Promise(r=>release=r);const reads=[];
 await mounted(async o=>{reads.push(o.selection.entity);if(o.selection.entity===security.instrument)await wait;return {research_view:savedView(o.selection.entity===security.instrument?security:second)}},async({host,render})=>{await render(security,1);await render(second,2);assert.deepEqual(reads,[security.instrument]);await act(async()=>release());assert.deepEqual(reads,[security.instrument,second.instrument]);assert.match(host.querySelector('[aria-label="公司研究选择"]').textContent,/第二隔离公司/);});
});
test('directory selection preserves a dirty question until the user decides to discard it',async()=>{
 const reads=[];await mounted(async o=>{reads.push(o.selection.entity);return {research_view:savedView(o.selection.entity===security.instrument?security:second)}},async({host,render})=>{await render(security,1);await input(host,'研究问题正文','尚未保存的问题');await render(second,2);assert.deepEqual(reads,[security.instrument]);assert.equal(host.querySelector('[aria-label="研究问题正文"]').value,'尚未保存的问题');assert.ok(host.querySelector('[aria-label="研究草稿替换确认"]'));await act(async()=>[...host.querySelectorAll('button')].find(b=>b.textContent==='继续编辑当前研究').click());assert.deepEqual(reads,[security.instrument]);await render(second,3);await act(async()=>[...host.querySelectorAll('button')].find(b=>b.textContent==='丢弃研究草稿并读取').click());assert.deepEqual(reads,[security.instrument,second.instrument]);});
});
test('an uncertain question save blocks directory replacement without a second save',async()=>{
 const reads=[];let saves=0;await mounted(async o=>{if(o.action==='research_question_save'){saves++;throw Error('Synthetic lost save receipt');}reads.push(o.selection.entity);return {research_view:savedView(security)}},async({host,render})=>{await render(security,1);await input(host,'研究问题正文','保存回执未决');await act(async()=>host.querySelector('[aria-label="确认保存研究问题"]').click());await act(async()=>[...host.querySelectorAll('button')].find(b=>b.textContent==='保存研究问题').click());await render(second,2);assert.equal(saves,1);assert.deepEqual(reads,[security.instrument]);assert.equal(host.querySelector('[aria-label="研究问题正文"]').value,'保存回执未决');assert.match(host.textContent,/研究保存状态待核对/);assert.equal(host.querySelector('[aria-label="研究草稿替换确认"]'),null);});
});
test('selecting a directory company immediately reads its saved research without a second read action when no draft exists',async()=>{
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host),reads=[];
 const request=async operation=>{assert.equal(operation.action,'research_view','company selection is read-only');reads.push(operation);return {research_view:{scope:{owner:'3'.repeat(32),catalog:security.catalog,entity:security.instrument},facts:[],questions:[],report:{publications:[],latest_publication:null,candidates_pending:[],pending_evidence_ids:[],evidence_sets:[],decisions:[],input_fingerprint:'4'.repeat(64)}}}};
 try{
  await act(async()=>{root.render(h(ResearchPanel,{storageKind:'ordinary',readonly:false,securities:[security],request,ordinaryResearchTarget:{catalog:security.catalog,instrument:security.instrument,revision:1,origin:'directory'}}));await new Promise(r=>setTimeout(r,80));});
  assert.equal(reads.length,1,'a clean selected company must read immediately; requiring another read click leaves every reader chapter without a view');
  assert.equal(reads[0].selection.entity,security.instrument);
  assert.ok(!host.querySelector('.research-reader [aria-label="研究正文阅读"]')?.hidden,'the selected company has its real reading surface');
 }finally{await act(async()=>root.unmount());host.remove();}
});

test('a clean directory company reads its stored valuation and opportunities when their page becomes active',async()=>{
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host),reads=[];
 const request=async o=>{reads.push(o);return {valuation_view:{scope:{owner:'3'.repeat(32),catalog:security.catalog,entity:security.instrument},research:[],facts:[],calculations:[],reports:[]}}};
 const render=active=>act(async()=>root.render(h(ValuationPanel,{active,confirmedLayout:true,storageKind:'ordinary',readonly:false,securities:[security],request,ordinarySecurityTarget:{catalog:security.catalog,instrument:security.instrument,revision:1,origin:'directory'}})));
 try{await render(false);assert.equal(reads.length,0);await render(true);assert.equal(reads.length,1,'the active clean page reads the selected company without another confirmation');assert.equal(reads[0].action,'valuation_view');assert.equal(reads[0].selection.entity,security.instrument);assert.match(host.textContent,/隔离研究公司/);}finally{await act(async()=>root.unmount());host.remove();}
});

test('a newer directory company waits for the active valuation read and then replaces its old result',async()=>{
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host),reads=[];let release;const wait=new Promise(r=>release=r);
 const request=async o=>{reads.push(o.selection.entity);if(o.selection.entity===security.instrument)await wait;return {valuation_view:{scope:{owner:'3'.repeat(32),catalog:security.catalog,entity:o.selection.entity},research:[],facts:[],calculations:[],reports:[]}}};
 const render=(s,revision)=>act(async()=>root.render(h(ValuationPanel,{active:true,confirmedLayout:true,storageKind:'ordinary',readonly:false,securities:[security,second],request,ordinarySecurityTarget:{catalog:s.catalog,instrument:s.instrument,revision,origin:'directory'}})));
 try{await render(security,1);await render(second,2);assert.deepEqual(reads,[security.instrument]);await act(async()=>release());assert.deepEqual(reads,[security.instrument,second.instrument]);assert.match(host.querySelector('.valuation-confirmed-page').textContent,/第二隔离公司/);}finally{await act(async()=>root.unmount());host.remove();}
});
test('a shared company keeps valuation draft text until explicit discard, then reads the replacement company',async()=>{
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host),reads=[];
 const request=async o=>{reads.push(o.selection.entity);return {valuation_view:{scope:{owner:'3'.repeat(32),catalog:security.catalog,entity:o.selection.entity},research:[],facts:[],calculations:[],reports:[]}}};
 const render=(s,revision)=>act(async()=>root.render(h(ValuationPanel,{active:true,confirmedLayout:true,storageKind:'ordinary',readonly:false,securities:[security,second],request,ordinarySecurityTarget:{catalog:s.catalog,instrument:s.instrument,revision,origin:'directory'}})));
 try{await render(security,1);await input(host,'估值发布理由','尚未保存的估值理由');await render(second,2);assert.deepEqual(reads,[security.instrument]);assert.equal(host.querySelector('[aria-label="估值发布理由"]').value,'尚未保存的估值理由');const discard=[...host.querySelectorAll('button')].find(b=>b.textContent==='丢弃草稿并切换公司');assert.ok(discard);await act(async()=>discard.click());assert.deepEqual(reads,[security.instrument,second.instrument],'explicit discard must continue the replacement read, not leave an empty reader');}finally{await act(async()=>root.unmount());host.remove()}
});

test('company direct entry rejects a mismatched inventory before following its published study',async()=>{
 const calls=[];const foreign=publication('b'.repeat(32),'c'.repeat(32),3000,'错误公司的正文');
 await mounted(async o=>{calls.push(o.selection.entity);return {research_view:savedView(second,[foreign])}},async({host,render})=>{
  await render(security,1);assert.deepEqual(calls,[security.instrument],'a foreign scope must never trigger a second read');
  assert.ok(!host.textContent.includes('错误公司的正文'));assert.match(host.textContent,/范围不一致/);
 });
});

test('switching companies opens research text instead of retaining an empty chapter from the previous company',async()=>{
 await mounted(async o=>({research_view:savedView(o.selection.entity===security.instrument?security:second)}),async({host,render})=>{
  await render(security,1);const logs=[...host.querySelectorAll('.research-reading-tabs button')].find(b=>b.textContent==='日志');assert.ok(logs);await act(async()=>logs.click());
  assert.equal(host.querySelector('[aria-label="研究日志阅读"]').hidden,false);
  await render(security,2);assert.equal(host.querySelector('[aria-label="研究日志阅读"]').hidden,false,'same company keeps reading chapter');
  await render(second,3);assert.equal(host.querySelector('[aria-label="研究正文阅读"]').hidden,false);assert.equal(host.querySelector('[aria-label="研究日志阅读"]').hidden,true);
 });
});
