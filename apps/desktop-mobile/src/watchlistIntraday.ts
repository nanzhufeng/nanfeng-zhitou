import {isBenchmarkMarketClosed,usCashEquitySessionEnds} from './accountBenchmarkMarketCalendar';
import {marketEpoch,marketStamp,type PublicChart} from './publicMarket';
import type {OrdinarySecurity} from './ordinaryWatchlistStore';
import type {StockIntradaySeries} from './stockIntradaySeries';

const width=184, height=60;
const splitDate=(stamp:string)=>stamp.slice(0,4)+'-'+stamp.slice(4,6)+'-'+stamp.slice(6,8);
const toClock=(minutes:number)=>String(Math.floor(minutes/60)).padStart(2,'0')+String(minutes%60).padStart(2,'0');

function tradingWindows(venue:OrdinarySecurity['venue'],date:string){
 const day=Date.parse(date+'T00:00:00Z');
 if(isBenchmarkMarketClosed(venue==='CN'?'sse':venue==='US'?'sp500':'hsi',day)
    ||[0,6].includes(new Date(day).getUTCDay()))return [];
 const hours=venue==='US'?[[570,usCashEquitySessionEnds(date).regularEnd]]:
  venue==='HK'?[[570,720],[780,960]]:[[570,690],[780,900]];
 return hours.map(([open,close])=>({
  open:marketEpoch(date,toClock(open),venue==='US'),
  close:marketEpoch(date,toClock(close),venue==='US'),
 }));
}

export function regularStockSession(chart:PublicChart,venue:OrdinarySecurity['venue']):StockIntradaySeries|undefined {
 const observed=chart.series.filter(point=>point.time<=chart.fetchedMs/1000);
 const last=observed.at(-1);
 if(!last)return;
 const date=splitDate(marketStamp(last.time,venue==='US'));
 const windows=tradingWindows(venue,date),start=windows[0]?.open,end=windows.at(-1)?.close;
 if(start===undefined||end===undefined)return;
 const series=observed.filter(point=>windows.some(window=>point.time>=window.open&&point.time<=window.close))
  .map(point=>({...point,x:(point.time-start)/(end-start)}));
 if(!series.length)return;
 return {session:'regular',date,start,end,baseline:chart.seriesBaseline,series};
}

/** The width represents a whole regular session. Every plotted point keeps its
 * exchange time; the series stays empty until the new session has real points. */
export function watchlistIntraday(chart:PublicChart,venue:OrdinarySecurity['venue'],now:number){
 const us=venue==='US',cutoff=Math.min(now,chart.fetchedMs)/1000;
 const today=splitDate(marketStamp(now/1000,us)),current=tradingWindows(venue,today);
 const observed=chart.series.filter(p=>p.time<=cutoff);
 const last=observed.at(-1);
 if(!last)return;
 const date=splitDate(marketStamp(last.time,us));
 if(date>today||(current.length&&now/1000>=current[0].open&&date!==today))return;
 const windows=date===today?current:tradingWindows(venue,date);
 if(!windows.length)return;
 const duration=windows.reduce((sum,window)=>sum+window.close-window.open,0);
 const samples=observed.flatMap(({time,value})=>{
  const index=windows.findIndex(window=>time>=window.open&&time<=window.close);
  if(index<0)return [];
  const elapsed=windows.slice(0,index).reduce((sum,window)=>sum+window.close-window.open,0)+time-windows[index].open;
  return [{time,value,x:width*elapsed/duration}];
 });
 if(samples.length<2)return;
 const levels=samples.map(sample=>sample.value);
 const reference=date===splitDate(marketStamp(chart.time,us))?chart.previousClose:undefined;
 if(reference!==undefined)levels.push(reference);
 let min=Math.min(...levels),max=Math.max(...levels);
 if(min===max){min*=.99;max*=1.01;}
 const y=(value:number)=>height-6-(value-min)/(max-min)*(height-12);
 return {date,marketStamp:marketStamp(samples.at(-1)!.time,us),points:samples.map(p=>({x:p.x,y:y(p.value)})),
  referenceY:reference===undefined?undefined:y(reference)};
}
