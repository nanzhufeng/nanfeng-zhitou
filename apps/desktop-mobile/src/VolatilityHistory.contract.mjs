import {test} from 'node:test';
import assert from 'node:assert/strict';
import {parseCboeChart} from './publicMarket.ts';
import {alignVolatility,areaSegments,calendarDay,calendarStart,clampRange,clipVolatilityRows,dailySma,extremaRows,latestDaily,lineSegments,periodRange,rowAtOrBefore,volatilityPeriods,volatilityStatistics} from './volatilityHistory.ts';
const csv=rows=>'DATE,OPEN,HIGH,LOW,CLOSE\n'+rows.map(([d,v])=>`${d},,,,${v}`).join('\n');
const fetched=Date.parse('2026-10-23T06:00:00Z');
const chart=rows=>parseCboeChart(csv(rows),'^VIX',fetched,'5y');
test('latest decision retains exactly eight periods, with calendar-safe five/ten year ranges',()=>{
 assert.deepEqual(volatilityPeriods,['1M','3M','6M','1Y','3Y','5Y','10Y','全部']);
 assert.equal(calendarStart(calendarDay('2024-02-29'),12),calendarDay('2023-02-28'));
 const rows=[{date:'2009-09-14',day:calendarDay('2009-09-14'),vix:20,vxn:30},{date:'2026-10-22',day:calendarDay('2026-10-22'),vix:19.03,vxn:28.72}];
 assert.equal(periodRange(rows,'5Y').start,calendarDay('2021-10-22'));assert.equal(periodRange(rows,'10Y').start,calendarDay('2016-10-22'));
 assert.equal(periodRange(rows,'全部').start,calendarDay('2009-09-14'));
});
test('source retains long history, raw precision, distinct date semantics and correct daily changes',()=>{
 const records=[];for(let i=0;i<2000;i++){const d=new Date(Date.UTC(2010,0,1+i));records.push([`${String(d.getUTCMonth()+1).padStart(2,'0')}/${String(d.getUTCDate()).padStart(2,'0')}/${d.getUTCFullYear()}`,20.1234]);}
 const q=chart(records);assert.equal(q.dailyHistory.length,2000);assert.equal(q.dailyHistory[0].date,'2010-01-01');assert.equal(q.dailyHistory[0].value,20.1234);assert.equal(q.frequency,'daily_close');
 assert.equal(q.asOfTime,undefined);assert.equal(q.tradingDate,q.dailyHistory.at(-1).date);
 const latest=latestDaily(chart([['10/21/2026',16.69],['10/22/2026',19.03]]));assert.ok(Math.abs(latest.amount-2.34)<1e-12);assert.equal(latest.percent.toFixed(2),'14.02');
});
test('missing closes stay missing, previous valid close is used, conflicting duplicates rejected',()=>{
 const q=chart([['10/19/2026',18],['10/20/2026',''],['10/21/2026',20],['10/22/2026','.']]);
 assert.equal(q.dailyHistory[1].value,null);assert.equal(q.dailyHistory[3].value,null);assert.equal(q.tradingDate,'2026-10-21');assert.equal(latestDaily(q).amount,2);
 assert.throws(()=>chart([['10/20/2026',20],['10/20/2026',21]]));assert.throws(()=>chart([['02/30/2026',20],['10/20/2026',21]]));assert.throws(()=>chart([['10/20/2026',20],['10/21/2026','NaN']]));
});
test('alignment starts at shared coverage but does not fill peer missing dates',()=>{
 const rows=alignVolatility([{date:'2026-10-19',value:18},{date:'2026-10-20',value:20},{date:'2026-10-22',value:22}],[{date:'2026-10-20',value:30},{date:'2026-10-21',value:31},{date:'2026-10-22',value:32}]);
 assert.deepEqual(rows.map(r=>[r.date,r.vix,r.vxn]),[['2026-10-20',20,30],['2026-10-21',null,31],['2026-10-22',22,32]]);
 const trailing=alignVolatility([{date:'2026-10-21',value:20},{date:'2026-10-22',value:null}],[{date:'2026-10-21',value:30},{date:'2026-10-22',value:null}]);assert.equal(periodRange(trailing,'5Y').end,calendarDay('2026-10-21'));
 assert.equal(rowAtOrBefore(rows,calendarDay('2026-10-24')).date,'2026-10-22');assert.equal(rowAtOrBefore(rows,calendarDay('2026-10-19')),undefined);
});
test('same-day spread and relative difference computed without reusing daily percentage',()=>{
 const a=chart([['10/21/2026',16.69],['10/22/2026',19.03]]),b=chart([['10/21/2026',24.4],['10/22/2026',28.72]]),s=volatilityStatistics(a,b);
 assert.ok(Math.abs(s.spread-9.69)<1e-12);assert.equal(s.relative.toFixed(1),'50.9');assert.equal(s.three.vix.value,null);
 const mismatch=volatilityStatistics(a,chart([['10/20/2026',24],['10/21/2026',25]]));assert.equal(mismatch.spread,null);assert.equal(mismatch.relative,null);assert.equal(mismatch.three.vix.end,'2026-10-21');
});
test('three/five year independent empirical ranks include ties and disclose sample counts',()=>{
 const rows=[];for(let i=0;i<2400;i++){const d=new Date(Date.UTC(2020,3,1+i));if(d.getTime()>Date.parse('2026-10-22T00:00:00Z'))break;if([0,6].includes(d.getUTCDay()))continue;rows.push([`${String(d.getUTCMonth()+1).padStart(2,'0')}/${String(d.getUTCDate()).padStart(2,'0')}/${d.getUTCFullYear()}`,20]);}
 const a=chart(rows),b=chart(rows.map(([d])=>[d,40]));b.dailyHistory.at(-1).value=20;
 const stats=volatilityStatistics(a,b);assert.equal(stats.three.vix.value,100);assert.equal(stats.five.vix.value,100);assert.ok(Math.abs(stats.three.vxn.value-100/stats.three.vxn.n)<1e-12);assert.ok(Math.abs(stats.five.vxn.value-100/stats.five.vxn.n)<1e-12);assert.ok(stats.five.vix.n>1200);assert.ok(stats.three.vix.n>750);assert.equal(stats.five.vix.start,'2021-10-22');
});
test('SMA20 uses twenty valid observations and leaves explicit missing day empty',()=>{
 const rows=Array.from({length:21},(_,i)=>({date:String(i),value:i+1}));rows.splice(10,0,{date:'gap',value:null});const average=dailySma(rows);
 assert.equal(average.get('18'),null);assert.equal(average.get('19'),10.5);assert.equal(average.get('20'),11.5);assert.equal(average.get('gap'),null);
});
test('range cannot cross bounds or collapse; pan retains its window size',()=>{
 assert.deepEqual(clampRange({start:80,end:85},{start:0,end:100}),{start:80,end:87});assert.deepEqual(clampRange({start:-20,end:30},{start:0,end:100}),{start:0,end:50});assert.deepEqual(clampRange({start:90,end:140},{start:0,end:100}),{start:50,end:100});
});
test('drawing preserves gaps and extreme peaks while inspection reads original records',()=>{
 const rows=Array.from({length:10000},(_,i)=>({day:i,date:String(i),vix:i===5555?150:20,vxn:30}));rows[5556].vix=null;
 const drawing=extremaRows(rows,800);assert.ok(drawing.length<1000);assert.ok(drawing.some(r=>r.vix===150));assert.ok(drawing.some(r=>r.vix===null));assert.equal(rowAtOrBefore(rows,5557).date,'5557');
 const segments=lineSegments(drawing,'vix',{start:0,end:9999},160);assert.equal(segments.length,2);assert.equal(areaSegments(segments).length,2);
});

