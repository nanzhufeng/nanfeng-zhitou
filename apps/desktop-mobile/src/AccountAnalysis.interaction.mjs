import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const browser=new Window({settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const n of ['window','document','HTMLElement','Event','MouseEvent','Node'])globalThis[n]=n==='window'?browser:browser[n];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {BrokerAccountAnalysis,FundAccountAnalysis,LedgerAccountAnalysis}=await server.ssrLoadModule('/src/AccountAnalysisWorkspace.tsx');
const {AssetDisplaySession,ReadonlyAnalysisSelection}=await server.ssrLoadModule('/src/AssetDisplaySession.tsx');
const {profitRows,analysisShareText}=await server.ssrLoadModule('/src/accountAnalysis.ts');
after(async()=>{await server.close();await browser.happyDOM.close()});
const row=(conid,profit,extra={})=>({conid,symbol:'SYN'+conid,name:'合成证券'+conid,currency:'USD',category:'STK',closed:true,profit,realized:profit,unrealized_change:'0',dividends:'0',fees:'1',taxes:'0',value:'0',quantity:'0',capital:'100',purchases:'0',rate:profit===null?null:'0.1',issues:[],records:[{kind:'trade',source:{side:'SELL',quantity:'2',price:'130',date_time_text:'20260203;120000'}}],...extra});
const report=(account)=>({version:'broker-account-analysis-v1',account,selected_raw_id:'raw',periods:[],rows:[row('1','9007199254740993.01'),row('2','9007199254740993.02'),row('3','-2'),row('4','0'),row('5',null)].map(r=>({...r,name:r.name+' · '+account})),from_date:'2026-02-01',to_date:'2026-02-28',issues:[],snapshot:null});
test('exact filters preserve zeros unknowns and precision beyond IEEE integer range',()=>{
 const rows=report('A').rows;const f={sign:'all',category:'',search:'',sort:'profit_desc'};
 assert.deepEqual(profitRows(rows,f).map(r=>r.conid),['2','1','4','3','5']);
 assert.deepEqual(profitRows(rows,{...f,sign:'zero'}).map(r=>r.conid),['4']);
 assert.deepEqual(profitRows(rows,{...f,sign:'loss'}).map(r=>r.conid),['3']);
 assert.ok(!analysisShareText(rows,true,'盈透账户',null,null).includes('9007199254740993'));
});
test('fund channels use an independent request and private lock clears all read surfaces',async()=>{
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node);const ops=[];const cache=new Map();
 const read=async op=>{ops.push(op);assert.equal(op.action,'fund_account_analysis');return {fund_account_analysis:{version:'fund-account-analysis-v1',accounts:op.accounts,rows:op.accounts.map(id=>row(id,id==='A'?'2':'-1',{account:id,channel:'渠道'+id,category:'FUND'})),from_date:null,to_date:null}}};
 const render=allowed=>act(async()=>root.render(h(AssetDisplaySession.Provider,{value:cache},h(FundAccountAnalysis,{scope:'fund-private',initialTab:'基金盈亏',account:'A:B',accounts:[{id:'A',label:'渠道A'},{id:'B',label:'渠道B'}],request:allowed?read:undefined,masked:false,onBack:()=>{}}))));
 try{
  await render(true);assert.equal(node.querySelectorAll('.analysis-profit-row').length,2);assert.match(node.textContent,/基金盈亏/);
  await act(async()=>{const e=node.querySelector('[aria-label="基金渠道"]');e.value='A';e.dispatchEvent(new Event('change',{bubbles:true}))});
  assert.deepEqual(ops.at(-1).accounts,['A']);assert.equal(node.querySelectorAll('.analysis-profit-row').length,1);assert.match(node.textContent,/渠道A/);
  await act(async()=>node.querySelector('[aria-label="分享账户分析"]').click());await act(async()=>node.querySelector('[aria-label="查看文字摘要"]').click());assert.match(node.querySelector('textarea').value,/基金账户/);assert.ok(!node.querySelector('textarea').value.includes('渠道B'));
  await render(false);assert.equal(node.querySelectorAll('.analysis-profit-row').length,0);assert.equal(node.querySelector('textarea'),null);assert.match(node.textContent,/请先解锁/);
 }finally{await act(async()=>root.unmount());node.remove()}
});
test('real component supports filters detail return retry mask and late-account isolation',async()=>{
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node),cache=new Map();let fail=false,held=null,account='A';
 const read=async op=>{assert.equal(op.action,'broker_account_analysis');if(fail)throw Error('offline');if(held)return await held;return {broker_account_analysis:report(account)}};
 const render=(scope='A',masked=false)=>act(async()=>root.render(h(AssetDisplaySession.Provider,{value:cache},h(BrokerAccountAnalysis,{key:scope,scope,account:scope,rawId:'raw',initialTab:'个股盈亏',source:'source',request:read,masked,onBack:()=>{}}))));
 const change=async(label,value)=>act(async()=>{const e=node.querySelector(`[aria-label="${label}"]`);e.value=value;e.dispatchEvent(new Event('change',{bubbles:true}));});
 try{
  await render();assert.equal(node.querySelectorAll('.analysis-profit-row').length,5);assert.match(node.textContent,/已清仓/);
  await change('盈亏筛选','loss');assert.equal(node.querySelectorAll('.analysis-profit-row').length,1);assert.match(node.textContent,/合成证券3/);
  await act(async()=>node.querySelector('.analysis-profit-row').click());assert.ok(node.querySelector('[aria-label="证券盈亏详情"]'));assert.match(node.textContent,/卖出/);
  await act(async()=>node.querySelector('[aria-label="返回个股盈亏"]').click());assert.equal(node.querySelectorAll('.analysis-profit-row').length,1);
  await render('A',true);assert.equal(node.querySelector('.analysis-profit-row>span:last-child strong')?.textContent,'••••');assert.match(node.textContent,/••••/);
  fail=true;account='B';await render('B');assert.match(node.textContent,/读取失败/);assert.equal(node.querySelectorAll('.analysis-profit-row').length,0);
  fail=false;await act(async()=>[...node.querySelectorAll('button')].find(b=>b.textContent==='重试').click());assert.equal(node.querySelectorAll('.analysis-profit-row').length,5);
  let release;held=new Promise(r=>release=r);await render('C');account='D';held=null;await render('D');
  await act(async()=>release({broker_account_analysis:report('C')}));assert.equal(node.querySelector('.analysis-account'),null);assert.match(node.textContent,/合成证券1 · D/);assert.ok(!node.textContent.includes('合成证券1 · C'));assert.equal(node.querySelectorAll('.analysis-profit-row').length,5);
 }finally{await act(async()=>root.unmount());node.remove()}
});
test('formal fund entrance binds verified summary and preserves method-independent privacy across tabs',async()=>{
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node);const cache=new Map();const ops=[];
 const summary={fingerprint:'f'.repeat(64),query:{at_ms:Date.UTC(2026,8,30)}};
 const read=async op=>{ops.push(op);assert.equal(op.action,'fund_ledger_account_analysis');assert.equal(op.summary,summary);return {fund_account_analysis:{version:'fund-account-analysis-v1',accounts:op.accounts,rows:[row('formal','2',{account:'A',category:'FUND',value:'20',closed:false})],principal_return:{principal:'100000',net_profit:'20000',rate:{lower:'0.2',upper:'0.2'},issue:null},principal_dates:['2026-09-30'],from_date:null,to_date:'2026-09-30'}}};
 try{
  await act(async()=>root.render(h(AssetDisplaySession.Provider,{value:cache},h(FundAccountAnalysis,{scope:'formal-private',initialTab:'基金盈亏',account:'A',accounts:[{id:'A',label:'渠道A'}],ledgerSummary:summary,request:read,masked:false,onBack:()=>{}}))));
  assert.equal(ops.length,1);assert.equal(node.querySelectorAll('.analysis-profit-row').length,1);
  await act(async()=>node.querySelector('[aria-label="隐藏分析金额"]').click());assert.equal(node.querySelector('.analysis-profit-row>span:last-child strong').textContent,'••••');
  await act(async()=>[...node.querySelectorAll('[aria-label="账户分析页签"] button')].find(b=>b.textContent==='收益情况').click());assert.equal(node.querySelector('.analysis-return-summary>summary>strong').textContent,'••••');
  await act(async()=>node.querySelector('[aria-label="显示分析金额"]').click());assert.equal(node.querySelector('.analysis-return-summary>summary>strong').textContent,'20%');
  await act(async()=>[...node.querySelectorAll('[aria-label="账户分析页签"] button')].find(b=>b.textContent==='资产情况').click());assert.match(node.querySelector('.analysis-allocation').textContent,/20/);
 }finally{await act(async()=>root.unmount());node.remove()}
});
test('return panel uses Rust interval values and hides every chart read surface',async()=>{
 const {AccountPerformancePanel}=await server.ssrLoadModule('/src/AccountPerformancePanel.tsx');
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node);let method='时间加权',metric='收益率',masked=false;
 const base=Date.UTC(2026,0,1),p=(i,profit,rate)=>({at_ms:base+i*86400000,source:'s'+i,net_assets:'120000',profit,twr:{status:'certified',interval:{lower:rate,upper:rate}},mwr_period:{lower:'0.2',upper:'0.2'},mwr_annualized:{status:{status:'unique',root:{lower:'0.8',upper:'0.8'}}},external_flows:[],issues:[]});
 const performance={account:'A',currency:'USD',from_ms:base,points:[p(30,'10000','0.1'),p(60,'20000','0.15')]};
 const render=()=>root.render(h(AccountPerformancePanel,{performance,principal:{principal:'100000',net_profit:'20000',rate:{lower:'0.2',upper:'0.2'},issue:null},masked,method,metric,onMethod:v=>{method=v;render()},onMetric:v=>{metric=v;render()}}));
 try{await act(async()=>render());assert.match(node.textContent,/15%/);assert.ok(node.querySelector('svg[aria-label="收益率历史曲线"]'));
 await act(async()=>[...node.querySelectorAll('button')].find(b=>b.textContent==='资金加权').click());assert.match(node.textContent,/20%/);assert.match(node.textContent,/80%/);
 await act(async()=>[...node.querySelectorAll('button')].find(b=>b.textContent==='本金收益率').click());assert.match(node.querySelector('.analysis-performance-total').textContent,/20%/);assert.equal(node.querySelector('svg[aria-label="收益率历史曲线"]'),null);
 metric='总资产';await act(async()=>render());assert.ok(node.querySelector('svg[aria-label="总资产历史曲线"]'));
 masked=true;await act(async()=>render());assert.equal(node.querySelector('svg[aria-label="总资产历史曲线"]'),null);assert.ok(!node.textContent.includes('120,000'));assert.equal(node.querySelector('[aria-label="收益曲线日期"]'),null);
 }finally{await act(async()=>root.unmount());node.remove()}
});
test('same component account changes restore independent methods benchmark choices and chart reading',async()=>{
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node),cache=new Map();
 const read=async op=>({broker_account_analysis:report(op.source)});
 const render=account=>act(async()=>root.render(h(AssetDisplaySession.Provider,{value:cache},h(BrokerAccountAnalysis,{scope:'shared',account,rawId:'raw',source:account,request:read,masked:false,onBack:()=>{},initialTab:'收益情况'}))));
 const method=name=>act(async()=>[...node.querySelectorAll('[aria-label="收益率方法"] button')].find(b=>b.textContent===name).click());
 const benchmark=name=>[...node.querySelectorAll('[aria-label="对比指数"] button')].find(b=>b.querySelector('.analysis-index-name')?.textContent===name);
 try{
  await render('A');await method('资金加权');await act(async()=>benchmark('纳斯达克100').click());
  await render('B');assert.equal(benchmark('纳斯达克100').getAttribute('aria-pressed'),'false');assert.equal([...node.querySelectorAll('[aria-label="收益率方法"] button')].find(b=>b.textContent==='时间加权').getAttribute('aria-pressed'),'true');
  await method('本金收益率');await act(async()=>benchmark('上证指数').click());
  await render('A');assert.equal(benchmark('纳斯达克100').getAttribute('aria-pressed'),'true');assert.equal(benchmark('上证指数').getAttribute('aria-pressed'),'false');assert.equal([...node.querySelectorAll('[aria-label="收益率方法"] button')].find(b=>b.textContent==='资金加权').getAttribute('aria-pressed'),'true');
 }finally{await act(async()=>root.unmount());node.remove()}
});
test('daily benchmark cursor never interpolates a missing account valuation',async()=>{
 const {AccountPerformancePanel}=await server.ssrLoadModule('/src/AccountPerformancePanel.tsx');const node=document.createElement('div');document.body.append(node);const root=createRoot(node);const base=Date.UTC(2026,0,1);
 const p=day=>({at_ms:base+day*86400000,source:'s'+day,net_assets:'100',profit:'1',twr:{status:'certified',interval:{lower:'0.01',upper:'0.01'}},mwr_period:{lower:'0.01',upper:'0.01'},mwr_annualized:{status:{status:'unique'}},external_flows:[],issues:[]});
 try{await act(async()=>root.render(h(AccountPerformancePanel,{performance:{account:'A',currency:'USD',from_ms:base,points:[p(30),p(60)]},masked:false,method:'时间加权',metric:'收益率',onMethod:()=>{},onMetric:()=>{},benchmarkChoices:['ndx'],benchmarks:[{id:'ndx',currency:'USD',timezone:'America/New_York',source:'daily receipt',price_return:true,points:[],daily_points:[{at_ms:base+45*86400000,from_ms:base+44*86400000,period_rate:{lower:'0.02',upper:'0.02'},rate:{lower:'0.07',upper:'0.07'},issue:null}],issue:null}]})));
 await act(async()=>{const slider=node.querySelector('[aria-label="收益曲线日期"]');Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(slider,'1');slider.dispatchEvent(new Event('input',{bubbles:true}))});assert.match(node.textContent,/此日期没有账户估值/);assert.match(node.textContent,/7%/);assert.match(node.querySelector('[aria-label="收益同日读数"]').textContent,/2%/);assert.doesNotMatch(node.querySelector('[aria-label="收益同日读数"]').textContent,/—/);assert.ok(!node.querySelector('[aria-label="收益同日读数"]').textContent.includes('领先'));
 }finally{await act(async()=>root.unmount());node.remove()}
});
test('return calendar uses weekdays where appropriate and preserves natural months, zero values and detail state',async()=>{
 const {AccountReturnCalendar}=await server.ssrLoadModule('/src/AccountReturnCalendar.tsx');const node=document.createElement('div');document.body.append(node);const root=createRoot(node);const at=s=>Date.parse(s+'T00:00:00Z');let reading={},masked=false,detail=null;
 const cell=(key,from,to,profit)=>({key,bucket_from_ms:at(from),bucket_to_ms:at(to),from_ms:at(from),to_ms:at(to),profit,twr:{lower:'0.1',upper:'0.1'},mwr:{lower:'0.1',upper:'0.1'},principal:{lower:'0.2',upper:'0.2'},source_dates:[at(to)],partial:false,issues:[],contributions:[{id:'1',symbol:'ABC',name:'示例证券',currency:'USD',profit:'10',rate:'0.1',closed:false}]});
 const value={account:'A',currency:'USD',days:[cell('2026-02-03','2026-02-03','2026-02-03','0')],weeks:[],months:[cell('2026-01','2026-01-01','2026-01-31','10'),cell('2026-02','2026-02-01','2026-02-28','-5')],years:[],stage:[]};
 const render=()=>root.render(h(AccountReturnCalendar,{value,reading,masked,method:'时间加权',onReading:v=>{reading=v;render()},onDetails:(c,r)=>{detail={c,r}}}));const choose=(label,text)=>act(async()=>[...node.querySelectorAll(`[aria-label="${label}"] button`)].find(b=>b.textContent===text||b.getAttribute('aria-label')===text).click());
 try{await act(async()=>render());assert.equal(node.querySelectorAll('.analysis-calendar-weekdays span').length,5);assert.equal(node.querySelectorAll('.analysis-calendar-tile').length,20);const zero=[...node.querySelectorAll('.analysis-calendar-tile')].find(b=>b.getAttribute('aria-label').startsWith('3，'));await act(async()=>zero.click());assert.match(zero.textContent,/0\.00/);assert.match(node.querySelector('.analysis-calendar-total').textContent,/2026年2月总收益额-5\.00/);assert.equal(node.querySelector('[data-date="2026-02-04"]').textContent.trim(),'4');
 detail=null;await act(async()=>{zero.dispatchEvent(new window.PointerEvent('pointerdown',{bubbles:true,clientX:5,clientY:5}));await new Promise(resolve=>setTimeout(resolve,480));zero.dispatchEvent(new window.PointerEvent('pointerup',{bubbles:true}))});assert.equal(detail.c.key,'2026-02-03');
 await choose('收益日历视图','柱状图');
 const dailyBars=node.querySelector('.analysis-calendar-bars');
 assert.equal(dailyBars.querySelectorAll('button[data-date]').length,20);
 assert.equal(dailyBars.querySelectorAll('.analysis-calendar-zero').length,1);
 assert.match(dailyBars.style.gridTemplateColumns,/repeat\(20,/);
 await act(async()=>dailyBars.querySelector('[data-date="2026-02-03"]').click());
 assert.match(node.querySelector('[aria-label="所选日收益"]').textContent,/2026-02-03.*0\.00/);
 await act(async()=>dailyBars.querySelector('[data-date="2026-02-04"]').click());
 assert.match(node.querySelector('[aria-label="所选日收益"]').textContent,/暂无收益数据/);
 await choose('收益日历视图','日历');
 await choose('收益日历周期','月');await act(async()=>node.querySelector('[aria-label^="跳转收益日期"]').click());await act(async()=>{const input=node.querySelector('[aria-label="收益日历跳转年月"]');Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(input,'2027-01');input.dispatchEvent(new Event('input',{bubbles:true}));input.dispatchEvent(new Event('change',{bubbles:true}))});await act(async()=>[...node.querySelectorAll('dialog button')].find(b=>b.textContent==='跳转').click());assert.match(node.querySelector('.analysis-calendar-title').textContent,/2027/);await act(async()=>node.querySelector('[aria-label="上一日历周期"]').click());assert.match(node.querySelector('.analysis-calendar-title').textContent,/2026/);assert.equal(node.querySelectorAll('.analysis-calendar-tile').length,12);assert.equal(node.querySelector('.analysis-calendar-tile>span').textContent,'1月');await choose('收益日历视图','柱状图');const bars=[...node.querySelectorAll('.analysis-bar-area i')];assert.equal(bars[0].style.height,'70px');assert.equal(bars[1].style.height,'35px');assert.equal(bars[1].style.top,'50%');
 await choose('收益日历视图','日历');const january=[...node.querySelectorAll('.analysis-calendar-tile')].find(b=>b.querySelector('span').textContent==='1月');await act(async()=>january.click());assert.equal(node.querySelector('[aria-label="收益明细"]'),null);assert.doesNotMatch(node.textContent,/计算方法/);
 await act(async()=>node.querySelector('[aria-label="折叠收益日历"]').click());assert.equal(node.querySelector('.analysis-calendar-grid'),null);await act(async()=>node.querySelector('[aria-label="展开收益日历"]').click());assert.equal(reading.selected,'月:2026-01');
 masked=true;await act(async()=>render());assert.doesNotMatch(node.querySelector('.analysis-calendar-grid').textContent,/10\.00/);assert.match(node.querySelector('.analysis-calendar-grid').textContent,/••••/);
 }finally{await act(async()=>root.unmount());node.remove()}
});
test('fund principal curve reads each historical principal while the lifetime summary stays latest',async()=>{
 const {AccountPerformancePanel}=await server.ssrLoadModule('/src/AccountPerformancePanel.tsx');const node=document.createElement('div');document.body.append(node);const root=createRoot(node);const first=Date.UTC(2026,1,3),last=Date.UTC(2026,1,4),principal=profit=>({principal:'100',net_profit:profit,rate:{lower:profit==='12'?'0.12':'0.13',upper:profit==='12'?'0.12':'0.13'},issue:null});
 const point=(at,profit)=>({at_ms:at,source:String(at),net_assets:'103',profit:'3',principal_return:principal(profit),twr:{status:'certified',interval:{lower:'0.03',upper:'0.03'}},mwr_period:{lower:'0.03',upper:'0.03'},mwr_annualized:{status:{status:'unique'}},external_flows:[],issues:[]});
 try{await act(async()=>root.render(h(AccountPerformancePanel,{performance:{account:'A',currency:'CNY',from_ms:Date.UTC(2026,1,2),points:[point(first,'12'),point(last,'13')]},principal:principal('13'),masked:false,method:'本金收益率',metric:'收益率',chartReading:{cursor_ms:first},onMethod:()=>{},onMetric:()=>{}})));assert.equal(node.querySelector('.analysis-performance-total>span').textContent,'13%');assert.match(node.querySelector('[aria-label="收益同日读数"]').textContent,/12%/);assert.ok(node.querySelector('svg[aria-label="收益率历史曲线"]'));
 }finally{await act(async()=>root.unmount());node.remove()}
});
test('position analysis uses the dated account projection and follows privacy',async()=>{
 const {AccountPerformancePanel}=await server.ssrLoadModule('/src/AccountPerformancePanel.tsx');const node=document.createElement('div');document.body.append(node);const root=createRoot(node);let masked=false;
 const at=Date.UTC(2026,8,30),point={at_ms:at,source:'statement',net_assets:'1100',profit:'100',twr:{status:'certified',interval:{lower:'0.1',upper:'0.1'}},mwr_period:{lower:'0.1',upper:'0.1'},mwr_annualized:{status:{status:'unique'}},external_flows:[],issues:[]};
 const exposure={account:'A',currency:'USD',source:'source',source_date:'2026-09-30',securities_value:'1320',net_assets:'1100',cash:'-220',financing:'220',rate:{lower:'1.2',upper:'1.2'},issue:null};
 const render=()=>root.render(h(AccountPerformancePanel,{exposure,performance:{account:'A',currency:'USD',from_ms:at-86400000,points:[point]},masked,method:'时间加权',metric:'收益率',onMethod:()=>{},onMetric:()=>{}}));
 try{await act(async()=>render());await act(async()=>node.querySelector('input[type="radio"]').click());const pane=node.querySelector('[aria-label="仓位分析结果"]');assert.match(pane.textContent,/120%/);assert.match(pane.textContent,/2026-09-30/);assert.match(pane.textContent,/-220/);const radios=node.querySelectorAll('input[type="radio"]');await act(async()=>radios[2].click());assert.equal(radios[0].checked,false);assert.equal(radios[2].checked,true);assert.equal(node.querySelector('[aria-label="仓位分析结果"]'),null);masked=true;await act(async()=>render());assert.equal(node.querySelector('[aria-label="仓位分析结果"]'),null)}finally{await act(async()=>root.unmount());node.remove()}
});

test('fund benchmarks retain one valid index from older preferences and pass its FX to Rust',async()=>{
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node),cache=new Map(),ops=[],fetches=[];
 cache.set('analysis:fund:fund-benchmark:A:reading',{tab:'收益情况',period:'全部',filter:{sign:'all',category:'',search:'',sort:'profit_desc'},selected:'',scroll:0,benchmarks:['unknown','sp500','csi300','sse','ndx']});
 const read=async op=>{ops.push(op);return {fund_account_analysis:{version:'fund-account-analysis-v1',accounts:op.accounts,rows:[],performance:{account:'A',currency:'CNY',from_ms:null,points:[]},benchmarks:[],from_date:null,to_date:null}}};
 const benchmarkRead=async id=>{fetches.push(id);return {id,body:'isolated receipt',fetched_ms:1}};
 try{
  await act(async()=>{root.render(h(AssetDisplaySession.Provider,{value:cache},h(FundAccountAnalysis,{scope:'fund-benchmark',account:'A',accounts:[{id:'A',label:'渠道A'}],request:read,ledgerSummary:{fingerprint:'f'.repeat(64),query:{at_ms:Date.UTC(2026,8,30)}},benchmarkRead,masked:false,onBack(){}})));await new Promise(r=>setTimeout(r,30));});
  await act(async()=>{await new Promise(r=>setTimeout(r,30));});
  assert.deepEqual([...new Set(fetches)].sort(),['fx_usdcny','sp500']);
  assert.ok(ops.some(op=>op.action==='fund_ledger_account_analysis'&&op.benchmark_histories?.map(h=>h.id).join(',')==='sp500,fx_usdcny'),'fund requests must carry the actual fetched histories into Rust');
 }finally{await act(async()=>root.unmount());node.remove()}
});

