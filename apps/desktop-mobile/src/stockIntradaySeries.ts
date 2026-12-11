import type {StockChartPoint} from './stockChartPresentation.ts';

export const stockSessionLabels={regular:'盘中',pre:'盘前',post:'盘后'} as const;
export type StockTradingSession=keyof typeof stockSessionLabels;
export type StockIntradayPoint=StockChartPoint & {time:number};
export type StockIntradaySeries={
 session:StockTradingSession;date:string;start:number;end:number;baseline?:number;afternoonStart?:number;series:StockIntradayPoint[];
};

const timeZones=['America/New_York','Asia/Hong_Kong','Asia/Shanghai'] as const;
const number=(value:unknown)=>typeof value==='number'&&Number.isFinite(value)?value:undefined;
const price=(value:unknown)=>{const n=number(value);return n!==undefined&&n>0?n:undefined;};
const record=(value:unknown)=>value&&typeof value==='object'&&!Array.isArray(value)?value as Record<string,unknown>:{};
const list=(value:unknown):unknown[]=>Array.isArray(value)?value:[];
const dates=new Map<string,Intl.DateTimeFormat>();
export function stockMarketDate(time:number,timeZone:string){
 let format=dates.get(timeZone);
 if(!format){format=new Intl.DateTimeFormat('sv-SE',{timeZone,year:'numeric',month:'2-digit',day:'2-digit'});dates.set(timeZone,format);}
 return format.format(time*1000);
}

/** Yahoo one-minute history carries exchange-supplied windows and minute bars.
 * Extended volume zeros accompany populated prices and do not establish traded volume. */
export function stockIntradayHistory(row:Record<string,unknown>,fetchedMs:number){
 const meta=record(row.meta),zone=String(meta.exchangeTimezoneName);
 if(!timeZones.some(timeZone=>timeZone===zone)||meta.dataGranularity!=='1m'||meta.range!=='5d')throw Error('分钟走势的市场或采样范围无法核实。');
 const periods=meta.tradingPeriods,current=record(meta.currentTradingPeriod);
 const grouped=new Map<string,StockIntradaySeries>();
 const sessions:StockTradingSession[]=zone==='America/New_York'?['regular','pre','post']:['regular'];
 for(const session of sessions){
  const history=Array.isArray(periods)?session==='regular'?periods:[]:list(record(periods)[session]);
  for(const raw of [...history.flat(1),current[session]]){
   const {start,end}=record(raw);
   if(typeof start!=='number'||typeof end!=='number'||!Number.isSafeInteger(start)||!Number.isSafeInteger(end)||
      start<=0||end<=start||end-start>8*3600||start*1000>fetchedMs+86_400_000)continue;
   const date=stockMarketDate(start,zone);
   if(date!==stockMarketDate(end,zone))continue;
   const key=`${date}:${session}`,previous=grouped.get(key);
   grouped.set(key,{session,date,start:Math.min(start,previous?.start??start),end:Math.max(end,previous?.end??end),series:[]});
  }
 }
 const regular=[...grouped.values()].filter(group=>group.session==='regular').sort((a,b)=>a.start-b.start);
 if(!regular.length)throw Error('分钟走势缺少可核实的交易时段。');
 const groups=[...grouped.values()].filter(group=>{
  const hours=grouped.get(`${group.date}:regular`);
  return hours&&(group.session==='regular'||group.session==='pre'&&group.end<=hours.start||group.session==='post'&&group.start>=hours.end);
 }).sort((a,b)=>a.start-b.start);
 const timestamps=list(row.timestamp),quotes=record(list(record(row.indicators).quote)[0]);
 if(!timestamps.length||timestamps.length>7000)throw Error('分钟走势样本范围无效。');
 const {open,high,low,close,volume}=Object.fromEntries(['open','high','low','close','volume'].map(field=>[field,list(quotes[field])]));
 let previousTime=0,windowIndex=0;
 for(let i=0;i<timestamps.length;i++){
  const time=number(timestamps[i]);
  if(time===undefined||!Number.isSafeInteger(time)||time<=previousTime)throw Error('分钟走势时间顺序无效。');
  previousTime=time;
  if(time%60!==0||time*1000>fetchedMs)continue;
  while(windowIndex<groups.length&&(time>groups[windowIndex].end||time===groups[windowIndex].end&&zone==='America/New_York'))windowIndex++;
  const group=groups[windowIndex],value=price(close[i]);
  if(!group||time<group.start||value===undefined)continue;
  const o=price(open[i]),h=price(high[i]),l=price(low[i]),v=number(volume[i]);
  const validBar=o!==undefined&&h!==undefined&&l!==undefined&&h>=Math.max(o,value)&&l<=Math.min(o,value);
  group.series.push({time,value,x:(time-group.start)/(group.end-group.start),
   ...(validBar?{open:o,high:h,low:l}:{}),volume:v!==undefined&&v>=0&&(group.session==='regular'||v>0)?v:undefined});
 }
 const priceTime=number(meta.regularMarketTime),quoteDate=priceTime?stockMarketDate(priceTime,zone):undefined;
 let priorClose=price(meta.chartPreviousClose);
 for(const hours of regular){
  if(zone!=='America/New_York'){
   const afternoon=Date.parse(`${hours.date}T13:00:00+08:00`)/1000;
   if(afternoon>hours.start&&afternoon<hours.end)hours.afternoonStart=afternoon;
  }
  const sessionReference=hours.date===quoteDate?price(meta.previousClose)??priorClose:priorClose;
  hours.baseline=sessionReference;
  const pre=grouped.get(`${hours.date}:pre`),post=grouped.get(`${hours.date}:post`);
  if(pre)pre.baseline=sessionReference;
  const last=hours.series.at(-1);
  const lastClose=last&&last.time>=hours.end-60&&fetchedMs>=hours.end*1000?last.value:undefined;
  if(post)post.baseline=lastClose;
  priorClose=lastClose;
 }
 return groups.filter(group=>group.series.length);
}

/** Roll up true minute OHLC bars in their own trading window. The grouping
 * cannot cross the day's market window or create candles from price-only quotes. */
export function stockMinuteCandles(history:StockIntradaySeries,minutes:number):StockIntradayPoint[]{
 const bars=new Map<number,StockIntradayPoint>();
 const duration=history.end-history.start;
 for(const point of history.series){
  const {open,high,low,volume,value}=point;
  if(open===undefined||high===undefined||low===undefined)continue;
  const anchor=history.afternoonStart!==undefined&&point.time>=history.afternoonStart?history.afternoonStart:history.start;
  const elapsed=anchor-history.start+Math.floor((Math.min(point.time,history.end-1)-anchor)/(minutes*60))*minutes*60;
  const previous=bars.get(elapsed);
  bars.set(elapsed,previous?{...previous,value,high:Math.max(previous.high!,high),low:Math.min(previous.low!,low),
   volume:previous.volume!==undefined&&volume!==undefined?previous.volume+volume:undefined}:
   {...point,x:elapsed/duration,time:history.start+elapsed});
 }
 return [...bars.values()];
}
