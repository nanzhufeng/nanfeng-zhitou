import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const browser=new Window({settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const n of ['window','document','HTMLElement','Event','MouseEvent','Node'])globalThis[n]=n==='window'?browser:browser[n];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {FundSummaryPanel}=await server.ssrLoadModule('/src/FundSummaryPanel.tsx');
const {FundWorkspaceContext}=await server.ssrLoadModule('/src/FundAssetWorkspace.tsx');
after(async()=>{await server.close();await browser.happyDOM.close()});
const group={id:'g1',account:'a1',catalog:'catalog',fund:'fund',label:'合成基金',fund_code:'000001',anchor:'anchor',explicit_account:true};
const scope=id=>({id,owner:'owner',label:id,cash_accounts:['a1'],groups:[group],reason:'独立入口测试',confirmed_ms:1});
const inventory={cash:[{id:'a1',label:'渠道一',currency:'CNY'}],groups:[{group,sources:['source']}],scopes:[scope('scope1'),scope('scope2')]};
const record={id:'old',owner:'owner',scope:{id:'scope1'},currency:'CNY',history:{start_date:'2026-01-02',through_date:'2026-01-06',opening:'1100',flows:[]},evidence:'原本金依据',recorded_ms:1767744000000};
async function mount({readonly=false,save,receipt}={}){
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node),reads=[],writes=[];
 const read=async op=>{reads.push(op);if(op.action==='summary_scope_view')return {summary_scope_inventory:inventory};if(op.action==='account_principal_history')return {account_principal_history:{scope_id:op.scope_id,currency:op.currency,records:[record]}};if(op.action==='fund_calendar_observation_receipt'&&receipt)return receipt(op);return {}};
 const write=async op=>{writes.push(op);if(save)return save(op);return {fund_calendar_observation_id:op.observation?.id}};
 await act(async()=>root.render(h(FundSummaryPanel,{request:read,scopeRequest:write,readonly,revision:0,active:true,owner:'owner',showSources:true,onBack:()=>{}})));
 const input=async(label,value)=>act(async()=>{const e=node.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);const setter=Object.getOwnPropertyDescriptor((e.tagName==='SELECT'?browser.HTMLSelectElement:browser.HTMLInputElement).prototype,'value').set;setter.call(e,value);e.dispatchEvent(new Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}))});
 const click=async text=>act(async()=>{const e=[...node.querySelectorAll('button')].find(e=>e.textContent===text);assert.ok(e,text);e.click()});
 await input('基金统计范围','scope1');await click('管理已确认统计范围');
 return {node,reads,writes,input,click,close:async()=>{await act(async()=>root.unmount());node.remove()}};
}
test('formal fund entrance reads principal history through its read transport and protects outer scope selection',async()=>{
 const app=await mount();try{await app.click('读取本金历史');assert.equal(app.reads.filter(o=>o.action==='account_principal_history').length,1);assert.equal(app.writes.length,0);assert.match(app.node.textContent,/原本金依据/);
 await app.click('以此记录填写');assert.equal(app.node.querySelector('[aria-label="基金统计范围"]').disabled,true);assert.equal(app.node.querySelector('[aria-label="已确认统计范围"]').disabled,true);
 await app.click('清空本金草稿');assert.equal(app.node.querySelector('[aria-label="基金统计范围"]').disabled,false);
 }finally{await app.close()}
});
test('formal fund entrance submits confirmed calendar evidence through its existing write transport',async()=>{
 const app=await mount();try{for(const [label,value] of [['日期证据来源日期','2026-01-05'],['日期证据依据','基金公告'],['日期证据指纹','a'.repeat(64)],['日期证据公告时间','2026-01-05T08:00'],['日期证据采集时间','2026-01-05T09:00']])await app.input(label,value);
 await act(async()=>app.node.querySelector('.scope-calendar-form input[type=checkbox]').click());await app.click('确认日期证据');
 assert.equal(app.writes.length,1);assert.equal(app.writes[0].action,'fund_calendar_observation_record');assert.equal(app.writes[0].observation.group_id,'g1');assert.equal(app.writes[0].confirmed,true);assert.equal(app.node.querySelector('[aria-label="日期证据依据"]').value,'');
 }finally{await app.close()}
});
test('readonly fund entrance exposes no principal or calendar write forms',async()=>{
 const app=await mount({readonly:true});try{assert.equal(app.node.querySelector('.scope-principal-form'),null);assert.equal(app.node.querySelector('.scope-calendar-form'),null);assert.equal(app.writes.length,0)}finally{await app.close()}
});
async function calendarDraft(app){
 for(const [label,value] of [['日期证据来源日期','2026-01-05'],['日期证据依据','基金公告'],['日期证据指纹','a'.repeat(64)],['日期证据公告时间','2026-01-05T08:00'],['日期证据采集时间','2026-01-05T09:00']])await app.input(label,value);
 await act(async()=>app.node.querySelector('.scope-calendar-form input[type=checkbox]').click());
}
test('calendar draft guards inner and outer scope selectors and clears without a write',async()=>{
 const app=await mount();try{
  await app.input('日期证据来源日期','2026-01-05');
  for(const label of ['基金统计范围','已确认统计范围'])assert.equal(app.node.querySelector(`[aria-label="${label}"]`).disabled,true);
  await app.click('清空日期草稿');assert.equal(app.node.querySelector('[aria-label="基金统计范围"]').disabled,false);assert.equal(app.writes.length,0);
 }finally{await app.close()}
});
test('lost calendar write receipt is recovered read-only with exact original content and no second write',async()=>{
 let submitted;const app=await mount({save:op=>{submitted=op.observation;throw Error('lost transport reply')},receipt:op=>({fund_calendar_observation_receipt:{...op,observation:submitted}})});
 try{await calendarDraft(app);await app.click('确认日期证据');
  assert.equal(app.node.querySelector('.scope-calendar-form fieldset').disabled,true);assert.equal(app.node.querySelector('[aria-label="基金统计范围"]').disabled,true);
  await app.click('核对本次日期证据');assert.equal(app.writes.length,1);const receipts=app.reads.filter(r=>r.action==='fund_calendar_observation_receipt');assert.equal(receipts.length,1);assert.equal(receipts[0].id,submitted.id);
  assert.equal(app.node.querySelector('[aria-label="日期证据依据"]').value,'');assert.equal(app.node.querySelector('[aria-label="基金统计范围"]').disabled,false);
 }finally{await app.close()}
});
test('mismatching calendar receipt stays locked; explicit absence retains draft and retries the same id',async()=>{
 let submitted,mode='wrong';const app=await mount({save:op=>{submitted??=op.observation;if(mode==='absent'){assert.deepEqual(op.observation,submitted);return {fund_calendar_observation_id:submitted.id}}throw Error('lost reply')},receipt:op=>({fund_calendar_observation_receipt:{...op,observation:mode==='absent'?null:{...submitted,source:'other evidence'}}})});
 try{await calendarDraft(app);await app.click('确认日期证据');await app.click('核对本次日期证据');
  assert.match(app.node.textContent,/回执内容不一致/);assert.equal(app.node.querySelector('.scope-calendar-form fieldset').disabled,true);assert.equal(app.writes.length,1);
  mode='absent';await app.click('核对本次日期证据');assert.equal(app.node.querySelector('[aria-label="日期证据依据"]').value,'基金公告');assert.equal(app.node.querySelector('.scope-calendar-form input[type=checkbox]').checked,false);
  await act(async()=>app.node.querySelector('.scope-calendar-form input[type=checkbox]').click());await app.click('确认日期证据');assert.equal(app.writes.length,2);assert.equal(app.node.querySelector('[aria-label="基金统计范围"]').disabled,false);
 }finally{await app.close()}
});