test('principal benchmark uses Rust lifetime comparison in legend and preserves privacy',async()=>{
 const {AccountPerformancePanel}=await server.ssrLoadModule('/src/AccountPerformancePanel.tsx');
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node);
 const at=Date.UTC(2026,0,5),own={principal:'200',net_profit:'50',rate:{lower:'0.25',upper:'0.25'},issue:null};
 const point={at_ms:at,source:'actual account source',net_assets:'250',profit:'50',twr:{status:'not_available'},mwr_period:null,mwr_annualized:{status:{status:'not_available'}},external_flows:[],issues:[],principal_return:own};
 const benchmark={id:'csi300',currency:'CNY',timezone:'Asia/Shanghai',source:'literal domain receipt',price_return:true,points:[],principal_points:[{at_ms:at,origin_ms:Date.UTC(2025,0,2),principal:'200',rate:{lower:'0.2',upper:'0.2'},lead_pp:{lower:'5',upper:'5'},quote_ms:at,issue:null}],issue:null};
 const render=masked=>root.render(h(AccountPerformancePanel,{performance:{account:'A',currency:'CNY',from_ms:at-86400000,points:[point]},principal:own,principalDates:['2026-01-05'],benchmarks:[benchmark],benchmarkChoices:['csi300'],masked,method:'本金收益率',metric:'收益率',onMethod(){},onMetric(){}}));
 try {await act(async()=>render(false));const summary=node.querySelector('.analysis-return-summary-card');const legend=node.querySelector('.analysis-curve-legend');assert.match(summary.textContent,/25%/);assert.match(summary.textContent,/20%/);assert.equal(legend.querySelector('.analysis-lead strong').textContent,'5%');assert.match(legend.lastElementChild.textContent,/跑赢指数/);assert.doesNotMatch(node.textContent,/收益来源|指数来源与口径/);await act(async()=>render(true));assert.doesNotMatch(summary.textContent,/25%|20%/);assert.match(summary.textContent,/••••/);assert.match(legend.lastElementChild.textContent,/••••/);}finally{await act(async()=>root.unmount());node.remove()}
});

