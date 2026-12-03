import assert from 'node:assert/strict';
import {after,test,mock} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({settings:{enableJavaScriptEvaluation:false}});
for(const key of ['window','document','HTMLElement','Event','MouseEvent','Node'])globalThis[key]=key==='window'?window:window[key];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {AccountReturnCalendar}=await server.ssrLoadModule('/src/AccountReturnCalendar.tsx');
after(async()=>{mock.timers.reset();await server.close();await window.happyDOM.close()});
const at=Date.UTC(2026,1,3);
const cell={key:'2026-02-03',bucket_from_ms:at,bucket_to_ms:at,from_ms:at,to_ms:at,profit:'0',twr:null,mwr:null,principal:null,source_dates:[at],partial:false,issues:[],contributions:[]};
const source=()=>({account:'A',currency:'CNY',days:[cell],weeks:[],months:[],years:[],stage:[]});
async function fixture(run){
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node);
 let props={value:source(),masked:false,method:'时间加权',reading:{},onDetails:()=>{}};
 const render=()=>root.render(h(AccountReturnCalendar,{...props,onReading:reading=>{props={...props,reading};render()}}));
 const update=async patch=>{props={...props,...patch};await act(async()=>render())};
 const details=[];props.onDetails=c=>details.push(c);mock.timers.enable({apis:['setTimeout']});
 try{await update({});await run({node,update,details,props:()=>props,tick:()=>act(async()=>mock.timers.tick(460))})}finally{mock.timers.reset();await act(async()=>root.unmount());node.remove()}
}
const pointer=async(node,type,x=4,y=4)=>act(async()=>node.dispatchEvent(new window.PointerEvent(type,{bubbles:true,clientX:x,clientY:y,pointerType:'touch'})));
test('a stable touch hold opens the actual zero-profit day once',async()=>fixture(async({node,details,tick})=>{
 const tile=node.querySelector('[data-date="2026-02-03"]');await pointer(tile,'pointerdown');await tick();await pointer(tile,'pointerup');assert.deepEqual(details,[cell]);
}));
test('scroll movement and pointer cancellation discard pending calendar details',async()=>fixture(async({node,details,tick})=>{
 const tile=node.querySelector('[data-date="2026-02-03"]');await pointer(tile,'pointerdown');await pointer(tile,'pointermove',4,20);await tick();assert.deepEqual(details,[]);
 await pointer(tile,'pointerdown');await pointer(tile,'pointercancel');await tick();assert.deepEqual(details,[]);
}));
test('source replacement during a touch hold cannot open an old private day',async()=>fixture(async({node,update,details,tick})=>{
 await pointer(node.querySelector('[data-date="2026-02-03"]'),'pointerdown');await update({value:{...source(),account:'B',days:[{...cell,profit:'9'}]}});await tick();assert.deepEqual(details,[],'old source callback must be invalidated');
 await pointer(node.querySelector('[data-date="2026-02-03"]'),'pointerdown');await tick();assert.equal(details.length,1);assert.equal(details[0].profit,'9','a new gesture uses only the replacement source');
}));
test('privacy and calendar collapse cancel a pending touch hold',async()=>fixture(async({node,update,details,tick,props})=>{
 await pointer(node.querySelector('[data-date="2026-02-03"]'),'pointerdown');await update({masked:true});await tick();assert.deepEqual(details,[],'privacy change must invalidate the old gesture');
 await update({masked:false});await pointer(node.querySelector('[data-date="2026-02-03"]'),'pointerdown');await update({reading:{...props().reading,expanded:false}});await tick();assert.deepEqual(details,[],'collapsed reader must not open a day behind the user');
}));

test('monthly-only data starts on day without attributing the monthly amount to a day',async()=>fixture(async({node,update})=>{
 const monthly={...cell,key:'2026-02',profit:'5'};
 await update({value:{...source(),days:[],months:[monthly]}});
 const cycle=node.querySelector('[aria-label="收益日历周期"]');
 assert.equal(cycle.querySelector('[aria-pressed="true"]').textContent,'日');
 assert.match(node.querySelector('[data-date="2026-02-03"]').getAttribute('aria-label'),/暂无可核对收益/);
 await act(async()=>[...cycle.querySelectorAll('button')].find(b=>b.textContent==='月').click());
 assert.match(node.querySelector('[data-date="2026-02"]').getAttribute('aria-label'),/5(?:\.00)? CNY/);
}));

test('monthly calendar keeps the date and omits absent amounts and source diagnostics',async()=>fixture(async({node,update})=>{
 const reconciliation='月报资产变动未与收益和资金流核平';
 const flow='出入金币种或类别尚需核对';
 const monthly={...cell,key:'2026-02',profit:null,issues:[reconciliation,...Array(15).fill(flow),'source_incomplete']};
 await update({value:{...source(),days:[],months:[monthly]},reading:{granularity:'月'}});
 const tile=node.querySelector('[data-date="2026-02"]');
 assert.ok(tile);assert.equal(tile.querySelector('strong').textContent,'');
 assert.doesNotMatch(node.querySelector('.analysis-calendar').textContent,/尚需核对|source_incomplete|计算方法|收益明细/);
 assert.equal(node.querySelector('.analysis-calendar-total'),null);
}));

test('a day without a return shows only its date even after the current month',async()=>fixture(async({node,update})=>{
 await update({reading:{month:'2099-11'}});
 const tile=node.querySelector('[data-date="2099-11-02"]');
 assert.ok(tile);
 assert.equal(tile.textContent,'2');
 assert.equal(tile.getAttribute('aria-label'),'2日');
}));

test('calendar switches to the available rate for week, month and year and omits recorded weekends from the daily grid',async()=>fixture(async({node,update})=>{
 const bounds=v=>({lower:v,upper:v});
 const period=(key,rate)=>({...cell,key,profit:null,twr:bounds(rate),mwr:null,principal:null});
 const value={...source(),days:[cell,{...cell,key:'2026-02-07',from_ms:Date.parse('2026-02-07'),to_ms:Date.parse('2026-02-07')}],
  weeks:[period('2026-02-02','0.04')],months:[period('2026-02','-0.08')],years:[period('2026','0')]};
 await update({value,method:'资金加权',reading:{month:'2026-02',metric:'收益额'}});
 assert.equal(node.querySelector('.analysis-calendar-grid').dataset.week,'business');
 assert.equal(node.querySelector('[data-date="2026-02-07"]'),null);
 for(const [label,key,text] of [['周','2026-02-02','4%'],['月','2026-02','-8%'],['年','2026','0%']]){
  const button=[...node.querySelectorAll('[aria-label="收益日历周期"] button')].find(b=>b.textContent===label);
  await act(async()=>button.click());
  assert.equal(node.querySelector(`[data-date="${key}"] strong`).textContent,text);
  assert.equal(node.querySelector('.analysis-calendar-basis').textContent,'时间加权收益率');
 }
}));
