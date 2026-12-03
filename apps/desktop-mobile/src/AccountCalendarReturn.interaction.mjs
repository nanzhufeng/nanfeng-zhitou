import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {readFileSync} from 'node:fs';
import {Window} from 'happy-dom';import {createServer} from 'vite';
const window=new Window({settings:{enableJavaScriptEvaluation:false}});
for(const k of ['window','document','HTMLElement','Event','MouseEvent','Node'])globalThis[k]=k==='window'?window:window[k];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {FundAccountAnalysis}=await server.ssrLoadModule('/src/AccountAnalysisWorkspace.tsx');
const {AssetDisplaySession}=await server.ssrLoadModule('/src/AssetDisplaySession.tsx');
const d=JSON.parse(readFileSync('../../.runtime/account-analysis-implementation-20261105/thread43/native-complete-report.json','utf8'));
after(async()=>{await server.close();await window.happyDOM.close()});
async function openDay(node,date){
 const tile=node.querySelector(`[data-date="${date}"]`);assert.ok(tile);
 await act(async()=>{
  tile.dispatchEvent(new window.PointerEvent('pointerdown',{bubbles:true,clientX:5,clientY:5,pointerType:'touch'}));
  await new Promise(resolve=>setTimeout(resolve,470));
  tile.dispatchEvent(new window.PointerEvent('pointerup',{bubbles:true,clientX:5,clientY:5,pointerType:'touch'}));
 });
}
for(const originalPeriod of ['全部','自定义'])for(const nativeBack of [false,true])test(`calendar day contributions returns to ${originalPeriod} via ${nativeBack?'system back':'header'}`,async()=>{
 const node=document.createElement('div');node.className='asset-visual-page';document.body.append(node);const root=createRoot(node),cache=new Map(),calls=[];
 const account=d.formal_series_accounts.map(a=>a.id).sort().join(':'),key='analysis:fund:calendar-return:'+account+':channel:"":reading';
 cache.set(key,{tab:'收益情况',period:'全部',from:'',to:'',filter:{sign:'all',category:'',search:'',sort:'profit_desc'},selected:'',scroll:412,scrollByTab:{收益情况:412},benchmarks:[],calendar:{granularity:'日',month:'2026-09',selected:'日:2026-09-29',detailsOpen:true}});
 if(originalPeriod==='自定义')Object.assign(cache.get(key),{period:'自定义',from:'2026-09-30',to:'2026-09-30'});
 const original=structuredClone(cache.get(key));
 const request=async op=>{calls.push([op.from_date,op.to_date]);assert.equal(op.action,'fund_ledger_account_analysis');assert.equal(op.summary.fingerprint,d.formal_series_summary.fingerprint);assert.deepEqual(op.accounts,d.formal_series_accounts.map(a=>a.id).sort());assert.deepEqual(op.benchmark_histories,[]);const v=op.from_date===null&&op.to_date===null?d.formal_series_report:op.from_date===op.to_date?d.formal_series_days[op.to_date]:null;assert.ok(v,'must use exact Native range receipt');return {fund_account_analysis:v}};
 const render=()=>root.render(h(AssetDisplaySession.Provider,{value:cache},h(FundAccountAnalysis,{scope:'calendar-return',account,accounts:d.formal_series_accounts,ledgerSummary:d.formal_series_summary,request,masked:false,onBack:()=>assert.fail('must return within analysis')})));
 const click=async el=>{assert.ok(el);await act(async()=>el.click())};
 try{await act(async()=>render());await openDay(node,'2026-09-29');
  assert.equal(cache.get(key).period,'自定义');assert.equal(cache.get(key).from,'2026-09-29');assert.equal(cache.get(key).to,'2026-09-29');
  if(nativeBack)await act(async()=>window.dispatchEvent(new Event('nanfeng:android-back',{cancelable:true})));else await click(node.querySelector('[aria-label="返回收益日历"]'));
  const restored=cache.get(key);for(const k of ['period','from','to','calendar','scrollByTab'])assert.deepEqual(restored[k],original[k],k+' restored');
  assert.equal(restored.selected,'');assert.equal(restored.tab,'收益情况');assert.equal(node.scrollTop,412);assert.deepEqual(calls.at(-1),originalPeriod==='全部'?[null,null]:['2026-09-30','2026-09-30']);
 }finally{await act(async()=>root.unmount());node.remove()}
});
for(const delayed of [false,true])test(`calendar holding ${delayed?'late':'failed'} read can return without losing the source range`,async()=>{
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node),cache=new Map();let release;
 const account=d.formal_series_accounts.map(a=>a.id).sort().join(':'),key='analysis:fund:calendar-failure:'+account+':channel:"":reading';
 cache.set(key,{tab:'收益情况',period:'全部',from:'',to:'',filter:{sign:'all',category:'',search:'',sort:'profit_desc'},selected:'',scroll:0,benchmarks:[],calendar:{selected:'日:2026-09-29',detailsOpen:true}});
 const request=async op=>{if(op.from_date===null)return {fund_account_analysis:d.formal_series_report};if(delayed)return new Promise(r=>release=r);throw Error('controlled unavailable day receipt')};
 try{await act(async()=>root.render(h(AssetDisplaySession.Provider,{value:cache},h(FundAccountAnalysis,{scope:'calendar-failure',account,accounts:d.formal_series_accounts,ledgerSummary:d.formal_series_summary,request,masked:false,onBack:()=>assert.fail('must stay in calendar')}))));
  await openDay(node,'2026-09-29');const back=node.querySelector('[aria-label="返回收益日历"]');assert.ok(back,'day failure/pending must retain return to calendar');
  await act(async()=>back.click());assert.equal(cache.get(key).period,'全部');assert.equal(node.querySelector('[data-date="2026-09-29"]').getAttribute('aria-pressed'),'true');
  if(delayed){await act(async()=>release({fund_account_analysis:d.formal_series_days['2026-09-29']}));assert.equal(cache.get(key).period,'全部');assert.equal(node.querySelector('[data-date="2026-09-29"]').getAttribute('aria-pressed'),'true')}
 }finally{await act(async()=>root.unmount());node.remove()}
});

