export type StockPriceBasis='adjusted'|'backward'|'raw';
export const stockPriceBasisLabels:Record<StockPriceBasis,string>={adjusted:'前复权',backward:'后复权',raw:'不复权'};

export type StockChartPoint={
 x:number;value:number;time?:number;open?:number;high?:number;low?:number;volume?:number;sessionDate?:string;
};

export function stockFiveDayLayout(points:readonly StockChartPoint[],timeZone:string){
 const formatter=new Intl.DateTimeFormat('sv-SE',{timeZone,year:'numeric',month:'2-digit',day:'2-digit'});
 const grouped=new Map<string,StockChartPoint[]>();
 for(const point of points){
  const date=(point.sessionDate??(point.time===undefined?'':formatter.format(point.time*1000))).replaceAll('-','');
  if(!date)return {points:points.map((sample,index)=>({...sample,x:(index+.5)/points.length})),days:[]};
  const group=grouped.get(date);
  if(group)group.push(point);
  else grouped.set(date,[point]);
 }
 const sessions=[...grouped].slice(-5);
 const days=sessions.map(([date],index)=>({
  label:`${date.slice(4,6)}/${date.slice(6,8)}`,start:index/sessions.length,end:(index+1)/sessions.length,
 }));
 return {
  points:sessions.flatMap(([,samples],day)=>samples.map((point,index)=>({
   ...point,x:(day+(index+.5)/samples.length)/sessions.length,
  }))),
  days,
 };
}

export const stockChartPeriods=[
 ['5日','五日'],['日K','日K'],['周K','周K'],['月K','月K'],['季K','季K'],['年K','年K'],
] as const;
export const stockMinuteChartPeriods=[
 ['1','1分'],['5','5分K'],['15','15分K'],['30','30分K'],['60','60分K'],
] as const;
export const isStockAdjustmentPeriod=(period:string)=>['日K','周K','月K','季K','年K'].includes(period);

/** Aggregate only consecutive, identity-checked monthly bars in the selected basis. */
export function aggregateStockMonths<T extends Omit<StockChartPoint,'x'> & {time:number}>(monthly:T[],timeZone:string,months:3|12){
 const formatter=new Intl.DateTimeFormat('en-CA',{timeZone,year:'numeric',month:'2-digit'});
 const groups=new Map<number,{month:number;point:T}[]>();
 for(const point of monthly){
  const parts=formatter.formatToParts(point.time*1000);
  const year=Number(parts.find(part=>part.type==='year')?.value);
  const month=year*12+Number(parts.find(part=>part.type==='month')?.value)-1;
  const group=Math.floor(month/months)*months;
  if(!groups.has(group))groups.set(group,[]);
  groups.get(group)?.push({month,point});
 }
 const lastGroup=[...groups.keys()].at(-1);
 return [...groups].flatMap(([first,bars])=>{
  if((first!==lastGroup&&bars.length!==months)||bars.some((bar,index)=>bar.month!==first+index))return [];
  const open=bars[0].point.open,close=bars.at(-1)!.point;
  if(open===undefined||bars.some(({point})=>point.high===undefined||point.low===undefined))return [];
  return [{
   time:close.time,open,value:close.value,
   high:Math.max(...bars.map(({point})=>point.high!)),low:Math.min(...bars.map(({point})=>point.low!)),
   volume:bars.every(({point})=>point.volume!==undefined)?bars.reduce((sum,{point})=>sum+point.volume!,0):undefined,
  }];
 });
}

export function stockInspectionTime(point:StockChartPoint,period:string,timeZone:string){
 if(!point.time||!Number.isFinite(point.time))return '时间未提供';
 const withTime=period==='1日'||period==='1分'||period==='5日'||period.endsWith('分K');
 const date=new Intl.DateTimeFormat('sv-SE',{timeZone,year:'numeric',month:'2-digit',day:'2-digit',...(withTime?{hour:'2-digit',minute:'2-digit',hourCycle:'h23'}:{})}).format(point.time*1000);
 if(period==='年K')return date.slice(0,4)+'年';
 if(period==='季K')return date.slice(0,4)+'年 Q'+Math.ceil(Number(date.slice(5,7))/3);
 if(period==='月K')return date.slice(0,7);
 return date;
}

export function stockPointChange(point:StockChartPoint,reference:number|undefined){
 if(reference===undefined||!Number.isFinite(reference)||reference<=0)return null;
 const amount=point.value-reference;
 return {amount,percent:amount/reference*100};
}

export function formatSecurityPrice(value:string|number|undefined,market?:string){
 if(value===undefined||typeof value==='string'&&!/^\d+(?:\.\d+)?$/.test(value.trim()))return '—';
 const number=Number(value);
 if(!Number.isFinite(number)||number<=0)return '—';
 const digits=number<1?4:market==='US'?2:3;
 return new Intl.NumberFormat('zh-CN',{minimumFractionDigits:2,maximumFractionDigits:digits,useGrouping:false}).format(number);
}

