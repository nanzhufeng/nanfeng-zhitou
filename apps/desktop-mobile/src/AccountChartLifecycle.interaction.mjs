import assert from 'node:assert/strict';
import {after,test,mock} from 'node:test';
import {Window} from 'happy-dom';import {createServer} from 'vite';
const window=new Window({settings:{enableJavaScriptEvaluation:false}});
for(const k of ['window','document','HTMLElement','Event','MouseEvent','Node'])globalThis[k]=k==='window'?window:window[k];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {AccountPerformancePanel}=await server.ssrLoadModule('/src/AccountPerformancePanel.tsx');
after(async()=>{mock.timers.reset();await server.close();await window.happyDOM.close()});
const base=Date.UTC(2026,0,1),day=86400000;
const source=(account='A',offset=0)=>({account,currency:'CNY',from_ms:base+offset,points:[1,2].map(n=>({at_ms:base+offset+n*day,source:account+n,net_assets:'100',profit:'1',twr:{status:'certified',interval:{lower:'0.01',upper:'0.01'}},mwr_period:{lower:'0.01',upper:'0.01'},mwr_annualized:{status:{status:'unique'}},external_flows:[],issues:[]}))});
async function fixture(run){
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node),changes=[];
 let props={performance:source(),masked:false,method:'时间加权',metric:'收益率',onMethod(){},onMetric(){},onChartReading:v=>changes.push(v)};
 const update=async patch=>{props={...props,...patch};await act(async()=>root.render(h(AccountPerformancePanel,props)))};
 const chart=()=>{const c=node.querySelector('.analysis-return-chart');if(c)c.getBoundingClientRect=()=>({left:0,top:0,width:600,height:246});return c};
 mock.timers.enable({apis:['setTimeout']});
 try{await update({});await run({node,update,chart,changes,tick:()=>act(async()=>mock.timers.tick(360))})}finally{mock.timers.reset();await act(async()=>root.unmount());node.remove()}
}
const pointer=async(node,type,x=578,y=20)=>act(async()=>node.dispatchEvent(new window.PointerEvent(type,{bubbles:true,clientX:x,clientY:y,pointerType:'touch',pointerId:1,isPrimary:true,button:0})));
test('stable chart hold reads the actual date; scroll and pointercancel do not',async()=>fixture(async({chart,changes,tick})=>{
 await pointer(chart(),'pointerdown');await tick();
 assert.equal(chart().closest(".analysis-plot-wrap").querySelector('[role="status"] strong').textContent,'2026-01-03');
 assert.deepEqual(changes,[]);
 await pointer(chart(),'pointerup');assert.deepEqual(changes,[{cursor_ms:base+2*day}]);changes.length=0;
 await pointer(chart(),'pointerdown');await pointer(chart(),'pointermove',578,40);await tick();assert.deepEqual(changes,[]);
 await pointer(chart(),'pointerdown');await pointer(chart(),'pointercancel');await tick();assert.deepEqual(changes,[]);
}));
test('a tap with small diagonal movement still opens the same-date reading',async()=>fixture(async({node,chart,changes})=>{
 const c=chart();
 await pointer(c,'pointerdown',440,60);
 await pointer(c,'pointermove',446,66);
 await pointer(c,'pointerup',446,66);
 assert.deepEqual(changes,[{cursor_ms:base+day}]);
 assert.equal(node.querySelector('[role="status"] strong').textContent,'2026-01-02');
}));
test('date axis scrubs and capture transfer from a child keeps the gesture active',async()=>fixture(async({node,chart,changes})=>{
 const axis=node.querySelector('.analysis-chart-axis span');
 const surface=chart().closest('.analysis-chart-hit-area');
 await pointer(axis,'pointerdown',134,260);
 await pointer(axis,'pointermove',320,261);
 await pointer(axis,'lostpointercapture',320,261);
 await pointer(surface,'pointerup',578,261);
 assert.deepEqual(changes,[{cursor_ms:base+2*day}]);
 assert.equal(node.querySelector('[role="status"] strong').textContent,'2026-01-03');
}));
test('the date slider previews locally, restores on cancel and commits once on release',async()=>fixture(async({node,changes})=>{
 const slider=node.querySelector('[aria-label="收益曲线日期"]');
 const slide=async value=>act(async()=>{
  slider.value=String(value);
  slider.dispatchEvent(new Event('input',{bubbles:true}));
 });
 const read=()=>node.querySelector('[role="status"] strong')?.textContent;
 await pointer(slider,'pointerdown');await slide(0);
 await act(async()=>new Promise(resolve=>window.requestAnimationFrame(()=>resolve())));
 assert.equal(read(),'2026-01-02');assert.deepEqual(changes,[]);
 await pointer(slider,'pointercancel');
 assert.equal(read(),undefined);assert.equal(slider.value,'1');assert.deepEqual(changes,[]);
 await pointer(slider,'pointerdown');await slide(0);await pointer(slider,'pointerup');
 assert.equal(read(),'2026-01-02');assert.deepEqual(changes,[{cursor_ms:base+day}]);
 await slide(1);
 assert.deepEqual(changes,[{cursor_ms:base+day},{cursor_ms:base+2*day}]);
}));
test('replacement source cancels old chart hold and new gestures read new dates',async()=>fixture(async({chart,changes,update,tick})=>{
 await pointer(chart(),'pointerdown');await update({performance:source('B',10*day)});await tick();assert.deepEqual(changes,[]);
 await pointer(chart(),'pointerdown');await pointer(chart(),'pointerup');await tick();assert.deepEqual(changes,[{cursor_ms:base+12*day}]);
}));
test('privacy and collapse cancel pending chart capture',async()=>fixture(async({node,chart,changes,update,tick})=>{
 await pointer(chart(),'pointerdown');await update({masked:true});await tick();assert.deepEqual(changes,[]);
 await update({masked:false});await pointer(chart(),'pointerdown');await act(async()=>node.querySelector('.analysis-curve-collapse').click());await update({chartReading:{expanded:false}});await tick();assert.deepEqual(changes,[{expanded:false}]);assert.equal(chart(),null);
}));
test('method and metric changes cancel the previous touch context',async()=>fixture(async({chart,changes,update,tick})=>{
 await pointer(chart(),'pointerdown');await update({method:'资金加权'});await tick();assert.deepEqual(changes,[]);
 await pointer(chart(),'pointerdown');await update({metric:'收益额'});await tick();assert.deepEqual(changes,[]);
}));