test('optional capital history stays inside the calibration form and can be removed',async()=>{
 const {PrincipalHistoryFields}=await server.ssrLoadModule('/src/PrincipalHistoryFields.tsx');
 const {validatePrincipalHistory}=await server.ssrLoadModule('/src/principalHistory.ts');
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node);let value;
 const render=()=>root.render(h(PrincipalHistoryFields,{value,onChange(v){value=v;render()}}));
 try {await act(async()=>render());assert.equal(node.querySelectorAll('input[type="date"]').length,0);await act(async()=>node.querySelector('input[type="checkbox"]').click());assert.equal(node.querySelectorAll('input[type="date"]').length,2);await act(async()=>[...node.querySelectorAll('button')].find(b=>b.textContent==='添加投入或取出').click());assert.equal(value.flows.length,1);await act(async()=>[...node.querySelectorAll('button')].find(b=>b.textContent==='移除此笔').click());assert.equal(value.flows.length,0);await act(async()=>node.querySelector('input[type="checkbox"]').click());assert.equal(value,undefined);
 const valid={start_date:'2025-01-02',through_date:'2026-01-05',opening:'100',flows:[{date:'2025-01-03',amount:'100'}]};assert.doesNotThrow(()=>validatePrincipalHistory(valid,'2026-01-05','200'));assert.throws(()=>validatePrincipalHistory(valid,'2026-01-05','201'),/不一致/);assert.doesNotThrow(()=>validatePrincipalHistory(valid,'2026-01-06','250'),'expired history remains evidence and cannot silently extend itself');
 }finally{await act(async()=>root.unmount());node.remove()}
});

test('formal allocation renders Rust weights signed cash and disclosure dates without unmasking values',async()=>{
 const {AccountAllocationView}=await server.ssrLoadModule('/src/AccountAllocationView.tsx');const node=document.createElement('div');document.body.append(node);const root=createRoot(node);const bound=n=>({lower:n,upper:n}),at=Date.UTC(2026,0,6);
 const value={at_ms:at,currency:'CNY',complete:true,net_assets:'100',holdings:'120',cash:'-20',financing:'50',exposure:bound('1.2'),top_five:bound('1'),entries:[{id:'F',name:'正式基金',kind:'fund',currency:'CNY',channel:'独立渠道',source_date:at,disclosure_date:at+86400000,value:'120',weight:bound('1.2')}],dimensions:{industry:[{name:'未披露',value:'120',weight:bound('1.2')}]},issues:[],lookthrough:[{group:'F',fund:'正式基金',as_of_ms:at-86400000,published_ms:at,collected_ms:at+1,source:'独立基金报告',coverage:'partial',quality:'confirmed',components:[{instrument:'S',name:'底层证券',weight:'0.5',value:'60',nested:false}]}]};
 const render=masked=>root.render(h(AccountAllocationView,{value,masked,show:v=>masked?'••••':v??'—'}));
 try{await act(async()=>render(false));assert.match(node.textContent,/120%/);assert.match(node.textContent,/-20/);assert.match(node.textContent,/50/);assert.match(node.textContent,/未披露/);assert.match(node.textContent,/部分披露/);assert.match(node.textContent,/2026-01-05/);await act(async()=>render(true));assert.doesNotMatch(node.textContent,/120%|50%/);assert.match(node.textContent,/••••/)}finally{await act(async()=>root.unmount());node.remove()}
});

test('formal principal keeps the confirmation id after a lost response and refreshes only after receipt',async()=>{
 const {ScopePrincipalForm}=await server.ssrLoadModule('/src/ScopePrincipalForm.tsx');const node=document.createElement('div');document.body.append(node);const root=createRoot(node),ops=[];let saved=0;
 const request=async op=>{ops.push(op);if(ops.length===1)throw Error('synthetic reply lost');const original=ops[0];return {account_principal_history:{scope_id:original.scope_id,currency:original.currency,records:[{id:original.id,scope:{id:original.scope_id},currency:original.currency,history:original.history,evidence:original.evidence,owner:'owner',recorded_ms:Date.UTC(2026,0,7)}]}}};
 const fill=async(label,value)=>act(async()=>{const e=node.querySelector(`[aria-label="${label}"]`);Object.getOwnPropertyDescriptor(browser.HTMLInputElement.prototype,'value').set.call(e,value);e.dispatchEvent(new Event('input',{bubbles:true}));e.dispatchEvent(new Event('change',{bubbles:true}))});
 try{await act(async()=>root.render(h(ScopePrincipalForm,{scopeId:'full-scope',request,onSaved(){saved++}})));await act(async()=>node.querySelector('input[type="checkbox"]').click());await fill('本金起点日期','2026-01-02');await fill('起点本金','1100');await fill('投入明细已核对至','2026-01-06');await fill('本金资料与核对依据','independent full scope capital');await act(async()=>[...node.querySelectorAll('input[type="checkbox"]')].at(-1).click());
 const button=()=>[...node.querySelectorAll('button')].find(b=>b.textContent==='确认本金来源');assert.equal(button().disabled,false);await act(async()=>button().click());assert.equal(saved,0);assert.match(node.textContent,/synthetic reply lost/);await act(async()=>[...node.querySelectorAll('button')].find(b=>b.textContent==='核对本次本金记录').click());assert.equal(saved,1);assert.equal(ops[1].action,'account_principal_history');assert.equal(ops.filter(op=>op.action==='account_principal_record').length,1);assert.equal(ops[0].scope_id,'full-scope');assert.equal(ops[0].history.opening,'1100');assert.equal(ops[0].confirmed,true);
 }finally{await act(async()=>root.unmount());node.remove()}
});

test('risk reference stays private and requires an explicit matching interval',async()=>{
 const {AccountRiskPanel}=await server.ssrLoadModule('/src/AccountRiskPanel.tsx');const node=document.createElement('div');document.body.append(node);const root=createRoot(node),refs=[];const bounds=lower=>({lower,upper:lower});const value={samples:20,from_ms:Date.UTC(2026,0,2),to_ms:Date.UTC(2026,0,22),interval_ms:86400000,annualized:false,volatility:bounds('0.102597835208'),sharpe:null,beta:[{id:'csi300',value:bounds('2'),issue:null}],reference:null,issues:['未提供同区间无风险参考收益及来源，Sharpe保持缺失']};
 const render=masked=>root.render(h(AccountRiskPanel,{value,masked,onReference:v=>refs.push(v)}));const fill=async(label,v)=>act(async()=>{const e=node.querySelector(`[aria-label="${label}"]`);Object.getOwnPropertyDescriptor(browser.HTMLInputElement.prototype,'value').set.call(e,v);e.dispatchEvent(new Event('input',{bubbles:true}));e.dispatchEvent(new Event('change',{bubbles:true}))});
 try{await act(async()=>render(false));assert.match(node.textContent,/20 个/);assert.match(node.textContent,/10.26%/);assert.match(node.textContent,/贝塔系数 · 沪深300/);await fill('每区间无风险参考收益','0');await act(async()=>[...node.querySelectorAll('button')].find(b=>b.textContent==='应用参考收益').click());assert.equal(refs.length,0);assert.match(node.textContent,/请填写参考收益/);await fill('无风险参考来源','explicit zero reference');await act(async()=>[...node.querySelectorAll('button')].find(b=>b.textContent==='应用参考收益').click());assert.deepEqual(refs[0],{interval_ms:86400000,per_interval:'0',source:'explicit zero reference'});await act(async()=>render(true));assert.equal(node.querySelector('[aria-label="每区间无风险参考收益"]'),null);assert.doesNotMatch(node.textContent,/10.26%/);assert.match(node.textContent,/••••/);}finally{await act(async()=>root.unmount());node.remove()}
});

