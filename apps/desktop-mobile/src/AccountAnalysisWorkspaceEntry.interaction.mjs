import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const browser=new Window({url:'http://fixture.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','HTMLTextAreaElement','Event','MouseEvent','Node','MutationObserver','localStorage','innerWidth','innerHeight'])globalThis[name]=name==='window'?browser:browser[name];
for(const name of ['requestAnimationFrame','cancelAnimationFrame','getComputedStyle'])globalThis[name]=browser[name].bind(browser);
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {InvestmentWorkspace}=await server.ssrLoadModule('/src/InvestmentWorkspace.tsx');
const {Ledger}=await server.ssrLoadModule('/src/Ledger.tsx');
const {BrokerCredentialsContext}=await server.ssrLoadModule('/src/BrokerTokenSettings.tsx');
const sha='a'.repeat(64),id='b'.repeat(64),brokerAccount='c'.repeat(32),line={line:20};
const source={binding:{archive_id:id,sha256:sha,account:brokerAccount,broker_account:'U1234567',period:'2026-10',account_as_printed:'U***4567',parser_version:'v1',confirmed_ms:1},archive:{id,sha256:sha,account:brokerAccount,broker_account:'U1234567',period:'2026-10',version:1,name:'synthetic.pdf'},report:{parser_version:'v1',source_sha256:sha,period:'2026-10',account_as_printed:'U***4567',currency:'USD',nav:{Total:{opening:'100',closing:'113',change:'13',source:line},Cash:{opening:'10',closing:'15',change:'5',source:line},Stock:{opening:'90',closing:'98',change:'8',source:line}},reported_twr_percent:'13.00',positions:[{symbol:'AAPL',currency:'USD',quantity:'1',multiplier:'1',cost_price:'90',cost_basis:'90',close_price:'98',value:'98',unrealized_profit:'8',source:line}],stock_profit:[{symbol:'AAPL',prior_quantity:'1',current_quantity:'1',position_profit:'8',transaction_profit:'0',commission:'0',other:'0',total_profit:'8',source:line}],account_binding_required:true,authenticity_verified:false,daily_nav_available:false,issues:['无每日NAV']}};
const projection={version:'broker-account-analysis-v1',account:'U1234567',local_account:brokerAccount,selected_raw_id:id,periods:[],rows:[{conid:'activity:AAPL',name:'AAPL',symbol:'AAPL',category:'STK',currency:'USD',profit_basis:'reported_mtm',closed:false,profit:'8',realized:null,unrealized_change:null,dividends:null,fees:'0',taxes:null,value:'98',quantity:'1',rate:null,issues:[],records:[]}],activity_history:[{raw_id:id,raw_sha256:sha,report:source.report}],from_date:'2026-10-01',to_date:'2026-10-31',issues:[],snapshot:null,calendar:{account:'U1234567',currency:'USD',days:[],weeks:[],months:[],years:[],stage:[]},risk:null};
after(async()=>{await server.close();await browser.happyDOM.close()});
const saved=['A','B'].map((account,index)=>({id:'original-'+account,account,profile:'profile-'+account,collected:1,sha256:String(index).repeat(64),snapshot:{version:'fund-assets-screenshot-v1',channel:account==='A'?'甲渠道':'乙渠道',asOf:'2026-10-01',unchanged:true,total:'100',sources:[{name:'synthetic-source',sha256:'f'.repeat(64)}],rows:[{code:'00000'+(index+1),name:account==='A'?'甲基金':'乙基金',amount:'100',navDate:'2026-10-01',shares:'100',nav:'1'}]}}));
function fundResult(op){return {fund_account_analysis:{version:'fund-account-analysis-v2',accounts:op.accounts,rows:op.accounts.map(account=>({account,conid:account,symbol:account,name:account==='A'?'甲基金':'乙基金',currency:'CNY',category:'FUND',closed:false,profit:'2',realized:null,unrealized_change:null,dividends:null,fees:null,taxes:null,value:'100',quantity:null,capital:null,purchases:null,rate:null,issues:[],records:[]})),from_date:null,to_date:null,allocation:{at_ms:Date.UTC(2026,9,1),currency:'CNY',complete:true,net_assets:'100',holdings:'100',cash:'0',financing:'0',exposure:null,top_five:null,entries:op.accounts.map(id=>({id,name:id,kind:'fund',currency:'CNY',channel:id,source_date:Date.UTC(2026,9,1),disclosure_date:null,value:'100',weight:null})),dimensions:{},issues:[],classifications:[]}}};}
const account={id:'a',label:'隔离美元账户',currency:'USD',opening:'123.45',opening_ms:1000,evidence:'synthetic'};
const base={unlocked:true,readonly:false,location:'synthetic-vault',accounts:[account],securities:[],files:[],receipt:null,snapshot:null,fund_display_bootstrap:saved};
const at=Date.UTC(2026,9,20),record={id:'eastmoney-synthetic',snapshot:{version:1,broker:'eastmoney',captured_ms:at,source_hashes:['e'.repeat(64)],total_wan:'1.25',securities_wan:'0.20',available_cny:'100.00',profit_cny:'20.00',daily_cny:'-2.00',positions:[{symbol:'00002.HK',name:'合成港股',currency:'HKD',quantity:'100',market_value:'2000',buy_price:'19.80',profit:'20',profit_rate:'1.01',daily:'-2',daily_rate:'-0.1',weight:'16',performance_ms:at-86400000}]}};
const paSource='9'.repeat(64),flexSource='8'.repeat(64);
const paArchives=[1,2].map(number=>({
 id:String(number).repeat(64),sha256:String(number+2).repeat(64),
 account:String(number+2).repeat(32),broker_account:'U123456'+number,currency:'USD',measure:'TWR',
 from_date:'2026-10-01',to_date:'2026-10-20',version:1,name:`synthetic-${number}.csv`,archived_ms:number,
}));
const flexArchives=paArchives.map((archive,index)=>({
 ...archive,id:String(index+5).repeat(64),sha256:String(index+6).repeat(64),name:`synthetic-flex-${index}.xml`,
}));
function dailyBrokerReply(op,finance){
 if(op.action==='broker_activity_sources')return {...finance,broker_activity_sources:{source:sha,reports:[],daily_source:paSource,daily_sources:paArchives}};
 if(op.action==='broker_flex_daily_sources')return {...finance,broker_flex_daily_sources:{source:flexSource,records:flexArchives}};
 if(!['broker_daily_read','broker_daily_analysis','broker_flex_daily_analysis'].includes(op.action))return;
 const archive=paArchives.find(entry=>entry.id===(op.pa_id??op.id));
 assert.ok(archive,'read uses a scoped PA original');
 const nav=archive===paArchives[0]?'101':'202';
 if(op.action==='broker_daily_read')return {...finance,broker_daily_report:{
  version:'ibkr-pa-daily-evidence-v1',sha256:archive.sha256,account:archive.broker_account,currency:'USD',measure:'TWR',
  analysis_period:`${archive.from_date} - ${archive.to_date}`,authenticity_verified:false,
  points:[{date:archive.to_date,nav,nav_text:nav,daily_percent:'1',daily_percent_text:'1',cumulative_percent:'1',cumulative_percent_text:'1',nav_line:1,daily_line:2,cumulative_line:3}],
 }};
 const flex=op.action==='broker_flex_daily_analysis'?flexArchives[paArchives.indexOf(archive)]:null;
 assert.equal(op.source,flex?flexSource:paSource);
 if(flex){assert.equal(op.id,flex.id);assert.equal(op.pa_source,paSource)}
 return {...finance,broker_activity_analysis:{
  ...projection,account:archive.broker_account,local_account:archive.account,selected_raw_id:archive.id,
  rows:[{...projection.rows[0],conid:archive.id,name:archive===paArchives[0]?'合成甲证券':'合成乙证券',symbol:'SYNTH'}],
  activity_history:[],from_date:archive.from_date,to_date:archive.to_date,calendar:null,
  performance:{account:archive.broker_account,currency:'USD',from_ms:Date.UTC(2026,9,1),points:[{
   at_ms:at,source:archive.sha256,net_assets:null,profit:null,twr:{status:'not_available',reason:'synthetic fixture'},
   mwr_period:null,mwr_period_issue:'synthetic fixture',mwr_annualized:{status:{status:'not_available'}},external_flows:[],issues:['isolated fixture'],
  }]},
  allocation:flex?{at_ms:at,currency:'USD',complete:false,net_assets:null,holdings:null,cash:null,financing:null,exposure:null,top_five:null,
   flex_source:{sha256:flex.sha256,date:archive.to_date},entries:[],dimensions:{},classifications:[],issues:[]}:null,
 }};
}
const legacyRaw={id:'d'.repeat(64),sha256:'e'.repeat(64),period:'2026-10',account:'U1234567',version:1,downloaded_ms:1,format:'flex_xml',envelope_accepted:true};
const legacyParser='ibkr-flex-standard-source-v1';
const legacyDisplay={raw_id:legacyRaw.id,raw_sha256:legacyRaw.sha256,parser_version:legacyParser,parsed_sha256:'f'.repeat(64),cash_available:false,cash_balances:[],source:{
 raw_sha256:legacyRaw.sha256,account:legacyRaw.account,period:legacyRaw.period,broker:'ibkr',parser_version:legacyParser,
 positions:[],nav_snapshots:[{account:legacyRaw.account,base_currency:'USD',from_date:'20261001',to_date:'20261031',starting:{currency:'USD',amount:'100'},ending:{currency:'USD',amount:'113'}}],
 trades:[],cash_flows:[],dividends:[],fees:[],interest:[],corporate_actions:[],
}};
const missingIssues=[...Array(15).fill('出入金币种或类别尚需核对'),'source_incomplete'];
const dailyRate={lower:'0.01',upper:'0.01'};
const originalProjection={...projection,issues:missingIssues,
 performance:{account:projection.account,currency:'USD',from_ms:at-86400000,points:[{
  at_ms:at,source:sha,net_assets:'113',profit:null,twr:{status:'certified',interval:dailyRate},
  mwr_period:null,mwr_period_issue:null,mwr_annualized:{status:{status:'not_available'}},external_flows:[],issues:missingIssues,
 }]},
 calendar:{...projection.calendar,days:[{key:'2026-10-20',from_ms:at,to_ms:at,profit:null,twr:dailyRate,contributions:projection.rows,issues:missingIssues}]},
};
async function fixture(run,{broker=false,daily=false,readonly=false,legacy=false,holdRead,holdingDays,localSummary}={}){
 browser.localStorage.clear();const host=document.createElement('div');document.body.append(host);const root=createRoot(host),ops=[],cache=new Map(),finance={...base,readonly};
 const transport=async op=>{ops.push(op);assert.ok(!/confirm|commit|delete|import|save|create/.test(op.action),'read-only flow: '+op.action);
 if(daily){
  const reply=dailyBrokerReply(op,finance);
  if(reply)return holdRead?holdRead(op,reply):reply;
  if(op.action==='broker_asset_snapshot_read')return {...finance,broker_asset_snapshot:record};
 }
 if(op.action==='broker_month_statement_read'&&legacy)return {...finance,broker_statement:legacyDisplay};
 if(op.action==='broker_activity_sources'){
  const reply={...finance,broker_activity_sources:{source:sha,reports:[source]}};
  return holdRead?holdRead(op,reply):reply;
 }
 if(op.action==='broker_activity_analysis'){
  const reply={...base,broker_activity_analysis:legacy?originalProjection:projection};
  return holdRead?holdRead(op,reply):reply;
 }
 if(op.action==='fund_account_analysis')return {...base,...fundResult(op)};
 if(op.action==='fund_snapshot_list')return {...base,fund_snapshots:saved};
 if(op.action==='summary_scope_view')return {...base,summary_scope_inventory:{cash:[account],groups:[],scopes:[]}};
 if(op.action==='summary_read')return {...base,summary:{query:op.query,fingerprint:'synthetic-summary',status:'partial',total:null,rows:[{account:'a',label:account.label,currency:'USD',cash:'112.45',holdings:null,issues:['missing_quote']}]}};
 if(op.action==='broker_holding_days')return {...finance,broker_holding_days:holdingDays?.filter(day=>day.account===op.account)??[]};
 if(op.action==='broker_local_analysis_summary')return {...finance,broker_local_analysis_summary:localSummary};
 if(op.action==='ledger_security_account_analysis'&&localSummary)return {...finance,ledger_security_account_analysis:{
  ...originalProjection,version:'ledger-security-analysis-v1',accounts:op.accounts,rows:[],
  performance:{...originalProjection.performance,account:localSummary.local_account},
  calendar:{...originalProjection.calendar,account:localSummary.local_account},
 }};
 if(op.action==='broker_asset_snapshot_read')return {...base,broker_asset_snapshot:record};
 if(op.action==='read')return {...base,snapshot:{account,as_of_ms:2000,securities:[],view:{cash:'112.45',cash_fact_balance:'133.45',positions:[]},cash_events:[],trades:[],trade_sources:{},reversible_cash_ids:[],reversible_trade_ids:[]}};
 return finance;};
 const props={profile:{username:'workspace-entry',email:'fixture@local.invalid',device_id:'synthetic'},busy:false,devices:[],sample:'',sampleEnabled:false,onCheck(){},onDevices(){},onLogout(){},onRevoke(){},onSampleChange(){},onSaveSample(){},windowLifecycle:{onCloseRequested:async()=>()=>{},destroy:async()=>{}}};
 // Same callback wiring as Identity; only identity/financial transport is synthetic.
 const render=extra=>act(async()=>{root.render(h(BrokerCredentialsContext.Provider,{value:broker||daily?{scope:'synthetic-broker',owner:'owner',request:async()=>({}),month:async()=>({view:{source:sha,raw:legacy?[legacyRaw]:[],jobs:[],has_more:false}})}:null},h(InvestmentWorkspace,{...props,ledger:(page,onNavigate,onDraftStateChange,renderHome)=>h(Ledger,{key:'synthetic',identity:props.profile.username,identityOwner:'owner',initialFinance:finance,displayCache:cache,transport,page,onNavigate,onDraftStateChange,renderHome}),...extra})));await new Promise(r=>setTimeout(r,20))});
 const visible=e=>!e.closest('[hidden],[inert]');
 const click=label=>act(async()=>{const matches=[...document.querySelectorAll(['首页','资产'].includes(label)?'.mobile-bottom-nav button':'button')].filter(e=>visible(e)&&(e.getAttribute('aria-label')??e.textContent.trim())===label);assert.equal(matches.length,1,label+' / '+matches.length);matches[0].click();await new Promise(r=>setTimeout(r,20))});
 const back=async()=>{await act(async()=>window.dispatchEvent(new Event('nanfeng:android-back',{cancelable:true})));await act(async()=>{await new Promise(r=>setTimeout(r,50))})};
 try{await render();await run({host,ops,click,back,render,visible});}finally{await act(async()=>root.unmount());host.remove()}
}
function assertReturnsTab(host) {
 const active = host.querySelector('[aria-label="账户分析页签"] [aria-pressed="true"]');
 assert.equal(active?.textContent, '收益情况');
}
const chooseBrokerOriginal=async(f,archive)=>{
 await f.click('更多');
 await f.click('导入记录');
 const select=f.host.querySelector('[aria-label="盈透分析来源"]');
 assert.ok(select);
 if(archive)await act(async()=>{select.value='daily:'+archive.id;select.dispatchEvent(new Event('change',{bubbles:true}))});
 const selected=select.value;
 await f.click('返回更多');
 await f.back();
 return selected;
};

