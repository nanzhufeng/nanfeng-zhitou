import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';

// Production parents and analysis components; only the data/market boundary is synthetic.
const browser=new Window({settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const key of ['window','document','HTMLElement','Event','MouseEvent','Node'])globalThis[key]=key==='window'?browser:browser[key];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');
const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {FundAssetWorkspace}=await server.ssrLoadModule('/src/FundAssetWorkspace.tsx');
const {FundMarketContext}=await server.ssrLoadModule('/src/AssetMarketContext.ts');
const {AssetDisplaySession}=await server.ssrLoadModule('/src/AssetDisplaySession.tsx');
const {AssetVisualizations}=await server.ssrLoadModule('/src/AssetOverview.tsx');
const {BrokerStatementAssets}=await server.ssrLoadModule('/src/BrokerStatementAssets.tsx');
const {BrokerCredentialsContext}=await server.ssrLoadModule('/src/BrokerTokenSettings.tsx');
const {AssetLiveContext}=await server.ssrLoadModule('/src/AssetSourceContext.ts');
const {EastmoneyAssets}=await server.ssrLoadModule('/src/EastmoneyAssets.tsx');
after(async()=>{await server.close();await browser.happyDOM.close()});
const saved=['A','B'].map((account,index)=>({id:'original-'+account,account,profile:'profile-'+account,collected:1,sha256:String(index).repeat(64),snapshot:{version:'fund-assets-screenshot-v1',channel:account==='A'?'甲渠道':'乙渠道',asOf:'2026-10-01',unchanged:true,total:'100',sources:[],rows:[{code:'00000'+(index+1),name:account==='A'?'甲基金':'乙基金',amount:'100',navDate:'2026-10-01',shares:'100',nav:'1'}]}}));
function fundResult(op){return {fund_account_analysis:{version:'fund-account-analysis-v2',accounts:op.accounts,rows:op.accounts.map(account=>({account,conid:account,symbol:account,name:account==='A'?'甲基金':'乙基金',currency:'CNY',category:'FUND',closed:false,profit:'2',realized:null,unrealized_change:null,dividends:null,fees:null,taxes:null,value:'100',quantity:null,capital:null,purchases:null,rate:null,issues:[],records:[]})),from_date:null,to_date:null,allocation:{at_ms:Date.UTC(2026,9,1),currency:'CNY',complete:true,net_assets:'100',holdings:'100',cash:'0',financing:'0',exposure:null,top_five:null,entries:op.accounts.map(id=>({id,name:id,kind:'fund',currency:'CNY',channel:id,source_date:Date.UTC(2026,9,1),disclosure_date:null,value:'100',weight:null})),dimensions:{},issues:[],classifications:[]}}};}
async function fundFixture(withCalendar=false){
 const host=document.createElement('main');host.className='investment-main';document.body.append(host);const root=createRoot(host),cache=new Map(),ops=[];
 const market={all:saved,current:saved,histories:{},loaded:true,error:'',quoteErrors:{},busy:false,reload:async()=>{},refresh:async()=>{}};
 const request=async op=>{ops.push(op);assert.equal(op.action,'fund_account_analysis','this flow must never write');const reply=fundResult(op);if(withCalendar){const at=Date.UTC(2026,9,1);reply.fund_account_analysis.calendar={account:op.accounts.join(':'),currency:'CNY',days:[{key:'2026-10-01',bucket_from_ms:at,bucket_to_ms:at,from_ms:at,to_ms:at,profit:'2',twr:null,mwr:null,principal:null,source_dates:[at],partial:false,issues:[],contributions:[{id:'A',symbol:'A',name:'甲基金',currency:'CNY',profit:'2',rate:null,closed:false}]}],weeks:[],months:[],years:[],stage:[]}}return reply};
 const render=(allowed=true,scope='parent-scope')=>act(async()=>root.render(h(AssetDisplaySession.Provider,{value:cache},h(FundMarketContext.Provider,{value:{scope,value:market}},h(FundAssetWorkspace,{active:true,blocked:!allowed,owner:scope,request:allowed?request:undefined,holdings:null,confirmation:null,reconciliation:null,exposure:null})))));
 const visible=e=>!e.closest('[hidden]');
 const click=label=>act(async()=>{const buttons=[...host.querySelectorAll('button')].filter(e=>visible(e)&&(e.getAttribute('aria-label')??e.textContent.trim())===label);assert.equal(buttons.length,1,label);buttons[0].click()});
 const change=(label,value)=>act(async()=>{const input=host.querySelector(`[aria-label="${label}"]`);assert.ok(input,label);if(input.tagName==='INPUT')Object.getOwnPropertyDescriptor(browser.HTMLInputElement.prototype,'value').set.call(input,value);else input.value=value;input.dispatchEvent(new Event('input',{bubbles:true}));input.dispatchEvent(new Event('change',{bubbles:true}))});
 const back=()=>act(async()=>window.dispatchEvent(new Event('nanfeng:android-back',{cancelable:true})));
 await render();return {host,ops,render,click,change,back,close:async()=>{await act(async()=>root.unmount());host.remove()}};
}
test('fund parent hardware back cannot discard a classification draft',async()=>{
 const f=await fundFixture();try{
  await f.click('账户分析');await f.change('基金渠道','A');await f.click('资产情况');await f.change('分类市场','尚未保存的市场');
  await f.back();
  assert.ok(!!f.host.querySelector('.account-analysis'),'hardware back must keep the production parent analysis mounted');
  assert.equal(f.host.querySelector('[aria-label="分类市场"]').value,'尚未保存的市场');
  assert.match(f.host.querySelector('.account-analysis').textContent,/请先完成或清空分类草稿/);
  await f.click('清空分类草稿');await f.back();assert.equal(!!f.host.querySelector('.account-analysis'),false);
  await f.click('账户分析');assert.equal(f.host.querySelector('[aria-label="基金渠道"]').value,'A');
  assert.equal(f.host.querySelector('[aria-label="账户分析页签"] [aria-pressed="true"]').textContent,'收益情况');
 }finally{await f.close()}
});
for(const kind of ['fund','security'])test(`${kind} ledger modal hardware back closes share and detail before returning to its parent`,async()=>{
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host),cache=new Map();let closes=0;
 const summary={fingerprint:'synthetic-confirmed-fund',query:{at_ms:Date.UTC(2026,9,1),currency:'CNY'},rows:[],fund_portfolio:{scope:{groups:[{account:'A',label:'甲渠道'}],cash_accounts:[]}}};
 if(kind==='security'){delete summary.fund_portfolio;summary.rows=[{account:'A',label:'证券账户'}]}
 const request=async op=>{assert.equal(op.action,kind==='fund'?'fund_ledger_account_analysis':'ledger_security_account_analysis');const value=fundResult(op).fund_account_analysis;return kind==='fund'?{fund_account_analysis:value}:{ledger_security_account_analysis:{...value,version:'ledger-security-analysis-v1',rows:value.rows.map(r=>({...r,category:'STK'})),history:[],issues:[],benchmarks:[]}}};
 const click=label=>act(async()=>{const b=[...host.querySelectorAll('button')].find(e=>(e.getAttribute('aria-label')??e.textContent.trim())===label);assert.ok(b,label);b.click()});
 const back=()=>act(async()=>window.dispatchEvent(new Event('nanfeng:android-back',{cancelable:true})));
 try{
  await act(async()=>root.render(h(AssetDisplaySession.Provider,{value:cache},h(AssetVisualizations,{owner:'modal-owner',current:summary,request,onBack:()=>closes++}))));
  await click(kind==='fund'?'基金盈亏':'个股盈亏');await act(async()=>host.querySelector('.analysis-profit-row').click());await click('分享账户分析');
  await back();assert.equal(closes,0,'modal must not preempt the analysis share');assert.equal(!!host.querySelector('[aria-label="分享内容"]'),false);assert.ok(!!host.querySelector(`[aria-label="${kind==='fund'?'基金':'证券'}盈亏详情"]`));
  await back();assert.equal(closes,0);assert.equal(!!host.querySelector(`[aria-label="${kind==='fund'?'基金':'证券'}盈亏详情"]`),false);
  await back();assert.equal(closes,1);
 }finally{await act(async()=>root.unmount());host.remove()}
});
test('fund parent restores channel, reading and privacy after nested returns and clears visible data on lock',async()=>{
 const f=await fundFixture();try{
  await f.click('账户分析');await f.change('基金渠道','B');await f.click('收益情况');await f.click('资金加权');
  await f.click('基金盈亏');await f.change('搜索名称或代码','乙基金');await f.change('盈亏排序','profit_asc');
  await act(async()=>f.host.querySelector('.analysis-profit-row').click());await f.click('分享账户分析');
  await f.back();assert.equal(!!f.host.querySelector('[aria-label="分享内容"]'),false);assert.ok(!!f.host.querySelector('[aria-label="基金盈亏详情"]'));
  await f.back();assert.equal(!!f.host.querySelector('[aria-label="基金盈亏详情"]'),false);assert.equal(f.host.querySelector('[aria-label="搜索名称或代码"]').value,'乙基金');
  await f.click('隐藏分析金额');await f.back();assert.equal(!!f.host.querySelector('.account-analysis'),false);
  await f.click('账户分析');assert.equal(f.host.querySelector('[aria-label="基金渠道"]').value,'B');assert.equal(f.host.querySelector('[aria-label="账户分析页签"] [aria-pressed="true"]').textContent,'收益情况');await f.click('基金盈亏');assert.equal(f.host.querySelector('[aria-label="搜索名称或代码"]').value,'乙基金');assert.equal(f.host.querySelector('[aria-label="盈亏排序"]').value,'profit_asc');assert.ok(!!f.host.querySelector('[aria-label="显示分析金额"]'));
  await f.click('收益情况');assert.equal([...f.host.querySelectorAll('[aria-label="收益率方法"] button')].find(e=>e.textContent==='资金加权').getAttribute('aria-pressed'),'true');
  await f.change('基金渠道','A');await f.click('基金盈亏');assert.equal(f.host.querySelector('[aria-label="搜索名称或代码"]').value,'');assert.match(f.host.querySelector('.analysis-profit-list').textContent,/甲基金/);
  await f.render(false);assert.equal(!!f.host.querySelector('.account-analysis'),false);assert.equal(f.host.querySelectorAll('.analysis-profit-row').length,0);
  await f.render(true,'other-owner');await f.click('账户分析');assert.equal(f.host.querySelector('[aria-label="基金渠道"]').value,'');
 }finally{await f.close()}
});
test('a hidden fund parent cannot consume a mobile back intended for the visible page',async()=>{
 const f=await fundFixture();try{
  await f.click('账户分析');f.host.hidden=true;
  const event=new Event('nanfeng:android-back',{cancelable:true});await act(async()=>window.dispatchEvent(event));
  assert.equal(event.defaultPrevented,false);assert.ok(!!f.host.querySelector('.account-analysis'));
 }finally{f.host.hidden=false;await f.close()}
});
test('fund analysis returns to the original parent scroll position',async()=>{
 const f=await fundFixture();try{
  f.host.scrollTop=420;await f.click('账户分析');await f.change('基金渠道','A');await f.click('资产情况');
  f.host.scrollTop=180;await act(async()=>f.host.dispatchEvent(new Event('scroll')));
  await f.click('返回基金账户');assert.equal(f.host.scrollTop,420);
 }finally{await f.close()}
});
test('fund parent calendar contribution and share return to the same day before the account parent',async()=>{
 const f=await fundFixture(true);try{
  await f.click('账户分析');await f.change('基金渠道','A');await f.click('收益情况');
  const day=[...f.host.querySelectorAll('.analysis-calendar-tile')].find(e=>e.getAttribute('aria-label').startsWith('1，'));assert.ok(day);await act(async()=>day.click());
  await act(async()=>{
   day.dispatchEvent(new browser.PointerEvent('pointerdown',{bubbles:true,clientX:5,clientY:5,pointerType:'touch'}));
   await new Promise(resolve=>setTimeout(resolve,470));
   day.dispatchEvent(new browser.PointerEvent('pointerup',{bubbles:true,pointerType:'touch'}));
  });
  await act(async()=>f.host.querySelector('.analysis-profit-row').click());assert.ok(!!f.host.querySelector('[aria-label="基金盈亏详情"]'));
  await f.click('分享账户分析');await f.back();assert.ok(!!f.host.querySelector('[aria-label="基金盈亏详情"]'));
  await f.back();assert.equal(!!f.host.querySelector('[aria-label="基金盈亏详情"]'),false);await f.back();assert.equal(f.host.querySelector('[aria-label="账户分析页签"] [aria-pressed="true"]').textContent,'收益情况');
  assert.equal(f.host.querySelector('.analysis-calendar-tile[aria-pressed="true"]').getAttribute('aria-label').startsWith('1，'),true);assert.equal(f.host.querySelector('[aria-label="基金渠道"]').value,'A');
  await f.back();assert.equal(!!f.host.querySelector('.account-analysis'),false);
 }finally{await f.close()}
});
test('broker monthly parent keeps its source and reading through nested back and reopen',async()=>{
 const host=document.createElement('main');host.className='investment-main';document.body.append(host);const root=createRoot(host),cache=new Map(),ops=[];
 const projection={version:'broker-account-analysis-v1',account:'U1234567',local_account:account,selected_raw_id:id,periods:[],rows:[{conid:'activity:AAPL',name:'AAPL',symbol:'AAPL',category:'STK',currency:'USD',profit_basis:'reported_mtm',closed:false,profit:'8',realized:null,unrealized_change:null,dividends:null,fees:'0',taxes:null,value:'98',quantity:'1',rate:null,issues:[],records:[]}],activity_history:[{raw_id:id,raw_sha256:sha,report:source.report}],from_date:'2026-10-01',to_date:'2026-10-31',issues:[],snapshot:null,calendar:{account:'U1234567',currency:'USD',days:[],weeks:[],months:[],years:[],stage:[]},risk:null};
 const request=async op=>{ops.push(op);if(op.action==='broker_activity_sources')return {broker_activity_sources:{source:sha,reports:[source]}};if(op.action==='broker_asset_snapshot_read')return {broker_asset_snapshot:null};assert.equal(op.action,'broker_activity_analysis');assert.equal(op.id,id);assert.equal(op.source,sha);return {broker_activity_analysis:projection}};
 const render=(allowed=true,scope='broker-owner')=>act(async()=>root.render(h(AssetDisplaySession.Provider,{value:cache},h(AssetLiveContext.Provider,{value:false},h(BrokerCredentialsContext.Provider,{value:{scope,owner:scope,request:async()=>({}),month:async()=>({view:{source:sha,raw:[],jobs:[],has_more:false}})}},h(BrokerStatementAssets,{request:allowed?request:undefined}))))));
 const click=label=>act(async()=>{const b=[...host.querySelectorAll('button')].find(e=>!e.closest('[hidden]')&&(e.getAttribute('aria-label')??e.textContent.trim())===label);assert.ok(b,label);b.click()});
 const back=()=>act(async()=>window.dispatchEvent(new Event('nanfeng:android-back',{cancelable:true})));
 try{
  await render();const origin=host.querySelector('[data-action="analysis"]');origin.focus();host.scrollTop=420;await click('账户分析');await click('资产情况');assert.match(host.querySelector('.account-analysis').textContent,/账户风险/);
  await click('个股盈亏');await act(async()=>host.querySelector('.analysis-profit-row').click());await click('分享账户分析');await back();assert.equal(!!host.querySelector('[aria-label="分享内容"]'),false);assert.ok(!!host.querySelector('[aria-label="证券盈亏详情"]'));
  await back();assert.equal(!!host.querySelector('[aria-label="证券盈亏详情"]'),false);host.scrollTop=180;await back();assert.equal(!!host.querySelector('.account-analysis'),false);assert.equal(host.scrollTop,420,'restore broker parent scroll');assert.equal(document.activeElement,origin,'restore broker entry focus');
  await click('账户分析');assert.equal(host.querySelector('[aria-label="账户分析页签"] [aria-pressed="true"]').textContent,'收益情况');await click('个股盈亏');assert.match(host.querySelector('.analysis-profit-list').textContent,/苹果/);
  host.hidden=true;const hiddenBack=new Event('nanfeng:android-back',{cancelable:true});await act(async()=>window.dispatchEvent(hiddenBack));assert.equal(hiddenBack.defaultPrevented,false);assert.ok(host.querySelector('.account-analysis'));host.hidden=false;
  host.scrollTop=211;await click('返回盈透账户');assert.equal(host.scrollTop,420);assert.equal(document.activeElement,origin);
  await click('账户分析');host.scrollTop=777;await render(false,'locked');assert.equal(!!host.querySelector('.account-analysis'),false);assert.equal(host.scrollTop,777,'lock must discard old parent restoration');
  await render(true,'new-broker-owner');assert.equal(!!host.querySelector('.account-analysis'),false);assert.equal(host.scrollTop,777);assert.ok(ops.filter(o=>o.action==='broker_activity_analysis').length>=2);
 }finally{await act(async()=>root.unmount());host.remove()}
});
test('Eastmoney parent preserves original currency and follows detail/share/back without history requests',async()=>{
 const host=document.createElement('main');host.className='investment-main';document.body.append(host);const root=createRoot(host),cache=new Map(),ops=[];
 const at=Date.UTC(2026,9,20),record={id:'eastmoney-synthetic',snapshot:{version:1,broker:'eastmoney',captured_ms:at,source_hashes:['e'.repeat(64)],total_wan:'1.25',securities_wan:'0.20',available_cny:'100.00',profit_cny:'20.00',daily_cny:'-2.00',positions:[{symbol:'00002.HK',name:'合成港股',currency:'HKD',quantity:'100',market_value:'2000',buy_price:'19.80',profit:'20',profit_rate:'1.01',daily:'-2',daily_rate:'-0.1',weight:'16',performance_ms:at-86400000}]}};
 const request=async op=>{ops.push(op);assert.equal(op.action,'broker_asset_snapshot_read');return {broker_asset_snapshot:record}};
 const render=allowed=>act(async()=>root.render(h(AssetDisplaySession.Provider,{value:cache},h(AssetLiveContext.Provider,{value:false},h(EastmoneyAssets,{owner:'eastmoney-owner',request:allowed?request:undefined,onOpenLedger:()=>{}})))));
 const click=label=>act(async()=>{const b=[...(host.querySelector('.account-analysis')??host).querySelectorAll('button')].find(e=>(e.getAttribute('aria-label')??e.textContent.trim())===label);assert.ok(b,label);b.click()});
 const back=()=>act(async()=>window.dispatchEvent(new Event('nanfeng:android-back',{cancelable:true})));
 try{
  await render(true);const origin=host.querySelector('[data-action="analysis"]');origin.focus();host.scrollTop=520;await click('账户分析');await click('收益情况');assert.equal(!!host.querySelector('svg[aria-label="收益率历史曲线"]'),false);await click('个股盈亏');assert.match(host.querySelector('.analysis-profit-list').textContent,/港元/);
  await act(async()=>host.querySelector('.analysis-profit-row').click());await click('分享账户分析');await back();assert.ok(!!host.querySelector('[aria-label="证券盈亏详情"]'));await back();assert.equal(!!host.querySelector('[aria-label="证券盈亏详情"]'),false);host.scrollTop=180;await back();assert.equal(!!host.querySelector('.account-analysis'),false);assert.equal(host.scrollTop,520,'restore Eastmoney parent scroll');assert.equal(document.activeElement,origin,'restore Eastmoney entry focus');
  await click('账户分析');assert.equal(host.querySelector('[aria-label="账户分析页签"] [aria-pressed="true"]').textContent,'收益情况');host.hidden=true;const hiddenBack=new Event('nanfeng:android-back',{cancelable:true});await act(async()=>window.dispatchEvent(hiddenBack));assert.equal(hiddenBack.defaultPrevented,false);assert.ok(host.querySelector('.account-analysis'));host.hidden=false;
  host.scrollTop=211;await click('返回东方财富资产');assert.equal(host.scrollTop,520);assert.equal(document.activeElement,origin);
  await click('账户分析');host.scrollTop=777;await render(false);assert.equal(!!host.querySelector('.account-analysis'),false);assert.equal(host.scrollTop,777);assert.equal(ops.length,1);
  await render(true);assert.equal(!!host.querySelector('.account-analysis'),false);assert.equal(host.scrollTop,777);
 }finally{await act(async()=>root.unmount());host.remove()}
});

