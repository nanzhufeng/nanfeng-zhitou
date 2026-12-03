import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const browser=new Window({settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const n of ['window','document','HTMLElement','Event','MouseEvent','Node'])globalThis[n]=n==='window'?browser:browser[n];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {BrokerAccountAnalysis,FundAccountAnalysis,LedgerAccountAnalysis}=await server.ssrLoadModule('/src/AccountAnalysisWorkspace.tsx');
const {AssetDisplaySession}=await server.ssrLoadModule('/src/AssetDisplaySession.tsx');

after(async()=>{await server.close();await browser.happyDOM.close()});
const row=(conid,profit,extra={})=>({conid,symbol:'SYN'+conid,name:'合成证券'+conid,currency:'USD',category:'STK',closed:true,profit,realized:profit,unrealized_change:'0',dividends:'0',fees:'1',taxes:'0',value:'0',quantity:'0',capital:'100',purchases:'0',rate:profit===null?null:'0.1',issues:[],records:[{kind:'trade',source:{side:'SELL',quantity:'2',price:'130',date_time_text:'20260203;120000'}}],...extra});
const report=(account)=>({version:'broker-account-analysis-v1',account,selected_raw_id:'raw',periods:[],rows:[row('1','9007199254740993.01'),row('2','9007199254740993.02'),row('3','-2'),row('4','0'),row('5',null)].map(r=>({...r,name:r.name+' · '+account})),from_date:'2026-02-01',to_date:'2026-02-28',issues:[],snapshot:null});
const point={at_ms:Date.parse('2026-02-28'),source:'private-source',net_assets:'2222',profit:'22',twr:{status:'available',interval:{lower:'0.02',upper:'0.02'}},mwr_period:{lower:'0.03',upper:'0.03'},mwr_annualized:{status:{status:'unique',root:{lower:'0.42',upper:'0.42'}}},external_flows:[],issues:[]};
const value={...report('A'),rows:[row('1','777')],performance:{account:'A',currency:'USD',from_ms:Date.parse('2026-02-01'),points:[point]},principal_return:{principal:'1000',net_profit:'200',rate:{lower:'0.2',upper:'0.2'},issue:null},principal_dates:['2026-02-28'],allocation:{at_ms:point.at_ms,currency:'USD',complete:true,net_assets:'2222',holdings:'1889',cash:'333',financing:'0',exposure:null,top_five:null,entries:[],dimensions:{},issues:[]}};
test('sharing follows return method and asset tab instead of exporting security profits',async()=>{
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node);
 const render=masked=>act(async()=>root.render(h(BrokerAccountAnalysis,{scope:'share',account:'A',rawId:'raw',source:'A',request:async()=>({broker_account_analysis:value}),masked,onBack(){},initialTab:'收益情况',benchmarkRead:async()=>{throw Error('local only')}})));
 const click=async label=>act(async()=>{const b=[...node.querySelectorAll('button')].find(b=>(b.getAttribute('aria-label')||b.textContent.trim())===label);assert.ok(b,label);b.click()});
 const copyView=async()=>{await click('分享账户分析');await click('查看文字摘要')};
 const exit=async()=>{await click('返回图片预览');await click('关闭分享内容')};
 const share=()=>node.querySelector('[aria-label="账户分析分享文本"]').value;
 try{
  await render(false);await click('分享账户分析');
  assert.equal(node.querySelectorAll('[aria-label="分享图片类型"] button').length,5);
  assert.match(node.querySelector('canvas').getAttribute('aria-label'),/累计收益率.*2%/);
  await click('查看文字摘要');assert.match(share(),/收益情况/);assert.match(share(),/时间加权收益率.*2%/);assert.match(share(),/区间收益.*22 USD/);assert.ok(!share().includes('777'));
  await exit();await click('资金加权');await copyView();assert.match(share(),/资金加权收益率.*3%/);assert.ok(!share().includes('42%'));
  await exit();await click('本金收益率');await copyView();assert.match(share(),/累计净收益.*200 USD/);assert.match(share(),/已确认本金.*1000 USD/);assert.match(share(),/本金收益率.*20%/);
  await exit();await click('资产情况');await copyView();assert.match(share(),/账户净资产.*2222 USD/);assert.match(share(),/现金余额.*333 USD/);assert.match(share(),/融资.*0 USD/);assert.ok(!share().includes('777'));
  await exit();await click('隐藏分析金额');await click('分享账户分析');assert.match(node.querySelector('canvas').getAttribute('aria-label'),/金额已隐藏/);
  assert.ok([...node.querySelectorAll('button')].find(b=>b.textContent==='分享图片').disabled);
  await click('查看文字摘要');for(const n of ['2222','1889','333','20%'])assert.ok(!share().includes(n));assert.match(share(),/••••/);
  await render(true);assert.ok(!share().includes('333'));
 }finally{await act(async()=>root.unmount());node.remove()}
});
test('missing returns never borrow other methods and exact amounts survive sharing',async()=>{
 const {accountAnalysisShare}=await server.ssrLoadModule('/src/accountAnalysisShare.ts');
 const own={...value,performance:{...value.performance,points:[{...point,profit:'9007199254740993.01',mwr_period:null}]},benchmarks:[{id:'sp500',points:[{at_ms:point.at_ms,twr:{lower:'0.8',upper:'0.8'},mwr_period:null}],daily_points:[]}]};
 const options={value:own,rows:own.rows,masked:false,accountLabel:'盈透账户',tab:'收益情况',method:'资金加权',metric:'收益率',benchmarks:['sp500','ndx']};
 const text=accountAnalysisShare(options);assert.match(text,/9007199254740993\.01 USD/);assert.match(text,/资金加权收益率 —/);assert.match(text,/标普500 · 资金加权 —/);assert.ok(!text.includes('80%'));assert.ok(!text.includes('777'));assert.ok(!text.includes('private-source'));
 const hidden=accountAnalysisShare({...options,masked:true});assert.ok(!hidden.includes('900719925'));assert.match(hidden,/••••/);
 const empty=accountAnalysisShare({...options,value:{...own,performance:null,principal_return:undefined},method:'本金收益率'});assert.match(empty,/已确认本金 —/);assert.match(empty,/本金收益率 —/);
});
test('fund channel changes remove old share while pending and access removal clears it',async()=>{
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node),cache=new Map();let release,hold=false;
 const request=async op=>{if(hold)await new Promise(r=>release=r);return {fund_account_analysis:{version:'fund-account-analysis-v1',accounts:op.accounts,rows:op.accounts.map(id=>row(id,id==='A'?'101':'202',{account:id,channel:'渠道'+id,category:'FUND'})),from_date:null,to_date:null}}};
 const render=allowed=>act(async()=>root.render(h(AssetDisplaySession.Provider,{value:cache},h(FundAccountAnalysis,{scope:'sharing-private',initialTab:'基金盈亏',account:'A:B',accounts:[{id:'A',label:'渠道A'},{id:'B',label:'渠道B'}],request:allowed?request:undefined,masked:false,onBack(){}}))));
 const click=label=>act(async()=>node.querySelector('[aria-label="'+label+'"]').click());
 const open=async()=>{await click('分享账户分析');await click('查看文字摘要')};
 try{
  await render(true);await open();assert.match(node.querySelector('textarea').value,/渠道B/);
  await click('返回图片预览');await click('关闭分享内容');
  hold=true;
  await act(async()=>{const e=node.querySelector('[aria-label="基金渠道"]');e.value='A';e.dispatchEvent(new Event('change',{bubbles:true}))});
  assert.ok(node.querySelector('[aria-label="分享账户分析"]').disabled);assert.equal(node.querySelector('textarea'),null);
  await act(async()=>release());await open();assert.match(node.querySelector('textarea').value,/渠道A/);assert.ok(!node.querySelector('textarea').value.includes('渠道B'));
  await render(false);assert.equal(node.querySelector('textarea'),null);
 }finally{await act(async()=>root.unmount());node.remove()}
});
test('exported benchmark reference retains original currency, index basis and missing FX restriction',async()=>{
 const {accountAnalysisShare}=await server.ssrLoadModule('/src/accountAnalysisShare.ts');
 const issue='缺少逐日汇率，仅展示指数原币价格收益参考';
 const benchmark={id:'sp500',currency:'USD',price_return:true,source:'公开指数来源',timezone:'America/New_York',issue,
  points:[{at_ms:point.at_ms,twr:{lower:'0.08',upper:'0.08'},twr_lead_pp:null,mwr_period:null,mwr_lead_pp:null,mwr_issue:'无法按相同资金流比较'}],daily_points:[],principal_points:[]};
 const own={...value,performance:{...value.performance,currency:'CNY'},benchmarks:[benchmark]};
 const options={value:own,rows:own.rows,masked:false,accountLabel:'基金账户',tab:'收益情况',method:'时间加权',metric:'收益率',benchmarks:['sp500']};
 const text=accountAnalysisShare(options);assert.match(text,/区间收益 22 CNY/);assert.match(text,/标普500 · 时间加权 8%/);assert.match(text,/指数口径 USD · 价格指数（不含现金分红再投资）/);assert.ok(text.includes(issue));assert.match(text,/公开指数来源 · America\/New_York/);assert.match(text,/差值 — 个百分点/);
 const mwr=accountAnalysisShare({...options,method:'资金加权'});assert.match(mwr,/标普500 · 资金加权 —/);assert.ok(!mwr.includes('8%'));assert.match(mwr,/无法按相同资金流比较/);
 const hidden=accountAnalysisShare({...options,masked:true});assert.ok(!hidden.includes('8%'));assert.ok(hidden.includes(issue));assert.ok(!hidden.includes('private-source'));
 const risk={samples:20,annualized:false,interval_ms:604800000,volatility:null,sharpe:null,beta:[{id:'sp500',value:null,issue:'缺少逐日汇率，无法计算Beta'}],issues:['Sharpe缺少本人参考收益']};
 const assetText=accountAnalysisShare({...options,value:{...own,risk},tab:'资产情况'});assert.match(assetText,/采样口径 每区间 7 天/);assert.match(assetText,/缺少逐日汇率，无法计算贝塔系数/);assert.match(assetText,/夏普比率缺少本人参考收益/);assert.match(assetText,/夏普比率 —/);
 const unspecified=accountAnalysisShare({...options,value:{...own,benchmarks:[{...benchmark,price_return:false}]}});assert.ok(!unspecified.includes('全收益指数'));
});

