import assert from 'node:assert/strict';import {test,after} from 'node:test';import {readFileSync} from 'node:fs';import {Window} from 'happy-dom';import {createServer} from 'vite';
const dto=JSON.parse(readFileSync(process.env.NF_CORPORATE_NATIVE_DTO,'utf8'));assert.equal(dto.length,4);
const window=new Window({url:'http://synthetic-corporate.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','HTMLTextAreaElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});const {BrokerMonthCorporateSource}=await server.ssrLoadModule('/src/BrokerMonthCorporateSource.tsx');after(async()=>{await server.close();await window.happyDOM.close()});
async function fill(c,label,value){const e=c.querySelector('[aria-label="'+label+'"]');assert.ok(e,label);await act(async()=>{const proto=e.tagName==='SELECT'?window.HTMLSelectElement.prototype:e.tagName==='TEXTAREA'?window.HTMLTextAreaElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(e,value);e.dispatchEvent(new window.Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}));await new Promise(r=>setTimeout(r,0))})}
async function click(c,label){const e=[...c.querySelectorAll('button')].find(x=>x.textContent===label);assert.ok(e,label);assert.equal(e.disabled,false,label);await act(async()=>{e.click();await new Promise(r=>setTimeout(r,0))})}
async function check(c,text){const label=[...c.querySelectorAll('label')].find(x=>x.textContent.includes(text));assert.ok(label,text);await act(async()=>label.querySelector('input[type="checkbox"]').click())}
for(const corruption of ['owner','raw_hash','ratio','group_leg','group_id'])test('Native DTO consumer rejects mismatched corporate '+corruption+' before any confirmation',async()=>{
 const v=corruption.startsWith('group_')?dto.find(x=>x.review.group_id):dto[0],p=structuredClone(v.source_preview),c=document.createElement('div');document.body.append(c);const root=createRoot(c),calls=[];
 if(corruption==='owner')p.body.context.owner='9'.repeat(32);else if(corruption==='ratio')p.body.events[0].event.terms.ratio_numerator='3';else{const r=JSON.parse(p.body.input.reason);if(corruption==='group_leg')r.source_leg_ids=[];else if(corruption==='group_id')r.group_id='WRONG-ISSUER';else r.raw_sha256='f'.repeat(64);p.body.input.reason=JSON.stringify(r)}
 try{await act(async()=>root.render(h(BrokerMonthCorporateSource,{parsed:v.parsed,channel:{owner:v.source_preview.body.context.owner,accounts:v.accounts,securities:v.securities,request:async o=>{calls.push(o);return {corporate_source_preview:p}}}})));
  await fill(c,'公司行为来源账户',v.review.account);await fill(c,'公司行为来源证券',v.review.listing);await fill(c,'公司行为比率分子',v.review.ratio_numerator);await fill(c,'公司行为比率分母',v.review.ratio_denominator);await fill(c,'公司行为来源UTC偏移',String(v.review.offset_minutes));await fill(c,'公司行为来源同刻顺序',String(v.review.order));await fill(c,'公司行为来源映射与比率证据',v.review.evidence);if(v.review.group_id){await fill(c,'公司行为来源事件分组',v.review.group_id);for(const id of v.review.source_leg_ids){const e=c.querySelector('[aria-label="选择公司行为来源腿 '+id+'"]');assert.ok(e);await act(async()=>e.click());}}await check(c,'本人已逐项核对来源映射');await click(c,'预览原公司行为来源候选');
  assert.equal(c.querySelector('[aria-label="公司行动来源正文"]'),null);assert.equal(calls.length,1);assert.ok(c.textContent.includes('未生成可确认预览'));
 }finally{await act(async()=>root.unmount());c.remove();}
});
for(const [index,v] of dto.entries())test('actual Native '+v.parsed.source.corporate_actions[0].source_type+' DTO uses original source/application and lost reply only queries same receipt',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c),calls=[];
 const owner=v.source_preview.body.context.owner;const channel={owner,accounts:v.accounts,securities:v.securities,request:async operation=>{
  calls.push(operation);
  if(operation.action==='corporate_source_prepare'){const r=JSON.parse(operation.input.reason);assert.equal(r.raw_id,v.parsed.raw_id);assert.equal(r.stable_id,v.review.stable_id);assert.equal(r.conid,v.review.conid);assert.equal(r.account,v.review.account);assert.equal(r.listing,v.review.listing);assert.equal(r.offset_minutes,v.review.offset_minutes);assert.equal(r.order,v.review.order);assert.equal(r.terms_reviewed,true);assert.equal(r.group_id,v.review.group_id??null);assert.deepEqual(r.source_leg_ids,v.review.source_leg_ids??[]);return {corporate_source_preview:v.source_preview};}
  if(operation.action==='corporate_source_finish'){assert.equal(operation.token,v.source_preview.token);assert.equal(operation.confirmed,true);if(index===0)throw Error('whole source reply lost after original archive');return {corporate_source_frozen:v.frozen};}
  if(operation.action==='corporate_source_read'){assert.equal(operation.id,v.source_preview.token);return {corporate_source_frozen:v.frozen};}
  if(operation.action==='accounts')return {accounts:v.accounts};
  if(operation.action==='corporate_application_prepare'){assert.deepEqual(operation.draft,v.application.draft);return {corporate_application_preview:v.application};}
  if(operation.action==='corporate_application_finish'){assert.equal(operation.token,v.application.token);assert.equal(operation.confirmed,true);throw Error('whole application reply lost after original financial apply');}
  assert.equal(operation.action,'corporate_application_read');assert.equal(operation.token,v.application.token);return {corporate_application_saved:v.saved};
 }};
 try{
  await act(async()=>root.render(h(BrokerMonthCorporateSource,{parsed:v.parsed,channel})));
  c.querySelector('details').open=true;
  await fill(c,'公司行为来源账户',v.review.account);await fill(c,'公司行为来源证券',v.review.listing);
  await fill(c,'公司行为比率分子',v.review.ratio_numerator+'.0');await fill(c,'公司行为比率分母',v.review.ratio_denominator+'.0');await fill(c,'公司行为来源UTC偏移',String(v.review.offset_minutes));await fill(c,'公司行为来源同刻顺序',String(v.review.order));await fill(c,'公司行为来源映射与比率证据',v.review.evidence);
  if(v.review.group_id){await fill(c,'公司行为来源事件分组',v.review.group_id);for(const id of v.review.source_leg_ids){const e=c.querySelector('[aria-label="选择公司行为来源腿 '+id+'"]');assert.ok(e);await act(async()=>e.click());}}
  await check(c,'本人已逐项核对来源映射');assert.deepEqual(calls,[]);await click(c,'预览原公司行为来源候选');assert.ok(c.querySelector('[aria-label="公司行动来源正文"]'));
  await check(c,'本人确认仅归档此来源');await click(c,'确认原公司行为来源');
  if(index===0){assert.equal([...c.querySelectorAll('button')].find(b=>b.textContent==='确认原公司行为来源').disabled,true);await click(c,'读取原来源归档回执');assert.equal(calls.filter(x=>x.action==='corporate_source_finish').length,1);}
  await click(c,'读取可应用账户');await fill(c,'公司行为应用账户',v.application.draft.account);await fill(c,'公司行为应用事件',v.application.draft.event_key);
  await fill(c,'公司行为零仓起点',new Date(v.application.draft.flat_at_ms).toISOString().slice(0,-1));await fill(c,'公司行为历史截止',new Date(v.application.draft.history_through_ms).toISOString().slice(0,-1));await fill(c,'公司行为历史依据',v.application.draft.history_evidence);await fill(c,'公司行为条款说明',v.application.draft.reason);
  await click(c,'预览公司行为应用');assert.ok(c.textContent.includes('总账面成本 201'));assert.ok(c.textContent.includes('原领域已结算数量 '+(v.parsed.source.corporate_actions[0].source_type==='FS'?'4':v.parsed.source.corporate_actions[0].source_type==='RS'?'1':'3')));
  await check(c,'我已核对来源、数量／现金条款');await click(c,'确认应用公司行为');assert.ok(c.textContent.includes('结果未核实；仅查询原令牌回执'));
  assert.equal([...c.querySelectorAll('button')].find(b=>b.textContent==='确认应用公司行为').closest('fieldset').disabled,true);
  await click(c,'核对本次公司行为应用回执');assert.ok(c.textContent.includes('应用记录 '+v.saved.record.id));assert.equal(calls.filter(x=>x.action==='corporate_application_finish').length,1);
 }finally{await act(async()=>root.unmount());c.remove();}
});