test('fund analysis inherits hidden summary amounts across profit navigation and releases only when the parent shows them',async()=>{
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node);
 const request=async op=>{
  if(op.action==='summary_scope_view')return {summary_scope_inventory:{...inventory,scopes:[scope('scope1')]}};
  if(op.action==='summary_read')return {summary:{query:op.query,fingerprint:'synthetic-privacy-summary',status:'complete_estimate',total:'110',rows:[],fund_portfolio:{scope:scope('scope1'),rows:[],excluded_groups:[]}}};
  if(op.action==='fund_ledger_account_analysis')return {fund_account_analysis:{version:'fund-account-analysis-v1',accounts:['a1'],rows:[{id:'g1',account:'a1',category:'FUND',symbol:'SYN',name:'合成基金',currency:'CNY',profit:'10',realized:'0',unrealized_change:'10',rate:'0.1'}]}};
  throw Error('unexpected synthetic privacy read '+op.action);
 };
 const render=async masked=>act(async()=>root.render(h(FundWorkspaceContext.Provider,{value:{masked,onMask(){},analysisSection:'资产情况',onCloseAnalysis(){}}},h(FundSummaryPanel,{request,revision:0,active:true,owner:'owner',showSources:false,onBack(){}}))));
 try{
  await render(true);await act(async()=>[...node.querySelectorAll('button')].find(e=>e.textContent==='基金盈亏').click());
  const analysis=node.querySelector('.account-analysis');assert.ok(analysis);assert.equal(analysis.querySelector('[aria-label="金额已随账户隐藏"]').disabled,true);
  assert.match(analysis.querySelector('.analysis-profit-row').textContent,/••••/);assert.doesNotMatch(analysis.querySelector('.analysis-profit-row').textContent,/10\.00/);
  await render(false);assert.equal(analysis.querySelector('[aria-label="金额已随账户隐藏"]'),null);assert.match(analysis.querySelector('.analysis-profit-row').textContent,/10\.00/);
 }finally{await act(async()=>root.unmount());node.remove()}
});
