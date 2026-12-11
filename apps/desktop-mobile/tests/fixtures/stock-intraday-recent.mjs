const time=(day,clock)=>Date.parse(`2026-10-${day}T${clock}:00-04:00`)/1000;
const days=[20,21];
const regular=days.map(day=>[{start:time(day,'09:30'),end:time(day,'16:00')}]);
const pre=days.map(day=>[{start:time(day,'04:00'),end:time(day,'09:30')}]);
const post=days.map(day=>[{start:time(day,'16:00'),end:time(day,'20:00')}]);
const bars=[
 [20,'04:01',98,99,97,98,0],
 [20,'09:30',99,100,98,99,10],
 [20,'15:59',99,101,99,100,20],
 [20,'16:01',100,102,100,101,0],
 [21,'04:01',101,102,99,101,0],
 [21,'09:30',101,103,100,102,100],
 [21,'09:31',102,104,101,103,200],
 [21,'09:32',103,104,102,103,300],
 [21,'16:01',103,104,102,104,0],
];
export const fixtureFetchedMs=time(21,'09:33')*1000;
export const stockIntradayFixture={chart:{result:[{
 meta:{symbol:'NVDA',currency:'USD',exchangeTimezoneName:'America/New_York',range:'5d',dataGranularity:'1m',
  regularMarketPrice:103,regularMarketTime:time(21,'09:32'),chartPreviousClose:97,previousClose:100,
  tradingPeriods:{regular,pre,post},currentTradingPeriod:{regular:regular[1][0],pre:pre[1][0],post:post[1][0]}},
 timestamp:bars.map(([day,clock])=>time(day,clock)),
 indicators:{quote:[Object.fromEntries(['open','high','low','close','volume'].map((key,index)=>[key,bars.map(bar=>bar[index+2])]))]},
}]}};
