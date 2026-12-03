import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const w=new Window({settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const k of ['window','document','HTMLElement','Event','MouseEvent','Node'])globalThis[k]=k==='window'?w:w[k];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {AccountPerformancePanel}=await server.ssrLoadModule('/src/AccountPerformancePanel.tsx');
const {accountAnalysisShare}=await server.ssrLoadModule('/src/accountAnalysisShare.ts');
after(async()=>{await server.close();await w.happyDOM.close()});
const at=Date.parse('2026-10-03'),origin=Date.parse('2026-10-01'),sha='private-reported-'.repeat(4),bounds=v=>({lower:v,upper:v});
const point={at_ms:at,source:'original-source',net_assets:'100',profit:null,twr:{status:'not_available'},mwr_period:null,mwr_annualized:{status:{status:'not_available'}},external_flows:[],issues:[]};
const performance={account:'synthetic',currency:'USD',from_ms:Date.parse('2026-10-02'),points:[point],reported_daily:{origin_date:'2026-10-01',twr_sha256:sha,mwr_sha256:null,basis:'原报来源',points:[{at_ms:at,twr:bounds('0.14'),mwr:null,twr_original:{nav_text:'100',nav_line:1,daily_percent_text:'10',cumulative_percent_text:'14'},mwr_original:null}]}};
const benchmark={id:'sp500',currency:'USD',timezone:'America/New_York',source:'SYNTHETIC PRICE ENDPOINTS',price_return:true,points:[],daily_points:[],principal_points:[],issue:null,reported_daily:{source_sha256:sha,source_origin_date:'2026-10-01',origin_ms:origin,software_certified:false,basis:'按原报日期标签比较；指数和汇率均需同日原始端点。',points:[{at_ms:at,quote_ms:at,origin_quote_ms:origin,fx_quote_ms:null,origin_fx_quote_ms:null,rate:bounds('0.137'),lead_pp:bounds('0.3'),period_from_ms:Date.parse('2026-10-02'),period_rate:bounds('0.01'),period_issue:null,issue:null}]}};
const options=(b=benchmark,method='时间加权',masked=false)=>({value:{version:'broker-account-analysis-v1',account:'synthetic',selected_raw_id:'source',periods:[],rows:[],snapshot:null,from_date:'2026-10-02',to_date:'2026-10-03',issues:[],performance,benchmarks:[b]},rows:[],masked,accountLabel:'盈透账户',tab:'收益情况',method,metric:'收益率',benchmarks:['sp500']});
async function render(b,method,masked,verify,extra={}){const node=document.createElement('div');document.body.append(node);const root=createRoot(node);try{await act(async()=>root.render(h(AccountPerformancePanel,{performance,benchmarks:[b],benchmarkChoices:['sp500'],masked,method,metric:'收益率',onMethod(){},onMetric(){},...extra})));await verify(node)}finally{await act(async()=>root.unmount());node.remove()}}
test('source benchmark reaches original legend and curve; share uses identical endpoint and lead',async()=>{
 await render(benchmark,'时间加权',false,node=>{assert.match(node.textContent,/13\.7%/);assert.match(node.textContent,/0\.3/);assert.match(node.querySelector('path[data-benchmark="sp500"]').getAttribute('d'),/^M/)});
 const text=accountAnalysisShare(options());assert.match(text,/标普500 · 时间加权 13\.7%/);assert.match(text,/差值 0\.3 个百分点/);assert.match(text,/比较起点 2026-10-01/);assert.match(text,/原报日期标签/);
});
test('missing source origin stays a gap on screen and share without substituting first close',async()=>{
 const reason='缺少首日前源端点';const b={...benchmark,issue:reason,reported_daily:{...benchmark.reported_daily,origin_ms:null,points:[{...benchmark.reported_daily.points[0],rate:null,lead_pp:null,issue:reason}]}};
 await render(b,'时间加权',false,node=>{assert.equal(node.querySelector('path[data-benchmark="sp500"]'),null);assert.equal(node.querySelector('.analysis-summary-benchmark strong'),null);assert.doesNotMatch(node.textContent,/13\.7%/)});const text=accountAnalysisShare(options(b));assert.match(text,/缺少首日前源端点/);assert.doesNotMatch(text,/13\.7%/);
});
test('source price comparison cannot become MWR or principal; privacy hides values and source fingerprint',async()=>{
 for(const method of ['资金加权','本金收益率']){await render(benchmark,method,false,node=>assert.doesNotMatch(node.textContent,/13\.7%/));assert.doesNotMatch(accountAnalysisShare(options(benchmark,method)),/13\.7%/)}
 await render(benchmark,'时间加权',true,node=>{assert.doesNotMatch(node.textContent,/13\.7%/);assert.ok(!node.textContent.includes(sha))});const masked=accountAnalysisShare(options(benchmark,'时间加权',true));assert.doesNotMatch(masked,/13\.7%/);assert.ok(!masked.includes(sha));
});

test('date readout displays its own cumulative index price reference without an account lead',async()=>{
 const b={...benchmark,reported_daily:{...benchmark.reported_daily,origin_ms:null,
  price_reference:{from_ms:origin,to_ms:at,rate:bounds('0.21')},
  points:[{...benchmark.reported_daily.points[0],rate:null,lead_pp:null,price_reference_rate:bounds('0.21')}]}}
 await render(b,'时间加权',false,node=>{
  const readout=node.querySelector('[aria-label="收益同日读数"]');
  assert.match(readout.textContent,/标普500.*21%/);
  assert.doesNotMatch(readout.textContent,/涨跌/);
  const [account,index]=[...readout.querySelectorAll('.analysis-tooltip-row')].slice(1);
  assert.deepEqual([...account.querySelectorAll('strong')].map(element=>element.textContent),['-1.25%','14%']);
  assert.deepEqual([...index.querySelectorAll('strong')].map(element=>element.textContent),['1%','21%']);
  assert.equal(account.querySelector('strong.is-loss').textContent,'-1.25%');
  assert.deepEqual([...index.querySelectorAll('strong.is-gain')].map(element=>element.textContent),['1%','21%']);
  assert.equal(node.querySelectorAll('.analysis-chart-index-point').length,1);
  assert.doesNotMatch(node.textContent,/领先指数|落后指数/);
 },{chartReading:{cursor_ms:at},calendar:{months:[],days:[{from_ms:at,to_ms:at,twr:bounds('-0.0125')}]}});
});

test('four reported indices connect across full market closure and break at an open-session gap',async()=>{
 const dates=['2026-06-18','2026-06-19','2026-06-22','2026-06-23','2026-06-24','2026-06-25'].map(s=>Date.parse(s));
 const own={...performance,from_ms:dates[0],points:dates.map(at_ms=>({...point,at_ms})),reported_daily:{
  ...performance.reported_daily,points:dates.map(at_ms=>({...performance.reported_daily.points[0],at_ms})),
 }};
 for(const id of ['sp500','ndx','csi300','sse']){
  const crossCurrency=id==='csi300'||id==='sse';
  const compared={...benchmark,id,reported_daily:{...benchmark.reported_daily,points:dates.map((at_ms,i)=>({
   ...benchmark.reported_daily.points[0],at_ms,
   quote_ms:i===1||i===3&&!crossCurrency?null:at_ms,
   fx_quote_ms:crossCurrency&&i!==1&&i!==3?at_ms:null,
   rate:i===1||i===3?null:bounds('0.137'),lead_pp:null,period_rate:null,
  }))}};
  const displayed={performance:own,benchmarkChoices:[id]};
  await render(compared,'时间加权',false,node=>{
   const paths=[...node.querySelectorAll(`path[data-benchmark="${id}"]`)];
   assert.deepEqual(paths.map(path=>path.getAttribute('d').split(' L').length),[2,2],id);
   const tooltip=node.querySelector('[aria-label="收益同日读数"]');
   assert.match(tooltip.textContent,/2026-06-19.*我的账户.*14%/);
   assert.equal(tooltip.querySelectorAll('.analysis-tooltip-row').length,3);
   assert.match(tooltip.querySelector('.analysis-tooltip-index').textContent,/休市/);
   assert.equal(tooltip.querySelector('.analysis-tooltip-index strong'),null);
   assert.equal(node.querySelectorAll('.analysis-chart-index-point').length,0);
  },{...displayed,chartReading:{cursor_ms:dates[1]}});
 }
});
test('filtered MWR readout keeps the original report cumulative reading and its distinct label',async()=>{
 const source={...performance,reported_daily:{...performance.reported_daily,mwr_sha256:'source',
  points:[{...performance.reported_daily.points[0],mwr:null,original_mwr_cumulative:bounds('0.1245')}]}};
 await render(benchmark,'资金加权',false,node=>{
  assert.match(node.querySelector('[aria-label="收益同日读数"]').textContent,/原报累计.*12\.45%/);
  assert.doesNotMatch(node.textContent,/13\.7%/);
 },{performance:source,chartReading:{cursor_ms:at}});
});

test('the account legend shows the same confirmed return as the range summary',async()=>{
 await render(benchmark,'时间加权',false,node=>{
  assert.equal(node.querySelector('.analysis-curve-legend > div:first-child strong')?.textContent,'14%');
 });
 await render(benchmark,'时间加权',true,node=>{
  assert.equal(node.querySelector('.analysis-curve-legend > div:first-child strong')?.textContent,'••••');
 });
});

test('principal mode plots a confirmed dated account observation alongside the price reference',async()=>{
 const b={...benchmark,reported_daily:{...benchmark.reported_daily,
  price_reference:{from_ms:origin,to_ms:at,rate:bounds('0.21')},
  points:[{...benchmark.reported_daily.points[0],price_reference_rate:bounds('0.21')}],
 }};
 await render(b,'本金收益率',false,node=>{
  assert.equal(node.querySelector('.analysis-curve-legend > div:first-child strong')?.textContent,'7.97%');
  assert.ok(node.querySelector('.analysis-chart-point'));
  assert.ok(node.querySelector('path[data-benchmark="sp500"]'));
  const readout=node.querySelector('[aria-label="收益同日读数"]');
  assert.match(readout.textContent,/我的账户.*7\.97%.*标普500.*21%/);
  assert.equal(node.querySelector('.analysis-lead'),null);
 },{principal:{principal:'1000',net_profit:'79.7',rate:bounds('0.0797'),issue:null},principalDates:['2026-10-03'],chartReading:{cursor_ms:at}});
});

test('principal uses the latest dated return and shows disconnected observations across missing dates',async()=>{
 const capital=rate=>({principal:'1000',net_profit:null,rate:rate==null?null:bounds(rate),issue:null});
 const dates=[5,6,7].map(day=>Date.UTC(2026,9,day));
 const sparse={...performance,reported_daily:undefined,from_ms:dates[0],points:dates.map((at_ms,index)=>({
  ...point,at_ms,principal_return:capital(['0.1',null,'0.2'][index]),
 }))};
 for(const aggregate of [capital('0.1'),capital(null)]){
  await render(benchmark,'本金收益率',false,node=>{
   assert.equal(node.querySelector('.analysis-curve-legend > div:first-child strong')?.textContent,'20%');
   assert.deepEqual([...node.querySelectorAll('[data-account-observation]')].map(el=>Number(el.dataset.accountObservation)),[dates[0],dates[2]]);
   assert.ok([...node.querySelectorAll('.analysis-chart-line')].every(path=>!path.getAttribute('d').includes(' L')));
  },{performance:sparse,principal:aggregate,principalDates:['2026-10-05']});
 }
});