test('reopening account analysis starts on day after reading the monthly calendar',async()=>{
 const node=document.createElement('div');document.body.append(node);
 const root=createRoot(node),cache=new Map();
 const accounts=d.formal_series_accounts,account=accounts.map(a=>a.id).sort().join(':');
 const request=async()=>({fund_account_analysis:d.formal_series_report});
 const render=()=>root.render(h(AssetDisplaySession.Provider,{value:cache},h(FundAccountAnalysis,{
  scope:'calendar-entry',account,accounts,ledgerSummary:d.formal_series_summary,masked:false,request,onBack:()=>{},
 })));
 const cycle=()=>node.querySelector('[aria-label="收益日历周期"]');
 const selected=()=>cycle().querySelector('[aria-pressed="true"]').textContent;
 try{
  await act(async()=>render());assert.equal(selected(),'日');
  await act(async()=>[...cycle().querySelectorAll('button')].find(b=>b.textContent==='月').click());
  assert.equal(selected(),'月');
  await act(async()=>root.render(null));await act(async()=>render());
  assert.equal(selected(),'日');
 }finally{await act(async()=>root.unmount());node.remove()}
});

test('calendar stage opens a date range and reads the chosen interval in place',async()=>{
 const node=document.createElement('div');document.body.append(node);
 const root=createRoot(node),cache=new Map(),calls=[];
 const accounts=d.formal_series_accounts,account=accounts.map(a=>a.id).sort().join(':');
 const from='2026-09-29',to='2026-09-30';
 const request=async op=>{
  calls.push([op.from_date,op.to_date]);
  return {fund_account_analysis:op.from_date===from&&op.to_date===to?{...d.formal_series_report,calendar:{...d.formal_series_report.calendar,
   stage:[{...d.formal_series_report.calendar.stage[0],from_ms:Date.parse(from),to_ms:Date.parse(to),profit:'42',source_profit_display:null}],
  }}:d.formal_series_report};
 };
 try{
  await act(async()=>root.render(h(AssetDisplaySession.Provider,{value:cache},h(FundAccountAnalysis,{
   scope:'calendar-stage-range',account,accounts,ledgerSummary:d.formal_series_summary,masked:false,request,onBack(){},
  }))));
  await act(async()=>[...node.querySelectorAll('[aria-label="收益日历周期"] button')].find(b=>b.textContent==='阶段').click());
  const opener=node.querySelector('[aria-label="选择收益日历阶段范围"]');
  assert.ok(opener&&!opener.disabled);
  await act(async()=>opener.click());
  const dialog=node.querySelector('[aria-label="收益日历阶段范围"]');
  for(const [name,value] of [['阶段开始日期',from],['阶段结束日期',to]]){
   const input=dialog.querySelector(`[aria-label="${name}"]`);
   await act(async()=>{Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(input,value);input.dispatchEvent(new Event('input',{bubbles:true}));input.dispatchEvent(new Event('change',{bubbles:true}));});
  }
  await act(async()=>dialog.querySelector('button[type="submit"]').click());
  assert.deepEqual(calls.at(-1),[from,to]);
  assert.equal(node.querySelector('[aria-label="收益日历周期"] [aria-pressed="true"]').textContent,'阶段');
  assert.equal(opener.textContent,`${from} — ${to}`);
  assert.match(node.querySelector('.analysis-calendar-total').textContent,/42\.00/);
 }finally{await act(async()=>root.unmount());node.remove()}
});