test('workspace restores the selected PA original after switching asset platforms and preserves explicit A → B → A reads',async()=>fixture(async f=>{
 await f.click('资产');
 for(const [index,archive] of [paArchives[0],paArchives[1],paArchives[0]].entries()){
  if(index>0)await chooseBrokerOriginal(f,archive);
  if(index===0){
   await chooseBrokerOriginal(f,archive);
   await f.click('资产平台');await f.click('东方财富');
   await f.click('资产平台');await f.click('盈透');
   assert.equal(await chooseBrokerOriginal(f), 'daily:'+archive.id);
  }
  assert.match(f.host.querySelector('.asset-total-value').textContent,archive===paArchives[0]?/101/:/202/);
  await f.click('账户分析');
  assertReturnsTab(f.host);
  const read=f.ops.filter(op=>op.action==='broker_daily_analysis').at(-1);
  assert.equal(read?.id,archive.id);
  assert.equal(read.source,paSource);
  await f.back();
 }
},{daily:true}));

test('workspace reads an explicit PA and Flex pair in a read-only ledger and restores both selections after returning',async()=>fixture(async f=>{
 await f.click('资产');
 await chooseBrokerOriginal(f,paArchives[0]);
 await f.click('账户分析');
 assertReturnsTab(f.host);
 const list=f.host.querySelector('[aria-label="日报资产来源"]');
 assert.ok(list);
 assert.deepEqual([...list.options].map(option=>option.value),['',flexArchives[0].id]);
 await act(async()=>{list.value=flexArchives[0].id;list.dispatchEvent(new Event('change',{bubbles:true}))});
 await f.click('个股盈亏');
 assert.match(f.host.querySelector('.account-analysis').textContent,/合成甲证券/);
 let read=f.ops.filter(op=>op.action==='broker_flex_daily_analysis').at(-1);
 assert.equal(read?.pa_id,paArchives[0].id);
 assert.equal(read.id,flexArchives[0].id);
 await f.back();
 await f.click('资产平台');await f.click('东方财富');
 await f.click('资产平台');await f.click('盈透');
 assert.equal(await chooseBrokerOriginal(f),'daily:'+paArchives[0].id);
 const reopenedFrom=f.ops.length;
 await f.click('账户分析');
 assertReturnsTab(f.host);
 assert.equal(f.host.querySelector('[aria-label="日报资产来源"]').value,flexArchives[0].id);
 read=f.ops.slice(reopenedFrom).filter(op=>op.action==='broker_flex_daily_analysis').at(-1);
 assert.equal(read?.pa_id,paArchives[0].id);
 assert.equal(read.id,flexArchives[0].id);
},{daily:true,readonly:true}));

