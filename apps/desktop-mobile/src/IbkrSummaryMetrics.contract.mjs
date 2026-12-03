import assert from 'node:assert/strict';
import {createServer} from 'vite';
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
try{
 const {ibkrSummaryMetrics:resolve}=await server.ssrLoadModule('/src/ibkrSummaryMetrics.ts');
 const {prepareIbkrImport,validateIbkrScreenshot:validate}=await server.ssrLoadModule('/src/ibkrScreenshot.ts');
 const s={version:1,broker:'ibkr',account:'SYN',currency:'USD',captured_ms:1,source_date:'2026-10-28',source_time:'18:25',source_hashes:['a'.repeat(64)],securities_value:'120',holding_profit:'20',principal:{amount:'100',opening:'10',net_inflows:'90'},positions:['ONE','TWO'].map(symbol=>({symbol,name:symbol,quantity:'1',market_value:'60',price:'60',average_cost:'50',profit:'10',profit_percent:'20'}))};
 s.performance={source_hash:'a'.repeat(64),source_time:'18:25',securities_value:'120',holding_profit:'20',positions:['ONE','TWO'].map((symbol,i)=>({symbol,profit:'10',profit_percent:'20',day_profit:i?'0.20':'0.10',day_percent:'1',reported_weight_percent:'50'}))};
 validate(s);assert.equal(resolve(s).today,'0.30');assert.equal(resolve(s).todayLabel,'持仓今日盈亏');assert.equal(resolve(s).todayRate,undefined);
 assert.equal(resolve({...s,performance:{...s.performance,positions:s.performance.positions.slice(0,1)}}).today,undefined);
 const summary={source_hash:'a'.repeat(64),source_date:'2026-10-28',source_time:'19:53',net_asset:'100',day_profit:'0',day_percent:'0',cash_balance:'-20',available_funds:'50',financing:'21'};
 validate({...s,account_summary:summary});assert.equal(resolve({...s,account_summary:summary}).cash,'-20');assert.equal(resolve({...s,account_summary:summary}).today,'0');assert.equal(resolve({...s,account_summary:summary}).todayLabel,'今日盈亏');
 validate({...s,account_summary:{...summary,cash_balance:'0'}});assert.equal(resolve({...s,account_summary:{...summary,cash_balance:'0'}}).cash,'0');
 assert.throws(()=>validate({...s,account_summary:{...summary,cash_balance:'NaN'}}));
 const report={account:'SYN',currency:'USD',amount:'35',date:'2026-09-30'};
 assert.equal(resolve(s,report).cash,undefined,'old month-end cash is not current snapshot cash');
 assert.equal(resolve(s,{...report,account:'OTHER'}).cash,undefined);assert.equal(resolve(s,{...report,currency:'HKD'}).cash,undefined);
 assert.equal(resolve({...s,account_summary:summary},report).cash,'-20');
 assert.equal(resolve({...s,account_summary:summary},{...report,date:'2026-10-31'}).cash,'-20','another date does not replace snapshot cash');
 const {cash_balance,...noCash}=summary;assert.equal(resolve({...s,account_summary:noCash},report).cash,undefined,'neither available funds, financing nor NAV minus securities is a cash balance');

 const aligned={...s,account_summary:{...noCash,source_time:s.source_time,securities_value:'120'}};
 assert.equal(resolve(aligned).leverage,'1.20');assert.equal(resolve(aligned).leverageEstimated,true);
 assert.equal(resolve({...aligned,account_summary:{...aligned.account_summary,leverage:'1.15'}}).leverage,'1.15');
 assert.equal(resolve({...aligned,account_summary:{...aligned.account_summary,leverage:'1.15'}}).leverageEstimated,false);
 for(const a of [{...aligned.account_summary,source_date:'2026-09-30'},{...aligned.account_summary,source_time:'19:00'},{...aligned.account_summary,net_asset:'0'},{...aligned.account_summary,securities_value:'121'}])assert.equal(resolve({...aligned,account_summary:a}).leverage,undefined);
 assert.equal(resolve({...aligned,positions:aligned.positions.slice(0,1)}).leverage,undefined,'partial holdings are not gross position exposure');
 assert.equal(resolve(aligned).cash,undefined);assert.equal(aligned.account_summary.available_funds,'50','available funds remain the independently sourced value');
 const update={...s,account:'',principal:undefined,source_hashes:['c'.repeat(64)],performance:undefined,account_summary:undefined,securities_value:'300'};
 const prepared=prepareIbkrImport(update,'SYN',s);assert.deepEqual(prepared.principal,s.principal);assert.equal(prepared.securities_value,'300');assert.deepEqual(prepared.source_hashes,['c'.repeat(64),'a'.repeat(64)]);
 assert.throws(()=>prepareIbkrImport(update,'OTHER',s));assert.throws(()=>prepareIbkrImport(update,'SYN'));assert.equal(update.account,'','input remains untouched');
 console.log('PASS exact holding-day total, account-day precedence, zero/negative cash, dated report fallback, account/currency isolation and invalid input');
}finally{await server.close()}
