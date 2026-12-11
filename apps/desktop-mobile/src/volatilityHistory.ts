import type {PublicChart,PublicDailyClose} from './publicMarket';
import {isKnownUsCashEquityHoliday} from './accountBenchmarkMarketCalendar.ts';

export const volatilityPeriods=['1M','3M','6M','1Y','3Y','5Y','10Y','全部'] as const;
export type VolatilityPeriod=typeof volatilityPeriods[number];
export type VolatilityRow={date:string;day:number;vix:number|null;vxn:number|null};
export type VolatilityRange={start:number;end:number};
export const dayMs=86_400_000;
export function calendarDay(date:string){return Date.parse(date+'T00:00:00Z')/dayMs;}
export function dateText(day:number){return new Date(day*dayMs).toISOString().slice(0,10);}
export function calendarStart(end:number,months:number){
 const d=new Date(end*dayMs),target=new Date(Date.UTC(d.getUTCFullYear(),d.getUTCMonth()-months,1));
 const last=new Date(Date.UTC(target.getUTCFullYear(),target.getUTCMonth()+1,0)).getUTCDate();
 target.setUTCDate(Math.min(d.getUTCDate(),last));return target.getTime()/dayMs;
}
export function alignVolatility(vix:PublicDailyClose[]=[],vxn:PublicDailyClose[]=[]):VolatilityRow[]{
 const starts=[vix.find(p=>p.value!==null)?.date,vxn.find(p=>p.value!==null)?.date].filter((d):d is string=>!!d);
 if(!starts.length)return [];
 const start=starts.sort().at(-1)!,rows=new Map<string,VolatilityRow>();
 for(const [key,points] of [['vix',vix],['vxn',vxn]] as const)for(const p of points){
  if(p.date<start)continue;
  const row=rows.get(p.date)??{date:p.date,day:calendarDay(p.date),vix:null,vxn:null};
  row[key]=p.value;rows.set(p.date,row);
 }
 const ordered=[...rows.values()].sort((a,b)=>a.day-b.day);
 while(ordered.length&&ordered.at(-1)!.vix===null&&ordered.at(-1)!.vxn===null)ordered.pop();
 return ordered;
}
export function periodRange(rows:VolatilityRow[],period:VolatilityPeriod):VolatilityRange|null{
 if(!rows.length)return null;
 const end=rows.at(-1)!.day,start=period==='全部'?rows[0].day:calendarStart(end,({'1M':1,'3M':3,'6M':6,'1Y':12,'3Y':36,'5Y':60,'10Y':120})[period]);
 return {start:Math.max(rows[0].day,start),end};
}
export function clampRange(range:VolatilityRange,bounds:VolatilityRange):VolatilityRange{
 const minimum=Math.min(7,bounds.end-bounds.start),width=Math.max(minimum,Math.min(range.end-range.start,bounds.end-bounds.start));
 const start=Math.max(bounds.start,Math.min(range.start,bounds.end-width));return {start,end:start+width};
}
function firstRowAfter(rows:VolatilityRow[],day:number){
 let lo=0,hi=rows.length;while(lo<hi){const mid=(lo+hi)>>>1;if(rows[mid].day<=day)lo=mid+1;else hi=mid;}return lo;
}
/** Read the original daily record on or before the requested calendar date. */
export function rowAtOrBefore(rows:VolatilityRow[],day:number):VolatilityRow|undefined{
 return rows[firstRowAfter(rows,day)-1];
}
type VolatilitySeries='vix'|'vxn';
function isSeriesClosure(row:VolatilityRow,key:VolatilitySeries){
 // VIX may have an observation on a Nasdaq holiday. VXN has no session to plot.
 return key==='vxn'&&row[key]===null&&isKnownUsCashEquityHoliday(row.date,'all');
}
/** Clip existing segments to the viewport. Boundary points are for drawing only. */
export function clipVolatilityRows(rows:VolatilityRow[],range:VolatilityRange):VolatilityRow[]{
 if(!rows.length)return [];
 const start=firstRowAfter(rows,range.start),end=firstRowAfter(rows,range.end);
 function edge(day:number,index:number):VolatilityRow{
  const exact=rows[index-1]?.day===day?rows[index-1]:undefined;
  function valueAt(key:VolatilitySeries){
   if(exact&&!isSeriesClosure(exact,key))return exact[key];
   let before=index-1,after=index;
   while(rows[before]&&isSeriesClosure(rows[before],key))before--;
   while(rows[after]&&isSeriesClosure(rows[after],key))after++;
   const left=rows[before],right=rows[after];
   const a=left?.[key],b=right?.[key];
   if(a==null||b==null)return null;
   return a+(b-a)*(day-left.day)/(right.day-left.day);
  }
  return {day,date:exact?.date??dateText(day),vix:valueAt('vix'),vxn:valueAt('vxn')};
 }
 const first=edge(range.start,start);
 if(range.start===range.end)return [first];
 const lastInRange=rows[end-1]?.day===range.end?end-1:end;
 return [first,...rows.slice(start,lastInRange),edge(range.end,end)];
}
export function latestDaily(chart:PublicChart|undefined){
 const points=chart?.dailyHistory??[];
 let last:{date:string;value:number}|undefined,previous:{date:string;value:number}|undefined;
 for(let i=points.length-1;i>=0;i--){const p=points[i];if(p.value===null)continue;
  const valid={date:p.date,value:p.value};if(!last)last=valid;else{previous=valid;break;}
 }
 return {last,previous,amount:last&&previous?last.value-previous.value:undefined,percent:last&&previous?(last.value/previous.value-1)*100:undefined};
}
export function volatilityStatistics(vix:PublicChart|undefined,vxn:PublicChart|undefined){
 const a=latestDaily(vix).last,b=latestDaily(vxn).last,same=!!a&&!!b&&a.date===b.date;
 const rows=alignVolatility(vix?.dailyHistory,vxn?.dailyHistory),common=[...rows].reverse().find(r=>r.vix!==null&&r.vxn!==null);
 const rank=(key:'vix'|'vxn',years:number)=>{
  if(!common)return {value:null,n:0,start:null,end:null};
  const start=calendarStart(common.day,years*12),source=(key==='vix'?vix:vxn)?.dailyHistory??[];
  const samples=source.filter(p=>p.date>=dateText(start)&&p.date<=common.date&&p.value!==null);
  const sufficient=samples.length>=years*200&&!!samples[0]&&calendarDay(samples[0].date)<=start+14;
  return {value:sufficient?samples.filter(p=>p.value!==null&&p.value<=common[key]!).length/samples.length*100:null,n:samples.length,start:dateText(start),end:common.date};
 };
 return {same,date:same?a!.date:null,spread:same?b!.value-a!.value:null,relative:same?(b!.value/a!.value-1)*100:null,three:{vix:rank('vix',3),vxn:rank('vxn',3)},five:{vix:rank('vix',5),vxn:rank('vxn',5)}};
}
export function dailySma(points:PublicDailyClose[],window=20):Map<string,number|null>{
 const queue:number[]=[],out=new Map<string,number|null>();let sum=0;
 for(const p of points){if(p.value===null){out.set(p.date,null);continue;}queue.push(p.value);sum+=p.value;if(queue.length>window)sum-=queue.shift()!;out.set(p.date,queue.length===window?sum/window:null);}return out;
}
/** Keep both extrema in each bucket and explicit gaps; inspection uses raw rows. */
export function extremaRows(rows:VolatilityRow[],budget=1000):VolatilityRow[]{
 if(rows.length<=budget)return rows;
 const step=Math.ceil(rows.length/(budget/6)),kept=new Set<number>([0,rows.length-1]);
 for(let i=0;i<rows.length;i+=step)for(const key of ['vix','vxn'] as const){
  let low=-1,high=-1;for(let j=i;j<Math.min(i+step,rows.length);j++){
   const v=rows[j][key];if(v===null){kept.add(j);if(j)kept.add(j-1);if(j+1<rows.length)kept.add(j+1);continue;}
   if(low<0||v<rows[low][key]!)low=j;if(high<0||v>rows[high][key]!)high=j;
  }if(low>=0)kept.add(low);if(high>=0)kept.add(high);
 }
 return [...kept].sort((a,b)=>a-b).map(i=>rows[i]);
}
export function lineSegments(rows:VolatilityRow[],key:VolatilitySeries,range:VolatilityRange,ymax:number,height=260,width=1000):string[]{
 const segments:string[]= [];let path='';
 for(const row of rows){
  const value=row[key];
  if(value===null){
   if(isSeriesClosure(row,key))continue;
   if(path)segments.push(path);
   path='';
   continue;
  }
  const x=(row.day-range.start)/Math.max(1,range.end-range.start)*width,y=height-value/ymax*height;
  path+=`${path?' L':'M'}${x.toFixed(2)},${y.toFixed(2)}`;
 }if(path)segments.push(path);return segments;
}
export function areaSegments(lines:string[],height=260):string[]{return lines.map(line=>{const first=line.match(/^M([\d.-]+),/),last=line.match(/([\d.-]+),[\d.-]+$/);return first&&last?`${line} L${last[1]},${height} L${first[1]},${height} Z`:'';});}