test('the daily preset follows newer confirmed dates returned on foreground refresh',async()=>{
 const latest='2026-10-21';
 let newerAvailable=false;
 const holdRead=(op,reply)=>{
  if(newerAvailable&&op.action==='broker_daily_analysis'&&(!op.to_date||op.to_date>=latest)){
   return {...reply,broker_activity_analysis:{...reply.broker_activity_analysis,to_date:latest}};
  }
  return reply;
 };
 await fixture(async f=>{
  await f.click('资产');
  await chooseBrokerOriginal(f,paArchives[0]);
  await f.click('账户分析');
  await f.click('当日');
  const read=()=>f.ops.filter(op=>op.action==='broker_daily_analysis').at(-1);
  assert.equal(read()?.from_date,'2026-10-20');
  newerAvailable=true;
  await act(async()=>{window.dispatchEvent(new Event('focus'));await new Promise(r=>setTimeout(r,50))});
  assert.equal(read()?.from_date,latest,'rebases the day filter on the updated local analysis result');
  assert.equal(read()?.to_date,null,'the PA export date must not cap the next refresh');
 },{daily:true,holdRead});
});

test('the broker calendar shows durable local estimates only on dates missing a statement amount',async()=>{
 const legacyDay={...originalProjection.calendar.days[0],profit:'2'};
 const holdRead=(op,reply)=>op.action==='broker_daily_analysis'
  ?{...reply,broker_activity_analysis:{...reply.broker_activity_analysis,calendar:{...originalProjection.calendar,days:[legacyDay]}}}
  :reply;
 const holdingDays=['2026-10-20','2026-10-21'].map(date=>({
  account:paArchives[0].broker_account,currency:'USD',date,captured_ms:at,holdings_source:sha,
  holdings_value:'211',market_movement:'4.5',
 }));
 await fixture(async f=>{
  await f.click('资产');
  await chooseBrokerOriginal(f,paArchives[0]);
  await f.click('账户分析');
  const tile=date=>f.host.querySelector(`[data-date="${date}"]`);
  assert.equal(tile('2026-10-20')?.querySelector('strong')?.textContent,'2.00');
  assert.equal(tile('2026-10-21')?.querySelector('strong')?.textContent,'4.50');
  assert.match(tile('2026-10-21')?.getAttribute('aria-label'),/持仓估算/);
  assert.equal(tile('2026-10-22')?.querySelector('strong')?.textContent,'');
  assert.equal(f.host.querySelector('.analysis-calendar-total'),null);
 },{daily:true,holdRead,holdingDays});
});