test('risk sharing preserves the applied reference and its interval while masking private assumptions',async()=>{
 const {accountAnalysisShare}=await server.ssrLoadModule('/src/accountAnalysisShare.ts');
 const risk={samples:20,annualized:false,interval_ms:86400000,volatility:{lower:'0.188096031215',upper:'0.188096031217'},sharpe:{lower:'0.088607',upper:'0.088608'},beta:[],issues:[],reference:{interval_ms:86400000,per_interval:'0',source:'本人明确的同区间零参考假设'}};
 const options={value:{...value,risk},rows:value.rows,masked:false,accountLabel:'基金账户',tab:'资产情况',method:'时间加权',metric:'收益率',benchmarks:[]};
 const text=accountAnalysisShare(options);assert.match(text,/夏普比率 0\.0886/);assert.match(text,/无风险参考收益（每区间小数） 0/);assert.match(text,/参考适用区间 每区间 1 天/);assert.match(text,/参考来源 本人明确的同区间零参考假设/);
 const trading={...risk,reference:{sampling:'trading_sessions',per_interval:'0.000123456789',source:'明确的每交易区间参考'}};
 const tradingText=accountAnalysisShare({...options,value:{...value,risk:trading}});assert.match(tradingText,/无风险参考收益（每区间小数） 0\.000123456789/);assert.match(tradingText,/参考适用区间 每个交易区间/);assert.match(tradingText,/参考来源 明确的每交易区间参考/);
 const hidden=accountAnalysisShare({...options,masked:true});assert.match(hidden,/无风险参考收益（每区间小数） ••••/);assert.match(hidden,/参考来源 ••••/);assert.doesNotMatch(hidden,/本人明确|0\.0886/);
 const missing=accountAnalysisShare({...options,value:{...value,risk:{...risk,reference:null,sharpe:null}}});assert.match(missing,/夏普比率 —/);assert.doesNotMatch(missing,/无风险参考收益（每区间小数）/);
});

