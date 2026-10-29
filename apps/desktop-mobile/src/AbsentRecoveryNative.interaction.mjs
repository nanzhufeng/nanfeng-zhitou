import assert from 'node:assert/strict';
import {readFileSync,rmSync,existsSync} from 'node:fs';
import {resolve,relative,isAbsolute,join} from 'node:path';
import {tmpdir} from 'node:os';
import {createHash} from 'node:crypto';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const actual=JSON.parse(readFileSync('../../.runtime/g14-absent-ui-native-actual-01.json','utf8'));
const fixtureRoot=resolve(actual.fixtureRoot),inside=relative(resolve(tmpdir()),fixtureRoot);
assert.ok(inside&&!inside.startsWith('..')&&!isAbsolute(inside),'isolated synthetic root must be within temporary directory');
const fixturePath=join(fixtureRoot,'g14-ui-synthetic.json');
const input=JSON.parse(readFileSync(fixturePath,'utf8'));assert.equal(input.syntheticOnly,true);
const digest=bytes=>createHash('sha256').update(Buffer.from(bytes)).digest('hex');
const packageHash=digest(input.raw);
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {RecoveryPanel}=await server.ssrLoadModule('/src/RecoveryPanel.tsx');
const {SellFollowupPanel}=await server.ssrLoadModule('/src/SellFollowupPanel.tsx');
const {TypedDecisionPanel}=await server.ssrLoadModule('/src/TypedDecisionPanel.tsx');
after(async()=>{try{await server.close();await window.happyDOM.close()}finally{input.recoveryCode='';input.raw=[];if(existsSync(fixturePath))rmSync(fixtureRoot,{recursive:true});assert.equal(existsSync(fixtureRoot),false)}});
async function click(c,text){const b=[...c.querySelectorAll('button')].find(e=>e.textContent.trim()===text);assert.ok(b,text);assert.equal(b.disabled,false,text);await act(async()=>{b.click();await new Promise(r=>setTimeout(r,10))})}
async function code(c){const e=c.querySelector('[aria-label="单独保管的恢复码"]');await act(async()=>{Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(e,input.recoveryCode);e.dispatchEvent(new window.Event('input',{bubbles:true}))})}
test('original library absent: exact actual backup inputs through normal recovery, frozen source review, lock and readonly reopen',async()=>{
 assert.equal(actual.originalAbsent,true);assert.equal(actual.restoredBytesPreserved,true);assert.equal(actual.readonlyWritesRejected,true);
 const c=document.createElement('div');document.body.append(c);let root=createRoot(c),candidate=null,locked=false,reopened=false,prepares=0,confirms=0,opens=0;
 const preview=actual.preview.recovery_preview,workspace=actual.workspace;const errors=[];const requests=[];
 const request=async o=>{try{
  requests.push(o.action);
  if(locked)throw Error('Synthetic locked workspace rejects reading');
  if(o.action==='recovery_cancel'){assert.deepEqual(o,{action:'recovery_cancel'});return {}}
  if(o.action==='recovery_prepare'){
   assert.deepEqual(Object.keys(o).sort(),['action','raw','recovery_code']);
   assert.equal(o.raw.length,input.raw.length,'complete original encrypted package length');assert.equal(digest(o.raw),packageHash,'complete original encrypted package bytes');
   assert.equal(o.recovery_code===input.recoveryCode,true,'exact isolated recovery material, never printed');prepares++;return actual.preview;
  }
  if(o.action==='recovery_confirm'){assert.deepEqual(o,{action:'recovery_confirm',token:preview.token});confirms++;candidate=workspace;return actual.confirmed}
  if(o.action==='recovery_list'){assert.deepEqual(o,{action:'recovery_list'});return actual.listed}
  if(o.action==='recovery_open'){assert.deepEqual(o,{action:'recovery_open',workspace});opens++;reopened=true;candidate=workspace;return actual.reopened}
  if(o.action==='sell_followup_view'){assert.deepEqual(o,{action:'sell_followup_view'});return reopened?actual.reopenedHistory:actual.restoredHistory}
  if(o.action==='typed_decision_view'){assert.deepEqual(o,{action:'typed_decision_view'});return reopened?actual.reopenedDecisions:actual.restoredDecisions}
  throw Error('unexpected request '+o.action);
 }catch(e){errors.push(e);throw e}};
 const recovery=()=>act(async()=>root.render(h(RecoveryPanel,{request,blocked:locked,candidate})));
 const renderSources=async()=>{
  await act(async()=>root.render(h(SellFollowupPanel,{readonly:true,request})));await click(c,'读取卖后跟踪');
  const history=c.querySelector('[aria-label="卖后确认报告历史"]');assert.ok(history);
  const report=actual.history.sell_followup_view.reports[0],plan=actual.history.sell_followup_view.plans[0];
  assert.deepEqual(actual.history.sell_followup_view.reports,actual.restoredHistory.sell_followup_view.reports);
  assert.deepEqual(actual.history.sell_followup_view.plans,actual.reopenedHistory.sell_followup_view.plans);
  assert.deepEqual(actual.history.sell_followup_view.reports,actual.reopenedHistory.sell_followup_view.reports);
  assert.ok(history.textContent.includes(report.id));for(const value of Object.values(report.draft.body))assert.ok(history.textContent.includes(value));
  assert.ok(c.querySelector(`[aria-label="卖后计划 ${plan.id}"]`).textContent.includes(plan.draft.decision_id));
  const details=history.querySelector('[aria-label="卖后总收益冻结来源详情"]');assert.ok(details);details.open=true;
  const s=report.sources.total_return;assert.deepEqual(s.comparison.result,{status:'exact',rate_difference:{numerator:'1',denominator:'10'},relative_wealth_ratio:{numerator:'11',denominator:'10'}});
  for(const corpus of [s.corporate,s.benchmark.corporate])assert.ok(details.textContent.includes(new TextDecoder().decode(new Uint8Array(corpus.body.input.raw))));
  for(const quote of [s.end_quote,s.benchmark.start_quote,s.benchmark.end_quote])for(const record of quote.view.records)assert.ok(details.textContent.includes(record.raw_sha256));
  assert.ok(c.textContent.includes('恢复工作区只读'));assert.equal([...c.querySelectorAll('button')].some(e=>e.textContent==='填写到期卖后复盘'),false);
  const reportText=history.textContent;
  const decision=actual.decisions.typed_decision_view.decisions[0];
  assert.deepEqual(actual.decisions.typed_decision_view.decisions,actual.restoredDecisions.typed_decision_view.decisions);
  assert.deepEqual(actual.decisions.typed_decision_view.decisions,actual.reopenedDecisions.typed_decision_view.decisions);
  await act(async()=>root.render(h(TypedDecisionPanel,{readonly:true,securities:actual.accounts.securities,request,journal:true,targetId:decision.id,targetRevision:reopened?2:1})));
  const version=c.querySelector(`[aria-label="决定版本 ${decision.id}"]`);assert.ok(version);assert.equal(version.open,true);assert.ok(version.textContent.includes(decision.draft.body.title));
  return {reportText,decisionText:version.textContent};
 };
 try{
  await recovery();const file=c.querySelector('[aria-label="选择已有加密备份"]');
  Object.defineProperty(file,'files',{value:[new window.File([new Uint8Array(input.raw)],'isolated-original.nfzbkp')],configurable:true});
  await act(async()=>file.dispatchEvent(new window.Event('change',{bubbles:true})));await code(c);await click(c,'验证备份并预览');
  assert.equal(prepares,1);assert.equal(confirms,0);assert.equal(c.querySelector('[aria-label="单独保管的恢复码"]').value,'');
  const shown=c.querySelector('[aria-label="恢复确认预览"]');assert.ok(shown);for(const value of [preview.principal,preview.authority,preview.target])assert.ok(shown.textContent.includes(value));
  const confirm=[...shown.querySelectorAll('button')].find(e=>e.textContent==='确认恢复并打开只读工作区');assert.equal(confirm.disabled,true);
  await act(async()=>shown.querySelector('input[type=checkbox]').click());await click(c,'确认恢复并打开只读工作区');await recovery();assert.equal(confirms,1);
  assert.ok(c.querySelector('[aria-label="已打开恢复库研究摘要"]'));const first=await renderSources();
  locked=true;await act(async()=>root.unmount());root=createRoot(c);await recovery();
  assert.equal([...c.querySelectorAll('button')].find(e=>e.textContent==='列出已恢复工作区').disabled,true);
  locked=false;await recovery();await click(c,'列出已恢复工作区');await click(c,'打开恢复工作区 '+workspace.slice(0,8));await recovery();assert.equal(opens,1);
  assert.deepEqual(await renderSources(),first,'all displayed frozen report and decision content remains identical after readonly reopen');
  assert.equal(errors.length,0);assert.equal(confirms,1);assert.equal(prepares,1);assert.ok(requests.includes('recovery_cancel'));
 }finally{await act(async()=>root.unmount());c.remove()}
});