test('the confirmed local account uses the ordinary analysis engine with just its mapped account',async()=>{
 const localSummary={broker_account:paArchives[0].broker_account,local_account:'mapped',label:'核对账本',
  summary:{fingerprint:'synthetic-current',query:{currency:'USD',at_ms:at,known_ms:at},rows:[{account:'mapped',currency:'USD'}],status:'partial',total:null}};
 await fixture(async f=>{
  await f.click('资产');
  await chooseBrokerOriginal(f,paArchives[0]);
  await f.click('更多');
  await f.click('导入记录');
  const select=f.host.querySelector('[aria-label="盈透分析来源"]');
  const localOption=[...select.options].find(option=>option.value.startsWith('local:'));
  assert.ok(localOption);
  await act(async()=>{select.value=localOption.value;select.dispatchEvent(new Event('change',{bubbles:true}))});
  await f.click('返回更多');
  await f.back();
  await f.click('账户分析');
  assertReturnsTab(f.host);
  const read=f.ops.filter(op=>op.action==='ledger_security_account_analysis').at(-1);
  assert.deepEqual(read?.accounts,['mapped']);
  assert.equal(read?.summary.fingerprint,'synthetic-current');
  await f.click('资产情况');
  assert.match(f.host.querySelector('.account-analysis').textContent,/净资产/);
 },{daily:true,localSummary});
});

