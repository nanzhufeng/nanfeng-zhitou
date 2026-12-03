import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {readFile} from 'node:fs/promises';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const browser=new Window({settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const n of ['window','document','HTMLElement','Event','MouseEvent','Node'])globalThis[n]=n==='window'?browser:browser[n];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {profitRows}=await server.ssrLoadModule('/src/accountAnalysis.ts');
after(async()=>{await server.close();await browser.happyDOM.close()});
const filter={sort:'profit_desc',sign:'all',search:'',category:''};
const row=(conid,currency,profit,amount)=>({conid,name:conid,symbol:conid,currency,profit,rate:null,reporting_profit:amount==null?undefined:{source:'current-source',conversion:{request:{base:currency,quote:'CNY',amount:profit},native_amount:profit,amount,issue:null,observation_ids:['original-fx'],context_ids:['original-context']}}});
test('source-backed closing-rate amounts rank 2 USD above 10 CNY without changing native profit',()=>{
 const usd=row('USD','USD','2','16'),cny=row('CNY','CNY','10','10');
 assert.deepEqual(profitRows([cny,usd],filter).map(r=>r.conid),['USD','CNY']);assert.equal(usd.profit,'2');
 assert.deepEqual(profitRows([cny,usd],{...filter,sort:'profit_asc'}).map(r=>r.conid),['CNY','USD']);
});
test('missing FX groups original currencies instead of comparing their numeric amounts',()=>{
 const rows=[row('USD-low','USD','2'),row('CNY-high','CNY','10'),row('USD-high','USD','20')];
 assert.deepEqual(profitRows(rows,filter).map(r=>r.conid),['CNY-high','USD-high','USD-low']);
 const bad=row('USD-low','USD','2','16');bad.reporting_profit.conversion.context_ids=[];
 assert.deepEqual(profitRows([bad,...rows.slice(1)],filter).map(r=>r.conid),['CNY-high','USD-high','USD-low']);
});
if(process.env.NANFENG_ACCOUNT_FX_VARYING_RECEIPT)test('actual Native varying-FX receipt displays original profit, CNY comparison and separate FX with privacy',async()=>{
 const d=JSON.parse(await readFile(process.env.NANFENG_ACCOUNT_FX_VARYING_RECEIPT,'utf8')),value=d.security.current;
 const {FundAccountAnalysis}=await server.ssrLoadModule('/src/AccountAnalysisWorkspace.tsx');
 const {AssetDisplaySession}=await server.ssrLoadModule('/src/AssetDisplaySession.tsx');
 const {AccountReturnCalendar}=await server.ssrLoadModule('/src/AccountReturnCalendar.tsx');
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node),cache=new Map();
 const render=masked=>act(async()=>root.render(h(AssetDisplaySession.Provider,{value:cache},h(FundAccountAnalysis,{scope:'independent-fx',account:value.accounts.join(':'),accounts:value.accounts.map(id=>({id,label:id})),ledgerSummary:d.security.summary,request:async()=>({fund_account_analysis:value}),masked,onBack:()=>{}}))));
 try{
  await render(false);await act(async()=>[...node.querySelectorAll('button')].find(b=>b.textContent==='基金盈亏').click());
  const stock=[...node.querySelectorAll('.analysis-profit-row')].find(row=>row.textContent.includes('独立美元证券'));assert.ok(stock);assert.match(stock.textContent,/美元/);assert.match(stock.textContent,/期末折算.*16\.00.*元/);
  await render(true);assert.ok(!node.textContent.includes('16.00'));
  let reading={granularity:'月',year:2026,selected:'月:2026-01'};
  const calendar=masked=>act(async()=>root.render(h(AccountReturnCalendar,{value:value.calendar,method:'时间加权',masked,reading,onReading:v=>{reading=v},onDetails:()=>{}})));
  await calendar(false);assert.equal(node.querySelector('[aria-label="收益明细"]'),null);
  const month=node.querySelector('[data-date="2026-01"] strong');assert.ok(month.textContent);
  assert.ok(value.calendar.months[0].fx_split,'projection keeps its exact exchange rate evidence');
  await calendar(true);assert.equal(month.textContent,'••••');
 }finally{await act(async()=>root.unmount());node.remove()}
});

test('comparison keeps decimal precision and rejects different frozen sources',()=>{
 const a=row('a','USD','9007199254740993.01','72057594037927944.08'),b=row('b','CNY','72057594037927944.09','72057594037927944.09');
 assert.deepEqual(profitRows([a,b],filter).map(r=>r.conid),['b','a']);
 const usd=row('USD','USD','20','160'),cny=row('CNY','CNY','10','10');usd.reporting_profit.source='different-old-source';
 assert.deepEqual(profitRows([usd,cny],filter).map(r=>r.conid),['CNY','USD']);
});
test('calendar shows the bucket’s total without expanding holding rows',async()=>{
 const {AccountReturnCalendar}=await server.ssrLoadModule('/src/AccountReturnCalendar.tsx');
 const cnyHigh={...row('high','CNY','40','40'),id:'high',closed:false},usd={...row('middle','USD','2','16'),id:'middle',closed:false},cnyLow={...row('low','CNY','10','10'),id:'low',closed:false};
 const at=Date.parse('2026-01-05T00:00:00Z'),cell={key:'2026-01',bucket_from_ms:Date.parse('2026-01-01'),bucket_to_ms:Date.parse('2026-01-31'),from_ms:at,to_ms:at,profit:'66',twr:null,mwr:null,principal:null,source_dates:[at],partial:true,issues:[],contributions:[usd,cnyLow,cnyHigh]};
 const value={currency:'CNY',account:'a',days:[],weeks:[],months:[cell],years:[],stage:[]},node=document.createElement('div');document.body.append(node);const root=createRoot(node);
 try{await act(async()=>root.render(h(AccountReturnCalendar,{value,method:'时间加权',masked:false,reading:{granularity:'月',year:2026,selected:'月:2026-01'},onReading:()=>{},onDetails:()=>{}})));assert.equal(node.querySelector('[data-date="2026-01"] strong').textContent,'66.00');assert.equal(node.querySelector('.analysis-contribution-row'),null);}finally{await act(async()=>root.unmount());node.remove()}
});
