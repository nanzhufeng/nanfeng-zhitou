import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {test,after} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://fixture.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const k of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node'])globalThis[k]=k==='window'?window:window[k];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;window.HTMLElement.prototype.scrollIntoView=function(){};
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');const {renderToStaticMarkup}=await import('react-dom/server');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {ExactOpportunityPriceComparison}=await server.ssrLoadModule('/src/ValuationPriceComparison.tsx');
const {JournalPageWorkspace}=await server.ssrLoadModule('/src/JournalPageWorkspace.tsx');
const native=JSON.parse(readFileSync('../../.runtime/account-analysis-implementation-20261105/thread60/native-linked.json','utf8'));
after(async()=>{await server.close();await window.happyDOM.close()});
test('Native no-price opportunity shows the gap and rejects mismatched or invented comparisons',()=>{
 const render=(opportunity,comparisons)=>renderToStaticMarkup(h(ExactOpportunityPriceComparison,{opportunity,comparisons}));
 const report=native.valuation.valuation_view.reports[0],comparison=native.valuation.valuation_view.price_comparisons[0];
 assert.equal(report.observation.price_evidence,null);assert.equal(comparison.price_evidence,null);
 assert.match(render(report,[comparison]),/缺少同币种、可核对来源的有效价格/);
 for(const wrong of [{...comparison,report_fingerprint:'wrong'},{...comparison,price_evidence:{evidence_id:'wrong',fingerprint:'wrong'}},{...comparison,status:{status:'computed',details:{}}}])assert.match(render(report,[wrong]),/不一致/);
});
const visible=e=>!e.closest('[hidden]')&&!e.closest('details:not([open])');
async function click(host,label){const e=[...host.querySelectorAll('button,input[type="checkbox"]')].find(e=>visible(e)&&(e.getAttribute('aria-label')===label||e.textContent===label));assert.ok(e,label);assert.equal(e.disabled,false);await act(async()=>{e.click();await new Promise(r=>setTimeout(r,20))})}
async function fill(host,label,value){const e=host.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);await act(async()=>{Object.getOwnPropertyDescriptor(e.tagName==='TEXTAREA'?window.HTMLTextAreaElement.prototype:e.tagName==='SELECT'?window.HTMLSelectElement.prototype:window.HTMLInputElement.prototype,'value').set.call(e,value);e.dispatchEvent(new window.Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}))})}
for(const lost of [false,true])test(`journal shows saved record after ${lost?'lost reply':'normal confirmation'}`,async()=>{
 const host=document.createElement('div');host.className='investment-main';document.body.append(host);const root=createRoot(host);
 const original=native.journal.typed_decision_view.decisions[0];const security={catalog:original.draft.catalog,instrument:original.draft.instrument,symbol:'ZQ59A',name:'手动流程验收（合成）',currency:'USD'};
 let preview,saved,writes=0;
 const request=async o=>{if(o.action==='typed_decision_view')return {typed_decision_view:{...native.journal.typed_decision_view,decisions:saved?[saved]:[]}};if(o.action==='typed_decision_prepare'){preview={token:'isolated-preview',prepared_ms:original.created_ms,draft:o.draft,sources:original.sources};return {typed_decision_preview:preview}}if(o.action==='typed_decision_finish'){writes++;saved={...original,draft:preview.draft};if(lost)throw Error('lost after commit');return {typed_decision_frozen:saved}}throw Error(o.action)};
 try{
  await act(async()=>root.render(h(JournalPageWorkspace,{active:true,heading:h('h1',null,'研究'),readonly:false,securities:[security],request,onStartReview(){},onChooseSecurity(){}})));
  await click(host,'记录日志');await fill(host,'决定证券',security.instrument);
  for(const [label,value] of Object.entries({'决定标题':'精确保存后直接阅读','计划量值缺失或不适用说明':'合成观察，无真实计划','决定理由':'复核版本引用','核心假设':'合成','最大风险':'合成','逻辑失效条件':'指纹不一致','替代方案':'继续观察','机会成本':'无','未来验证指标':'保持原引用','本版决定记录原因':'正常UI验收'}))await fill(host,label,value);
  await click(host,'预览投资日志');await click(host,'确认投资日志');await click(host,'确认保存投资决定');
  if(lost){assert.ok(host.querySelector('[aria-label="决定保存待核对"]'));await click(host,'核对决定保存状态')}
  assert.equal(writes,1);const reading=host.querySelector('[aria-label="类型化决定历史"]');assert.equal(visible(reading),true,'saved result must be visible');assert.match(reading.textContent,/精确保存后直接阅读/);assert.doesNotMatch(host.textContent,/已保存人工决定并重读精确版本/);
  await click(host,'返回日志与会议');assert.ok([...host.querySelectorAll('button')].find(e=>visible(e)&&e.getAttribute('aria-label')==='查看精确保存后直接阅读'));
 }finally{await act(async()=>root.unmount());host.remove()}
});