test('formal order-only calendar days keep dates channel and zero distinct from missing',async()=>{
 const {AccountReturnCalendar}=await server.ssrLoadModule('/src/AccountReturnCalendar.tsx');
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node);
 const at=s=>Date.parse(s+'T00:00:00Z');let reading={month:'2026-01',granularity:'日'};
 const base={bucket_from_ms:at('2026-01-05'),bucket_to_ms:at('2026-01-05'),from_ms:at('2026-01-05'),to_ms:at('2026-01-05'),profit:'0',twr:null,mwr:null,principal:null,source_dates:[at('2026-01-05')],partial:false,issues:[],contributions:[]};
 const value={account:'A',currency:'CNY',days:[{...base,key:'2026-01-05'}],weeks:[],months:[],years:[],stage:[],events:[{id:'E',order_id:'O',group_id:'G',account:'A',channel:'渠道甲',symbol:'QDII001',currency:'CNY',kind:'申购',lifecycle:'confirmed',date_role:'disclosure',at_ms:at('2026-01-02'),order_date_ms:at('2026-01-02'),nav_date_ms:at('2026-01-02'),confirmation_date_ms:at('2026-01-02'),disclosure_date_ms:at('2026-01-02'),collected_ms:at('2026-01-04'),evidence_fingerprint:'abc'}]};
 const render=()=>root.render(h(AccountReturnCalendar,{value,method:'时间加权',masked:false,reading,onReading:v=>{reading=v;render()},onDetails:()=>{}}));
 try{
  await act(async()=>render());
  assert.equal(node.querySelector('[data-date="2026-01-02"]').textContent.trim(),'2');
  assert.match(node.querySelector('[data-date="2026-01-05"]').getAttribute('aria-label'),/已核对零收益/);
  assert.equal(node.querySelector('[data-date="2026-01-04"]'),null);
  await act(async()=>node.querySelector('[data-date="2026-01-02"]').click());
  assert.match(node.querySelector('[aria-label="所选期间订单事件"]').textContent,/渠道甲/);
  assert.match(node.querySelector('[aria-label="所选期间订单事件"]').textContent,/净值归属日.*2026-01-02/);
  assert.doesNotMatch(node.textContent,/暂无收益数据/);
 }finally{await act(async()=>root.unmount());node.remove()}
});
test('fund calendar notices keep conflicts scoped and intake reads the same receipt after a lost response',async()=>{
 const {FundCalendarEvidenceForm}=await server.ssrLoadModule('/src/FundCalendarEvidenceForm.tsx');
 const {AccountReturnCalendar}=await server.ssrLoadModule('/src/AccountReturnCalendar.tsx');
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node);let calls=[],saved=0;
 const group={id:'a'.repeat(32),account:'b'.repeat(32),catalog:'c'.repeat(32),fund:'d'.repeat(32),label:'渠道甲',fund_code:'QDII001',anchor:'',explicit_account:true};
 const request=async op=>{calls.push(op);if(calls.length===1)throw Error('response lost');assert.equal(op.action,'fund_calendar_observation_receipt');return {fund_calendar_observation_receipt:{...op,observation:calls[0].observation}}};
 const change=async(label,value)=>act(async()=>{const e=node.querySelector(`[aria-label="${label}"]`);Object.getOwnPropertyDescriptor(browser.HTMLInputElement.prototype,'value').set.call(e,value);e.dispatchEvent(new Event('input',{bubbles:true}));e.dispatchEvent(new Event('change',{bubbles:true}));});
 try{
  await act(async()=>root.render(h(FundCalendarEvidenceForm,{groups:[group],request,onSaved:()=>saved++})));
  for(const [label,value] of [['日期证据来源日期','2026-01-02'],['日期证据依据','对应基金的官方公告'],['日期证据指纹','e'.repeat(64)],['日期证据公告时间','2026-01-02T09:00'],['日期证据采集时间','2026-01-04T10:00']])await change(label,value);
  await act(async()=>node.querySelector('input[type="checkbox"]').click());
  await act(async()=>node.querySelector('button').click());assert.match(node.textContent,/response lost/);assert.equal(saved,0);
  await act(async()=>node.querySelector('button').click());assert.equal(calls.length,1,'unresolved writes cannot be blindly resubmitted');
  await act(async()=>[...node.querySelectorAll('button')].find(b=>b.textContent==='核对本次日期证据').click());assert.equal(saved,1);assert.equal(calls[0].observation.id,calls[1].id);assert.equal(calls[1].group_id,group.id);
  const at=Date.parse('2026-01-02T00:00:00Z');const facts=[{...calls[0].observation,id:'one',status:'closed',date_ms:at},{...calls[0].observation,id:'two',status:'not_disclosed',date_ms:at}];
  await act(async()=>root.render(h(AccountReturnCalendar,{value:{account:'A',currency:'CNY',events:[],day_evidence:facts,days:[],weeks:[],months:[],years:[],stage:[]},method:'时间加权',masked:true,reading:{month:'2026-01',granularity:'日'},onReading:()=>{},onDetails:()=>{}})));
  const tile=node.querySelector('[data-date="2026-01-02"]');assert.match(tile.textContent,/日期来源冲突/);assert.doesNotMatch(tile.textContent,/0\.00/);
 }finally{await act(async()=>root.unmount());node.remove()}
});
test('allocation exposes separate recursive leaves and every disclosure date without changing net assets',async()=>{
 const {AccountAllocationView}=await server.ssrLoadModule('/src/AccountAllocationView.tsx');
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node);
 const value={at_ms:Date.parse('2026-01-06'),currency:'CNY',complete:true,net_assets:'121',holdings:'121',cash:'0',financing:'0',exposure:null,top_five:null,entries:[],dimensions:{},issues:[],lookthrough:[{group:'g',fund:'QDII001',as_of_ms:Date.parse('2026-01-02'),published_ms:Date.parse('2026-01-03'),collected_ms:Date.parse('2026-01-04'),source:'根披露',coverage:'complete',quality:'confirmed',components:[],underlying:[{instrument:'a',name:'底层甲',weight:'0.8',value:'96.8',nested:false},{instrument:'b',name:'底层乙',weight:'0.2',value:'24.2',nested:false}],sources:[{id:'root',as_of_ms:Date.parse('2026-01-02'),published_ms:Date.parse('2026-01-03'),collected_ms:Date.parse('2026-01-04'),source:'根披露'},{id:'child',as_of_ms:Date.parse('2026-01-02'),published_ms:Date.parse('2026-01-04'),collected_ms:Date.parse('2026-01-05'),source:'下层披露'}],issues:[]}]};
 try{await act(async()=>root.render(h(AccountAllocationView,{value,masked:false,show:v=>v??'—'})));assert.match(node.querySelector('[aria-label="递归底层持仓"]').textContent,/底层甲.*96.8/);assert.match(node.querySelector('[aria-label="递归披露来源"]').textContent,/下层披露/);assert.match(node.textContent,/不重复计入账户净资产/);
 await act(async()=>root.render(h(AccountAllocationView,{value,masked:true,show:()=> '••••'})));assert.ok(!node.textContent.includes('96.8'));}finally{await act(async()=>root.unmount());node.remove()}
});
test('account allocation classification intake binds the current fund and refreshes source-backed dimensions',async()=>{
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node),cache=new Map();const account='a'.repeat(32),target='b'.repeat(32),at=Date.parse('2026-01-06');let classified=false,record;
 const read=async op=>{if(op.action==='asset_classification_record'){record=op.observation;classified=true;return {asset_classification_id:record.id}}assert.equal(op.action,'fund_account_analysis');return {fund_account_analysis:{version:'fund-account-analysis-v2',accounts:[account],rows:[row(target,'21',{account,channel:'当前渠道',category:'FUND'})],from_date:null,to_date:null,allocation:{at_ms:at,currency:'CNY',complete:true,net_assets:'121',holdings:'121',cash:'0',financing:'0',exposure:null,top_five:null,entries:[{id:target,name:'当前基金',kind:'fund',currency:'CNY',channel:'当前渠道',source_date:at,disclosure_date:at,value:'121',weight:null}],dimensions:{market:[{name:classified?'全球市场':'未披露',value:'121',weight:null}],industry:[{name:classified?'信息技术':'未披露',value:'121',weight:null}]},issues:[],classifications:classified?[record]:[]}}}};
 const fill=async(label,value)=>act(async()=>{const e=node.querySelector(`[aria-label="${label}"]`);Object.getOwnPropertyDescriptor(browser.HTMLInputElement.prototype,'value').set.call(e,value);e.dispatchEvent(new Event('input',{bubbles:true}));e.dispatchEvent(new Event('change',{bubbles:true}))});
 try{await act(async()=>root.render(h(AssetDisplaySession.Provider,{value:cache},h(FundAccountAnalysis,{scope:'classify',account,accounts:[{id:account,label:'当前渠道'}],request:read,masked:false,initialTab:'资产情况',onBack:()=>{},benchmarkRead:async()=>{throw Error('fixture only')}}))));
 assert.match(node.querySelector('.analysis-classification-form').textContent,/当前基金/);
 for(const [label,value] of [['分类日期','2026-01-02'],['分类市场','全球市场'],['分类行业','信息技术'],['分类资料与依据','明确的分类来源'],['分类来源指纹','c'.repeat(64)],['分类公告时间','2026-01-03T09:00'],['分类采集时间','2026-01-04T10:00']])await fill(label,value);
 await act(async()=>[...node.querySelectorAll('button')].find(b=>b.textContent==='收益情况').click());assert.ok(node.querySelector('.analysis-classification-form'));assert.match(node.textContent,/请先完成或清空分类草稿/);
 await act(async()=>node.querySelector('.analysis-classification-form input[type="checkbox"]').click());await act(async()=>node.querySelector('.analysis-classification-form button').click());
 assert.equal(record.account,account);assert.equal(record.target,target);assert.equal(record.kind,'fund');assert.match(node.querySelector('[aria-label="行业配置"]').textContent,/信息技术/);assert.match(node.querySelector('[aria-label="同日资产配置"]').textContent,/121/);assert.match(node.querySelector('[aria-label="市场行业分类来源"]').textContent,/明确的分类来源/);
 }finally{await act(async()=>root.unmount());node.remove()}
});
test('account allocation classification intake binds a security in a mixed fund report and refreshes source-backed dimensions',async()=>{
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node),cache=new Map();const account='a'.repeat(32),target='b'.repeat(32),at=Date.parse('2026-01-06');let classified=false,record;
 const read=async op=>{if(op.action==='asset_classification_record'){record=op.observation;classified=true;return {asset_classification_id:record.id}}assert.equal(op.action,'fund_account_analysis');return {fund_account_analysis:{version:'fund-account-analysis-v2',accounts:[account],rows:[row(target,'21',{account,channel:'当前渠道',category:'STK'})],from_date:null,to_date:null,allocation:{at_ms:at,currency:'CNY',complete:true,net_assets:'121',holdings:'121',cash:'0',financing:'0',exposure:null,top_five:null,entries:[{id:target,name:'当前基金',kind:'stock',currency:'CNY',channel:'当前渠道',source_date:at,disclosure_date:at,value:'121',weight:null}],dimensions:{market:[{name:classified?'全球市场':'未披露',value:'121',weight:null}],industry:[{name:classified?'信息技术':'未披露',value:'121',weight:null}]},issues:[],classifications:classified?[record]:[]}}}};
 const fill=async(label,value)=>act(async()=>{const e=node.querySelector(`[aria-label="${label}"]`);Object.getOwnPropertyDescriptor(browser.HTMLInputElement.prototype,'value').set.call(e,value);e.dispatchEvent(new Event('input',{bubbles:true}));e.dispatchEvent(new Event('change',{bubbles:true}))});
 try{await act(async()=>root.render(h(AssetDisplaySession.Provider,{value:cache},h(FundAccountAnalysis,{scope:'classify',account,accounts:[{id:account,label:'当前渠道'}],request:read,masked:false,initialTab:'资产情况',onBack:()=>{},benchmarkRead:async()=>{throw Error('fixture only')}}))));
 assert.match(node.querySelector('.analysis-classification-form').textContent,/当前基金/);
 for(const [label,value] of [['分类日期','2026-01-02'],['分类市场','全球市场'],['分类行业','信息技术'],['分类资料与依据','明确的分类来源'],['分类来源指纹','c'.repeat(64)],['分类公告时间','2026-01-03T09:00'],['分类采集时间','2026-01-04T10:00']])await fill(label,value);
 await act(async()=>[...node.querySelectorAll('button')].find(b=>b.textContent==='收益情况').click());assert.ok(node.querySelector('.analysis-classification-form'));assert.match(node.textContent,/请先完成或清空分类草稿/);
 await act(async()=>node.querySelector('.analysis-classification-form input[type="checkbox"]').click());await act(async()=>node.querySelector('.analysis-classification-form button').click());
 assert.equal(record.account,account);assert.equal(record.target,target);assert.equal(record.kind,'security');assert.match(node.querySelector('[aria-label="行业配置"]').textContent,/信息技术/);assert.match(node.querySelector('[aria-label="同日资产配置"]').textContent,/121/);assert.match(node.querySelector('[aria-label="市场行业分类来源"]').textContent,/明确的分类来源/);
 }finally{await act(async()=>root.unmount());node.remove()}
});
test('broker analysis refresh pins the archived input and never retries writes or changed accounts',async()=>{
 const {readCurrentBrokerSource}=await server.ssrLoadModule('/src/brokerSourceRead.ts');
 const expected={id:'a'.repeat(64),sha256:'b'.repeat(64),account:'U_TEST',period:'2026-09',version:1,downloaded_ms:1,format:'flex_xml',envelope_accepted:true,complete_numeric_schema_verified:true,parser_version:'fixture'};
 const view={source:'c'.repeat(64),jobs:[],raw:[expected],has_more:false};const operation={action:'broker_account_analysis',source:'d'.repeat(64),raw_id:expected.id};const seen=[];
 const result=await readCurrentBrokerSource(operation,async op=>{seen.push(op);if(op.source!==view.source)throw Error('BROKER_MONTH_SOURCE_MISMATCH');return {profit:'21.5'}},async()=>view,expected,()=>true);
 assert.equal(result.profit,'21.5');assert.equal(seen[1].source,view.source);assert.equal(seen[1].raw_id,expected.id);assert.equal(operation.source,'d'.repeat(64));
 const reject=async()=>{throw Error('BROKER_MONTH_SOURCE_MISMATCH')};
 await assert.rejects(()=>readCurrentBrokerSource(operation,reject,async()=>({...view,raw:[{...expected,sha256:'e'.repeat(64)}]}),expected,()=>true),/BROKER_SOURCE_REMOVED/);
 await assert.rejects(()=>readCurrentBrokerSource(operation,reject,async()=>view,expected,()=>false),/BROKER_SOURCE_SCOPE_CHANGED/);
 await assert.rejects(()=>readCurrentBrokerSource({...operation,action:'asset_classification_record'},reject,async()=>{throw Error('write retried')},expected,()=>true),/BROKER_MONTH_SOURCE_MISMATCH/);
});
test('risk reference explicitly follows trading-session units and keeps calendar provenance visible',async()=>{
 const {AccountRiskPanel}=await server.ssrLoadModule('/src/AccountRiskPanel.tsx');const node=document.createElement('div');document.body.append(node);const root=createRoot(node);let applied;
 const value={samples:20,from_ms:Date.parse('2026-01-02'),to_ms:Date.parse('2026-01-30'),interval_ms:null,sampling:'trading_sessions',calendar_sources:['对应基金的明确休市公告'],annualized:false,volatility:{lower:'0.1',upper:'0.1'},sharpe:null,beta:[],reference:null,issues:[]};
 const fill=async(label,value)=>act(async()=>{const e=node.querySelector(`[aria-label="${label}"]`);Object.getOwnPropertyDescriptor(browser.HTMLInputElement.prototype,'value').set.call(e,value);e.dispatchEvent(new Event('input',{bubbles:true}))});
 try{await act(async()=>root.render(h(AccountRiskPanel,{value,masked:false,onReference:v=>applied=v})));assert.match(node.textContent,/每个交易区间/);assert.match(node.textContent,/明确休市公告/);await fill('每区间无风险参考收益','0');await fill('无风险参考来源','本人明确的每交易区间零参考假设');await act(async()=>[...node.querySelectorAll('button')].find(b=>b.textContent==='应用参考收益').click());assert.equal(applied.sampling,'trading_sessions');assert.equal(applied.interval_ms,undefined);assert.equal(applied.per_interval,'0');}finally{await act(async()=>root.unmount());node.remove()}
});
test('formal securities read actual historical positions and keep closed price PNL distinct from unknown net income',async()=>{
 const {LedgerSecurityAnalysisPanel}=await server.ssrLoadModule('/src/LedgerSecurityAnalysisPanel.tsx');const node=document.createElement('div');document.body.append(node);const root=createRoot(node);const at=s=>Date.parse(s+'T23:59:59.999Z');const current={fingerprint:'formal-source',query:{at_ms:at('2026-01-04'),market_offset:0},rows:[{account:'A'}]};let seen;
 const value={version:'ledger-security-analysis-v1',accounts:['A'],from_ms:Date.parse('2026-01-02'),to_ms:at('2026-01-04'),issues:[],history:[['2026-01-02','2','24','21'],['2026-01-03','1','16','10.5'],['2026-01-04','0','0','0']].map(([date,quantity,value,book_cost])=>({at_ms:at(date),summary_fingerprint:date,positions:[{account:'A',catalog:'C',instrument:'I',symbol:'SEC001',name:'正式证券样例',currency:'CNY',quantity,value,book_cost,source:'source-proof',issues:[]}]})),rows:[row('A:C:I',null,{name:'正式证券样例',symbol:'SEC001',currency:'CNY',closed:true,realized:'10',unrealized_change:'0',fees:'3',taxes:'0',value:'0',quantity:'0',issues:['现金来源尚待核对'],records:[]})]};
 const request=async op=>{seen=op;return {ledger_security_account_analysis:value}};
 try{await act(async()=>root.render(h(LedgerSecurityAnalysisPanel,{current,request,period:'全部',section:'资产情况'})));assert.equal(seen.action,'ledger_security_account_analysis');assert.equal(seen.from_date,null);assert.deepEqual(seen.accounts,['A']);const select=node.querySelector('[aria-label="正式证券历史日期"]');await act(async()=>{select.value=String(at('2026-01-02'));select.dispatchEvent(new Event('change',{bubbles:true}))});assert.match(node.textContent,/24.00/);assert.match(node.textContent,/21.00/);
 await act(async()=>root.render(h(LedgerSecurityAnalysisPanel,{current,request,period:'全部',section:'个股盈亏'})));assert.match(node.textContent,/已清仓/);assert.match(node.textContent,/10.00/);assert.match(node.textContent,/期间净收益—/);assert.match(node.textContent,/现金来源尚待核对/);
 }finally{await act(async()=>root.unmount());node.remove()}
});

