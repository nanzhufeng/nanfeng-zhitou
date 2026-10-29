export type PublicMacro={value:number;date:string;unit:string;change:string;source:string;scope:string;url:string;fetchedMs:number};
const obj=(v:unknown):Record<string,unknown>=>v&&typeof v==='object'&&!Array.isArray(v)?v as Record<string,unknown>:{};
function validDate(value:unknown,today:string):value is string{return typeof value==='string'&&/^\d{4}-\d{2}-\d{2}$/.test(value)&&Number.isFinite(Date.parse(value))&&new Date(value).toISOString().slice(0,10)===value&&value<=today}
export function parseCreditSpread(body:string,fetchedMs:number):PublicMacro{
 const lines=body.trim().split(/\r?\n/),today=new Date(fetchedMs).toISOString().slice(0,10);
 if(lines.shift()!=='observation_date,BAMLH0A0HYM2')throw Error('信用利差来源代码不匹配。');
 const values:{date:string;value:number}[]=[];
 for(const line of lines){const [date,raw]=line.split(',');if(raw===''||raw==='.')continue;if(!validDate(date,today)||!/^\d+(\.\d+)?$/.test(raw)||Number(raw)>100||values.length&&date<=values.at(-1)!.date)throw Error('信用利差日期或数值无法核对。');values.push({date,value:Number(raw)})}
 const last=values.at(-1),previous=values.at(-2);if(!last)throw Error('暂无信用利差公布值。');
 const change=previous?(last.value-previous.value)*100:undefined;
 return {...last,unit:'%',change:change===undefined?'前值暂无':`${change>0?'+':''}${change.toFixed(1)} bp`,source:'FRED / ICE BofA',scope:'美国高收益公司债期权调整利差（OAS），低于投资级，日收盘；并非全市场信用利差。',url:'https://fred.stlouisfed.org/series/BAMLH0A0HYM2',fetchedMs};
}
export function parsePutCall(body:string,fetchedMs:number):PublicMacro{
 if(body.length>1_048_576)throw Error('期权统计响应过大。');
 // Read JSON payloads only. Never execute provider scripts or render provider HTML.
 const parts:string[]=[];
 for(const match of body.matchAll(/self\.__next_f\.push\((\[[\s\S]*?\])\)<\/script>/g)){try{const part=JSON.parse(match[1]);if(Array.isArray(part)&&part[0]===1&&typeof part[1]==='string')parts.push(part[1])}catch{/* Non-data scripts are ignored. */}}
 for(const line of parts.join('').split('\n')){
  if(!/^[\da-f]+:\[/.test(line)||!line.includes('TOTAL PUT/CALL RATIO'))continue;
  const payload=JSON.parse(line.slice(line.indexOf(':')+1)),data=obj(obj(Array.isArray(payload)?payload[3]:null).data),options=obj(data.optionsData),rows=options.ratios;
  const ratio=Array.isArray(rows)?rows.map(obj).filter(row=>row.name==='TOTAL PUT/CALL RATIO'):[];
  if(ratio.length!==1||typeof ratio[0].value!=='string'||!/^\d+(\.\d+)?$/.test(ratio[0].value)||!validDate(data.selectedDate,new Date(fetchedMs).toISOString().slice(0,10)))throw Error('期权成交比率或日期无法核对。');
  const totals=options['SUM OF ALL PRODUCTS'],volume=Array.isArray(totals)?totals.map(obj).find(row=>row.name==='VOLUME'):undefined;
  if(!volume||!Number.isSafeInteger(volume.call)||!Number.isSafeInteger(volume.put)||Number(volume.call)<=0||Number(volume.put)<0||Number(volume.total)!==Number(volume.call)+Number(volume.put)||Math.abs(Number(ratio[0].value)-Number(volume.put)/Number(volume.call))>.0051)throw Error('期权比率与官方成交量不一致。');
  return {value:Number(ratio[0].value),date:data.selectedDate,unit:'',change:'成交量 Put / Call',source:'Cboe · 日度市场统计',scope:'Cboe公布的全部产品看跌/看涨期权成交量比率；不是持仓量比率或全美市场汇总。',url:'https://www.cboe.com/markets/us/options/market-statistics/daily',fetchedMs};
 }
 throw Error('期权统计来源格式已变化，请稍后重试。');
}