test('the ordinary broker entry finds the confirmed ledger from an activity statement without a monthly Flex or PA original',async()=>{
 const localSummary={broker_account:source.binding.broker_account,local_account:'mapped',label:'核对账本',
  summary:{fingerprint:'verified-activity-account',query:{currency:'USD',at_ms:at,known_ms:at},rows:[{account:'mapped',currency:'USD'}],status:'partial',total:null}};
 await fixture(async f=>{
  await f.click('资产');
  await f.click('更多');
  await f.click('导入记录');
  const select=f.host.querySelector('[aria-label="盈透分析来源"]');
  const option=[...select.options].find(option=>option.textContent==='本地账本');
  assert.ok(option,'an activity statement identifies the broker for the existing confirmed ledger relation');
  assert.deepEqual(f.ops.filter(op=>op.action==='broker_local_analysis_summary').at(-1),
   {action:'broker_local_analysis_summary',account:source.binding.broker_account,currency:'USD'});
  await act(async()=>{select.value=option.value;select.dispatchEvent(new Event('change',{bubbles:true}))});
  await f.click('返回更多');
  await f.back();
  await f.click('账户分析');
  assertReturnsTab(f.host);
  const read=f.ops.filter(op=>op.action==='ledger_security_account_analysis').at(-1);
  assert.deepEqual(read?.accounts,['mapped']);
  assert.equal(read?.summary.fingerprint,'verified-activity-account');
 },{broker:true,localSummary});
});