test('formal securities use shared tabs, exact net cash details and private reading state',async()=>{
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node),cache=new Map(),ops=[];
 const current={fingerprint:'formal-security-source',query:{at_ms:Date.parse('2026-09-30T23:59:59.999Z'),market_offset:0},rows:[{account:'SEC_A',label:'正式证券账户'}]};
 const value={version:'ledger-security-analysis-v1',accounts:['SEC_A'],from_ms:Date.parse('2026-09-02'),to_ms:current.query.at_ms,from_date:'2026-09-02',to_date:'2026-09-30',rows:[row('SEC_A:C:I','10',{account:'SEC_A',name:'正式净收益样例',currency:'CNY',category:'ETF',fees:'3',dividends:'0',rate:null})],history:[],issues:[],benchmarks:[],principal_return:{principal:'1000',net_profit:'10',rate:{lower:'0.01',upper:'0.01'},issue:null}};
 const request=async op=>{ops.push(op);assert.equal(op.action,'ledger_security_account_analysis');assert.equal(op.summary.fingerprint,current.fingerprint);assert.deepEqual(op.accounts,['SEC_A']);return {ledger_security_account_analysis:value}};
 const render=(masked=false)=>act(async()=>root.render(h(AssetDisplaySession.Provider,{value:cache},h(LedgerAccountAnalysis,{scope:'security-private',account:'SEC_A',accounts:[{id:'SEC_A',label:'正式证券账户'}],ledgerSummary:current,initialTab:'个股盈亏',request,masked,onBack:()=>{},benchmarkRead:async()=>{throw Error('isolated source only')}}))));
 try{await render();assert.equal(node.querySelectorAll('.analysis-main-tabs button').length,3);assert.match(node.querySelector('.analysis-profit-row').textContent,/10.00/);assert.match(node.textContent,/已清仓/);
 await act(async()=>node.querySelector('.analysis-profit-row').click());assert.match(node.querySelector('[aria-label="证券盈亏详情"]').textContent,/费用.*3.00/);
 await act(async()=>node.querySelector('[aria-label="返回个股盈亏"]').click());await act(async()=>node.querySelector('[aria-label="隐藏分析金额"]').click());assert.equal(node.querySelector('.analysis-profit-row>span:last-child strong').textContent,'••••');
 await act(async()=>node.querySelector('[aria-label="分享账户分析"]').click());await act(async()=>node.querySelector('[aria-label="查看文字摘要"]').click());assert.ok(!node.querySelector('textarea').value.includes('收益 10'));assert.match(node.querySelector('textarea').value,/••••/);
 await act(async()=>node.querySelector('[aria-label="返回图片预览"]').click());await act(async()=>node.querySelector('[aria-label="关闭分享内容"]').click());await render(true);assert.equal(node.querySelector('[aria-label="金额已随账户隐藏"]').disabled,true);assert.ok(ops.length>0);
 }finally{await act(async()=>root.unmount());node.remove()}
});