// Synthetic monthly source reused from the existing production-parent fixture.
const sha='a'.repeat(64),id='b'.repeat(64),account='c'.repeat(32),line={line:20};
const source={binding:{archive_id:id,sha256:sha,account,broker_account:'U1234567',period:'2026-10',account_as_printed:'U***4567',parser_version:'v1',confirmed_ms:1},archive:{id,sha256:sha,account,broker_account:'U1234567',period:'2026-10',version:1,name:'synthetic.pdf'},report:{parser_version:'v1',source_sha256:sha,period:'2026-10',account_as_printed:'U***4567',currency:'USD',nav:{Total:{opening:'100',closing:'113',change:'13',source:line},Cash:{opening:'10',closing:'15',change:'5',source:line},Stock:{opening:'90',closing:'98',change:'8',source:line}},reported_twr_percent:'13.00',positions:[{symbol:'AAPL',currency:'USD',quantity:'1',multiplier:'1',cost_price:'90',cost_basis:'90',close_price:'98',value:'98',unrealized_profit:'8',source:line}],stock_profit:[{symbol:'AAPL',prior_quantity:'1',current_quantity:'1',position_profit:'8',transaction_profit:'0',commission:'0',other:'0',total_profit:'8',source:line}],account_binding_required:true,authenticity_verified:false,daily_nav_available:false,issues:['无每日NAV']}};

