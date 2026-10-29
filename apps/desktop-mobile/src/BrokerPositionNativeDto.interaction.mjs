import assert from 'node:assert/strict';import {test,after} from 'node:test';import {readFileSync} from 'node:fs';import {Window} from 'happy-dom';import {createServer} from 'vite';
const dto=JSON.parse(readFileSync(process.env.NF_POSITION_NATIVE_DTO,'utf8'));
const historical=process.env.NF_POSITION_HISTORICAL_DTO?JSON.parse(readFileSync(process.env.NF_POSITION_HISTORICAL_DTO,'utf8')):null;
const window=new Window({url:'http://synthetic-position.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});const {BrokerMonthPositionSource}=await server.ssrLoadModule('/src/BrokerMonthPositionSource.tsx');after(async()=>{await server.close();await window.happyDOM.close()});
async function input(c,label,value){const e=c.querySelector('[aria-label="'+label+'"]');assert.ok(e,label);await act(async()=>{Object.getOwnPropertyDescriptor(e.tagName==='SELECT'?window.HTMLSelectElement.prototype:window.HTMLInputElement.prototype,'value').set.call(e,value);e.dispatchEvent(new window.Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}));await new Promise(r=>setTimeout(r,0))})}
async function click(c,label){const e=[...c.querySelectorAll('button')].find(x=>x.textContent===label);assert.ok(e,label);assert.equal(e.disabled,false);await act(async()=>{e.click();await new Promise(r=>setTimeout(r,0))})}
const cases=[...dto.cases,{view:dto.stale_view,parsed:dto.stale_parsed,mapping:dto.stale_view.receipt.mapping,source:dto.stale_source},{view:dto.local_changed_view,parsed:dto.local_changed_parsed,mapping:dto.local_changed_view.receipt.mapping,source:dto.stale_source}];
for(const [i,entry] of (historical?.cases??[]).entries())test('original v1 Native quantity-only DTO '+i+' stays historical without a cost claim',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);const calls=[];
 assert.equal(Object.hasOwn(entry.view.receipt,'cost_proof'),false);
 const channel={owner:historical.owner,accounts:[historical.account],securities:historical.securities,request:async op=>{calls.push(op);assert.equal(op.action,'broker_position_receipt');return {broker_position_comparison:entry.view}}};
 try{
  await act(async()=>root.render(h(BrokerMonthPositionSource,{parsed:entry.parsed??historical.parsed,source:entry.source,channel})));
  await click(c,'读取本来源既有对账回执');assert.equal(calls.length,1);
  const result=c.querySelector('[aria-label="持仓对账回执"]');assert.ok(result);
  assert.ok(result.textContent.includes('历史数量回执（未比较成本）'));
  assert.equal(result.textContent.includes('数量与成本金额一致'),false);
  assert.equal(result.textContent.includes('成本金额 '),false);
  assert.deepEqual(JSON.parse(result.querySelector('pre').textContent),entry.view.receipt);
 }finally{await act(async()=>root.unmount());c.remove()}
});
for(const [i,v] of cases.entries())test('actual Native position '+v.view.receipt.status+' DTO binds original mapping and unknown response only queries receipt',async()=>{
 const receipt=v.view.receipt,parsed=v.parsed??dto.parsed,calls=[],c=document.createElement('div');document.body.append(c);const root=createRoot(c),descriptor=Object.getOwnPropertyDescriptor(globalThis,'crypto');
 Object.defineProperty(globalThis,'crypto',{configurable:true,value:{randomUUID:()=>receipt.id}});
 const channel={owner:dto.owner,accounts:[dto.account],securities:dto.securities,request:async op=>{calls.push(op);if(op.action==='broker_position_compare'){assert.deepEqual(op.mapping,v.mapping);assert.equal(op.stable_id,receipt.record.stable_id);assert.equal(op.command_id,receipt.id);if(i===0)throw Error('response lost after receipt write');return {broker_position_comparison:v.view}}assert.equal(op.action,'broker_position_receipt');assert.equal(op.command_id,receipt.id);return {broker_position_comparison:v.view}}};
 try{await act(async()=>root.render(h(BrokerMonthPositionSource,{parsed,source:v.source,channel})));
 await input(c,'月档持仓记录',receipt.record.stable_id);await input(c,'持仓对账账户',v.mapping.account);await input(c,'持仓对账证券',v.mapping.security.listing);await input(c,'持仓报告时刻',v.mapping.report_clock);await input(c,'持仓报告UTC偏移',String(v.mapping.offset_minutes));await input(c,'持仓数量口径',v.mapping.quantity_basis);await input(c,'持仓对账依据',v.mapping.evidence);await input(c,'持仓成本口径',v.mapping.cost_policy);await input(c,'成本原券商账户',v.mapping.account_relation.broker_account);
 await act(async()=>c.querySelector('[aria-label="确认持仓对账范围"]').click());await click(c,'比较原持仓投影');
 if(i===0){assert.equal([...c.querySelectorAll('button')].find(x=>x.textContent==='比较原持仓投影').disabled,true);await click(c,'核对原持仓对账回执')}
 assert.ok(c.querySelector('[aria-label="持仓对账回执"]'));assert.equal(calls.filter(x=>x.action==='broker_position_compare').length,1);
 assert.ok(c.textContent.includes(receipt.status==='matched'?'单条数量与成本金额一致':receipt.status==='difference'?'单条对账存在差异':'Unknown／待补'));
 if(receipt.status==='unknown')assert.ok(c.textContent.includes('Unknown，未补零'));
 if(!v.view.source_current||!v.view.local_basis_current)assert.ok(c.textContent.includes('不代表当前已对账'));else if(receipt.status==='unknown')assert.ok(c.textContent.includes('仍待补条件'));else assert.ok(c.textContent.includes('未校准'));
 }finally{await act(async()=>root.unmount());c.remove();if(descriptor)Object.defineProperty(globalThis,'crypto',descriptor)}
});
