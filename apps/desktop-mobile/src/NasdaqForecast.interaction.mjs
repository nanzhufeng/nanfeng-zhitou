import assert from 'node:assert/strict';import {readFileSync} from 'node:fs';import {test,after} from 'node:test';import {Window} from 'happy-dom';import {createServer} from 'vite';
const browser=new Window({url:'http://forecast.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const n of ['window','document','HTMLElement','Event','Node','MutationObserver'])globalThis[n]=n==='window'?browser:browser[n];globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});const {useNasdaqForecast}=await server.ssrLoadModule('/src/useNasdaqForecast.ts');after(async()=>{await server.close();await browser.happyDOM.close()});
const body=readFileSync(new URL('./fixtures/nasdaq-forecast-20261102/msft-earnings-forecast.json',import.meta.url),'utf8'),entry={id:'US:MSFT:USD:stock',name:'微软',symbol:'MSFT',venue:'US',currency:'USD',kind:'stock'};
function Harness(props){const v=useNasdaqForecast(props.namespace??'guest',props.entry??entry,props.active??true,props.allowed??true,props.read);return h('output',null,JSON.stringify(v));}
const create=()=>{const host=document.createElement('div');document.body.append(host);return {host,root:createRoot(host),value:()=>JSON.parse(host.textContent)}};
const tick=()=>new Promise(r=>setTimeout(r,5));
test('a real official receipt reaches the existing source consumer as nine exact preview rows, without a financial command',async()=>{
 const s=create(),calls=[];const read=async request=>{calls.push(request);return {body,fetchedMs:Date.now()}};
 try{await act(async()=>{s.root.render(h(Harness,{read}));await tick()});assert.equal(s.value().report.rows.length,9);assert.equal(s.value().report.rows[0].consensus,'19.71');assert.equal(s.value().report.currency,null);assert.equal(s.value().report.captureAllowed,false);assert.deepEqual(calls,[{action:'earningsForecast',symbol:'MSFT'}]);}finally{await act(async()=>s.root.unmount());s.host.remove()}
});
test('readonly restore and closed source surface make no request; switching owner rejects a late source reply',async()=>{
 const s=create();let finish;const calls=[],read=request=>{calls.push(request);return new Promise(r=>finish=r)};
 try{
  await act(async()=>{s.root.render(h(Harness,{read,allowed:false}));await tick()});assert.equal(calls.length,0);
  await act(async()=>{s.root.render(h(Harness,{read,active:false}));await tick()});assert.equal(calls.length,0);
  await act(async()=>{s.root.render(h(Harness,{read}));await tick()});assert.equal(calls.length,1);
  await act(async()=>{s.root.render(h(Harness,{read,namespace:'other-owner',entry:{...entry,id:'US:AAPL:USD:stock',symbol:'AAPL'}}));finish({body,fetchedMs:Date.now()});await tick()});assert.equal(s.value().report,null);assert.equal(s.value().error,'');assert.equal(calls.length,1);
 }finally{await act(async()=>s.root.unmount());s.host.remove()}
});
test('transport failure is visible and never becomes a zero EPS or a saved estimate',async()=>{
 const s=create(),read=async()=>{throw Error('network offline')};try{await act(async()=>{s.root.render(h(Harness,{read}));await tick()});assert.equal(s.value().report,null);assert.match(s.value().error,/重新打开数据详情/);assert.equal(s.value().loading,false);}finally{await act(async()=>s.root.unmount());s.host.remove()}
});
