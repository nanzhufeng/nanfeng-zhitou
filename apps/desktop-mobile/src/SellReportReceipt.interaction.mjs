import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const n of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node'])globalThis[n]=n==='window'?window:window[n];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {SellFollowupPanel}=await server.ssrLoadModule('/src/SellFollowupPanel.tsx');
const {JournalDraftContext}=await server.ssrLoadModule('/src/JournalDraftState.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const execution={decision:{id:'decision',draft:{account:'account',body:{title:'原卖出决定',stage:'decision',action:'sell',currency:'USD',confidence:50,validation_ms:200}},sources:{}},links:[],prefix:{known_ms:10,decisions:'original decisions',links:'original links',trades:'original trades'}};
const body={reason_assessment:'本人原理由',information_vs_outcome:'事后不改原信息',short_term_volatility:'尚无完整行情',rule_review:'不自动修改规则',absolute_performance_gap:'未计算个股表现',benchmark_performance_gap:'未计算基准',data_gaps:'原行情缺口',revision_reason:'本人初版'};
const plan={id:'plan',created_ms:10,algorithm:'calendar',draft:{decision_id:'decision',trade_id:'trade',body:{reason:'position_control',extent:'partial',rationale:'原理由',known_information:'原信息',after_sale_plan:'原卖后计划',offset_minutes:480}},source:execution,dues:[{months:1,local_date:'2026-09-02',due_ms:20}]};
const original={id:'original-report',candidate_id:'candidate',version:1,created_ms:30,draft:{plan_id:plan.id,months:1,parent:null,review_id:null,body},sources:{execution,review:null,anchor_active:true}};
for(const mode of ['normal first report','normal revision','known ID missing','same ID wrong sources'])test('sell report receipt: '+mode,async()=>{
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 let preview,saved,writes=0,valid=false,dirty=false,uncertain=false;
 const revision=mode==='normal revision';
 const history=()=>!saved?[]:valid||mode.startsWith('normal')?[saved]:mode==='known ID missing'?[]:[{...saved,sources:{...saved.sources,anchor_active:false}}];
 const view=()=>({now_ms:200,plans:[plan],plan_states:[{plan_id:plan.id,root:plan.id,head:plan.id,version:1,status:'active'}],cancellations:[],reports:[...(revision?[original]:[]),...history()],candidates:[{id:'candidate',plan_id:plan.id,due:plan.dues[0],status:revision?'confirmed':'due',anchor_active:true,report_id:revision?original.id:null}]});
 const request=async o=>{
  if(o.action==='sell_followup_view')return {sell_followup_view:view()};
  if(o.action==='sell_report_prepare'){preview={token:'report-token',prepared_ms:100,prepared:{kind:'report',value:{draft:o.draft,sources:{execution,review:null,anchor_active:true}}}};return {sell_followup_preview:preview}}
  if(o.action==='sell_followup_finish'&&o.publish){writes++;saved={id:'saved-report',candidate_id:'candidate',version:revision?2:1,created_ms:101,...preview.prepared.value};return {sell_followup_saved:{kind:'report',value:saved}}}
  if(o.action==='sell_followup_finish')return {};
  throw Error('unexpected '+o.action);
 };
 const click=label=>act(async()=>{const b=[...host.querySelectorAll('button')].find(x=>x.textContent===label);assert.ok(b,label);assert.equal(b.disabled,false);b.click()});
 const change=(label,value)=>act(async()=>{const e=host.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);Object.getOwnPropertyDescriptor(window.HTMLTextAreaElement.prototype,'value').set.call(e,value);e.dispatchEvent(new window.Event('input',{bubbles:true}))});
 try{
  await act(async()=>root.render(h(JournalDraftContext.Provider,{value:(_id,s)=>{if(s){dirty=s.dirty;uncertain=s.uncertain}}},h(SellFollowupPanel,{readonly:false,request}))));
  await click('读取卖后跟踪');const old=host.querySelector('[aria-label="卖后确认报告历史"]').textContent;
  await click(revision?'追加卖后报告修订':'填写到期卖后复盘');
  await change('原卖出理由是否成立','本版判断仍需来源');await change('卖后复盘本版原因','本人新增说明');
  await click('预览到期卖后报告');assert.equal(preview.prepared.value.draft.parent,revision?original.id:null);
  await act(async()=>host.querySelector('[aria-label="确认卖后跟踪"]').click());await click('确认保存卖后跟踪');assert.equal(writes,1);
  if(!mode.startsWith('normal')){
   assert.equal(uncertain,true);assert.equal(dirty,true);await click('核对卖后保存状态');
   assert.equal(uncertain,true,'known saved ID cannot be downgraded by absent or wrong history');
   assert.equal(host.querySelector('[aria-label="原卖出理由是否成立"]').value,'本版判断仍需来源');assert.equal(writes,1);
   valid=true;await click('核对卖后保存状态');assert.equal(writes,1);
  }
  assert.equal(dirty,false);assert.equal(uncertain,false);assert.equal(host.querySelector('[aria-label="原卖出理由是否成立"]'),null);
  if(revision)assert.ok(host.querySelector('[aria-label="卖后确认报告历史"]').textContent.startsWith(old),'original report remains unchanged');
 }finally{await act(async()=>root.unmount());host.remove()}
});