test('formal security classification confirms the exact asset then refreshes the read source without replacing the old report',async()=>{
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node),cache=new Map(),ops=[];let observation;
 const account='SEC_SCOPE',target='SEC_SCOPE:C:I';const current={fingerprint:'original-source',query:{currency:'CNY',at_ms:Date.parse('2026-01-02T23:59:59.999Z'),known_ms:1,market_offset:0},rows:[{account,label:'证券账户'}]};
 const result=classified=>({version:'ledger-security-analysis-v1',accounts:[account],rows:[row(target,'1',{account,name:'分类证券',currency:'CNY'})],from_date:'2026-01-02',to_date:'2026-01-02',issues:[],allocation:{at_ms:Date.parse('2026-01-02'),currency:'CNY',complete:true,net_assets:'121',holdings:'121',cash:'0',financing:'0',exposure:null,top_five:null,entries:[{id:target,name:'分类证券',kind:'stock',currency:'CNY',channel:'证券账户',source_date:Date.parse('2026-01-02'),disclosure_date:null,value:'121',weight:null}],dimensions:{industry:[{name:classified?'信息技术':'未披露',value:'121',weight:null}]},classifications:classified?[observation]:[],issues:[]}});
 const read=async op=>{ops.push(op);if(op.action==='asset_classification_record'){observation=op.observation;return {asset_classification_id:observation.id}}if(op.action==='summary_read')return {summary:{...current,query:op.query,fingerprint:'fresh-source'}};assert.equal(op.action,'ledger_security_account_analysis');return {ledger_security_account_analysis:result(op.summary.fingerprint==='fresh-source')}};
 const fill=async(label,value)=>act(async()=>{const e=node.querySelector(`[aria-label="${label}"]`);Object.getOwnPropertyDescriptor(browser.HTMLInputElement.prototype,'value').set.call(e,value);e.dispatchEvent(new Event('input',{bubbles:true}));e.dispatchEvent(new Event('change',{bubbles:true}))});
 try{await act(async()=>root.render(h(AssetDisplaySession.Provider,{value:cache},h(LedgerAccountAnalysis,{scope:'formal-classify',account,accounts:[{id:account,label:'证券账户'}],ledgerSummary:current,request:read,masked:false,initialTab:'资产情况',onBack:()=>{},benchmarkRead:async()=>{throw Error('isolated')}}))));
 for(const [label,value] of [['分类日期','2026-01-02'],['分类市场','美国市场'],['分类行业','信息技术'],['分类资料与依据','明确证券分类资料'],['分类来源指纹','c'.repeat(64)],['分类公告时间','2026-01-03T09:00'],['分类采集时间','2026-01-04T10:00']])await fill(label,value);
 await act(async()=>node.querySelector('.analysis-classification-form input[type="checkbox"]').click());await act(async()=>node.querySelector('.analysis-classification-form button').click());assert.equal(observation.kind,'security');assert.equal(observation.target,target);assert.equal(observation.account,account);assert.equal(current.fingerprint,'original-source');assert.equal(ops.filter(o=>o.action==='asset_classification_record').length,1);assert.equal(ops.at(-1).summary.fingerprint,'fresh-source');assert.match(node.querySelector('[aria-label="行业配置"]').textContent,/信息技术/);
 }finally{await act(async()=>root.unmount());node.remove()}
});

test('applied principal dates and flows appear in returns and privacy hides amounts and source evidence',async()=>{
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node);
 const report={version:'fund-account-analysis-v1',accounts:['A'],rows:[],principal_return:{principal:'1200',net_profit:'-68.5',rate:{lower:'-0.057083333333',upper:'-0.057083333333'}},principal_source:{id:'original',scope:{id:'scope'},currency:'CNY',history:{start_date:'2026-09-28',through_date:'2026-09-30',opening:'1000',flows:[{date:'2026-09-29',amount:'200'}]},evidence:'sensitive source amount 1200'}};
 try{await act(async()=>root.render(h(FundAccountAnalysis,{scope:'owner',account:'A',accounts:[{id:'A',label:'基金'}],initialTab:'收益情况',masked:false,request:async()=>({fund_account_analysis:report}),benchmarkRead:async()=>{throw Error('no benchmark')},onBack(){}})));
 const source=()=>node.querySelector('[aria-label="本次使用的本金来源"]');assert.match(source().textContent,/2026-09-29/);assert.match(source().textContent,/200/);assert.match(source().textContent,/sensitive/);
 await act(async()=>node.querySelector('[aria-label="隐藏分析金额"]').click());assert.ok(!source().textContent.includes('sensitive'));assert.ok(!source().textContent.includes('1,000'));assert.ok(!source().textContent.includes('200'));assert.match(source().textContent,/••••/);
 }finally{await act(async()=>root.unmount());node.remove()}
});

test('classification lost reply freezes exact account/kind/target, checks content and retries only verified absence',async()=>{
 const {AssetClassificationForm}=await server.ssrLoadModule('/src/AssetClassificationForm.tsx');
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);let pending,mode='mismatch',saved=0,dirty=false;const calls=[];
 const targets=[{account:'account-a',target:'same-symbol',kind:'broker',label:'渠道甲'},{account:'account-b',target:'same-symbol',kind:'broker',label:'渠道乙'}];
 const request=async op=>{calls.push(op);if(op.action==='asset_classification_record'){pending=structuredClone(op.observation);throw Error('reply lost')}assert.equal(op.action,'asset_classification_receipt');return {asset_classification_receipt:{id:pending.id,account:pending.account,target:pending.target,kind:pending.kind,observation:mode==='absent'?null:mode==='mismatch'?{...pending,industry:'不同内容'}:pending}}};
 const fill=async(label,value)=>act(async()=>{const input=host.querySelector(`[aria-label="${label}"]`);Object.getOwnPropertyDescriptor(browser.HTMLInputElement.prototype,'value').set.call(input,value);input.dispatchEvent(new Event('input',{bubbles:true}));input.dispatchEvent(new Event('change',{bubbles:true}))});
 const click=async name=>act(async()=>{const b=[...host.querySelectorAll('button')].find(b=>b.textContent===name);assert.ok(b);b.click()});
 try{
 await act(async()=>root.render(h(AssetClassificationForm,{targets,request,onSaved:()=>saved++,onDraftChange:v=>dirty=v})));
 const select=host.querySelector('select');assert.notEqual(select.options[0].value,select.options[1].value);
 await act(async()=>{select.value=select.options[1].value;select.dispatchEvent(new Event('change',{bubbles:true}))});
 for(const [label,value] of [['分类日期','2026-01-02'],['分类市场','美国'],['分类行业','信息技术'],['分类资料与依据','独立原件'],['分类来源指纹','a'.repeat(64)],['分类公告时间','2026-01-03T09:00'],['分类采集时间','2026-01-04T10:00']])await fill(label,value);
 assert.equal(dirty,true);await act(async()=>host.querySelector('input[type="checkbox"]').click());await click('确认分类来源');
 assert.equal(pending.account,'account-b');assert.equal(host.querySelector('fieldset').disabled,true);assert.equal(saved,0);const id=pending.id;
 await click('核对本次分类记录');assert.match(host.textContent,/内容不一致/);assert.equal(host.querySelector('fieldset').disabled,true);assert.equal(saved,0);
 mode='absent';await click('核对本次分类记录');assert.equal(host.querySelector('fieldset').disabled,false);assert.equal(host.querySelector('[aria-label="分类资料与依据"]').value,'独立原件');assert.equal(host.querySelector('input[type="checkbox"]').checked,false);
 await act(async()=>host.querySelector('input[type="checkbox"]').click());await click('确认分类来源');assert.equal(pending.id,id);
 mode='present';await click('核对本次分类记录');assert.equal(saved,1);assert.equal(dirty,false);assert.equal(host.querySelector('[aria-label="分类资料与依据"]').value,'');assert.equal(calls.filter(c=>c.action==='asset_classification_record').length,2);
 }finally{await act(async()=>root.unmount());host.remove()}
});

test('asset risk reports each failed public source and retry restores the same selected scope',async()=>{
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node),cache=new Map(),ops=[];let failed=true;
 cache.set('analysis:fund:risk-failure57:A:reading',{tab:'资产情况',period:'全部',filter:{sign:'all',category:'',search:'',sort:'profit_desc'},selected:'',scroll:0,benchmarks:['sp500','csi300']});
 const read=async op=>{ops.push(op);return {fund_account_analysis:{version:'fund-account-analysis-v1',accounts:op.accounts,rows:[],performance:{account:'A',currency:'CNY',from_ms:null,points:[]},risk:{samples:0,from_ms:null,to_ms:null,interval_ms:null,annualized:false,volatility:null,sharpe:null,beta:[],reference:null,issues:[]},benchmarks:[],from_date:null,to_date:null}}};
 const benchmarkRead=async id=>{if(failed&&['sp500','fx_usdcny'].includes(id))throw Error('controlled network failure');return {id,body:'source-'+id,fetched_ms:57}};
 try{
  await act(async()=>root.render(h(AssetDisplaySession.Provider,{value:cache},h(FundAccountAnalysis,{scope:'risk-failure57',initialTab:'资产情况',account:'A',accounts:[{id:'A',label:'合成渠道'}],request:read,benchmarkRead,masked:false,onBack(){}}))));
  await act(async()=>{await new Promise(r=>setTimeout(r,20))});
  const risk=node.querySelector('[aria-label="账户风险统计"]');assert.ok(risk);
  assert.match(risk.textContent,/标普500.*读取失败/);assert.match(risk.textContent,/美元兑人民币.*读取失败/);
  assert.deepEqual(ops.at(-1).benchmark_histories??[],[]);
  failed=false;await act(async()=>[...risk.querySelectorAll('button')].find(b=>b.textContent==='重试指数').click());
  await act(async()=>{await new Promise(r=>setTimeout(r,20))});
  assert.doesNotMatch(risk.textContent,/读取失败/);assert.deepEqual(ops.at(-1).benchmark_histories.map(h=>h.id),['sp500','fx_usdcny']);
 }finally{await act(async()=>root.unmount());node.remove()}
});

test('late public replies after access loss cannot reread private analysis and recovery uses fresh receipts',async()=>{
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node),cache=new Map(),ops=[],pending=[];let generation=1;
 cache.set('analysis:fund:risk-access57:A:reading',{tab:'资产情况',period:'全部',filter:{sign:'all',category:'',search:'',sort:'profit_desc'},selected:'',scroll:0,benchmarks:['sp500']});
 const read=async op=>{ops.push(op);return {fund_account_analysis:{version:'fund-account-analysis-v1',accounts:op.accounts,rows:[],performance:{account:'A',currency:'USD',from_ms:null,points:[]},risk:{samples:0,from_ms:null,to_ms:null,interval_ms:null,annualized:false,volatility:null,sharpe:null,beta:[],reference:null,issues:[]},benchmarks:[],from_date:null,to_date:null}}};
 const benchmarkRead=id=>new Promise(resolve=>pending.push(()=>resolve({id,body:'receipt-generation-'+generation,fetched_ms:generation})));
 const render=allowed=>root.render(h(AssetDisplaySession.Provider,{value:cache},h(FundAccountAnalysis,{scope:'risk-access57',account:'A',accounts:[{id:'A',label:'合成渠道'}],request:allowed?read:undefined,benchmarkRead,masked:!allowed,onBack(){}})));
 try{
  await act(async()=>render(true));assert.equal(pending.length,1);
  await act(async()=>render(false));const count=ops.length;
  await act(async()=>pending.shift()());assert.equal(ops.length,count);assert.equal(node.querySelector('[aria-label="账户风险统计"]'),null);
  generation=2;await act(async()=>render(true));assert.equal(pending.length,1);
  await act(async()=>pending.shift()());assert.equal(ops.at(-1).benchmark_histories[0].body,'receipt-generation-2');
  assert.ok(!ops.some(op=>op.benchmark_histories?.some(h=>h.body==='receipt-generation-1')));
 }finally{await act(async()=>root.unmount());node.remove()}
});

