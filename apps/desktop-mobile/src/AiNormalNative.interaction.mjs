import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const actual=JSON.parse(readFileSync(new URL('../../../.runtime/g20-normal-ai-actual-01.json',import.meta.url),'utf8'));
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {AiPanel}=await server.ssrLoadModule('/src/AiPanel.tsx');
const {ServiceSettingsContext}=await server.ssrLoadModule('/src/AiServiceConfiguration.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
async function change(c,label,value){const el=c.querySelector(`[aria-label="${label}"]`);assert.ok(el,label);await act(async()=>{const proto=el.tagName==='SELECT'?window.HTMLSelectElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(el,value);el.dispatchEvent(new Event(el.tagName==='SELECT'?'change':'input',{bubbles:true}))})}
async function click(c,text){const el=[...c.querySelectorAll('button')].find(el=>el.textContent===text);assert.ok(el,text);assert.equal(el.disabled,false,text);await act(async()=>{el.click();await new Promise(resolve=>setTimeout(resolve,15))})}
async function check(c,label){const el=c.querySelector(`[aria-label="${label}"]`);assert.ok(el,label);assert.equal(el.checked,false,label);await act(async()=>el.click())}
function disabled(c,text){const el=[...c.querySelectorAll('button')].find(el=>el.textContent===text);assert.ok(el,text);assert.equal(el.disabled,true,text)}
test('normal AiPanel binds actual frozen create/send/cost/review responses and complete readonly reopened history',async()=>{
 const command=actual.create_preview.ai_preview.command,task=actual.created.ai_view.tasks[0].task,security=actual.valuation.securities[0];
 const route=task.plan.stages.map(({role,display_model})=>({role,display_model}));
 const saved={revision:1,services:route.map((r,i)=>({...r,...command.external.stages[i]}))};
 window.__TAURI_INTERNALS__={invoke:async (name,args)=>{assert.equal(name,'identity_ai_route');assert.ok(['auto_standard','manual_quick'].includes(args.mode));assert.deepEqual(args.risks,[]);assert.equal(args.includePreparation,false);return route}};
 const host=document.createElement('div');document.body.append(host);let root=createRoot(host);
 const errors=[],calls=[];let phase='initial',readonly=false,readCount=0,sends=0;
 const request=async o=>{try{calls.push(structuredClone(o));let response;
  switch(o.action){
   case 'ai_view':assert.deepEqual(o,{action:'ai_view'});response=readonly?(readCount++===0?actual.readonly:actual.readonly_reopened):phase==='initial'?actual.initial:actual.reopened;break;
   case 'valuation_view':assert.deepEqual(o,{action:'valuation_view',selection:{catalog:security.catalog,entity:security.instrument}});response=actual.valuation;break;
   case 'ai_prepare':{
    assert.equal(readonly,false);const stage=phase==='initial'?'create_preview':phase==='sent'?'cost_preview':phase==='cost_saved'?'review_preview':null;assert.ok(stage,phase);
    assert.deepEqual(o,{action:'ai_prepare',command:actual[stage].ai_preview.command});response=actual[stage];break;
   }
   case 'ai_confirm':{
    assert.equal(readonly,false);const stage=phase==='initial'?'create':phase==='sent'?'cost':phase==='cost_saved'?'review':null;assert.ok(stage,phase);
    assert.deepEqual(o,{action:'ai_confirm',token:actual[stage+'_preview'].ai_preview.token,publish:true,confirmed:true});
    phase=stage==='create'?'created':stage+'_saved';response=stage==='create'?actual.created:actual[phase];break;
   }
   case 'ai_send_prepare':assert.equal(phase,'created');assert.deepEqual(o,{action:'ai_send_prepare',task_id:task.id});response=actual.send_preview;break;
   case 'ai_send_confirm':assert.equal(phase,'created');assert.deepEqual(o,{action:'ai_send_confirm',token:actual.send_preview.ai_send_preview.token,confirmed:true});sends++;phase='sent';response=actual.sent;break;
   case 'ai_send_cancel':assert.ok(o.token===undefined||o.token===actual.create_preview.ai_preview.token);response={};break;
   default:throw Error('unexpected '+o.action);
  }return structuredClone(response);
 }catch(e){errors.push(e);throw e}};
 const render=()=>h(ServiceSettingsContext.Provider,{value:{scope:readonly?'synthetic:readonly':'synthetic:active',writable:!readonly,read:async()=>structuredClone(saved),save:async()=>{throw Error('no system credential or settings write in captured memory fixture')}}},h(AiPanel,{readonly,settingsReadonly:readonly,securities:actual.valuation.securities,request}));
 try{
  await act(async()=>root.render(render()));
  await change(host,'AI输入证券',security.instrument);await click(host,'读取AI任务与本地估值');
  await change(host,'AI任务模式',command.mode);await change(host,'AI估值版本',command.valuation_id);
  await change(host,'AI任务目的',command.purpose);await change(host,'AI合成预算',command.budget);await change(host,'AI阶段预留',command.reservation);
  await check(host,'允许本地AI读取研究估值');await check(host,'新任务使用外部AI服务');
  await click(host,'预览创建AI任务');disabled(host,'确认执行本地AI动作');assert.equal(calls.filter(o=>o.action==='ai_confirm').length,0);
  assert.deepEqual(JSON.parse(host.querySelector('[aria-label="AI动作预览"] pre').textContent),actual.create_preview.ai_preview);
  await check(host,'确认冻结AI动作');await click(host,'确认执行本地AI动作');
  await click(host,'发送给 AI');assert.ok(host.querySelector('dialog[open]'));assert.equal(sends,0);
  for(const value of [actual.send_preview.ai_send_preview.provider.model_id,actual.send_preview.ai_send_preview.provider.endpoint,actual.send_preview.ai_send_preview.input_fingerprint,actual.send_preview.ai_send_preview.disclosure])assert.ok(host.textContent.includes(value),value);
  await click(host,'确认发送');assert.equal(sends,1);assert.equal(host.querySelector('dialog[open]'),null);
  assert.match(host.textContent,/费用未知，暂停/);assert.match(host.textContent,/剩余 未知/);assert.match(host.textContent,/未知费用尝试 1/);
  disabled(host,'发送给 AI');disabled(host,'预览明确未知费用');
  assert.equal(host.querySelector('[aria-label="AI合成结果JSON"]'),null);
  await change(host,'AI处理理由',actual.cost_preview.ai_preview.command.reason);await change(host,'AI费用状态','reported');await change(host,'AI费用金额','0.2');
  await click(host,'预览明确未知费用');disabled(host,'确认执行本地AI动作');
  assert.deepEqual(JSON.parse(host.querySelector('[aria-label="AI动作预览"] pre').textContent),actual.cost_preview.ai_preview);
  await check(host,'确认冻结AI动作');await click(host,'确认执行本地AI动作');
  await change(host,'AI处理理由',actual.review_preview.ai_preview.command.reason);await click(host,'预览审阅AI候选');disabled(host,'确认执行本地AI动作');
  assert.deepEqual(JSON.parse(host.querySelector('[aria-label="AI动作预览"] pre').textContent),actual.review_preview.ai_preview);
  await check(host,'确认冻结AI动作');await click(host,'确认执行本地AI动作');assert.equal(phase,'review_saved');
  await click(host,'读取AI任务与本地估值');
  const report=host.querySelector('[aria-label="AI任务报告"]'),text=report.textContent;
  assert.match(text,/已审阅候选，未正式发布/);assert.match(text,/0.2 USD/);
  const pres=[...report.querySelectorAll('pre')].map(p=>JSON.parse(p.textContent));
  assert.deepEqual(pres[0],actual.reopened.ai_view.tasks[0].task);assert.deepEqual(pres[1],actual.reopened.ai_view.tasks[0].stages[0]);assert.deepEqual(pres[2],actual.reopened.ai_view.facts);
  for(const value of ['synthetic candidate only','synthetic counterevidence','synthetic invalidation',task.source_fingerprint,task.id])assert.ok(text.includes(value),value);
  assert.equal(actual.reopened.ai_view.tasks[0].formal_write_allowed,false);
  await act(async()=>root.unmount());root=createRoot(host);readonly=true;
  await act(async()=>root.render(render()));await click(host,'读取AI任务与本地估值');await change(host,'AI任务选择',task.id);
  const readonlyReport=host.querySelector('[aria-label="AI任务报告"]');assert.equal(readonlyReport.querySelector('button'),null);
  assert.deepEqual([...readonlyReport.querySelectorAll('pre')].map(p=>JSON.parse(p.textContent)),pres);
  await click(host,'读取AI任务与本地估值');assert.deepEqual([...readonlyReport.querySelectorAll('pre')].map(p=>JSON.parse(p.textContent)),pres);
  assert.equal(sends,1);assert.deepEqual(errors,[]);assert.equal(actual.readonly.readonly,true);assert.equal(actual.readonly_reopened.readonly,true);
 }finally{await act(async()=>root.unmount());host.remove()}
});