// Synthetic PA/Flex originals enter through the production broker parent, not a direct analysis mount.
const dailySource='9'.repeat(64),flexSource='8'.repeat(64);
const dailyArchives=['A','B'].map((tag,i)=>({id:String(i+1).repeat(64),sha256:String(i+3).repeat(64),account:'local-'+tag,broker_account:'U123456'+(i+1),currency:'USD',measure:'TWR',from_date:'2026-10-01',to_date:'2026-10-02',version:1,name:tag+'.csv',archived_ms:1}));
const flexArchives=dailyArchives.map((d,i)=>({...d,id:String(i+5).repeat(64),sha256:String(i+6).repeat(64),name:i+'.xml'}));
function dailyOriginal(d){return {version:'ibkr-pa-daily-evidence-v1',sha256:d.sha256,account:d.broker_account,currency:'USD',measure:'TWR',analysis_period:'2026-10-01 - 2026-10-02',authenticity_verified:false,points:[{date:'2026-10-02',nav:d===dailyArchives[0]?'101':'202',nav_text:d===dailyArchives[0]?'101':'202',daily_percent:'1',daily_percent_text:'1',cumulative_percent:'1',cumulative_percent_text:'1',nav_line:1,daily_line:2,cumulative_line:3}]};}
function dailyProjection(d,flex){return {version:'broker-account-analysis-v1',account:d.broker_account,local_account:d.account,selected_raw_id:d.id,periods:[],rows:[],activity_history:[],from_date:d.from_date,to_date:d.to_date,snapshot:null,issues:[],performance:{account:d.broker_account,currency:'USD',from_ms:Date.UTC(2026,9,1),points:[{at_ms:Date.UTC(2026,9,2),source:d.sha256,net_assets:null,profit:null,twr:{status:'not_available',reason:'synthetic boundary fixture'},mwr_period:null,mwr_period_issue:'synthetic boundary fixture',mwr_annualized:{status:{status:'not_available'}},external_flows:[],issues:['isolated transport fixture']}]},allocation:flex?{at_ms:Date.UTC(2026,9,2),currency:'USD',complete:false,net_assets:null,holdings:null,cash:null,financing:null,exposure:null,top_five:null,flex_source:{sha256:flex.sha256,date:'2026-10-02'},entries:[],dimensions:{},issues:[],classifications:[]}:null};}
async function dailyParent({flex=false,multi=false,pending=false}={}){
 const host=document.createElement('main');host.className='investment-main';document.body.append(host);const root=createRoot(host),ops=[],cache=new Map();let finish;
 if(flex){const d=dailyArchives[0];cache.set('flex:'+JSON.stringify(['daily-owner',d.broker_account,d.account,d.id,dailySource]),flexArchives[0].id)}
 const request=async op=>{
  ops.push(op);
  if(op.action==='broker_activity_sources')return {broker_activity_sources:{source:sha,reports:[],daily_source:dailySource,daily_sources:multi?dailyArchives:[dailyArchives[0]]}};
  if(op.action==='broker_asset_snapshot_read')return {broker_asset_snapshot:null};
  if(op.action==='broker_flex_daily_sources')return {broker_flex_daily_sources:{source:flexSource,records:flexArchives}};
  const d=dailyArchives.find(d=>d.id===(op.pa_id??op.id));assert.ok(d,'analysis stays on an explicit PA original');
  if(op.action==='broker_daily_read')return {broker_daily_report:dailyOriginal(d)};
  assert.ok(['broker_daily_analysis','broker_flex_daily_analysis'].includes(op.action),'unexpected operation '+op.action);
  if(op.action==='broker_flex_daily_analysis'){assert.equal(op.pa_source,dailySource);assert.equal(op.source,flexSource);assert.equal(op.id,flexArchives[dailyArchives.indexOf(d)].id)}else assert.equal(op.source,dailySource);
  const reply={broker_activity_analysis:dailyProjection(d,op.action==='broker_flex_daily_analysis'?flexArchives[dailyArchives.indexOf(d)]:null)};
  if(pending){return new Promise(resolve=>{finish=()=>resolve(reply)})}return reply;
 };
 const render=(scope='daily-owner',allowed=true)=>act(async()=>root.render(h(AssetDisplaySession.Provider,{value:cache},h(AssetLiveContext.Provider,{value:false},h(BrokerCredentialsContext.Provider,{value:{scope,owner:scope,request:async()=>({}),month:async()=>({view:{source:sha,raw:[],jobs:[],has_more:false}})}},h(BrokerStatementAssets,{request:allowed?request:undefined}))))));
 const click=label=>act(async()=>{const b=[...host.querySelectorAll('button')].filter(e=>!e.closest('[hidden]')&&(e.getAttribute('aria-label')??e.textContent.trim())===label);assert.equal(b.length,1,label);b[0].click()});
 const choose=async d=>{await click('更多');await click('导入记录');await act(async()=>{const select=host.querySelector('[aria-label="盈透分析来源"]');select.value='daily:'+d.id;select.dispatchEvent(new Event('change',{bubbles:true}))});await click('返回更多');await click('返回盈透资产')};
 await render();return {host,ops,cache,click,choose,render,finish:()=>finish?.(),close:async()=>{await act(async()=>root.unmount());host.remove()}};
}
for(const flex of [false,true])test(`broker daily parent preserves exact ${flex?'PA and Flex':'PA'} source and restores parent on return`,async()=>{
 const f=await dailyParent({flex});try{
  assert.match(f.host.querySelector('.asset-total-value').textContent,/101/);const origin=f.host.querySelector('[data-action="analysis"]');origin.focus();f.host.scrollTop=610;
  await f.click('账户分析');assert.ok(f.host.querySelector('.account-analysis'));const reads=f.ops.filter(o=>o.action==='broker_daily_analysis'||o.action==='broker_flex_daily_analysis');assert.ok(reads.length);assert.ok(reads.every(o=>o.action===(flex?'broker_flex_daily_analysis':'broker_daily_analysis')));
  assert.equal(f.host.querySelectorAll('[role="alert"]').length,0);f.host.scrollTop=123;await f.click('返回盈透账户');assert.equal(f.host.scrollTop,610);assert.equal(document.activeElement,origin);
  await f.click('账户分析');assert.ok(f.host.querySelector('.account-analysis'));assert.equal(f.ops.filter(o=>o.action==='broker_month_statement_read').length,0);
 }finally{await f.close()}
});
test('broker daily multi-account parent preserves explicit original selection across analysis returns',async()=>{
 const f=await dailyParent({multi:true});try{
  for(const d of [dailyArchives[0],dailyArchives[1],dailyArchives[0]]){
   await f.choose(d);assert.match(f.host.querySelector('.asset-total-value').textContent,d===dailyArchives[0]?/101/:/202/);
   f.host.scrollTop=720;await f.click('账户分析');assert.ok(f.host.querySelector('.account-analysis'));
   const op=f.ops.filter(o=>o.action==='broker_daily_analysis').at(-1);assert.equal(op.id,d.id);assert.equal(op.source,dailySource);
   await f.click('资产情况');f.host.scrollTop=147;await f.click('返回盈透账户');assert.equal(f.host.scrollTop,720);
   await f.click('更多');await f.click('导入记录');assert.equal(f.host.querySelector('[aria-label="盈透分析来源"]').value,'daily:'+d.id);await f.click('返回更多');await f.click('返回盈透资产');
  }
 }finally{await f.close()}
});
test('broker daily parent discards a pending old identity read and cannot restore its old scroll',async()=>{
 const f=await dailyParent({pending:true});try{
  f.host.scrollTop=610;await f.click('账户分析');assert.ok(f.host.querySelector('.account-analysis'));
  f.host.scrollTop=777;await f.render('new-daily-owner',false);await act(async()=>f.finish());assert.equal(f.host.querySelector('.account-analysis'),null);assert.equal(f.host.scrollTop,777);
  await f.render('new-daily-owner');assert.equal(f.host.querySelector('.account-analysis'),null);assert.equal(f.host.scrollTop,777);
 }finally{await f.close()}
});
