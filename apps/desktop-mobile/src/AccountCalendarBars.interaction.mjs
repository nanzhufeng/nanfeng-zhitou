import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';

const browser=new Window({settings:{enableJavaScriptEvaluation:false}});
for(const key of ['window','document','HTMLElement','Event','Node'])globalThis[key]=key==='window'?browser:browser[key];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act,useState}=await import('react');
const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,ws:false,hmr:false},appType:'custom'});
const {AccountReturnCalendar}=await server.ssrLoadModule('/src/AccountReturnCalendar.tsx');
after(async()=>{await server.close();await browser.happyDOM.close()});

const value={currency:'USD',months:[],weeks:[],years:[],stage:[],days:[
 ['2026-10-01','1000','0.01'],['2026-10-02','-1500','-0.02'],['2026-10-05','0','0'],
].map(([key,profit,lower])=>({key,from_ms:Date.parse(key),to_ms:Date.parse(key),profit,twr:{lower},issues:[]}))};

async function fixture(run){
 const host=document.createElement('div');
 document.body.append(host);
 const root=createRoot(host);
 const commits=[];
 let ticks=0,setMask;
 browser.NanfengSkinHaptics={tick:()=>{ticks++}};
 function App(){
  const [reading,setReading]=useState({display:'柱状图',month:'2026-10',metric:'收益额',selected:'日:2026-10-01'});
  const [masked,setMasked]=useState(false);
  setMask=setMasked;
  return h(AccountReturnCalendar,{value,reading,masked,method:'时间加权',onDetails:()=>assert.fail('Selecting a column must not open detail navigation'),
   onReading:next=>{commits.push(next);setReading(next)}});
 }
 try{
  await act(async()=>root.render(h(App)));
  const plot=host.querySelector('.analysis-calendar-bars');
  const bars=[...plot.querySelectorAll('button[data-date]')];
  plot.getBoundingClientRect=()=>({left:40,right:40+bars.length*10,width:bars.length*10});
  bars.forEach((bar,i)=>{bar.getBoundingClientRect=()=>({left:40+i*10,right:50+i*10,width:10})});
  await run({host,plot,bars,commits,ticks:()=>ticks,mask:()=>act(async()=>setMask(true))});
 }finally{await act(async()=>root.unmount());delete browser.NanfengSkinHaptics;host.remove()}
}

test('the calendar axis switches from account currency amounts to percentages and masks the scale',async()=>{
 await fixture(async({host,mask,ticks})=>{
  const axis=()=>host.querySelector('[aria-label="收益纵轴"]');
  assert.match(axis()?.textContent??'',/USD/);
  assert.match(axis().textContent,/2,000/);
  await act(async()=>host.querySelector('button[aria-label="收益率"]').click());
  assert.match(axis().textContent,/2%/);
  assert.doesNotMatch(axis().textContent,/USD|2,000/);
  await mask();
  assert.doesNotMatch(axis().textContent,/\d/);
  assert.equal(ticks(),0);
 });
});

test('drag previews and ticks once per changed column, then commits only the final selection',async()=>{
 await fixture(async({host,plot,bars,commits,ticks})=>{
  const read=()=>host.querySelector('[aria-label="所选日收益"]').textContent;
  const gesture=(node,type,x,y=20)=>act(async()=>node.dispatchEvent(new browser.PointerEvent(type,
   {bubbles:true,pointerType:'touch',pointerId:1,isPrimary:true,button:0,clientX:x,clientY:y})));
  assert.match(read(),/2026-10-01/);
  await gesture(bars[0],'pointerdown',45);
  await gesture(plot,'pointermove',55);
  assert.match(read(),/2026-10-02.*-1500\.00/);
  assert.equal(bars[1].getAttribute('aria-pressed'),'true');
  assert.equal(ticks(),1);
  assert.equal(commits.length,0);
  await gesture(plot,'pointermove',57);
  assert.equal(ticks(),1);
  await gesture(plot,'pointermove',65);
  assert.match(read(),/2026-10-05.*0\.00/);
  assert.equal(ticks(),2);
  await gesture(plot,'pointerup',65);
  assert.deepEqual(commits.map(x=>x.selected),['日:2026-10-05']);
  assert.equal(ticks(),2);

  await gesture(bars[2],'pointerdown',65);
  await gesture(plot,'pointermove',64,36);
  await gesture(plot,'pointercancel',64,36);
  assert.match(read(),/2026-10-05/);
  assert.equal(ticks(),2);

  await gesture(bars[2],'pointerdown',65);
  await gesture(plot,'pointermove',55);
  assert.match(read(),/2026-10-02/);
  await gesture(plot,'pointercancel',55);
  assert.match(read(),/2026-10-05/);
  assert.equal(commits.length,1);
  assert.equal(ticks(),3);

  await act(async()=>bars[0].click());
  await act(async()=>bars[0].click());
  assert.match(read(),/2026-10-01/);
  assert.equal(ticks(),4);
  assert.deepEqual(commits.map(x=>x.selected),['日:2026-10-05','日:2026-10-01']);
 });
});
