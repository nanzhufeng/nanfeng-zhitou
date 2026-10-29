import assert from 'node:assert/strict';import {test,after} from 'node:test';import {readFileSync} from 'node:fs';import {Window} from 'happy-dom';import {createServer} from 'vite';
const v=JSON.parse(readFileSync(process.env.NF_SO_NATIVE_DTO,'utf8'));
const window=new Window({url:'http://synthetic-so.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','HTMLTextAreaElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});const {BrokerMonthCorporateSource}=await server.ssrLoadModule('/src/BrokerMonthCorporateSource.tsx');after(async()=>{await server.close();await window.happyDOM.close()});
async function fill(c,label,value){const e=c.querySelector('[aria-label="'+label+'"]');assert.ok(e,label);await act(async()=>{const proto=e.tagName==='SELECT'?window.HTMLSelectElement.prototype:e.tagName==='TEXTAREA'?window.HTMLTextAreaElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(e,value);e.dispatchEvent(new window.Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}));await new Promise(r=>setTimeout(r,0))})}
async function click(c,text){const e=[...c.querySelectorAll('button')].find(x=>x.textContent===text);assert.ok(e,text);assert.equal(e.disabled,false,text);await act(async()=>{e.click();await new Promise(r=>setTimeout(r,0))})}
async function check(c,text){const e=[...c.querySelectorAll('label')].find(x=>x.textContent.includes(text));assert.ok(e,text);await act(async()=>e.querySelector('input[type="checkbox"]').click())}
test('actual Native SO crosses reviewed parent/child source, original application, replay and independently observed delivery',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c),calls=[];let delivered=false;
 const channel={owner:v.source_preview.body.context.owner,accounts:v.accounts,securities:v.securities,request:async o=>{
  calls.push(o);
  if(o.action==='corporate_source_prepare'){const r=JSON.parse(o.input.reason);assert.equal(r.successor_listing,v.review.successor_listing);assert.equal(r.successor_conid,v.review.successor_conid);assert.deepEqual(r.source_leg_ids,v.review.source_leg_ids);assert.equal(r.group_id,v.review.group_id);return {corporate_source_preview:v.source_preview};}
  if(o.action==='corporate_source_finish'){assert.equal(o.token,v.source_preview.token);return {corporate_source_frozen:v.frozen};}
  if(o.action==='accounts')return {accounts:v.accounts,securities:v.securities};
  if(o.action==='corporate_application_prepare'){assert.deepEqual(o.draft,v.draft);return {corporate_application_preview:v.application};}
  if(o.action==='corporate_application_finish'){assert.equal(o.token,v.application.token);throw Error('application reply lost after actual Native commit');}
  if(o.action==='corporate_application_read')return {corporate_application_saved:v.saved};
  if(o.action==='corporate_application_inspect'){assert.equal(o.token,v.application.token);return {corporate_application_report:delivered?v.delivered_report:v.report};}
  if(o.action==='corporate_successor_prepare'){assert.deepEqual(o.draft,v.delivery_draft);return {corporate_successor_preview:v.delivery};}
  if(o.action==='corporate_successor_finish'){assert.equal(o.token,v.delivery.token);assert.equal(o.confirmed,true);delivered=true;throw Error('delivery reply lost after actual Native commit');}
  assert.equal(o.action,'corporate_successor_read');assert.equal(o.token,v.delivery.token);return {corporate_successor_saved:v.delivered};
 }};
 try{
  await act(async()=>root.render(h(BrokerMonthCorporateSource,{parsed:v.parsed,channel})));await fill(c,'公司行为来源记录',v.review.stable_id);await fill(c,'公司行为来源账户',v.review.account);await fill(c,'公司行为来源证券',v.review.listing);
  await fill(c,'公司行为来源后继证券',v.review.successor_listing);await fill(c,'公司行为来源后继Conid',v.review.successor_conid);await fill(c,'公司行为来源事件分组',v.review.group_id);
  for(const id of v.review.source_leg_ids){const e=c.querySelector('[aria-label="选择公司行为来源腿 '+id+'"]');assert.ok(e);await act(async()=>e.click())}
  await fill(c,'公司行为比率分子',v.review.ratio_numerator);await fill(c,'公司行为比率分母',v.review.ratio_denominator);await fill(c,'公司行为来源UTC偏移',String(v.review.offset_minutes));await fill(c,'公司行为来源同刻顺序',String(v.review.order));await fill(c,'公司行为来源映射与比率证据',v.review.evidence);await check(c,'本人已逐项核对来源映射');await click(c,'预览原公司行为来源候选');await check(c,'本人确认仅归档此来源');await click(c,'确认原公司行为来源');
  await click(c,'读取可应用账户');await fill(c,'公司行为应用账户',v.draft.account);await fill(c,'公司行为应用事件',v.draft.event_key);await fill(c,'公司行为应用后继证券',v.draft.spin_off.successor_listing);await fill(c,'公司行为后继成本分子',v.draft.spin_off.cost_numerator);await fill(c,'公司行为后继成本分母',v.draft.spin_off.cost_denominator);
  await fill(c,'公司行为零仓起点',new Date(v.draft.flat_at_ms).toISOString().slice(0,-1));await fill(c,'公司行为历史截止',new Date(v.draft.history_through_ms).toISOString().slice(0,-1));await fill(c,'公司行为历史依据',v.draft.history_evidence);await fill(c,'公司行为条款说明',v.draft.reason);await click(c,'预览公司行为应用');await check(c,'我已核对来源、数量／现金条款');await click(c,'确认应用公司行为');assert.ok(c.textContent.includes('结果未核实'));await click(c,'核对本次公司行为应用回执');await click(c,'读取原前后继持仓');assert.ok(c.textContent.includes('原前继成本 150.75'));assert.ok(c.textContent.includes('成本 50.25'));assert.ok(c.textContent.includes('未交付权益'));
  assert.equal(c.querySelector('[aria-label="后继实际交付数量"]').value,'','do not copy a source quantity or calculated ratio into actual delivery');
  await fill(c,'后继实际交付数量',v.delivery_draft.observed_quantity);await fill(c,'后继实际交付时间',new Date(v.delivery_draft.observed_ms).toISOString().slice(0,-1));await fill(c,'后继独立交付证据',v.delivery_draft.evidence);await click(c,'预览独立后继交付');await check(c,'本人核对实际交付与独立证据');await click(c,'确认独立后继交付');assert.ok(c.textContent.includes('后继交付结果未知'));assert.equal([...c.querySelectorAll('button')].find(x=>x.textContent==='确认独立后继交付').closest('fieldset').disabled,true);await click(c,'核对原后继交付回执');await click(c,'读取原前后继持仓');assert.ok(c.textContent.includes('已独立交付入仓'));assert.equal(calls.filter(o=>o.action==='corporate_application_finish').length,1);assert.equal(calls.filter(o=>o.action==='corporate_successor_finish').length,1);
 }finally{await act(async()=>root.unmount());c.remove()}
});