test('workspace ignores a late PA reply after leaving its analysis and opening another account',async()=>{
 let finishOld;
 const holdRead=(op,reply)=>op.action==='broker_daily_analysis'&&op.id===paArchives[0].id
  ?new Promise(resolve=>{finishOld=()=>resolve(reply)})
  :reply;
 await fixture(async f=>{
  await f.click('资产');
  await chooseBrokerOriginal(f,paArchives[0]);
  await f.click('账户分析');
  assert.equal(typeof finishOld,'function');
  await f.back();
  await chooseBrokerOriginal(f,paArchives[1]);
  await f.click('账户分析');
  await f.click('个股盈亏');
  assert.match(f.host.querySelector('.account-analysis').textContent,/合成乙证券/);
  await act(async()=>finishOld());
  assert.match(f.host.querySelector('.account-analysis').textContent,/合成乙证券/);
  assert.doesNotMatch(f.host.querySelector('.account-analysis').textContent,/合成甲证券/);
 },{daily:true,holdRead});
});
test('workspace → Ledger → Eastmoney analysis retains source across main navigation and nested return',async()=>fixture(async f=>{
 await f.click('资产');
 await f.click('资产平台');
 await f.click('东方财富');
 const scroller=f.host.querySelector('.investment-main'),origin=f.host.querySelector('[data-action="analysis"]');origin.focus();scroller.scrollTop=520;
 await f.click('账户分析');assertReturnsTab(f.host);
 await f.click('个股盈亏');assert.match(f.host.querySelector('.account-analysis').textContent,/合成港股/);
 scroller.scrollTop=180;await f.back();assert.equal(f.host.querySelector('.account-analysis'),null);assert.equal(scroller.scrollTop,520);assert.equal(document.activeElement,origin);await f.click('首页');await f.click('资产');await f.click('账户分析');assertReturnsTab(f.host);await f.click('个股盈亏');assert.match(f.host.querySelector('.account-analysis').textContent,/合成港股/);
 await f.back();assert.equal(f.host.querySelector('.account-analysis'),null);
 assert.ok(f.ops.some(o=>o.action==='broker_asset_snapshot_read'));
}));