test('image cards preserve exact rank order, scope, and observed sources',async()=>{
 const {accountShareCard,hasShareContent}=await server.ssrLoadModule('/src/accountShareCards.ts');
 const options={masked:false,fund:false,method:'时间加权'};
 const input={...value,rows:[...report('A').rows,{...row('hk','10000000'),currency:'HKD'},{...row('execution','99999'),profit_basis:'reported_execution'}]};
 const winner=accountShareCard(input,'winners',options);
 assert.deepEqual(winner.currencies,['HKD','USD']);
 assert.deepEqual(winner.ranks.map(r=>r.amount),['9007199254740993.02','9007199254740993.01']);
 assert.deepEqual(accountShareCard(input,'winners',{...options,currency:'HKD'}).ranks.map(r=>r.amount),['10000000']);
 assert.deepEqual(accountShareCard(input,'losers',options).ranks.map(r=>r.amount),['-2']);
 const hidden=accountShareCard(input,'assets',{...options,masked:true});
 assert.equal(hidden.metric,null);assert.equal(hidden.period,'');assert.deepEqual(hidden.series,[]);assert.equal(hasShareContent(hidden),false);
 const amount=accountShareCard({...input,performance:{...input.performance,points:[{...point,profit:null}]}},'profit',options);
 assert.equal(amount.metric,null);assert.equal(hasShareContent(amount),false);
});