export function formatStockChartPrice(value:number|undefined,market?:string){
 if(value===0)return '0.00';
 if(value!==undefined&&Number.isFinite(value)&&value<0)return '-'+formatSecurityPrice(-value,market);
 return formatSecurityPrice(value,market);
}

export function formatSecurityQuoteTime(value:string|number|undefined,timeZone:string,now=Date.now()){
 if(value===undefined||typeof value==='number'&&(!Number.isFinite(value)||value<=0||value>253402300799))return undefined;
 const formatter=new Intl.DateTimeFormat('sv-SE',{timeZone,year:'numeric',month:'2-digit',day:'2-digit',hour:'2-digit',minute:'2-digit',hour12:false});
 const stamp=typeof value==='number'?formatter.format(value*1000):value;
 const match=/^(\d{4}-\d{2}-\d{2}) (\d{2}:\d{2})/.exec(stamp);
 if(!match)return undefined;
 const [,day,time]=match;
 return day===formatter.format(now).slice(0,10)?time:`${day} ${time}`;
}

export const averagePeriods=[5,10,20] as const;

export function stockChartIndicators(points:StockChartPoint[]){
 const sums=averagePeriods.map(()=>0);
 let fast=0,slow=0,signal=0;
 return points.map((point,index)=>{
  const averages=averagePeriods.map((period,i)=>{
   sums[i]+=point.value-(index>=period?points[index-period].value:0);
   return index>=period-1?sums[i]/period:undefined;
  });
  fast=index===0?point.value:fast+(point.value-fast)*2/13;
  slow=index===0?point.value:slow+(point.value-slow)*2/27;
  const diff=fast-slow;
  signal+= (diff-signal)*2/10;
  const middle=averages[2];
  const deviation=middle===undefined?undefined:Math.sqrt(points.slice(index-19,index+1).reduce((sum,row)=>sum+(row.value-middle)**2,0)/20);
  const boll=middle!==undefined&&deviation!==undefined?{middle,upper:middle+2*deviation,lower:middle-2*deviation}:undefined;
  return {...point,averages,boll,macd:index>=33?{diff,signal,histogram:(diff-signal)*2}:undefined};
 });
}

export function stockPriceBounds(points:StockChartPoint[]){
 const prices=points.flatMap(point=>[point.high??point.value,point.low??point.value]);
 const low=Math.min(...prices),high=Math.max(...prices);
 const padding=Math.max((high-low)*.06,Math.abs(high)*.001)||.01;
 return {min:low<0?low-padding:Math.max(0,low-padding),max:high+padding};
}

/** The chart series is ordered by x, including any market breaks. */
export function nearestStockPoint<T extends StockChartPoint>(points:readonly T[],x:number):T|undefined{
 if(!points.length)return undefined;
 let left=0,right=points.length-1;
 while(left<right){
  const middle=Math.floor((left+right)/2);
  if(points[middle].x<x)left=middle+1;
  else right=middle;
 }
 const previous=points[left-1],next=points[left];
 return previous&&Math.abs(previous.x-x)<=Math.abs(next.x-x)?previous:next;
}

type PriceGap={
 previous:number;formed:number;start:number;end:number;top:number;bottom:number;direction:'up'|'down';
};

/** Track the remaining band from the edge where price returns. */
export function stockPriceGaps(bars:readonly StockChartPoint[]){
 const gaps:PriceGap[]=[];
 for(let i=1;i<bars.length;i++){
  const previous=bars[i-1],current=bars[i];
  if(previous.high===undefined||previous.low===undefined||current.high===undefined||current.low===undefined)continue;
  const rising=current.low>previous.high;
  if(!rising&&current.high>=previous.low)continue;
  let remaining:PriceGap|null={
   previous:previous.x,formed:current.x,start:current.x,end:1,
   top:rising?current.low:previous.low,bottom:rising?previous.high:current.high,direction:rising?'up':'down',
  };
  for(let j=i+1;j<bars.length&&remaining;j++){
   const next=bars[j];
   if(next.high===undefined||next.low===undefined)continue;
   const top:number=rising?Math.min(remaining.top,next.low):remaining.top;
   const bottom:number=rising?remaining.bottom:Math.max(remaining.bottom,next.high);
   if(top===remaining.top&&bottom===remaining.bottom)continue;
   gaps.push({...remaining,end:next.x});
   // A return wick reduces the near edge. A move across the far edge ends the band.
   remaining=bottom<top?{...remaining,start:next.x,top,bottom}:null;
  }
  if(remaining)gaps.push(remaining);
 }
 return gaps;
}