test('changed benchmark receipts hide the old risk while Native recalculates and reject older replies',async()=>{
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node),cache=new Map(),pending=[];let defer=false;
 cache.set('analysis:fund:risk-epoch61:A:reading',{tab:'资产情况',period:'全部',filter:{sign:'all',category:'',search:'',sort:'profit_desc'},selected:'',scroll:0,benchmarks:['sp500']});
 const result=(op,beta)=>({fund_account_analysis:{version:'fund-account-analysis-v1',accounts:op.accounts,rows:[],performance:{account:'A',currency:'USD',from_ms:null,points:[]},risk:{samples:20,from_ms:null,to_ms:null,interval_ms:86400000,annualized:false,volatility:null,sharpe:null,beta:[{id:'sp500',value:{lower:beta,upper:beta},issue:null}],reference:null,issues:[]},benchmarks:[],from_date:null,to_date:null}});
 const read=op=>defer?new Promise(resolve=>pending.push(beta=>resolve(result(op,beta)))):Promise.resolve(result(op,'1.2345'));
 const benchmarkRead=async id=>({id,body:'controlled-'+id,fetched_ms:61});
 const tab=label=>[...node.querySelectorAll('[aria-label="账户分析页签"] button')].find(b=>b.textContent===label);
 try{
  await act(async()=>root.render(h(AssetDisplaySession.Provider,{value:cache},h(FundAccountAnalysis,{scope:'risk-epoch61',initialTab:'资产情况',account:'A',accounts:[{id:'A',label:'合成渠道'}],request:read,benchmarkRead,masked:false,onBack(){}}))));
  assert.match(node.textContent,/1\.2345/);
  await act(async()=>tab('收益情况').click());defer=true;
  await act(async()=>node.querySelector('[aria-label="纳斯达克100"]').click());
  await act(async()=>tab('资产情况').click());
  assert.doesNotMatch(node.textContent,/1\.2345/,'old risk belongs to the previous selected source set');
  assert.ok(pending.length>=2);
  await act(async()=>pending.at(-1)('2.3456'));assert.match(node.textContent,/2\.3456/);
  await act(async()=>pending[0]('9.8765'));assert.doesNotMatch(node.textContent,/9\.8765/);assert.match(node.textContent,/2\.3456/);
 }finally{await act(async()=>root.unmount());node.remove()}
});

test('a replaced public body at the same timestamp invalidates the old risk',async()=>{
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node),cache=new Map(),pending=[];let body='first-body',defer=false;
 cache.set('analysis:fund:receipt-body61:A:reading',{tab:'资产情况',period:'全部',filter:{sign:'all',category:'',search:'',sort:'profit_desc'},selected:'',scroll:0,benchmarks:['sp500']});
 const report={version:'fund-account-analysis-v1',accounts:['A'],rows:[],performance:{account:'A',currency:'USD',from_ms:null,points:[]},risk:{samples:20,from_ms:null,to_ms:null,interval_ms:86400000,annualized:false,volatility:null,sharpe:null,beta:[{id:'sp500',value:{lower:'1.2345',upper:'1.2345'},issue:null}],reference:null,issues:[]},benchmarks:[],from_date:null,to_date:null};
 const read=op=>defer?new Promise(resolve=>pending.push({op,resolve})):Promise.resolve({fund_account_analysis:report});
 const tab=label=>[...node.querySelectorAll('[aria-label="账户分析页签"] button')].find(b=>b.textContent===label);
 try{
  await act(async()=>root.render(h(AssetDisplaySession.Provider,{value:cache},h(FundAccountAnalysis,{scope:'receipt-body61',initialTab:'资产情况',account:'A',accounts:[{id:'A',label:'合成渠道'}],request:read,benchmarkRead:async id=>({id,body,fetched_ms:61}),masked:false,onBack(){}}))));
  assert.match(node.textContent,/1\.2345/);defer=true;
  await act(async()=>tab('收益情况').click());await act(async()=>tab('资产情况').click());assert.equal(pending.length,0,'identical receipts do not repeat Native calculations');
  body='replaced-body';
  await act(async()=>tab('收益情况').click());await act(async()=>tab('资产情况').click());
  assert.doesNotMatch(node.textContent,/1\.2345/);
  assert.equal(pending.at(-1)?.op.benchmark_histories[0].body,'replaced-body');
 }finally{await act(async()=>root.unmount());node.remove()}
});

test('stock names match the outer holdings Chinese owner in list detail and share without changing source',async()=>{
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node);
 const source={...report('A'),rows:[row('msft-id','12.34',{symbol:'MSFT',name:'MICROSOFT CORP'}),row('unknown-id','1',{symbol:'UNLISTED',name:'Unknown source company'}),row('fund-id','2',{symbol:'MSFT',name:'已披露基金名称',category:'FUND'})]};const frozen=JSON.stringify(source);
 const {brokerChineseName}=await server.ssrLoadModule('/src/brokerHoldingIdentity.ts');
 const click=async label=>act(async()=>{const b=[...node.querySelectorAll('button')].find(b=>(b.getAttribute('aria-label')||b.textContent.trim())===label);assert.ok(b,label);b.click()});
 try{
  await act(async()=>root.render(h(BrokerAccountAnalysis,{scope:'chinese-labels',initialTab:'个股盈亏',account:'A',rawId:'raw',source:'A',request:async()=>({broker_account_analysis:source}),masked:false,onBack(){}})));
  assert.equal(node.querySelector('.analysis-profit-row strong').textContent,brokerChineseName(source.rows[0]));
  assert.doesNotMatch(node.textContent,/MICROSOFT CORP/);assert.match(node.textContent,/已披露基金名称/);
  await act(async()=>node.querySelector('.analysis-profit-row').click());assert.match(node.querySelector('[aria-label="证券盈亏详情"]').textContent,/微软/);
  await click('分享账户分析');await click('查看文字摘要');assert.match(node.querySelector('[aria-label="账户分析分享文本"]').value,/微软/);assert.doesNotMatch(node.querySelector('[aria-label="账户分析分享文本"]').value,/MICROSOFT CORP/);
  assert.equal(JSON.stringify(source),frozen);
 }finally{await act(async()=>root.unmount());node.remove()}
});
test('index picker closes on outside pointer and uses an accessible selected icon',async()=>{
 const {AccountPerformancePanel}=await server.ssrLoadModule('/src/AccountPerformancePanel.tsx');const node=document.createElement('div');document.body.append(node);const root=createRoot(node);let choices=['ndx'];
 const render=()=>root.render(h(AccountPerformancePanel,{masked:false,method:'时间加权',metric:'收益率',onMethod(){},onMetric(){},benchmarkChoices:choices,onBenchmarks:v=>{choices=v;render()}}));
 try{await act(async()=>render());const picker=node.querySelector('.analysis-index-picker');await act(async()=>{picker.open=true});
 const selected=node.querySelector('[aria-label="纳斯达克100"]');assert.equal(selected.getAttribute('aria-pressed'),'true');assert.equal(selected.textContent.includes('已选'),false);assert.ok(selected.querySelector('svg'));
 await act(async()=>selected.dispatchEvent(new browser.Event('pointerdown',{bubbles:true})));assert.equal(picker.open,true);
 await act(async()=>document.body.dispatchEvent(new browser.Event('pointerdown',{bubbles:true})));assert.equal(picker.open,false);
 await act(async()=>{picker.open=true;document.dispatchEvent(new browser.KeyboardEvent('keydown',{key:'Escape',bubbles:true}))});assert.equal(picker.open,false);
 const chartPicker=node.querySelector('[aria-label="选择图表对比指数"]').parentElement;
 assert.match(chartPicker.querySelector('summary').textContent,/纳斯达克100/);
 await act(async()=>{chartPicker.open=true;chartPicker.querySelector('button[aria-label="沪深300"]').click()});
 assert.equal(chartPicker.open,false);assert.match(chartPicker.querySelector('summary').textContent,/沪深300/);
 assert.match(picker.querySelector('summary').textContent,/沪深300/);
 assert.equal(chartPicker.querySelector('button[aria-label="沪深300"]').getAttribute('aria-pressed'),'true');
 }finally{await act(async()=>root.unmount());node.remove()}
});

test('return method menu has complete labels, keeps selection inside and dismisses outside',async()=>{
 const {AccountPerformancePanel}=await server.ssrLoadModule('/src/AccountPerformancePanel.tsx');
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node);
 let method='时间加权';
 const render=()=>root.render(h(AccountPerformancePanel,{masked:false,method,metric:'收益率',onMethod(value){method=value;render()},onMetric(){}}));
 try{
  await act(async()=>render());
  const trigger=node.querySelector('[aria-label="选择收益率方法"]'),picker=trigger.parentElement;
  const options=Array.from(picker.querySelectorAll('button'));
  assert.deepEqual(options.map(option=>option.textContent),['时间加权','资金加权','本金收益率']);
  assert.equal(picker.querySelector('button svg'),null);
  assert.equal(options[0].getAttribute('aria-pressed'),'true');
  assert.equal(trigger.textContent,'时间加权');
  const dispatch=(target,type)=>target.dispatchEvent(new browser.Event(type,{bubbles:true,composed:true}));
  picker.open=true;dispatch(options[2],'pointerdown');assert.equal(picker.open,true);
  dispatch(node.querySelector('.analysis-performance'),'pointerdown');assert.equal(picker.open,false);
  picker.open=true;dispatch(document.body,'click');assert.equal(picker.open,false);
  for(const option of [options[1],options[2],options[0]]){
   picker.open=true;
   await act(async()=>option.click());
   assert.equal(picker.open,false);
   assert.equal(option.getAttribute('aria-pressed'),'true');
   assert.equal(trigger.textContent,option.textContent);
  }
  picker.open=true;document.dispatchEvent(new browser.KeyboardEvent('keydown',{key:'Escape',bubbles:true}));
  assert.equal(picker.open,false);assert.equal(document.activeElement,trigger);
 }finally{await act(async()=>root.unmount());node.remove()}
});

test('cumulative profit is independent of the selected return method',async()=>{
 const {AccountPerformancePanel}=await server.ssrLoadModule('/src/AccountPerformancePanel.tsx');
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node);
 const at=Date.UTC(2026,8,30),bounds=value=>({lower:value,upper:value});
 const point={at_ms:at,source:'isolated amount fixture',net_assets:'1500',twr:{status:'certified',interval:bounds('0.1')},
  mwr_period:bounds('0.12'),mwr_annualized:{status:{status:'not_available'}},external_flows:[],issues:[]};
 const principal={principal:'1000',net_profit:'250',rate:bounds('0.25'),issue:null};
 const render=(method,profit,source_profit_display,masked=false)=>act(async()=>root.render(h(AccountPerformancePanel,{
  performance:{account:'A',currency:'USD',from_ms:Date.UTC(2026,8,1),points:[{...point,profit,source_profit_display}]},
  principal,principalDates:['2026-11-06'],metric:'收益率',method,masked,onMethod(){},onMetric(){},
 })));
 const amount=()=>node.querySelector('.analysis-summary-grid>strong')?.textContent;
 const source=()=>node.querySelector('.analysis-summary-amount-source')?.textContent;
 try{
  for(const method of ['时间加权','资金加权','本金收益率']){
   await render(method,null,null);assert.equal(amount(),'250.00');assert.equal(source(),'本金资料 · 2026-11-06');
   await render(method,'0','90');assert.equal(amount(),'0.00');assert.equal(source(),undefined);
   await render(method,null,'90');assert.equal(amount(),'90.00');assert.equal(source(),undefined);
  }
  await render('时间加权',null,null,true);assert.equal(amount(),'••••');
 }finally{await act(async()=>root.unmount());node.remove()}
});

test('an early index reply does not restart the first private read and reopening reuses the exact report',async()=>{
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node),cache=new Map();
 const requests=[];
 const read=op=>new Promise(resolve=>requests.push({op,resolve}));
 const render=()=>act(async()=>root.render(h(AssetDisplaySession.Provider,{value:cache},h(BrokerAccountAnalysis,{
  scope:'loading-fixture',account:'A',rawId:'raw',source:'source',request:read,masked:false,onBack(){},
  benchmarkRead:async id=>({id,body:'{}',fetched_ms:1}),
 }))));
 try{
  await render();
  assert.equal(requests.length,1);
  assert.deepEqual(requests[0].op.benchmark_histories,[]);
  assert.equal(node.querySelector('.analysis-initial-loading')?.textContent,'正在读取收益情况');
  await act(async()=>requests[0].resolve({broker_account_analysis:report('A')}));
  assert.ok(node.querySelector('.analysis-return-summary-card'));
  assert.equal(requests.length,2);assert.equal(requests[1].op.benchmark_histories[0].id,'sp500');
  await act(async()=>root.render(null));
  await render();
  assert.ok(node.querySelector('.analysis-return-summary-card'));
  assert.equal(node.querySelector('.analysis-initial-loading'),null);
 }finally{await act(async()=>root.unmount());node.remove()}
});

