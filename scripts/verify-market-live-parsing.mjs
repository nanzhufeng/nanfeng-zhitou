import {readFileSync,writeFileSync,existsSync} from 'node:fs';
import assert from 'node:assert/strict';
import {parseSearch,parseQuotes,parseChart,parseRankings} from '../apps/desktop-mobile/src/publicMarket.ts';
import {parseTreasuryRates,parseFredTreasuryRates} from '../apps/desktop-mobile/src/treasuryRates.ts';
import {parseCreditSpread,parsePutCall} from '../apps/desktop-mobile/src/publicMacro.ts';
const root=new URL('../.runtime/public-market-live/',import.meta.url),transport=JSON.parse(readFileSync(new URL('transport.json',root),'utf8'));
const retryFile=new URL('transport-retry.json',root);if(existsSync(retryFile))for(const retry of JSON.parse(readFileSync(retryFile,'utf8'))){const index=transport.findIndex(r=>r.case===retry.case);if(index>=0&&retry.fetchedMs>transport[index].fetchedMs)transport[index]=retry}
const results=[];
for(const row of transport){
 if(!row.ok){results.push({case:row.case,ok:false,error:row.error});continue}
 try{
  const body=readFileSync(new URL(row.file,root),'utf8');let detail;
  if(row.case==='credit'||row.case==='put-call'){detail=(row.case==='credit'?parseCreditSpread:parsePutCall)(body,row.fetchedMs)}
  else if(row.case.startsWith('search-')){const values=parseSearch(body);assert.ok(values.length);detail={count:values.length,first:values[0].symbol}}
  else if(row.case==='quotes'){
   const keys=['usMSFT','usNVDA','usVOO','hk00700','sz300750','sh600519','usINX','usIXIC','usDJI','hkHSI','hkHSCEI','hkHSTECH','sh000300','sh000001','sz399001'];
   const values=parseQuotes(body,keys);assert.equal(Object.keys(values).length,keys.length);detail=Object.fromEntries(Object.entries(values).map(([k,v])=>[k,{price:v.price,change:v.change,time:v.time}]));
  }else if(row.case.startsWith('ranking-')){const values=parseRankings(body,row.case.slice(8));assert.ok(values.length);detail={count:values.length}}
  else if(row.case.startsWith('treasury')){const values=(row.case==='treasury'?parseTreasuryRates:parseFredTreasuryRates)(body,new Date(row.fetchedMs).toISOString().slice(0,10));assert.ok(values.ust2y&&values.ust10y);detail=values}
  else{const [name,range]=row.case.split('-'),symbol=({msft:'MSFT',tencent:'0700.HK',moutai:'600519.SS',sp500:'^GSPC',hsi:'^HSI',csi300:'000300.SS',VIX:'^VIX',VXN:'^VXN'})[name];const chart=parseChart(body,symbol,row.fetchedMs,range??'1mo');assert.ok(chart.series.length>1);detail={price:chart.price,change:chart.change,points:chart.series.length,source:chart.source,time:new Date(chart.time*1000).toISOString()}}
  results.push({case:row.case,ok:true,...detail});
 }catch(e){results.push({case:row.case,ok:false,error:String(e)})}
}
writeFileSync(new URL('parsed.json',root),JSON.stringify(results,null,2));
console.log(JSON.stringify({passed:results.filter(r=>r.ok).length,total:results.length,failures:results.filter(r=>!r.ok)},null,2));
if(results.some(r=>!r.ok))process.exitCode=1;
