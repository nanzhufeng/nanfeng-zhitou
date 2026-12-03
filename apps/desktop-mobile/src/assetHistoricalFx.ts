import {quotient} from './brokerDisplayNumbers';
export type FxHistory={currency:'CNY'|'HKD';fetchedMs:number;points:{time:number;rate:string}[]};
export type ValuationFx={rate:(base:string,target:string)=>string|undefined;historicalRate:(base:string,target:string,at:number)=>string|undefined};
export function parseFxHistory(body:string,currency:'CNY'|'HKD',fetchedMs:number):FxHistory{
 if(body.length>1048576)throw Error('历史汇率响应过大');
 const chart=JSON.parse(body)?.chart?.result?.[0],meta=chart?.meta;
 if(meta?.symbol!==currency+'=X'||meta.currency!==currency||meta.instrumentType!=='CURRENCY'||meta.dataGranularity&&meta.dataGranularity!=='1d'||!Number.isFinite(fetchedMs)||!Array.isArray(chart.timestamp)||chart.timestamp.length>2000)throw Error('历史汇率来源不匹配');
 const closes=chart.indicators?.quote?.[0]?.close;if(!Array.isArray(closes)||closes.length!==chart.timestamp.length)throw Error('历史汇率数据不完整');
 let prior=0;const points:FxHistory['points']=[];
 for(let i=0;i<closes.length;i++){const time=chart.timestamp[i]*1000,value=closes[i];if(!Number.isSafeInteger(time)||time<=prior||time>fetchedMs+300000)throw Error('历史汇率时间无效');prior=time;if(value===null)continue;if(typeof value!=='number'||!Number.isFinite(value)||value<=0||value>1000)throw Error('历史汇率金额无效');
  // Daily bars are stamped at the start: use only completed bars, never a
  // later close as if it were known at the screenshot time.
  if(time+86400000<=fetchedMs)points.push({time:time+86400000,rate:value.toFixed(8)});
 }
 if(!points.length)throw Error('历史汇率尚未取得');return {currency,fetchedMs,points};
}
export function historicalFxRate(histories:Partial<Record<'CNY'|'HKD',FxHistory>>,base:string,target:string,at:number){
 if(base===target)return '1';if(!['USD','HKD','CNY'].includes(base)||!['USD','HKD','CNY'].includes(target)||!Number.isFinite(at))return undefined;
 const a=base==='USD'?undefined:histories[base as 'CNY'|'HKD'],b=target==='USD'?undefined:histories[target as 'CNY'|'HKD'];
 if(base!=='USD'&&!a||target!=='USD'&&!b)return undefined;
 const dates=(a??b)!.points.map(p=>p.time).filter(time=>time<=at&&at-time<=5*86400000&&(!a||a.points.some(p=>p.time===time))&&(!b||b.points.some(p=>p.time===time)));
 const time=dates.at(-1);if(time===undefined)return undefined;
 return quotient(b?.points.find(p=>p.time===time)?.rate??'1',a?.points.find(p=>p.time===time)?.rate??'1',false,8);
}