test('fractional viewport edges clip existing segments without adding daily observations',()=>{
 const rows=[
  {date:'2025-05-30',day:0,vix:20,vxn:30},
  {date:'2025-06-02',day:3,vix:26,vxn:36},
  {date:'2025-06-03',day:4,vix:28,vxn:38},
  {date:'2025-06-04',day:5,vix:34,vxn:44},
 ].map(row=>({...row,day:calendarDay('2025-05-30')+row.day}));
 const start=rows[0].day+1.5,end=rows[3].day-.5;
 const drawing=clipVolatilityRows(rows,{start,end});
 assert.deepEqual(drawing.map(row=>row.vix),[23,26,28,31]);
 assert.deepEqual(drawing.map(row=>row.vxn),[33,36,38,41]);
 assert.equal(rowAtOrBefore(rows,start),rows[0]);
 assert.equal(rowAtOrBefore(rows,end),rows[2]);
 assert.deepEqual(clipVolatilityRows(rows,{start,end:start+.5}).map(row=>row.vix),[23,24]);
});

test('viewport clipping leaves true gaps and unavailable endpoints empty',()=>{
 const dates=['2022-06-17','2022-06-20','2022-06-21','2022-06-22','2022-06-23','2022-06-24'];
 const rows=alignVolatility(
  dates.map(date=>({date,value:22})),
  [dates[0],dates[2],dates[4]].map((date,i)=>({date,value:30+i*4})),
 );
 const holiday=calendarDay(dates[1]),missing=calendarDay(dates[3]);
 const clipped=clipVolatilityRows(rows,{start:holiday,end:missing+.5});
 assert.equal(clipped[0].vxn,33);
 assert.equal(clipped.at(-1).vxn,null);
 assert.equal(clipped.at(-1).vix,22);
 const fromMissingDay=clipVolatilityRows(rows,{start:missing,end:rows.at(-1).day});
 assert.deepEqual(fromMissingDay.map(row=>row.vxn),[null,38,null]);
 assert.equal(rowAtOrBefore(rows,holiday).vxn,null);
 assert.equal(clipVolatilityRows(rows,{start:rows[0].day-1,end:rows[0].day})[0].vxn,null);
});