test('ordinary reading rerenders keep active dragging and equivalent benchmark choices stable',async()=>fixture(async({chart,changes,update,tick})=>{
 await update({benchmarkChoices:['sp500']});await pointer(chart(),'pointerdown');await tick();
 assert.equal(changes.length,0);
 await update({benchmarkChoices:['sp500'],performance:source()});await pointer(chart(),'pointermove',62,20);
 await act(async()=>new Promise(resolve=>window.requestAnimationFrame(()=>resolve())));
 assert.equal(chart().closest(".analysis-plot-wrap").querySelector('[role="status"] strong').textContent,'2026-01-02');
 assert.equal(changes.length,0);
 await pointer(chart(),'pointerup',62,20);await pointer(chart(),'pointermove',578,20);
 assert.deepEqual(changes,[{cursor_ms:base+day}]);
}));
test('a changed benchmark selection cancels a pending hold',async()=>fixture(async({chart,changes,update,tick})=>{
 await update({benchmarkChoices:['sp500']});await pointer(chart(),'pointerdown');await update({benchmarkChoices:['ndx']});await tick();assert.deepEqual(changes,[]);
}));
test('source invalidation releases an active browser capture and blocks stale moves',async()=>fixture(async({chart,changes,update,tick})=>{
 const c=chart(),surface=c.closest('.analysis-chart-hit-area'),released=[];let held=false;surface.setPointerCapture=()=>{held=true};surface.hasPointerCapture=()=>held;surface.releasePointerCapture=id=>{held=false;released.push(id)};
 await pointer(c,'pointerdown');await tick();assert.equal(changes.length,0);
 await update({performance:source('B',10*day)});assert.deepEqual(released,[1]);await pointer(chart(),'pointermove',62,20);assert.equal(changes.length,0);
}));
