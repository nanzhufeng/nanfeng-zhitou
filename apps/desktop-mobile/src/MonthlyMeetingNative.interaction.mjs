import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const actual=JSON.parse(readFileSync(new URL('../../../.runtime/g12-meeting-monthly-native-actual-01.json',import.meta.url),'utf8'));
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {MeetingCalendarPanel}=await server.ssrLoadModule('/src/MeetingCalendarPanel.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
async function change(c,label,value){const el=c.querySelector(`[aria-label="${label}"]`);assert.ok(el,label);await act(async()=>{const proto=el.tagName==='SELECT'?window.HTMLSelectElement.prototype:el.tagName==='TEXTAREA'?window.HTMLTextAreaElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(el,value);el.dispatchEvent(new Event(el.tagName==='SELECT'?'change':'input',{bubbles:true}))})}
async function click(c,text){const el=[...c.querySelectorAll('button')].find(el=>el.textContent===text);assert.ok(el,text);assert.equal(el.disabled,false,text);await act(async()=>{el.click();await new Promise(resolve=>setTimeout(resolve,10))})}
async function check(c,label){const el=c.querySelector(`[aria-label="${label}"]`);assert.ok(el,label);assert.equal(el.disabled,false,label);await act(async()=>el.click())}
// Compare every raw JSON field semantically; key serialization order is not a visual contract.
function archivePresentation(node){const clone=node.cloneNode(true);const canonical=value=>Array.isArray(value)?value.map(canonical):value&&typeof value==='object'?Object.fromEntries(Object.keys(value).sort().map(key=>[key,canonical(value[key])])):value;for(const pre of clone.querySelectorAll('pre')){try{pre.textContent=JSON.stringify(canonical(JSON.parse(pre.textContent)))}catch{ /* Non-JSON source text remains byte-for-byte visible. */ }}return clone.textContent}
function disabled(c,text){const el=[...c.querySelectorAll('button')].find(el=>el.textContent===text);assert.ok(el,text);assert.equal(el.disabled,true,text)}
for(const [index,c] of actual.cases.entries())test(`actual ${c.currency} monthly rights flow binds normal return, human review and archive before readonly remount`,async()=>{
 const frozen=c.return_saved.portfolio_return_frozen,preview=c.return_preview.portfolio_return_preview;
 const review=c.review_saved.investment_review_frozen,reviewPreview=c.review_preview.investment_review_preview;
 const archive=c.archive_saved.meeting_saved.value,archivePreview=c.archive_preview.meeting_preview;
 const plan=c.plan_saved.meeting_saved.value,period=archive.period,action=review.draft.body.actions[0];
 const cryptoDescriptor=Object.getOwnPropertyDescriptor(globalThis,'crypto'),now=Date.now;
 Object.defineProperty(globalThis,'crypto',{configurable:true,value:{subtle:globalThis.crypto.subtle,randomUUID:()=>action.id}});
 const host=document.createElement('div');document.body.append(host);let root=createRoot(host);
 let returned=false,reviewed=false,archived=false,readonly=false,reads=0;const errors=[],calls=[];
 const request=async o=>{try{calls.push(structuredClone(o));let response;
  switch(o.action){
   case 'meeting_view':
    assert.deepEqual(o,{action:'meeting_view',plan_id:null,start:null});reads++;
    response=readonly?actual.recovery.passes[index]:archived?c.archive_saved:c.plan_saved;break;
   case 'portfolio_return_sources':{
    assert.equal(returned,false);const expected=structuredClone(preview.report.draft.query);expected.summary.known_ms=0;
    assert.deepEqual(o,{action:'portfolio_return_sources',query:expected});response=c.sources;break;
   }
   case 'portfolio_return_prepare':assert.equal(returned,false);assert.deepEqual(o,{action:'portfolio_return_prepare',draft:preview.report.draft});response=c.return_preview;break;
   case 'portfolio_return_finish':assert.equal(returned,false);assert.deepEqual(o,{action:'portfolio_return_finish',token:preview.id,publish:true,confirmed:true,period_coverage:frozen.period_coverage});returned=true;response=c.return_saved;break;
   case 'portfolio_return_contribution':assert.equal(returned,true);assert.deepEqual(o,{action:'portfolio_return_contribution',id:frozen.id});response=c.contribution;break;
   case 'investment_review_prepare':assert.equal(returned,true);assert.equal(reviewed,false);assert.deepEqual(o,{action:'investment_review_prepare',draft:reviewPreview.draft});response=c.review_preview;break;
   case 'investment_review_finish':assert.equal(reviewed,false);assert.deepEqual(o,{action:'investment_review_finish',token:reviewPreview.token,publish:true,confirmed:true});reviewed=true;response=c.review_saved;break;
   case 'investment_review_view':assert.equal(reviewed,true);assert.deepEqual(o,{action:'investment_review_view'});response=c.review_saved;break;
   case 'meeting_archive_prepare':assert.equal(reviewed,true);assert.equal(archived,false);assert.deepEqual(o,{action:'meeting_archive_prepare',draft:archive.draft});response=c.archive_preview;break;
   case 'meeting_finish':assert.equal(archived,false);assert.deepEqual(o,{action:'meeting_finish',token:archivePreview.token,publish:true,confirmed:true});archived=true;response=c.archive_saved;break;
   default:throw Error('unexpected '+o.action);
  }
  return structuredClone(response);
 }catch(e){errors.push(e);throw e}};
 try{
  await act(async()=>root.render(h(MeetingCalendarPanel,{readonly:false,securities:c.sources.securities,request})));
  await click(host,'读取会议日历');
  assert.deepEqual(c.plan_saved.meeting_view.plans.find(p=>p.id===plan.id),plan);
  const candidate=host.querySelector(`[aria-label="会议候选 ${archive.candidate_id}"]`);assert.ok(candidate);
  await click(candidate,'开始本期复盘流程');
  disabled(host,'按本期范围核对收益来源');
  await change(host,'会议收益策略','fund_entitlements_v4');
  await change(host,'会议行情最大年龄','86400');await change(host,'会议汇率最大年龄','86400');await change(host,'会议NAV最大年龄','31');
  await click(host,'按本期范围核对收益来源');await click(host,'读取范围收益来源');
  for(const [n,choice] of preview.report.draft.choices.entries()){
   await change(host,`现金流类别 ${n+1}`,choice.kind.kind);await change(host,`现金流依据 ${n+1}`,choice.reason);
  }
  await change(host,'收益审阅说明',preview.report.draft.reason);await check(host,'确认收益口径');await click(host,'预览范围收益');
  disabled(host,'冻结范围收益');await check(host,'声明完整期间覆盖');await change(host,'完整期间覆盖理由',frozen.period_coverage.evidence);
  await check(host,'确认冻结收益');Date.now=()=>frozen.period_coverage.declared_ms;await click(host,'冻结范围收益');Date.now=now;
  assert.equal(returned,true);await click(host,'继续填写本期复盘');
  for(const [key,label] of [['title','复盘标题'],['original_judgment','原判断与依据'],['observed_result','结果与原判断对照'],['discipline_and_risks','纪律与风险检查'],['alternative_explanation','替代解释'],['data_gaps','本次资料缺口'],['revision_reason','本版记录原因']])await change(host,label,reviewPreview.draft.body[key]);
  await change(host,'行动1内容',action.text);await change(host,'行动1日期',new Date(action.due_ms).toISOString().slice(0,10));
  await click(host,'预览人工复盘');disabled(host,'确认保存复盘版本');
  const body=host.querySelector('[aria-label="人工复盘预览"]');assert.ok(body);
  for(const value of Object.values(review.draft.body).filter(v=>typeof v==='string'))assert.ok(body.textContent.includes(value),value);
  await click(body,'读取账户金额贡献');
  for(let wait=0;wait<100&&!body.querySelector('[aria-label="冻结一般混合因素"]');wait++)await act(async()=>{await new Promise(resolve=>setTimeout(resolve,20))});
  const factors=c.contribution.portfolio_return_contribution.general_mixed_factors;
  const factorText=body.querySelector('[aria-label="冻结一般混合因素"]')?.textContent;assert.ok(factorText,'actual source fingerprint accepted by original contribution reader');
  for(const word of [`账户小计 ${factors.accounts.total}`,`基金小计 ${factors.funds.total}`,`费用 ${factors.fee}`,'本期毛权益 28','内部再投核销 25','实际扣费','实际扣税','申赎费用'])assert.ok(factorText.includes(word),word);
  assert.equal(factors.total,c.currency==='USD'?'157':'263.2');assert.equal(factors.dividend,c.currency==='USD'?'28':'24.64');
  assert.ok(body.textContent.includes(factors.total));
  for(const item of factors.funds.items.filter(item=>item.fund)){
   for(const original of item.distribution.originals)for(const word of [original.publication.original_id,original.publication.original_sha256,original.publication.receipt_id])assert.ok(factorText.includes(word),word);
   for(const event of item.distribution.events)for(const word of [new Date(event.at_ms).toISOString(),...event.conversion.observation_ids])assert.ok(factorText.includes(word),word);
  }
  await check(host,'确认人工复盘');await click(host,'确认保存复盘版本');assert.equal(reviewed,true);
  assert.equal(host.querySelector('[aria-label="会议复盘ID"]').value,review.id);
  await change(host,'本人会议摘要',archive.draft.summary);await click(host,'预览本期会议归档');disabled(host,'确认保存会议记录');
  assert.ok(host.querySelector('[aria-label="会议记录预览"]').textContent.includes(archive.draft.summary));
  await check(host,'确认会议记录');await click(host,'确认保存会议记录');assert.equal(archived,true);
  assert.ok(host.textContent.includes('会议记录已保存'));
  const history=host.querySelector(`[aria-label="会议归档 ${archive.id}"]`);assert.ok(history);
  const originalText=archivePresentation(history);
  assert.deepEqual(archive.review,review);assert.deepEqual(archive.review.sources.returns,frozen);
  await act(async()=>root.unmount());readonly=true;root=createRoot(host);
  await act(async()=>root.render(h(MeetingCalendarPanel,{readonly:true,securities:c.sources.securities,request})));
  await click(host,'读取会议日历');
  const restored=host.querySelector(`[aria-label="会议归档 ${archive.id}"]`);assert.ok(restored);assert.equal(archivePresentation(restored),originalText);
  assert.equal(host.querySelector('[aria-label="本人会议摘要"]'),null);
  assert.ok(host.textContent.includes('恢复工作区只读'));
  assert.deepEqual(actual.recovery.passes[index].meeting_view.archives.find(a=>a.id===archive.id),archive);
  assert.deepEqual(errors,[]);assert.equal(reads,3);
  for(const name of ['portfolio_return_prepare','portfolio_return_finish','investment_review_prepare','investment_review_finish','meeting_archive_prepare','meeting_finish'])assert.equal(calls.filter(o=>o.action===name).length,1,name);
  assert.equal(period.from_ms,1704067199999);assert.equal(period.to_ms,1706745599999);
 }finally{Date.now=now;await act(async()=>root.unmount());host.remove();if(cryptoDescriptor)Object.defineProperty(globalThis,'crypto',cryptoDescriptor);else delete globalThis.crypto}
});
