import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';

const browser=new Window({settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const n of ['window','document','HTMLElement','Event','MouseEvent','Node'])globalThis[n]=n==='window'?browser:browser[n];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {BrokerAccountAnalysis}=await server.ssrLoadModule('/src/AccountAnalysisWorkspace.tsx');
const {AssetDisplaySession}=await server.ssrLoadModule('/src/AssetDisplaySession.tsx');
after(async()=>{await server.close();await browser.happyDOM.close()});
const pa='a'.repeat(64),paSource='b'.repeat(64),id='c'.repeat(64),sha='d'.repeat(64),stamp='e'.repeat(64);
const choiceKey=(scope,raw=pa)=>'flex:'+JSON.stringify([scope,'U1234567','local',raw,paSource]);
const archive={id,sha256:sha,account:'local',broker_account:'U1234567',from_date:'2026-10-01',to_date:'2026-10-02',version:1,name:'synthetic.xml',archived_ms:1};
const sources={source:stamp,records:[archive]};
const report=(flex=true)=>({version:'broker-account-analysis-v1',account:'U1234567',local_account:'local',selected_raw_id:pa,periods:[],rows:[],activity_history:[],from_date:'2026-10-01',to_date:'2026-10-02',snapshot:null,issues:[],performance:{account:'U1234567',currency:'USD',points:[{at_ms:Date.UTC(2026,9,2)}]},allocation:flex?{flex_source:{sha256:sha,date:'2026-10-02'},entries:[],dimensions:{}}:null});
async function fixture({saved=id,list=async()=>sources,analysis=async op=>({...report(op.action==='broker_flex_daily_analysis'),selected_raw_id:op.pa_id??op.id}),cache=new Map()}={}){
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host),ops=[];
 let currentScope='owner-A',raw=pa;
 cache.set(choiceKey(currentScope),saved);
 const request=async op=>{ops.push(op);if(op.action==='broker_flex_daily_sources')return {broker_flex_daily_sources:await list()};return {broker_activity_analysis:await analysis(op)}};
 const render=async(scope=currentScope,rawId=raw)=>{currentScope=scope;raw=rawId;await act(async()=>root.render(h(AssetDisplaySession.Provider,{value:cache},h(BrokerAccountAnalysis,{scope,account:'U1234567',daily:{localAccount:'local',endDate:'2026-10-02',periods:[]},rawId,source:paSource,request,initialTab:'个股盈亏',masked:false,onBack(){}}))));};
 await render();
 const analysisOps=()=>ops.filter(op=>op.action==='broker_daily_analysis'||op.action==='broker_flex_daily_analysis');
 return {host,ops,analysisOps,cache,render,async retry(){await act(async()=>{const button=[...host.querySelectorAll('[role=alert] button')].find(b=>b.textContent==='重试');assert.ok(button,'retry is available');button.click()})},async close(){await act(async()=>root.unmount());host.remove()}};
}
test('a restored Flex choice never reads another asset source while its list is unavailable; retry restores the same version',async()=>{
 let fail=true;const f=await fixture({list:async()=>{if(fail)throw Error('synthetic unavailable');return sources}});
 try{
  assert.equal(f.ops.filter(o=>o.action==='broker_daily_analysis').length,0,'must not silently read PA assets instead');
  assert.match(f.host.querySelector('[role=alert]')?.textContent??'',/来源/);
  assert.equal(f.host.querySelector('[aria-label="分享账户分析"]').disabled,true);
  fail=false;await f.retry();
  assert.equal(f.ops.filter(o=>o.action==='broker_flex_daily_analysis').at(-1)?.id,id);
  assert.equal(f.host.querySelector('[aria-label="分享账户分析"]').disabled,false);
  assert.equal(f.cache.get(choiceKey('owner-A')),id);
 }finally{await f.close()}
});
for(const [label,records] of [['missing',[]],['foreign local',[{...archive,account:'other'}]],['foreign broker',[{...archive,broker_account:'U7654321'}]]]){
 test(`a ${label} restored version remains selected and cannot fall back until explicitly changed`,async()=>{
  const f=await fixture({list:async()=>({...sources,records})});
  try{
   assert.equal(f.ops.filter(o=>o.action!=='broker_flex_daily_sources').length,0);
   assert.match(f.host.querySelector('[role=alert]').textContent,/所选资产来源不可用/);
   assert.equal(f.cache.get(choiceKey('owner-A')),id);
   const select=f.host.querySelector('[aria-label="日报资产来源"]');assert.equal(select.value,id);
   await act(async()=>{select.value='';select.dispatchEvent(new Event('change',{bubbles:true}))});
   assert.equal(f.analysisOps().at(-1)?.action,'broker_daily_analysis');
   assert.equal(f.analysisOps().at(-1)?.id,pa);
   assert.equal(f.cache.get(choiceKey('owner-A')),'');
   assert.equal(f.host.querySelector('[role=alert]'),null);
  }finally{await f.close()}
 });
}
test('a malformed list is retryable without losing the restored version',async()=>{
 let valid=false;const f=await fixture({list:async()=>valid?sources:{...sources,source:'wrong'}});
 try{
  assert.equal(f.ops.filter(o=>o.action!=='broker_flex_daily_sources').length,0);
  assert.match(f.host.querySelector('[role=alert]').textContent,/来源读取失败/);
  valid=true;await f.retry();assert.equal(f.ops.at(-1).action,'broker_flex_daily_analysis');
 }finally{await f.close()}
});
for(const [label,allocation] of [['another version',{flex_source:{sha256:'f'.repeat(64),date:'2026-10-02'},entries:[],dimensions:{}}],['PA assets',null],['outside version dates',{flex_source:{sha256:sha,date:'2026-10-03'},entries:[],dimensions:{}}],['absent PA date',{flex_source:{sha256:sha,date:'2026-10-01'},entries:[],dimensions:{}}]]){
 test(`a Flex request rejects ${label} in an otherwise matching receipt`,async()=>{
  let wrong=true;const f=await fixture({analysis:async()=>({...report(),allocation:wrong?allocation:report().allocation})});
  try{
   assert.match(f.host.querySelector('[role=alert]').textContent,/账户分析读取失败/);
   assert.equal(f.host.querySelector('[aria-label="分享账户分析"]').disabled,true);
   assert.equal(f.ops.filter(o=>o.action==='broker_daily_analysis').length,0);
   wrong=false;await f.retry();assert.equal(f.host.querySelector('[aria-label="分享账户分析"]').disabled,false);
  }finally{await f.close()}
 });
}
test('a pending list never reads fallback assets and a late old-scope receipt cannot restore another identity selection',async()=>{
 let release;const waiting=new Promise(resolve=>{release=resolve});let calls=0;
 const f=await fixture({list:async()=>++calls===1?waiting:sources});
 try{
  assert.equal(f.ops.length,1);assert.equal(f.host.querySelector('[aria-label="分享账户分析"]').disabled,true);
  await f.render('owner-B');
  assert.equal(f.analysisOps().at(-1)?.action,'broker_daily_analysis');
  assert.equal(f.analysisOps().at(-1)?.id,pa);
  await act(async()=>{release(sources);await waiting});
  assert.equal(f.ops.filter(o=>o.action==='broker_flex_daily_analysis').length,0);
  await f.render('owner-A');
  assert.equal(f.ops.at(-1).action,'broker_flex_daily_analysis');
  assert.equal(f.ops.at(-1).id,id);
 }finally{await f.close()}
});
test('changing the PA source restores only that exact source selection and returning restores the previous explicit version',async()=>{
 const otherPa='f'.repeat(64),f=await fixture();
 try{
  assert.equal(f.ops.at(-1).action,'broker_flex_daily_analysis');
  await f.render('owner-A',otherPa);
  assert.equal(f.analysisOps().at(-1)?.action,'broker_daily_analysis');
  assert.equal(f.analysisOps().at(-1)?.id,otherPa);
  await f.render('owner-A',pa);assert.equal(f.ops.at(-1).action,'broker_flex_daily_analysis');
  assert.equal(f.ops.at(-1).id,id);assert.equal(f.cache.get(choiceKey('owner-A')),id);
 }finally{await f.close()}
});
test('an explicit original-source choice stays original when Flex versions are available',async()=>{
 const f=await fixture({saved:''});
 try{assert.ok(f.ops.some(o=>o.action==='broker_daily_analysis'));assert.equal(f.ops.filter(o=>o.action==='broker_flex_daily_analysis').length,0)}finally{await f.close()}
});

test('a selected Flex version with no dates in the PA window preserves returns without fallback assets',async()=>{
 const f=await fixture({analysis:async()=>({...report(),allocation:null,exposure:null,
  performance:{account:'U1234567',currency:'USD',points:[{at_ms:Date.UTC(2026,8,30),profit:null}],reported_daily:{flex_amounts:{version:'ibkr-flex-account-amounts-v1',sha256:sha,currency:'USD',days:[]}}},
  flex_history:{version:'ibkr-flex-security-history-v1',sha256:sha,dates:[],unlinked_executions:[],unlinked_cash:[]}})});
 try{assert.ok(!f.host.querySelector('[role=alert]'),'a source amount gap must not fail the whole PA view');assert.equal(f.host.querySelector('[aria-label="分享账户分析"]').disabled,false);assert.equal(f.ops.filter(o=>o.action==='broker_daily_analysis').length,0);assert.equal(f.cache.get(choiceKey('owner-A')),id)}finally{await f.close()}
});
