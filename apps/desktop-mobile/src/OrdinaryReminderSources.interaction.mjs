import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
import {readFileSync} from 'node:fs';
const window=new Window({url:'http://fixture.invalid',settings:{enableJavaScriptEvaluation:false}});
for(const key of ['window','document','HTMLElement','Event','MouseEvent','Node'])globalThis[key]=key==='window'?window:window[key];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {WatchPanel}=await server.ssrLoadModule('/src/WatchPanel.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const scope={owner:'owner',catalog:'catalog',entity:'entity'};
const notice={id:'notice',job_id:'job',run_id:'run',completion_id:'completion',source_fingerprint:'source',data_cutoff_ms:100,created_ms:100,title:'研究来源变化',action:{kind:'open_research',id:'entity'}};
const report={job:{id:'job',task_key:'正式研究观察',scope,roots:['original'],opportunity_observation:null},state:'ready',notifications:[notice],runs:[{run:{id:'run',source_fingerprint:'source',data_cutoff_ms:100},attempts:[{id:'attempt',job_id:'job',run_id:'run'}],completions:[{command:{id:'completion',attempt_id:'attempt'},job_id:'job',run_id:'run',notification_ids:['notice']}]}]};
async function mounted(r,read,run){const host=document.createElement('div');document.body.append(host);const root=createRoot(host);const calls=[];const request=async op=>{calls.push(op);return op.action==='watch_view'?{watch_view:{reports:[r],facts:[],handling:[]}}:read(op)};try{await act(async()=>root.render(h(WatchPanel,{storageKind:'ordinary',displayScope:'synthetic:reminder-source',readonly:true,inbox:true,securities:[],request})));await act(async()=>[...host.querySelectorAll('button')].find(b=>b.textContent==='查看冻结详情').click());await run(host,calls,root)}finally{await act(async()=>root.unmount());host.remove()}}
const sourceButton=host=>[...host.querySelectorAll('button')].find(b=>b.textContent==='读取当前任务证券的研究根');
test('ordinary reminder opens the existing exact research-root reader without a write',async()=>{
 await mounted(structuredClone(report),async op=>{assert.deepEqual(op,{action:'valuation_view',selection:{catalog:'catalog',entity:'entity'}});return {valuation_view:{scope,research:[],reports:[],facts:[]}}},async(host,calls)=>{
  assert.equal(!!sourceButton(host),true,'ordinary frozen detail must expose its existing source action');
  await act(async()=>sourceButton(host).click());
  assert.equal(host.textContent.includes('当前读取未找到冻结原报告根：original'),true);
  assert.deepEqual(calls.map(c=>c.action),['watch_view','valuation_view']);
 });
});
test('a broken frozen completion chain cannot offer a research read',async()=>{
 const r=structuredClone(report);r.runs[0].completions[0].notification_ids=['another'];
 await mounted(r,async()=>{throw Error('must not read')},async host=>{assert.equal(host.textContent.includes('完成记录未精确列出此提醒'),true);assert.equal(!!sourceButton(host),false)});
});
test('wrong-owner source response is rejected instead of shown as a matching research root',async()=>{
 await mounted(structuredClone(report),async()=>({valuation_view:{scope:{...scope,owner:'other'},research:[],reports:[],facts:[]}}),async host=>{assert.equal(!!sourceButton(host),true);await act(async()=>sourceButton(host).click());assert.equal(host.querySelector('[role=alert]')?.textContent.includes('研究来源范围'),true);assert.equal(host.textContent.includes('当前读取未找到冻结原报告根：original'),false)});
});
test('returning from detail rejects its late source response',async()=>{
 let release;
 await mounted(structuredClone(report),()=>new Promise(resolve=>{release=()=>resolve({valuation_view:{scope,research:[],reports:[],facts:[]}})}),async host=>{
  await act(async()=>sourceButton(host).click());
  await act(async()=>host.querySelector('[aria-label="返回提醒记录"]').click());
  await act(async()=>release());
  assert.equal(!!host.querySelector('[aria-label="观察冻结研究根"]'),false);
  assert.equal(host.querySelector('[aria-label="本地跟踪详情"]').hidden,true);
 });
});
test('opportunity reminders cannot replace the frozen observation with a different target',async()=>{
 const r=structuredClone(report);r.job.opportunity_observation='original-observation';r.notifications[0].action={kind:'review_opportunity',id:'other-observation'};
 await mounted(r,async()=>{throw Error('must not read')},async host=>{assert.equal(host.textContent.includes('提醒机会目标与任务冻结观察不一致'),true);assert.equal([...host.querySelectorAll('button')].some(b=>b.textContent==='读取当前提醒对应机会'),false)});
});
test('exact opportunity reminder preserves a missing original observation after reading',async()=>{
 const r=structuredClone(report);r.job.opportunity_observation='original-observation';r.notifications[0].action={kind:'review_opportunity',id:'original-observation'};
 await mounted(r,async()=>({valuation_view:{scope,research:[],reports:[],facts:[]}}),async host=>{const read=[...host.querySelectorAll('button')].find(b=>b.textContent==='读取当前提醒对应机会');assert.equal(!!read,true);await act(async()=>read.click());assert.equal(host.textContent.includes('当前资料中没有原机会记录，保留原提醒'),true)});
});
test('the ordinary reminder reader displays the retained Native60 original without rewriting it',async()=>{
 const raw=readFileSync('../../.runtime/account-analysis-implementation-20261105/thread60/native-final-reopened.json','utf8');
 const value=JSON.parse(raw).valuation.valuation_view,original=value.research.find(x=>x.kind==='original').fact,r=structuredClone(report);
 r.job.scope=structuredClone(value.scope);r.job.roots=[original.id];r.notifications[0].action.id=value.scope.entity;
 await mounted(r,async op=>{assert.deepEqual(op.selection,{catalog:value.scope.catalog,entity:value.scope.entity});return {valuation_view:structuredClone(value)}},async host=>{
  await act(async()=>sourceButton(host).click());
  const body=host.querySelector(`[aria-label="研究正文 ${original.id}"]`);assert.equal(!!body,true);
  await act(async()=>{body.open=true;body.dispatchEvent(new Event('toggle'))});
  assert.equal(body.textContent.includes(new TextDecoder().decode(Uint8Array.from(original.document))),true);
 });
 assert.equal(readFileSync('../../.runtime/account-analysis-implementation-20261105/thread60/native-final-reopened.json','utf8'),raw);
});
