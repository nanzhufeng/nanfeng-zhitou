import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const n of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node'])globalThis[n]=n==='window'?window:window[n];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {MeetingCalendarPanel}=await server.ssrLoadModule('/src/MeetingCalendarPanel.tsx');
const {JournalDraftContext}=await server.ssrLoadModule('/src/JournalDraftState.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const scope={id:'scope',label:'原明确范围',confirmed_ms:1,cash_accounts:['account'],groups:[]};
const original={id:'original-plan',preview_token:'old-token',created_ms:10,algorithm:'calendar',draft:{label:'原自然月会议',scope_id:scope.id,currency:'USD',calendar:{frequency:'monthly',start_month:'2026-08',offset_minutes:480},reason:'原计划'},scope};
const period={index:0,label:'2026-08',calendar_start_ms:100,from_ms:99,to_ms:200,due_ms:201};
const returns={id:'return',created_ms:20,report:{draft:{query:{from_ms:99,summary:{at_ms:200,known_ms:200,currency:'USD',fund_scope:{id:scope.id},valuation_policy:'fund_assets_v3'}}},sources:{opening:{total:null,rows:[]},closing:{total:null,rows:[]},flows:[],issues:[],fingerprint:'meeting-return-source'},result:{money_pnl:null,external_total:null,twr:{status:'not_available'},xirr:{status:{status:'not_available'}},approximate:null,issues:[]}}};
const originalArchive={id:'archive',preview_token:'archive-token',created_ms:20,candidate_id:'candidate',version:1,draft:{plan_id:original.id,index:0,parent:null,review_id:'review',summary:'原归档不覆盖'},period,review:{id:'review',version:1,draft:{body:{title:'原复盘',data_gaps:'来源不足',actions:[]}},sources:{returns,research:[],valuations:[],decisions:[]}}};

for(const scenario of ['revision exact','cancel exact','cancel foreign plan','cancel wrong root','revision wrong parent','lost reply duplicate token','known ID replaced','known ID missing history','no receipt ID and absent history'])test('meeting lifecycle receipt: '+scenario,async()=>{
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 let preview,saved,writes=0,dirty=false,uncertain=false,valid=false;
 const cancel=scenario.startsWith('cancel');
 const malformed=()=>{
  if(valid||scenario.endsWith('exact'))return [saved];
  if(scenario==='cancel foreign plan')return [{...saved,plan_id:'foreign-plan'}];
  if(scenario==='cancel wrong root')return [{...saved,root:'foreign-root'}];
  if(scenario==='revision wrong parent')return [{...saved,revision:{...saved.revision,parent:'foreign-parent'}}];
  if(scenario==='known ID replaced')return [{...saved,id:'replacement-id'}];
  if(scenario==='known ID missing history')return [];
  if(scenario==='no receipt ID and absent history')return [];
  return [saved,{...saved,id:'duplicate-id'}];
 };
 const view=()=>({now_ms:300,plans:[original,...(saved&&!cancel?malformed():[])],plan_states:[{plan_id:original.id,root:original.id,head:original.id,version:1,status:'active'}],cancellations:saved&&cancel?malformed():[],archives:[originalArchive],selection:{plan_id:original.id,total:1,due:1,start:0,next:null,candidates:[{id:'candidate',period,status:'archived',archive_id:originalArchive.id,backfilled:true}]}});
 const request=async o=>{
  if(o.action==='meeting_view')return {meeting_view:view()};
  if(o.action==='summary_scope_view')return {summary_scope_inventory:{scopes:[scope]}};
  if(o.action==='meeting_plan_revision_prepare'){preview={token:'new-token',prepared_ms:100,prepared:{kind:'plan_revision',value:{parent:o.parent,draft:o.draft,scope}}};return {meeting_preview:preview}}
  if(o.action==='meeting_plan_cancel_prepare'){preview={token:'new-token',prepared_ms:100,prepared:{kind:'cancel',value:{parent:o.parent,reason:o.reason,plan:original}}};return {meeting_preview:preview}}
  if(o.action==='meeting_finish'&&o.publish){writes++;saved=cancel?{id:'saved-id',preview_token:preview.token,created_ms:150,parent:original.id,root:original.id,version:2,plan_id:original.id,reason:preview.prepared.value.reason}:{id:'saved-id',preview_token:preview.token,created_ms:150,algorithm:'calendar',draft:preview.prepared.value.draft,scope,revision:{parent:original.id,root:original.id,version:2}};if(scenario==='lost reply duplicate token'||scenario==='no receipt ID and absent history')throw Error('lost after commit');return {meeting_saved:{kind:cancel?'cancelled':'plan',value:saved}}}
  if(o.action==='meeting_finish')return {};
  throw Error('unexpected '+o.action);
 };
 const click=async label=>act(async()=>{const b=[...host.querySelectorAll('button')].find(x=>x.textContent===label);assert.ok(b,label);assert.equal(b.disabled,false,label);assert.ok(!b.closest('fieldset')?.disabled,label);b.click()});
 const change=async(label,value)=>act(async()=>{const e=host.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);const proto=e.tagName==='TEXTAREA'?window.HTMLTextAreaElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(e,value);e.dispatchEvent(new window.Event('input',{bubbles:true}))});
 try{
  await act(async()=>root.render(h(JournalDraftContext.Provider,{value:(_id,state)=>{if(state){dirty=state.dirty;uncertain=state.uncertain}}},h(MeetingCalendarPanel,{readonly:false,securities:[],request}))));
  await click('读取会议日历');const before=host.querySelector('[aria-label="会议归档 archive"]').textContent;
  if(cancel){await change('会议计划撤销理由','本人取消，保留历史');await click('预览撤销会议计划')}
  else{await click('修订会议计划');await change('会议计划名称','修订后自然月会议');await change('会议计划说明','本人修订，保持原范围');await click('预览会议日历计划')}
  await act(async()=>host.querySelector('[aria-label="确认会议记录"]').click());await click('确认保存会议记录');
  assert.equal(writes,1);assert.equal(host.querySelector('[aria-label="会议归档 archive"]').textContent,before,'old archive remains exact');
  if(!scenario.endsWith('exact')){
   assert.equal(uncertain,true,'wrong receipt must retain write uncertainty');assert.equal(dirty,true);
   if(scenario==='no receipt ID and absent history'){
    await click('按原令牌核对会议历史');assert.equal(uncertain,false);assert.equal(dirty,true);
    assert.equal(host.querySelector('[aria-label="会议计划名称"]').value,'修订后自然月会议');
    assert.equal(host.querySelector('[aria-label="会议记录预览"]'),null);assert.equal(writes,1);
    await click('预览会议日历计划');assert.ok(host.querySelector('[aria-label="会议记录预览"]'));assert.equal(writes,1);return;
   }
   await click('按原令牌核对会议历史');assert.equal(uncertain,true,'ambiguous or foreign historical fact must remain locked');assert.equal(writes,1);
   assert.equal(host.querySelector(`[aria-label="${cancel?'会议计划撤销理由':'会议计划名称'}"]`).value,cancel?'本人取消，保留历史':'修订后自然月会议');
   valid=true;await click('按原令牌核对会议历史');assert.equal(writes,1,'history reconciliation never resubmits');
  }
  assert.equal(dirty,false);assert.equal(uncertain,false);assert.equal(host.querySelector(`[aria-label="${cancel?'会议计划撤销理由':'会议计划名称'}"]`).value,'');
  assert.equal(host.querySelector('[aria-label="会议归档 archive"]').textContent,before);
 }finally{await act(async()=>root.unmount());host.remove()}
});
