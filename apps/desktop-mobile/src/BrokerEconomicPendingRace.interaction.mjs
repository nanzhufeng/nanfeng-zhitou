import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://isolated-pil-race.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','Event','MouseEvent','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {BrokerMonthEconomicSource}=await server.ssrLoadModule('/src/BrokerMonthEconomicSource.tsx');
const {useEconomicPendingCheckpoint}=await server.ssrLoadModule('/src/EconomicPendingCheckpoint.ts');
after(async()=>{await server.close();await window.happyDOM.close()});
const owner='1'.repeat(32),source='2'.repeat(64),raw='3'.repeat(64),sha='4'.repeat(64),parser='isolated-pil-race-v1';
const account={id:'5'.repeat(32),currency:'USD',label:'Isolated synthetic account'};
const security={catalog:'6'.repeat(32),instrument:'7'.repeat(32),listing:'8'.repeat(32),symbol:'SYN_PIL_RACE',currency:'USD',venue:'XNAS',timezone:'America/New_York'};
const fee={stable_id:'9'.repeat(64),account:'U_SYN_RACE',source_type:'Other Fees',date_time_text:'20260909;120000',money:{amount:'0.25',currency:'USD'},conid:null,symbol:null,description:'isolated synthetic fee'};
const pil={...fee,stable_id:'a'.repeat(64),source_type:'Payment In Lieu Of Dividends',money:{amount:'12.5',currency:'USD'},conid:'SYN_CONID',symbol:security.symbol,description:'isolated synthetic PIL'};
const parsed={raw_id:raw,raw_sha256:sha,parsed_sha256:'b'.repeat(64),parser_version:parser,source:{account:'U_SYN_RACE',fees:[fee],dividends:[pil]}};
const marker=kind=>({owner,source,preview:{token:(kind==='fee'?'c':'d').repeat(32),provenance:{raw_id:raw,raw_sha256:sha,parser_version:parser,kind,record:kind==='fee'?fee:pil,mapping:{account:account.id,offset_minutes:0,boundary:'internal',security:kind==='fee'?null:security,evidence:'Human checked isolated synthetic source'},effective_ms:1788955200000},before_cash:'1000',projected_cash:kind==='fee'?'1000.25':'1012.5'}});
function button(c,label){const b=[...c.querySelectorAll('button')].find(e=>e.textContent===label);assert.ok(b,label);return b}
async function input(c,label,value){const e=c.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);await act(async()=>{const proto=e.tagName==='SELECT'?window.HTMLSelectElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(e,value);e.dispatchEvent(new window.Event(e.tagName==='SELECT'?'change':'input',{bubbles:true}));await new Promise(r=>setTimeout(r,0))})}
for(const kind of ['fee','payment_in_lieu'])test(`${kind} existing preview cannot confirm over an arriving foreign-kind checkpoint`,async()=>{
 const foreign=marker(kind==='fee'?'payment_in_lieu':'fee'),calls=[],writes=[];let pending=null;
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);
 const label=t=>kind==='fee'?t:t.replaceAll('费用','PIL补偿');
 const channel=()=>({owner,accounts:[account],securities:[security],pendingRecovery:pending,checkpoint:{ready:true,write:async value=>{writes.push(structuredClone(value));pending=value}},request:async op=>{calls.push(structuredClone(op));if(op.action==='broker_economic_preview')return{broker_economic_preview:{...marker(kind).preview,provenance:{...marker(kind).preview.provenance,mapping:op.mapping}}};throw Error('Financial confirm must not be invoked')} });
 const render=()=>root.render(h(BrokerMonthEconomicSource,{parsed,source,kind,channel:channel()}));
 try{
  await act(async()=>render());await input(c,label('月档费用记录'),kind==='fee'?fee.stable_id:pil.stable_id);await input(c,label('月档费用本地账户'),account.id);await input(c,label('月档费用UTC偏移分钟'),'0');if(kind==='payment_in_lieu')await input(c,label('月档费用证券'),security.listing);await input(c,label('月档费用映射依据'),'Human checked isolated synthetic source');
  await act(async()=>{button(c,label('预览这条费用事件')).click();await new Promise(r=>setTimeout(r,0))});
  await act(async()=>c.querySelector(`[aria-label="${label('确认月档费用事件')}"]`).click());
  assert.equal(button(c,label('确认这条费用事件')).disabled,false,'preview was actionable before competition');
  pending=structuredClone(foreign);await act(async()=>render());
  assert.equal(button(c,label('确认这条费用事件')).disabled,true,'foreign pending token must withdraw existing confirmation');
  assert.deepEqual(pending,foreign);assert.deepEqual(writes,[]);assert.equal(calls.filter(op=>op.action==='broker_economic_confirm').length,0);
 }finally{await act(async()=>root.unmount());c.remove()}
});
test('checkpoint reload changing the sealed token rejects an earlier write even with current CAS revision',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c),durable={revision:0,pending:null},calls=[];let api;
 const client={scope:'isolated-original-lease',economicRequest:async op=>{calls.push(structuredClone(op));if(op.action==='save_economic_pending'){assert.equal(op.expected_revision,durable.revision);durable.revision++;durable.pending=structuredClone(op.pending)}return{owner,revision:durable.revision,pending:structuredClone(durable.pending)}}};
 function App(){api=useEconomicPendingCheckpoint(client,owner,true);return h('output',null,api.ready?'ready':'blocked')}
 try{
  await act(async()=>{root.render(h(App));await new Promise(r=>setTimeout(r,0))});const issuedWrite=api.write;
  durable.revision=1;durable.pending=marker('payment_in_lieu');await act(async()=>{await api.reload()});
  let error;await act(async()=>{try{await issuedWrite(marker('fee'))}catch(e){error=e}});
  assert.ok(error,'updated revision alone cannot authorize replacing another sealed token');assert.deepEqual(durable,{revision:1,pending:marker('payment_in_lieu')});assert.equal(calls.filter(op=>op.action==='save_economic_pending').length,0);
  await act(async()=>{await api.reload()});error=null;await act(async()=>{try{await api.write(marker('fee'))}catch(e){error=e}});assert.ok(error,'even a fresh writer cannot replace an existing different marker');
  await act(async()=>{await api.reload()});error=null;await act(async()=>{try{await issuedWrite(null)}catch(e){error=e}});assert.ok(error,'stale clear cannot erase the marker revealed by reload');assert.deepEqual(durable,{revision:1,pending:marker('payment_in_lieu')});assert.equal(calls.filter(op=>op.action==='save_economic_pending').length,0);
 }finally{await act(async()=>root.unmount());c.remove()}
});
test('late PIL receipt for an old token cannot clear a newly arrived same-kind marker',async()=>{
 const kind='payment_in_lieu',original=marker(kind),foreign=structuredClone(original);foreign.preview.token='e'.repeat(32);
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);let pending=null,release;const writes=[],calls=[],committed=[];
 const channel=()=>({owner,accounts:[account],securities:[security],pendingRecovery:pending,checkpoint:{ready:true,write:async value=>{writes.push(structuredClone(value));pending=value}},onCommitted:async r=>committed.push(r),request:async op=>{calls.push(op);if(op.action==='broker_economic_preview')return{broker_economic_preview:original.preview};if(op.action==='broker_economic_confirm')throw Error('whole response lost');if(op.action==='broker_economic_receipt')return new Promise(resolve=>{release=()=>resolve({broker_economic_receipt:{event_id:original.preview.token,provenance:original.preview.provenance}})});throw Error('unexpected action')}});
 const render=()=>root.render(h(BrokerMonthEconomicSource,{parsed,source,kind,channel:channel()}));
 try{
  await act(async()=>render());await input(c,'月档PIL补偿记录',pil.stable_id);await input(c,'月档PIL补偿本地账户',account.id);await input(c,'月档PIL补偿UTC偏移分钟','0');await input(c,'月档PIL补偿证券',security.listing);await input(c,'月档PIL补偿映射依据','Human checked isolated synthetic source');
  await act(async()=>{button(c,'预览这条PIL补偿事件').click();await new Promise(r=>setTimeout(r,0))});await act(async()=>c.querySelector('[aria-label="确认月档PIL补偿事件"]').click());await act(async()=>{button(c,'确认这条PIL补偿事件').click();await new Promise(r=>setTimeout(r,0))});
  assert.deepEqual(pending,original);await act(async()=>{render();button(c,'核对本次PIL补偿回执').click();await new Promise(r=>setTimeout(r,0))});assert.ok(release);
  pending=structuredClone(foreign);await act(async()=>render());await act(async()=>{release();await new Promise(r=>setTimeout(r,0))});
  assert.deepEqual(pending,foreign);assert.equal(writes.filter(v=>v===null).length,0);assert.equal(committed.length,0);assert.equal(calls.filter(o=>o.action==='broker_economic_confirm').length,1);
 }finally{release?.();await act(async()=>root.unmount());c.remove()}
});