test('VXN draws across confirmed holidays and keeps actual trading-day gaps',()=>{
 const dates=['2022-06-17','2022-06-20','2022-06-21','2022-06-22','2022-06-23'];
 const vix=dates.map(date=>({date,value:22}));
 const vxn=[dates[0],dates[2],dates[4]].map(date=>({date,value:30}));
 const rows=alignVolatility(vix,vxn),range={start:rows[0].day,end:rows.at(-1).day};
 assert.equal(rowAtOrBefore(rows,calendarDay(dates[1])).vxn,null);
 assert.equal(rowAtOrBefore(rows,calendarDay(dates[3])).vxn,null);
 const segments=lineSegments(extremaRows(rows), 'vxn',range,40);
 assert.equal(segments.length,2);
 assert.match(segments[0],/^M[^L]+ L[^L]+$/,'Juneteenth joins the adjacent actual closes');
 assert.match(segments[1],/^M[^L]+$/,'the missing trading day remains a break');

 const current=[
  {date:'2026-07-02',vxn:32},
  {date:'2026-07-03',vxn:null},
  {date:'2026-07-06',vxn:34},
 ].map(row=>({...row,day:calendarDay(row.date),vix:24}));
 assert.equal(lineSegments(current,'vxn',{start:current[0].day,end:current[2].day},40).length,1);
});
test('an actual event owns the Chinese story and both indices; unsupported >30 days never become events',async()=>{
 const {buildVolatilityEvents}=await import('./volatilityEvents.ts');
 const rows=alignVolatility(
  [{date:'2026-11-19',value:30},{date:'2026-11-20',value:35.89},{date:'2026-11-23',value:54}],
  [{date:'2026-11-19',value:36.48},{date:'2026-11-20',value:45.25},{date:'2026-11-23',value:60}]);
 assert.deepEqual(buildVolatilityEvents(rows,[]),[]);
 const events=buildVolatilityEvents(rows);
 const event=events.find(e=>e.id==='selloff-20261120');
 assert.match(event?.detail??'',/人工智能.*纳斯达克/);
 assert.equal(events.filter(e=>e.date==='2026-11-20').length,1);
 assert.equal(events.some(e=>e.date==='2026-11-23'),false);
 assert.deepEqual(event?.marketCloses,{date:'2026-11-20',vix:35.89,vxn:45.25});
 assert.deepEqual(events.find(e=>e.id==='ant-20261119')?.marketCloses,{date:'2026-11-19',vix:30,vxn:36.48});
});
test('an explicitly sourced market-reaction day supplies both closes without moving the event date',async()=>{
 const {buildVolatilityEvents}=await import('./volatilityEvents.ts');
 const rows=alignVolatility(
  [{date:'2025-04-02',value:21.51},{date:'2025-04-04',value:45.31},{date:'2025-04-07',value:46.98},{date:'2025-04-09',value:33.62}],
  [{date:'2025-04-02',value:23.65},{date:'2025-04-04',value:37.65},{date:'2025-04-07',value:38.64},{date:'2025-04-09',value:34.8}]);
 const event=buildVolatilityEvents(rows).find(e=>e.id==='tariffs-20250402');
 assert.equal(event?.date,'2025-04-02');
 assert.deepEqual(event?.marketCloses,{date:'2025-04-04',vix:45.31,vxn:37.65});
});
test('missing source values retain both index slots without borrowing a different trading day',async()=>{
 const {buildVolatilityEvents}=await import('./volatilityEvents.ts');
 const rows=[
  {date:'2026-11-19',day:calendarDay('2026-11-19'),vix:28.44,vxn:36.48},
  {date:'2026-11-20',day:calendarDay('2026-11-20'),vix:35.89,vxn:null},
 ];
 const events=buildVolatilityEvents(rows);
 assert.deepEqual(events.find(e=>e.id==='selloff-20261120')?.marketCloses,{date:'2026-11-20',vix:35.89,vxn:null});
 assert.deepEqual(events.find(e=>e.id==='fed-20261209')?.marketCloses,{date:'2026-12-09',vix:null,vxn:null});
});