test('switching back to a verified range restores its exact report before the other range settles',async()=>{
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node),cache=new Map(),requests=[];
 const read=op=>new Promise(resolve=>requests.push({op,resolve}));
 const click=label=>act(async()=>[...node.querySelectorAll('button')].find(button=>button.textContent.trim()===label).click());
 try{
  await act(async()=>root.render(h(AssetDisplaySession.Provider,{value:cache},h(BrokerAccountAnalysis,{
   scope:'range-cache',account:'A',rawId:'raw',source:'source',request:read,masked:false,onBack(){},
   benchmarkRead:async()=>{throw Error('isolated benchmark unavailable')},
  }))));
  await act(async()=>requests[0].resolve({broker_account_analysis:report('A')}));
  assert.ok(node.querySelector('.analysis-return-summary-card'));
  await click('近一年');
  assert.equal(node.querySelector('.analysis-return-summary-card'),null,'a different range must never show the old report');
  assert.notEqual(requests[1].op.from_date,null);
  await act(async()=>requests[1].resolve({broker_account_analysis:report('A')}));
  await click('本月');
  await click('至今');
  assert.ok(node.querySelector('.analysis-return-summary-card'));
  assert.equal(node.querySelector('.analysis-initial-loading'),null);
  assert.equal(requests[3].op.from_date,null,'returning can refresh privately after restoring the exact report');
  const altered={...report('A'),principal_return:{principal:'1000',net_profit:'4567',rate:{lower:'4.567',upper:'4.567'},issue:null}};
  await act(async()=>requests[2].resolve({broker_account_analysis:altered}));
  assert.doesNotMatch(node.textContent,/4567/);
  await act(async()=>requests[3].resolve({broker_account_analysis:report('A')}));
 }finally{await act(async()=>root.unmount());node.remove()}
});

test('reopening during the first read shares the pending exact request within the same grant',async()=>{
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node),cache=new Map(),requests=[];
 const read=op=>new Promise(resolve=>requests.push({op,resolve}));
 const render=()=>act(async()=>root.render(h(AssetDisplaySession.Provider,{value:cache},h(BrokerAccountAnalysis,{
  scope:'pending-reopen',account:'A',rawId:'raw',source:'source',request:read,masked:false,onBack(){},
  benchmarkRead:async()=>{throw Error('isolated benchmark unavailable')},
 }))));
 try{
  await render();await act(async()=>root.render(null));await render();
  assert.equal(requests.length,1);
  await act(async()=>requests[0].resolve({broker_account_analysis:report('A')}));
  assert.ok(node.querySelector('.analysis-return-summary-card'));
  assert.equal(node.querySelector('[aria-label="账户分析"]').getAttribute('aria-busy'),'false');
 }finally{await act(async()=>root.unmount());node.remove()}
});

test('a hung first read leaves loading and can retry the same range without accepting the late reply',async t=>{
 t.mock.timers.enable({apis:['setTimeout']});
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node),requests=[];
 const read=op=>new Promise(resolve=>requests.push({op,resolve}));
 try{
  await act(async()=>root.render(h(BrokerAccountAnalysis,{
   scope:'read-deadline',account:'A',rawId:'raw',source:'source',request:read,masked:false,onBack(){},
   benchmarkRead:async()=>{throw Error('isolated benchmark unavailable')},
  })));
  assert.ok(node.querySelector('.analysis-initial-loading'));
  await act(async()=>t.mock.timers.tick(12_001));
  assert.equal(node.querySelector('.analysis-initial-loading'),null);
  assert.equal(node.querySelector('.analysis-return-summary-card'),null);
  const retry=node.querySelector('.analysis-notice[role="alert"] button');
  assert.ok(retry);
  await act(async()=>retry.click());
  assert.deepEqual(requests[1].op,requests[0].op);
  await act(async()=>requests[1].resolve({broker_account_analysis:report('A')}));
  assert.ok(node.querySelector('.analysis-return-summary-card'));
  await act(async()=>requests[0].resolve({broker_account_analysis:{...report('A'),principal_return:{principal:'1000',net_profit:'6543',rate:{lower:'6.543',upper:'6.543'},issue:null}}}));
  assert.doesNotMatch(node.textContent,/6543/);
 }finally{await act(async()=>root.unmount());node.remove();t.mock.timers.reset()}
});

test('daily returns render before archival supplementation, and a public reply cannot restart it',async()=>{
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node),requests=[];
 let resolveIndex;
 const read=op=>new Promise(resolve=>requests.push({op,resolve}));
 const reply={...report('A'),local_account:'local-A',activity_history:[],principal_return:{principal:'1000',net_profit:'50',rate:{lower:'0.05',upper:'0.05'},issue:null}};
 try{
  await act(async()=>root.render(h(BrokerAccountAnalysis,{
   scope:'archive-first-paint',account:'A',rawId:'raw',source:'source',request:read,masked:false,onBack(){},
   activity:{localAccount:'local-A',endDate:'2026-02-28',periods:['2026-02']},
   benchmarkRead:()=>new Promise(resolve=>{resolveIndex=resolve}),
  })));
  assert.equal(requests[0].op.defer_archive,true);
  await act(async()=>requests[0].resolve({broker_activity_analysis:{...reply,archive_pending:true}}));
  assert.ok(node.querySelector('.analysis-return-summary-card'));
  assert.equal(node.querySelector('.analysis-initial-loading'),null);
  assert.equal(requests[1].op.defer_archive,undefined);
  await act(async()=>resolveIndex({id:'sp500',body:'{}',fetched_ms:1}));
  assert.equal(requests.length,2);
  await act(async()=>requests[1].resolve({broker_activity_analysis:reply}));
  assert.ok(node.querySelector('.analysis-return-summary-card'));
  assert.equal(requests[2].op.benchmark_histories[0].id,'sp500');
  await act(async()=>requests[2].resolve({broker_activity_analysis:reply}));
  assert.equal(requests.length,3);
 }finally{await act(async()=>root.unmount());node.remove()}
});

test('a partial holdings snapshot keeps the exact selected monthly NAV separately and unknown profit stays unknown',async()=>{
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node);
 const p=(raw_id,period,amount)=>({raw_id,raw_sha256:'a'.repeat(64),opening_raw_id:null,
  nav:{base_currency:'USD',from_date:period+'01',to_date:period+'30',starting:{amount:'90'},ending:{amount},components:{}},
  result:{account:'A',period:period.slice(0,4)+'-'+period.slice(4),rows:[]}});
 const value={...report('A'),rows:[row('1',null)],periods:[p('raw','202609','1234.56'),p('foreign-date','202610','9100.98')],
  allocation:{at_ms:Date.UTC(2026,9,30),currency:'USD',complete:false,net_assets:null,holdings:'100',cash:null,financing:null,exposure:null,top_five:null,entries:[],dimensions:{},issues:[],classifications:[]}};
 const press=label=>act(async()=>{
  const button=[...node.querySelectorAll('button')].find(el=>el.textContent.trim()===label||el.getAttribute('aria-label')===label);
  assert.ok(button,label);button.click();
 });
 try{
  await act(async()=>root.render(h(BrokerAccountAnalysis,{scope:'month-fallback',account:'A',rawId:'raw',source:'a',
   initialTab:'资产情况',request:async()=>({broker_account_analysis:value}),masked:false,onBack:()=>{}})));
  const monthly=node.querySelector('[aria-label="月报净资产"]');
  assert.ok(monthly);
  assert.match(monthly.textContent,/1,?234\.56/);
  assert.match(monthly.textContent,/2026-09-30/);
  assert.doesNotMatch(monthly.textContent,/9,?100\.98/);
  await press('隐藏分析金额');assert.doesNotMatch(monthly.textContent,/1,?234\.56/);
  await press('显示分析金额');await press('个股盈亏');
  const totals=node.querySelector('[aria-label="区间收益摘要"] .analysis-total-values');
  assert.equal(totals.textContent.trim(),'');
 }finally{await act(async()=>root.unmount());node.remove()}
});

test('failed Flex supplementation leaves verified dashboard and computes the available index before a manual retry',async()=>{
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node),requests=[];
 const receipt={...report('A'),local_account:'local-A',activity_history:[]};
 const request=op=>new Promise((resolve,reject)=>requests.push({op,resolve,reject}));
 try{
  await act(async()=>root.render(h(BrokerAccountAnalysis,{
   scope:'archive-independent-index',account:'A',rawId:'raw',source:'source',request,masked:false,onBack(){},
   activity:{localAccount:'local-A',endDate:'2026-02-28',periods:['2026-02']},
   benchmarkRead:async id=>({id,body:'isolated benchmark',fetched_ms:1}),
  })));
  await act(async()=>requests[0].resolve({broker_activity_analysis:{...receipt,archive_pending:true}}));
  await act(async()=>requests[1].reject(Error('archive unavailable')));
  assert.ok(node.querySelector('.analysis-return-summary-card'));
  assert.match(node.querySelector('[role="alert"]').textContent,/收益额与本金历史暂未补齐/);
  assert.equal(requests[2].op.defer_archive,true);
  assert.equal(requests[2].op.benchmark_histories[0].id,'sp500');
  await act(async()=>requests[2].resolve({broker_activity_analysis:{...receipt,archive_pending:true}}));
  assert.equal(requests.length,3,'do not restart the broken archive until retry');
  await act(async()=>node.querySelector('[role="alert"] button').click());
  assert.equal(requests[3].op.defer_archive,undefined);
  await act(async()=>requests[3].resolve({broker_activity_analysis:receipt}));
  assert.equal(node.querySelector('[role="alert"]'),null);
 }finally{await act(async()=>root.unmount());node.remove()}
});

test('remembered explicit Flex waits with a compact status and offers retry if its source list fails',async()=>{
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node),calls=[];
 const cache=new Map([['flex:'+JSON.stringify(['flex-wait','A','local-A','raw','source']),'saved-version']]);
 try{
  const request=op=>new Promise((resolve,reject)=>calls.push({op,resolve,reject}));
  await act(async()=>root.render(h(ReadonlyAnalysisSelection.Provider,{value:cache},h(BrokerAccountAnalysis,{
   scope:'flex-wait',account:'A',rawId:'raw',source:'source',request,masked:false,onBack(){},
   daily:{localAccount:'local-A',endDate:'2026-02-28'},
   benchmarkRead:async()=>{throw Error('isolated offline')},
  }))));
  assert.deepEqual(calls.map(c=>c.op.action),['broker_flex_daily_sources']);
  assert.equal(node.querySelector('[aria-label="账户分析"]').getAttribute('aria-busy'),'true');
  assert.equal(node.querySelector('.analysis-initial-loading').textContent,'正在读取所选资产来源');
  await act(async()=>calls[0].reject(Error('offline')));
  assert.equal(node.querySelector('.analysis-initial-loading'),null);
  assert.match(node.querySelector('[role="alert"]').textContent,/资产来源读取失败/);
  await act(async()=>node.querySelector('[role="alert"] button').click());
  assert.equal(calls.length,2);
  assert.ok(node.querySelector('.analysis-initial-loading'));
 }finally{await act(async()=>root.unmount());node.remove()}
});