test('cold broker entry waits for bound originals and shows their profit and net assets instead of the cached Flex statement',async()=>{
 let finishSources,finishAnalysis;
 const holdRead=(op,reply)=>op.action==='broker_activity_sources'?new Promise(resolve=>{finishSources=()=>resolve(reply)}):op.action==='broker_activity_analysis'?new Promise(resolve=>{finishAnalysis=()=>resolve(reply)}):reply;
 await fixture(async f=>{
  await f.click('资产');
  assert.ok(f.ops.some(op=>op.action==='broker_month_statement_read'));
  assert.equal(typeof finishSources,'function');
  await f.click('账户分析');
  assert.equal(f.ops.some(op=>op.action==='broker_account_analysis'),false,'wait for archive discovery before falling back');
  await act(async()=>finishSources());
  const loading=f.host.querySelector('.account-analysis');
  assert.equal(loading.getAttribute('aria-busy'),'true');
  assert.equal(loading.querySelector('[role="status"]').textContent,'正在读取收益情况');
  assert.equal(loading.querySelector('.analysis-return-summary-card'),null);
  await act(async()=>finishAnalysis());
  assertReturnsTab(f.host);
  assert.equal(f.host.querySelector('.analysis-monthly-history'),null);
  assert.equal(f.host.querySelector('[aria-label="月报范围"]'),null);
  assert.equal(f.host.querySelector('[data-date="2026-10-20"] strong').textContent,'1%');
  assert.equal(f.host.querySelector('[data-date="2026-10-19"] strong').textContent,'');
  await act(async()=>[...f.host.querySelectorAll('[aria-label="收益曲线指标"] button')].find(button=>button.textContent==='收益额').click());
  assert.equal(f.host.querySelector('.analysis-performance-total>strong'),null);
  assert.doesNotMatch(f.host.querySelector('.account-analysis').textContent,/尚需核对|source_incomplete/);
  await f.click('资产情况');
  assert.match(f.host.querySelector('.account-analysis').textContent,/月末净资产.*113\.00/);
  await f.click('个股盈亏');
  assert.match(f.host.querySelector('.account-analysis').textContent,/苹果.*8\.00/);
  assert.ok(f.ops.some(op=>op.action==='broker_activity_analysis'&&op.id===id&&op.source===sha));
 },{broker:true,legacy:true,holdRead});
});

