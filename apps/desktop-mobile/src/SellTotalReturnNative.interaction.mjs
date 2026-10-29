import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const actual=JSON.parse(readFileSync('../../.runtime/g12-review-ui-sell-native-actual-01.json','utf8'));
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {SellFollowupPanel}=await server.ssrLoadModule('/src/SellFollowupPanel.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
async function change(c,label,value){const el=c.querySelector(`[aria-label="${label}"]`);assert.ok(el,label);await act(async()=>{const proto=el.tagName==='SELECT'?window.HTMLSelectElement.prototype:el.tagName==='TEXTAREA'?window.HTMLTextAreaElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(el,String(value));el.dispatchEvent(new window.Event(el.tagName==='SELECT'?'change':'input',{bubbles:true}))})}
async function click(c,text){const el=[...c.querySelectorAll('button')].find(el=>el.textContent===text);assert.ok(el,text);assert.equal(el.disabled,false);await act(async()=>{el.click();await new Promise(resolve=>setTimeout(resolve,10))})}
async function press(c,label){const el=c.querySelector(`[aria-label="${label}"]`);assert.ok(el,label);assert.equal(el.disabled,false);await act(async()=>el.click())}
test('actual Runtime sell total return normal full draft, human save, frozen plan and report readonly reopen',async()=>{
 const preview=actual.preview.sell_followup_preview,draft=preview.prepared.value.draft;
 const report=actual.saved.sell_followup_saved.value,plan=actual.initial.sell_followup_view.plans[0];
 assert.equal(actual.planBytesPreserved,true);assert.equal(actual.reportBytesPreserved,true);assert.equal(actual.retrospectiveOnly,true);
 assert.deepEqual(actual.before.sell_followup_view.plans,actual.reopened.sell_followup_view.plans);
 assert.deepEqual(actual.before.sell_followup_view.reports,actual.reopened.sell_followup_view.reports);
 assert.deepEqual(report.sources.total_return.comparison.result,{status:'exact',rate_difference:{numerator:'1',denominator:'10'},relative_wealth_ratio:{numerator:'11',denominator:'10'}});
 const c=document.createElement('div');document.body.append(c);let root=createRoot(c);
 let saved=false,reopened=false,prepareCount=0,saveCount=0,reads=0;const errors=[];
 const request=async o=>{try{
  if(o.action==='sell_followup_view'){reads++;return reopened?actual.reopened:saved?actual.saved:actual.initial}
  if(o.action==='sell_report_prepare'){assert.deepEqual(o,{action:'sell_report_prepare',draft},'complete public form draft matches actual Native preview');prepareCount++;return actual.preview}
  if(o.action==='sell_followup_finish'){assert.deepEqual(o,{action:'sell_followup_finish',token:preview.token,publish:true,confirmed:true});saved=true;saveCount++;return actual.saved}
  throw Error('unexpected action '+o.action);
 }catch(e){errors.push(e);throw e}};
 try{
  await act(async()=>root.render(h(SellFollowupPanel,{readonly:false,request})));
  await click(c,'读取卖后跟踪');
  const planEl=c.querySelector(`[aria-label="卖后计划 ${plan.id}"]`);assert.ok(planEl);assert.ok(planEl.textContent.includes(plan.draft.trade_id));assert.ok(planEl.textContent.includes('用户声明部分减仓'));
  const candidate=[...planEl.querySelectorAll('section')].find(el=>el.querySelector('p')?.textContent?.includes(actual.initial.sell_followup_view.candidates.find(v=>v.due.months===1).id));assert.ok(candidate);
  await click(candidate,'填写到期卖后复盘');
  const fields={reason_assessment:'原卖出理由是否成立',information_vs_outcome:'当时信息与事后结果的区分',short_term_volatility:'是否受短期波动影响',rule_review:'规则复核建议（不自动生效）',absolute_performance_gap:'绝对表现未评估说明',benchmark_performance_gap:'基准表现未评估说明',data_gaps:'卖后复盘资料缺口',revision_reason:'卖后复盘本版原因'};
  for(const [key,label] of Object.entries(fields))await change(c,label,draft.body[key]);
  await press(c,'冻结总收益来源');const total=draft.total_return;
  for(const [label,value] of [['总收益公司行动档案ID',total.corporate_source_id],['总收益期末报价ID',total.end_quote_id],['总收益知识截止UTC毫秒',total.known_ms],['总收益报告币种',total.report_currency],['总收益现金处理',total.mode],['总收益允许FX陈旧秒数',total.max_fx_age_ms/1000]])await change(c,label,value);
  await press(c,'冻结基准总收益来源');
  for(const [label,value] of [['基准总收益公司行动档案ID',total.benchmark.corporate_source_id],['基准总收益期初报价ID',total.benchmark.start_quote_id],['基准总收益期末报价ID',total.benchmark.end_quote_id],['基准总收益现金处理',total.benchmark.mode]])await change(c,label,value);
  await click(c,'预览到期卖后报告');assert.equal(prepareCount,1);assert.equal(saveCount,0);
  const shown=c.querySelector('[aria-label="卖后跟踪预览"]');assert.ok(shown);assert.ok(shown.textContent.includes('收益差 1/10'));assert.ok(shown.textContent.includes('相对财富比 11/10'));assert.ok(shown.textContent.includes('不是实际盈亏或卖出对错判定'));
  const saveButton=[...shown.querySelectorAll('button')].find(el=>el.textContent==='确认保存卖后跟踪');assert.equal(saveButton.disabled,true);
  await press(c,'确认卖后跟踪');await click(c,'确认保存卖后跟踪');assert.equal(saveCount,1);assert.equal(reads,2);assert.equal(errors.length,0);assert.ok(c.textContent.includes('已保存并精确重读'));assert.equal(c.querySelector('[aria-label="原卖出理由是否成立"]'),null);
  const history=c.querySelector('[aria-label="卖后确认报告历史"]');assert.ok(history.textContent.includes(report.id));for(const value of Object.values(draft.body))assert.ok(history.textContent.includes(value));
  for(const id of [total.corporate_source_id,total.end_quote_id,total.benchmark.corporate_source_id,total.benchmark.start_quote_id,total.benchmark.end_quote_id,plan.draft.trade_id])assert.equal(history.textContent.includes(id),true,'frozen report exposes precise sale and original total return source identifiers');
  const sourceDetails=history.querySelector('[aria-label="卖后总收益冻结来源详情"]');assert.ok(sourceDetails);sourceDetails.open=true;
  const frozenSources=report.sources.total_return;
  for(const corpus of [frozenSources.corporate,frozenSources.benchmark.corporate])assert.equal(sourceDetails.textContent.includes(new TextDecoder().decode(new Uint8Array(corpus.body.input.raw))),true,'original confirmed corporate source bytes rendered by shared body component');
  for(const quote of [frozenSources.end_quote,frozenSources.benchmark.start_quote,frozenSources.benchmark.end_quote])for(const record of quote.view.records)assert.equal(sourceDetails.textContent.includes(record.raw_sha256),true,'original confirmed quote provenance rendered by shared source component');
  assert.equal(sourceDetails.textContent.includes('不会以当前行情或新版档案替换'),true);
  const historyText=history.textContent;
  await act(async()=>root.unmount());root=createRoot(c);reopened=true;
  await act(async()=>root.render(h(SellFollowupPanel,{readonly:true,request})));await click(c,'读取卖后跟踪');
  assert.equal(c.querySelector('[aria-label="卖后确认报告历史"]').textContent,historyText);
  assert.ok(c.querySelector(`[aria-label="卖后计划 ${plan.id}"]`).textContent.includes(plan.draft.decision_id));
  assert.ok(c.textContent.includes('恢复工作区只读'));assert.equal([...c.querySelectorAll('button')].some(el=>el.textContent==='填写到期卖后复盘'),false);assert.equal(saveCount,1);assert.equal(errors.length,0);
 }finally{await act(async()=>root.unmount());c.remove()}
});
