import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const actual=JSON.parse(readFileSync('../../.runtime/g12-research-decision-native-actual-03.json','utf8'));
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {InvestmentReviewPanel}=await server.ssrLoadModule('/src/InvestmentReviewPanel.tsx');
const {ReviewDuePanel}=await server.ssrLoadModule('/src/ReviewDuePanel.tsx');
const {TypedDecisionPanel}=await server.ssrLoadModule('/src/TypedDecisionPanel.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
async function change(c,label,value){const el=c.querySelector(`[aria-label="${label}"]`);assert.ok(el,label);await act(async()=>{const proto=el.tagName==='SELECT'?window.HTMLSelectElement.prototype:el.tagName==='TEXTAREA'?window.HTMLTextAreaElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(el,value);el.dispatchEvent(new window.Event(el.tagName==='SELECT'?'change':'input',{bubbles:true}))})}
async function click(c,text){const el=[...c.querySelectorAll('button')].find(el=>el.textContent===text);assert.ok(el,text);assert.equal(el.disabled,false);await act(async()=>{el.click();await new Promise(resolve=>setTimeout(resolve,10))})}
async function press(c,label){const el=c.querySelector(`[aria-label="${label}"]`);assert.ok(el,label);assert.equal(el.disabled,false);await act(async()=>{el.click();await new Promise(resolve=>setTimeout(resolve,10))})}

test('actual Runtime review draft, original decision and trade, due action acknowledgement survive exact history reopen',async()=>{
 const frozen=actual.reviewSaved.investment_review_frozen,preview=actual.reviewPreview.investment_review_preview;
 const decision=actual.saved.typed_decision_frozen,action=frozen.draft.body.actions[0];
 const securities=actual.initial.securities;
 const cryptoDescriptor=Object.getOwnPropertyDescriptor(globalThis,'crypto');
 Object.defineProperty(globalThis,'crypto',{configurable:true,value:{randomUUID:()=>action.id}});
 const c=document.createElement('div');document.body.append(c);let root=createRoot(c);
 let saved=false,reopened=false,handled=false,prepareCount=0,saveCount=0,handleCount=0;
 const openedDecisions=[],openedTrades=[],openedReviews=[],savedReviews=[],errors=[];
 const request=async o=>{try{
  switch(o.action){
   case 'typed_decision_view':return actual.reopened;
   case 'investment_review_view':return reopened||saved?actual.reviewReopened:actual.reviewInitial;
   case 'investment_review_prepare':assert.deepEqual(o.draft,preview.draft,'complete normal UI draft equals original Native preview input');prepareCount++;return actual.reviewPreview;
   case 'investment_review_finish':assert.deepEqual(o,{action:'investment_review_finish',token:preview.token,publish:true,confirmed:true});saved=true;saveCount++;return actual.reviewSaved;
   case 'review_alert_view':return handled?actual.alertReopened:actual.alertInitial;
   case 'review_alert_handle':assert.deepEqual(o,{action:'review_alert_handle',review_id:frozen.id,action_id:action.id,choice:'acknowledge',snoozed_until_ms:null,reason:'Human acknowledged original review action'});handled=true;handleCount++;return actual.alertHandled;
   default:throw Error('unexpected '+o.action);
  }
 }catch(e){errors.push(e);throw e}};
 const reviewProps={readonly:false,securities,request,decisionSeed:{decisionId:decision.id,revision:1},onSaved:f=>savedReviews.push(f),onOpenDecision:id=>openedDecisions.push(id)};
 try{
  await act(async()=>root.render(h(InvestmentReviewPanel,reviewProps)));
  await click(c,'引用此版本建立复盘草稿');
  assert.equal(c.textContent.includes('已核对并引用精确日志版本'),true);
  await change(c,'复盘收益冻结',preview.draft.return_id);
  for(const [key,label] of [['title','复盘标题'],['original_judgment','原判断与依据'],['observed_result','结果与原判断对照'],['discipline_and_risks','纪律与风险检查'],['alternative_explanation','替代解释'],['data_gaps','本次资料缺口'],['revision_reason','本版记录原因']])await change(c,label,preview.draft.body[key]);
  await change(c,'行动1内容',action.text);await change(c,'行动1日期',new Date(action.due_ms).toISOString().slice(0,10));
  await click(c,'预览人工复盘');
  assert.equal(prepareCount,1);assert.equal(c.textContent.includes(actual.trade.id),true);
  assert.equal(c.textContent.includes('Retrospective association does not prove prior planning'),true);
  await press(c,'确认人工复盘');await click(c,'确认保存复盘版本');
  assert.equal(saveCount,1);assert.deepEqual(savedReviews,[frozen]);
  assert.equal(c.querySelector('[aria-label="复盘标题"]').value,'');
  assert.equal(c.textContent.includes('人工复盘版本已保存'),true);
  reopened=true;await act(async()=>root.unmount());root=createRoot(c);
  await act(async()=>root.render(h(InvestmentReviewPanel,{...reviewProps,decisionSeed:null,readonly:true,targetId:frozen.id,targetRevision:1})));
  const history=c.querySelector(`[aria-label="复盘版本 ${frozen.id}"]`);assert.ok(history);assert.equal(history.open,true);
  assert.equal(history.textContent.includes(actual.trade.id),true);assert.equal(history.textContent.includes(action.text),true);
  assert.equal(history.textContent.includes(actual.original.frozen_candidate.body),true);
  assert.equal(history.textContent.includes('Later evidence must not rewrite'),false);
  await press(history,`读取当前决定 ${decision.id}`);assert.equal(history.textContent.includes('已用现有类型化决定读取入口核对精确版本'),true);
  await press(history,`打开原决定版本 ${decision.id}`);assert.deepEqual(openedDecisions,[decision.id]);
  await act(async()=>root.unmount());root=createRoot(c);
  await act(async()=>root.render(h(TypedDecisionPanel,{readonly:true,securities,request,journal:true,targetId:decision.id,targetRevision:1,onOpenTrade:t=>openedTrades.push(t)})));
  await press(c,`打开原成交 ${actual.trade.id}`);assert.deepEqual(openedTrades,[{accountId:actual.account,tradeId:actual.trade.id}]);
  await act(async()=>root.unmount());root=createRoot(c);
  await act(async()=>root.render(h(ReviewDuePanel,{request,onOpenReview:id=>openedReviews.push(id)})));
  assert.equal(c.textContent.includes(action.text),true);assert.equal(c.textContent.includes('未读'),true);
  await press(c,`打开复盘 ${frozen.id}`);assert.deepEqual(openedReviews,[frozen.id]);
  await change(c,`关闭原因 ${frozen.id}:${action.id}`,'Human acknowledged original review action');
  await press(c,`确认提醒 ${frozen.id}:${action.id}`);assert.equal(handleCount,1);assert.equal(c.textContent.includes('已确认'),true);
  await act(async()=>root.unmount());root=createRoot(c);
  await act(async()=>root.render(h(ReviewDuePanel,{request,readonly:true,onOpenReview:id=>openedReviews.push(id)})));
  assert.equal(c.textContent.includes('已确认'),true);assert.equal(c.querySelector(`[aria-label="延后提醒 ${frozen.id}:${action.id}"]`).disabled,true);
  assert.equal(actual.reviewBytesPreserved,true);assert.deepEqual(actual.alertReopened.review_alert_handling,actual.alertHandled.review_alert_handling);
  assert.deepEqual(errors,[]);assert.equal(saveCount,1);assert.equal(handleCount,1);
 }finally{await act(async()=>root.unmount());c.remove();if(cryptoDescriptor)Object.defineProperty(globalThis,'crypto',cryptoDescriptor);else delete globalThis.crypto}
});