test('workspace → Ledger → broker monthly analysis keeps exact source and parent return',async()=>fixture(async f=>{
 await f.click('资产');const scroller=f.host.querySelector('.investment-main'),origin=f.host.querySelector('[data-action="analysis"]');origin.focus();scroller.scrollTop=420;await f.click('账户分析');assertReturnsTab(f.host);await f.click('个股盈亏');assert.match(f.host.querySelector('.account-analysis').textContent,/苹果/);
 const read=f.ops.find(o=>o.action==='broker_activity_analysis');assert.equal(read.id,id);assert.equal(read.source,sha);
 scroller.scrollTop=180;await f.back();assert.equal(scroller.scrollTop,420);assert.equal(document.activeElement,origin);await f.click('更多');assert.ok(f.host.querySelector('[data-navigation-depth="detail"]'));await f.back();await f.click('首页');await f.click('资产');await f.click('账户分析');assertReturnsTab(f.host);await f.click('个股盈亏');assert.match(f.host.querySelector('.account-analysis').textContent,/苹果/);
 await f.back();assert.equal(f.host.querySelector('.account-analysis'),null);
},{broker:true}));

test('workspace → Ledger → fund account analysis returns through platform selection',async()=>fixture(async f=>{
 await f.click('资产');await f.click('资产平台');
 await act(async()=>{const option=document.querySelector('[role="option"][data-value="funds"]')??[...document.querySelectorAll('[role="option"]')].find(e=>e.textContent.trim()==='基金');assert.ok(option);option.click()});
 await act(async()=>{await new Promise(r=>setTimeout(r,40))});
 await f.click('账户分析');assertReturnsTab(f.host);
 await f.click('基金盈亏');assert.match(f.host.querySelector('.account-analysis').textContent,/甲基金/);
 await f.back();await f.click('首页');await f.click('资产');assert.equal(f.host.querySelector('main').dataset.page,'funds');await f.click('账户分析');assertReturnsTab(f.host);await f.click('基金盈亏');assert.match(f.host.querySelector('.account-analysis').textContent,/甲基金/);
 assert.ok(f.ops.some(o=>o.action==='fund_account_analysis'));
 await f.back();await f.click('首页');await f.render({profile:{username:'new-navigation-owner',email:'other@local.invalid',device_id:'other'}});await f.click('资产');assert.equal(f.host.querySelector('main').dataset.page,'portfolio','new owner does not inherit fund route');
}));

test('workspace native gate removes the real Ledger analysis and prevents reads after lock',async()=>{
 let unlocked=true;const native=[];
 globalThis.isTauri=true;window.__TAURI_INTERNALS__={invoke:async(command,args)=>{native.push({command,action:args?.request?.action});if(command==='build_capabilities')return {platform:'android',assetAccess:true};if(command==='asset_access_action')return {supported:true,deviceSecure:true,unlocked,generation:unlocked?'1':'2',scopeGeneration:unlocked?'1':'2',authenticating:false,method:'device_credential',reason:'native_auto_cancelled'};if(command==='ordinary_research_action')return {ordinary_securities:[]};throw Error('Unsupported synthetic native call: '+command)}};
 try{await fixture(async f=>{
  await act(async()=>{await new Promise(r=>setTimeout(r,40))});
  await f.click('资产');await f.click('资产平台');await f.click('东方财富');await f.click('账户分析');await f.click('个股盈亏');assert.match(f.host.querySelector('.account-analysis').textContent,/合成港股/);
  const before=f.ops.length;unlocked=false;
  await act(async()=>window.dispatchEvent(new Event('blur')));await act(async()=>window.dispatchEvent(new Event('focus')));
  await act(async()=>{await new Promise(r=>setTimeout(r,40))});
  assert.equal(f.host.querySelector('.account-analysis'),null);assert.doesNotMatch(f.host.textContent,/合成港股/);
  assert.ok(f.host.querySelector('[aria-label="资产访问入口"]'));assert.equal(f.ops.length,before);
  assert.equal(native.some(o=>o.command==='identity_action'||o.action==='unlock'),false);
  unlocked=true;
  await act(async()=>window.dispatchEvent(new Event('focus')));
  await act(async()=>{await new Promise(r=>setTimeout(r,40))});
  const returned=f.host.querySelector('.account-analysis');
  assert.equal(f.host.querySelector('main').dataset.page,'portfolio');
  assert.equal(returned?.querySelector('[aria-label="账户分析页签"] [aria-pressed="true"]')?.textContent,'个股盈亏');
  assert.match(returned.textContent,/合成港股/);
 });}finally{delete window.__TAURI_INTERNALS__;delete globalThis.isTauri;}
});
