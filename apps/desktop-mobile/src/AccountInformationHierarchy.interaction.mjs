import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const key of ['window','document','HTMLElement','Event','MouseEvent','Node'])globalThis[key]=key==='window'?window:window[key];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {AccountReturnCalendar}=await server.ssrLoadModule('/src/AccountReturnCalendar.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const day=Date.UTC(2026,0,5),fingerprint='a'.repeat(64);
const event={order_id:'order-one',group_id:'fund-one',account:'channel-one',channel:'同一渠道',symbol:'同一基金',currency:'CNY',kind:'期初持仓',lifecycle:'confirmed',order_date_ms:day-2*86400000,confirmation_date_ms:day,nav_date_ms:day,disclosure_date_ms:day+86400000,collected_ms:day+2*86400000,evidence_fingerprint:fingerprint};
const cell={key:'2026-01',bucket_from_ms:Date.UTC(2026,0,1),bucket_to_ms:Date.UTC(2026,0,31),from_ms:day-2*86400000,to_ms:day,profit:'256',twr:null,mwr:null,principal:null,source_dates:[day],partial:true,issues:[],contributions:[],fx_split:{native_change_at_closing_rate:'16',fx_change:'100',issue:null}};
const value={account:'a',currency:'CNY',days:[],weeks:[],months:[cell],years:[],stage:[],events:['order','confirmation','nav','disclosure','collection'].map((date_role,n)=>({...event,id:'event-'+n,date_role,at_ms:day}))};
test('one order has one compact entry and all its dates remain in its detail',async()=>{
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node);
 try{
  await act(async()=>root.render(h(AccountReturnCalendar,{value,method:'时间加权',masked:false,reading:{granularity:'月',year:2026,selected:'月:2026-01'},onReading:()=>{},onDetails:()=>{}})));
  const orders=node.querySelector('[aria-label="所选期间订单事件"]');assert.ok(orders);assert.equal(orders.tagName,'DETAILS','orders are secondary to the selected return');assert.equal(orders.open,false);
  const entries=orders.querySelectorAll('[aria-label="订单详情"]');assert.equal(entries.length,1,'five lifecycle dates must not become five order cards');
  await act(async()=>orders.querySelector('summary').click());await act(async()=>entries[0].querySelector('summary').click());
  for(const label of ['订单发生日','确认日','净值归属日','披露日','采集日'])assert.ok(entries[0].textContent.includes(label),label);
  assert.ok(entries[0].textContent.includes('2026-01-07'),'collection date remains reachable');assert.ok(entries[0].textContent.includes(fingerprint),'original source fingerprints remain reachable');
  assert.equal(node.querySelector('[aria-label="收益明细"]'),null);
  assert.doesNotMatch(node.querySelector('.analysis-calendar-grid').textContent,/部分日期|订单/);
  assert.doesNotMatch(node.querySelector('.analysis-calendar').textContent,/计算方法/);
 }finally{await act(async()=>root.unmount());node.remove()}
});
