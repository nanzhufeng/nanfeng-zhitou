import assert from 'node:assert/strict';
import {readFileSync,writeFileSync} from 'node:fs';
import {spawn} from 'node:child_process';
import {once} from 'node:events';
import {createInterface} from 'node:readline';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';

const window=new Window({url:'http://fixture.invalid'});
for(const name of ['window','document','HTMLElement','Event','MouseEvent','Node','localStorage','MutationObserver']){
 Object.defineProperty(globalThis,name,{configurable:true,value:name==='window'?window:window[name]});
}
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');
const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {AccountReturnCalendar}=await server.ssrLoadModule('/src/AccountReturnCalendar.tsx');
const {Identity}=await server.ssrLoadModule('/src/Identity.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});

function startAndroidReplay(command){
 const child=spawn(command,[],{stdio:['pipe','pipe','inherit']});
 const lines=createInterface({input:child.stdout})[Symbol.asyncIterator]();
 const exited=once(child,'exit');
 const request=async value=>{
  child.stdin.write(JSON.stringify(value)+'\n');
  const line=await lines.next();
  assert.equal(line.done,false,'Android fixture stopped before returning a receipt');
  return JSON.parse(line.value);
 };
 return {request,close:async()=>{child.stdin.end();assert.equal((await exited)[0],0)}};
}

test('an unlocked identity records a verified close from Home and pauses while hidden',async()=>{
 const replay=process.env.NF_ANDROID_CLOSE_BRIDGE?startAndroidReplay(process.env.NF_ANDROID_CLOSE_BRIDGE):null;
 const now=Date.parse('2026-12-04T21:01:00Z'),oldNow=Date.now;
 const profile={authority:'fixture',user_id:'synthetic-owner',username:'隔离用户',device_id:'synthetic',expires_ms:now+3600000};
 const finance={unlocked:true,readonly:false,location:'isolated-vault',accounts:[],securities:[],files:[]};
 let session={mode:'offline',profile,access_id:'synthetic-grant',profiles:[],devices:[],preferences:null,error:null,finance};
 const operations=[],fields=Array(40).fill('');
 fields[2]='MSFT';fields[3]='120.25';fields[4]='118.25';fields[30]='20261204160001';fields[32]='1.69';
 let visibility='hidden';
 Object.defineProperty(document,'visibilityState',{configurable:true,get:()=>visibility});
 globalThis.isTauri=true;
 window.__TAURI_INTERNALS__={metadata:{currentWindow:{label:'main'}},transformCallback:()=>0,invoke:async(command,{request}={})=>{
  if(command==='build_capabilities')return {platform:'android',assetAccess:true};
  if(command==='asset_access_action')return {
   supported:true,deviceSecure:true,unlocked:true,generation:'1',scopeGeneration:'1',authenticating:false,
   method:'device_credential',reason:'authenticated'
  };
  if(command==='public_market_request'&&request.action==='quotes')return {body:raw,fetchedMs:now};
  throw Error('Unavailable in close fixture');
 }};
 const bridge={isAvailable:()=>true,invoke:async(command,{request}={})=>{
  if(command==='identity_service_status')return 'ready';
  if(command==='build_capabilities')return {platform:'android',identity:true,assetAccess:true};
  if(command==='identity_action'&&request.action==='boot'){
   if(replay)session=await replay.request({fixture:'boot'});
   return session;
  }
  if(command!=='identity_action'||request.action!=='finance')throw Error('Unavailable fixture command');
  assert.equal(request.access_id,session.access_id);
  if(request.operation.action==='open')return replay?replay.request(request):session;
  operations.push(request.operation);
  if(replay)return replay.request(request);
  const {action}=request.operation;
  if(action==='broker_holding_close_sources')return {...session,finance:{...finance,broker_holding_close_sources:[{account:'U1000001',basis_id:'basis',symbols:['MSFT']}]}};
  if(action==='broker_holding_day_record')return {...session,finance:{...finance,broker_holding_day:{account:'U1000001',currency:'USD',date:'2026-12-04',captured_ms:now,holdings_source:'basis',holdings_value:'240.50',market_movement:'4'}}};
  throw Error('Unexpected finance operation '+action);
 }};
 const host=document.createElement('div'),root=createRoot(host);
 document.body.append(host);
 const settle=()=>new Promise(resolve=>setTimeout(resolve,40));
 const until=async check=>{
  for(let attempts=0;attempts<150&&!check();attempts++)await act(settle);
  assert.ok(check(),'timed out waiting for foreground replay');
 };
 const rawPath=process.env.NF_ANDROID_CLOSE_QUOTES_FILE;
 const raw=rawPath?new TextDecoder('gb18030').decode(readFileSync(rawPath)):`v_usMSFT="${fields.join('~')}";`;
 Date.now=()=>now;
 try{
  await act(async()=>{root.render(h(Identity,{bridge}));await settle()});
  await until(()=>host.querySelector('main.investment-workspace')?.dataset.page==='overview');
  assert.deepEqual(operations,[]);
  visibility='visible';
  await act(async()=>{document.dispatchEvent(new Event('visibilitychange'));await settle()});
  await until(()=>operations.some(op=>op.action==='broker_holding_close_sources'));
  const accounts=replay?['U1000001','U1000002']:['U1000001'];
  await until(()=>operations.filter(op=>op.action==='broker_holding_day_record').length===accounts.length);
  const writes=operations.filter(op=>op.action==='broker_holding_day_record');
  assert.deepEqual(writes.map(op=>op.account),accounts);
  for(const op of writes){
   assert.match(op.basis_id,replay?/^[a-f0-9]{64}$/:/^basis$/);
   assert.deepEqual(op.quotes,[{symbol:'MSFT',price:rawPath?'450.00':'120.25',previous_close:rawPath?'467.11':'118.25',at_ms:Date.parse('2026-12-04T21:00:01Z'),fetched_ms:now}]);
  }
  assert.equal(host.querySelector('main.investment-workspace')?.dataset.page,'overview');
  await act(async()=>{window.dispatchEvent(new Event('focus'));await settle()});
  assert.equal(operations.filter(op=>op.action==='broker_holding_day_record').length,accounts.length);
  if(replay){
   const cold=await replay.request({fixture:'cold_reopen'});
   const read=operation=>replay.request({action:'finance',key:`${cold.profile.authority}-${cold.profile.user_id}`,access_id:cold.access_id,operation});
   let holdingDays;
   for(const account of accounts){
    const {finance,error}=await read({action:'broker_holding_days',account});
    assert.equal(error,null);
    const days=finance.broker_holding_days;
    holdingDays=days;
    assert.equal(days.length,1);
    assert.deepEqual([days[0].account,days[0].date,days[0].market_movement,days[0].holdings_value],[account,'2026-12-04',rawPath?'-34.22':'4',rawPath?'900':'240.5']);
   }
   const {finance}=await read({action:'broker_holding_days',account:'U1000999'});
   assert.deepEqual(finance.broker_holding_days,[]);
   const {finance:formal}=await read({action:'broker_local_analysis_summary',account:'U1000001',currency:'USD'});
   assert.equal(formal.broker_local_analysis_summary,undefined,'observations never manufacture a formal account binding');
   const matching=await read({action:'broker_local_analysis_summary',account:'U1000003',currency:'USD'});
   assert.equal(matching.error,null);
   const local=matching.finance.broker_local_analysis_summary;
   assert.equal(local.broker_account,'U1000003');
   const report=await read({
    action:'ledger_security_account_analysis',summary:local.summary,accounts:[local.local_account],
    from_date:'2026-12-04',to_date:'2026-12-04',benchmark_histories:[]
   });
   assert.equal(report.error,null);
   const analysis=report.finance.ledger_security_account_analysis;
   assert.deepEqual(analysis.accounts,[local.local_account]);
   assert.equal(analysis.performance.points.at(-1).net_assets,'118.75');
   assert.equal(analysis.calendar.days.at(-1).profit,'2');
   assert.ok(analysis.allocation&&analysis.risk);
   assert.equal(analysis.principal_return.principal,'110');
   assert.equal(analysis.principal_return.net_profit,'8.75');
   assert.ok(analysis.calendar.days.at(-1).twr);
   assert.ok(analysis.risk.issues.length,'one interval cannot supply a complete risk history');
   assert.deepEqual(analysis.rows.map(row=>[row.symbol,row.quantity,row.profit]),[['SYNCL','2','2']]);
   await act(async()=>root.render(h(AccountReturnCalendar,{
    holdingDays,method:'时间加权',reading:{month:'2026-12',expanded:true,metric:'收益额'},
    onReading(){},onDetails(){},masked:false
   })));
   const tile=host.querySelector('[data-date="2026-12-04"]');
   assert.match(tile?.textContent??'',rawPath?/-34\.22.*估算/:/4\.00.*估算/);
   assert.equal(host.querySelector('[data-date="2026-12-03"] strong')?.textContent,'');
   if(process.env.NF_ANDROID_CLOSE_RESULT){
    const day=analysis.calendar.days.at(-1);
    writeFileSync(process.env.NF_ANDROID_CLOSE_RESULT,JSON.stringify({
     reopenedObservations:accounts.length,
     syntheticObservation:{date:holdingDays[0].date,marketMovement:holdingDays[0].market_movement,holdingsValue:holdingDays[0].holdings_value},
     independentLedger:{netAssets:analysis.performance.points.at(-1).net_assets,dailyProfit:day.profit,
      twr:day.twr??null,mwr:day.mwr??null,principalReturn:analysis.principal_return,
      securities:analysis.rows.map(row=>({symbol:row.symbol,profit:row.profit,quantity:row.quantity})),
      allocationNetAssets:analysis.allocation.net_assets,riskSamples:analysis.risk.samples,riskIssues:analysis.risk.issues}
    },null,2)+'\n');
   }

  }
 } finally {
  await act(async()=>root.unmount());host.remove();Date.now=oldNow;
  if(replay)await replay.close();
  delete document.visibilityState;delete window.__TAURI_INTERNALS__;delete globalThis.isTauri;
 }
});
