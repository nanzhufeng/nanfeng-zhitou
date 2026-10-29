import assert from 'node:assert/strict';import {test,after} from 'node:test';import {readFileSync} from 'node:fs';import {Window} from 'happy-dom';import {createServer} from 'vite';
const dto=JSON.parse(readFileSync(process.env.NF_PIL_NATIVE_DTO,'utf8'));
const window=new Window({url:'http://isolated-ledger-pil-native.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','HTMLTextAreaElement','Event','MouseEvent','Node'])globalThis[name]=name==='window'?window:window[name];globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {Ledger}=await server.ssrLoadModule('/src/Ledger.tsx');const {BrokerCredentialsContext}=await server.ssrLoadModule('/src/BrokerTokenSettings.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
function button(c,label){const b=[...c.querySelectorAll('button')].find(e=>e.textContent===label);assert.ok(b,label);return b}
async function click(c,label){const b=button(c,label);assert.equal(b.disabled,false);await act(async()=>{b.click();await new Promise(r=>setTimeout(r,0))})}
async function input(c,label,value){const e=c.querySelector('[aria-label="'+label+'"]');assert.ok(e,label);await act(async()=>{Object.getOwnPropertyDescriptor(e.tagName==='SELECT'?window.HTMLSelectElement.prototype:window.HTMLInputElement.prototype,'value').set.call(e,value);e.dispatchEvent(new window.Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}));await new Promise(r=>setTimeout(r,0))})}
for(const [i,value] of dto.cases.entries())test('original ParsedSource and Ledger consume actual signed PIL DTO and reread account: '+value.receipt.provenance.record.money.amount,async()=>{
 const preview=value.cash_preview,p=preview.provenance,sealed=value.pending_checkpoint.pending,account=value.before.account;
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c),calls=[],states=[];let committed=false;
 const base={readonly:false,unlocked:true,location:'isolated-ledger-native-fixture',accounts:[account],securities:value.before.securities,files:[],receipt:null,snapshot:null};
 const transport=async op=>{
  calls.push(structuredClone(op));
  if(op.action==='read')return{...base,snapshot:structuredClone(committed?value.after:value.before)};
  if(op.action==='summary_scope_view')return{...base,summary_scope_inventory:{cash:[account],groups:[],scopes:[]}};
  // Original summary DTO; request bridge, checkpoint and session are DOM fixture boundaries, not Native IPC.
  if(op.action==='summary_read')return{...base,summary:{...structuredClone(dto.income_sources.opening),query:op.query}};
  if(op.action==='broker_month_parsed_read')return{...base,broker_month_parsed:structuredClone(dto.parsed)};
  if(op.action==='broker_economic_preview'){assert.equal(op.kind,'payment_in_lieu');assert.deepEqual(op.mapping,p.mapping);return{...base,broker_economic_preview:structuredClone(preview)}}
  if(op.action==='broker_economic_cancel')return{...base,broker_economic_cancelled_token:op.token};
  if(op.action==='broker_economic_confirm'){committed=true;if(i===0)throw Error('whole confirmation response dropped');return{...base,broker_economic_receipt:structuredClone(value.receipt)}}
  if(op.action==='broker_economic_receipt'){assert.equal(op.event_id,value.receipt.event_id);return{...base,broker_economic_receipt:structuredClone(value.receipt)}}
  return base;
 };
 const raw={id:p.raw_id,sha256:p.raw_sha256,account:p.record.account,period:dto.parsed.source.period,version:1,format:'flex_xml',envelope_accepted:true,complete_numeric_schema_verified:false};
 const credentials={scope:'isolated-native-pil-ledger',owner:sealed.owner,request:async()=>({revision:0,references:[],configured:null}),month:async()=>({status:'read',view:{source:sealed.source,jobs:[],raw:[raw],has_more:false}})};
 const render=page=>root.render(h(BrokerCredentialsContext.Provider,{value:credentials},h(Ledger,{identity:'isolated-pil-identity',identityOwner:sealed.owner,page,transport,onDraftStateChange:s=>states.push(s)})));
 try{
  await act(async()=>{render('holdings');await new Promise(r=>setTimeout(r,0))});await act(async()=>render('portfolio'));await click(c,'读取跨币汇总');await act(async()=>render('settings'));await click(c,'读取连接配置');await click(c,'读取已保存解析');
  async function prepare(){for(const [name,v] of [['月档PIL补偿记录',p.record.stable_id],['月档PIL补偿本地账户',account.id],['月档PIL补偿UTC偏移分钟',String(p.mapping.offset_minutes)],['月档PIL补偿证券',p.mapping.security.listing],['月档PIL补偿映射依据',p.mapping.evidence]])await input(c,name,v);await click(c,'预览这条PIL补偿事件')}
  await prepare();await click(c,'取消PIL补偿预览');assert.equal(calls.filter(o=>o.action==='broker_economic_confirm').length,0);await prepare();await act(async()=>c.querySelector('[aria-label="确认月档PIL补偿事件"]').click());const readBefore=calls.filter(o=>o.action==='read').length;await click(c,'确认这条PIL补偿事件');
  assert.match(c.textContent,/上次查询（已过期）/);assert.equal(calls.filter(o=>o.action==='broker_economic_confirm').length,1);
  if(i===0){assert.equal(states.at(-1).uncertain,true);assert.equal(states.at(-1).recoveryPage,'settings');assert.equal(c.querySelector('[aria-label="当前账本"]'),null);await click(c,'核对本次PIL补偿回执')}
  assert.equal(calls.filter(o=>o.action==='broker_economic_confirm').length,1);assert.ok(calls.filter(o=>o.action==='read').length>readBefore);assert.match(c.querySelector('[aria-label="当前账本"]').textContent,new RegExp(preview.projected_cash.replace('.','\\.')));const pil=c.querySelector('[aria-label="月档PIL补偿人工确认"]');assert.ok(pil);assert.match(pil.textContent,/已记录PIL补偿/);assert.ok(!pil.textContent.includes('费用／退款'));
 }finally{await act(async()=>root.unmount());c.remove()}
});
