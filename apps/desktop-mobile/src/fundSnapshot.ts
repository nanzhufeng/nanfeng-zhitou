import {validatePrincipalHistory,type PrincipalHistory} from './principalHistory';
/** Screenshot observations are read-only evidence, never orders or inferred confirmed shares. */
export type FundSnapshotRow={code:string;name:string;amount:string;navDate:string;shares?:string;nav?:string;latest?:string;latestDate?:string;held?:string;cumulative?:string;cumulativeCapital?:string};
export type FundSnapshotProfitSummary={principalHistory?:PrincipalHistory;held?:string;cumulative?:string;cumulativeCapital?:string};
export type FundSnapshot={profitSummary?:FundSnapshotProfitSummary;version:'fund-assets-screenshot-v1';channel:string;asOf:string;unchanged:boolean;rows:FundSnapshotRow[];total:string;unallocated?:string;sources:{name:string;sha256:string;image?:string}[]};
export type FundNavPoint={date:string;nav:string;event:string};
export type FundNavHistory={code:string;name:string;points:FundNavPoint[];fetchedMs:number};
const scale=100000000n;
export function decimal(s:string):bigint{if(typeof s!=='string'||!/^[-]?\d{1,14}(?:\.\d{1,8})?$/.test(s))throw Error('金额或净值格式无效');const neg=s.startsWith('-'),[a,b='']=(neg?s.slice(1):s).split('.');return(BigInt(a)*scale+BigInt(b.padEnd(8,'0')))*(neg?-1n:1n)}
export function money(n:bigint){const sign=n<0n?'-':'';const c=((n<0n?-n:n)+500000n)/1000000n;return sign+(c/100n)+'.'+(c%100n).toString().padStart(2,'0')}
export function sumMoney(values:string[]){return money(values.reduce((a,b)=>a+decimal(b),0n))}
export function day(value:unknown):value is string{return typeof value==='string'&&/^\d{4}-\d{2}-\d{2}$/.test(value)&&Number.isFinite(Date.parse(value+'T00:00:00Z'))&&new Date(value+'T00:00:00Z').toISOString().slice(0,10)===value}
export function validateSnapshot(value:unknown):FundSnapshot{
 const s=value as FundSnapshot;
 if(!s||s.version!=='fund-assets-screenshot-v1'||typeof s.channel!=='string'||!s.channel.trim()||s.channel.length>40||!day(s.asOf)||s.asOf>new Date().toISOString().slice(0,10)||typeof s.unchanged!=='boolean'||!Array.isArray(s.rows)||s.rows.length>100||!Array.isArray(s.sources)||!s.sources.length||s.sources.length>8)throw Error('基金截图资料缺少渠道、日期或持仓');
 const codes=new Set<string>();
 for(const r of s.rows){if(!/^\d{6}$/.test(r.code)||codes.has(r.code)||typeof r.name!=='string'||!r.name.trim()||r.name.length>120||!day(r.navDate)||r.navDate>s.asOf||decimal(r.amount)<0n)throw Error('基金代码、日期或重复持仓待核对');codes.add(r.code);for(const k of ['shares','nav','held','cumulative','latest','cumulativeCapital'] as const)if(r[k]!==undefined){const n=decimal(r[k]!);if((k==='shares'&&n<0n)||((k==='nav'||k==='cumulativeCapital')&&n<=0n))throw Error('份额或净值无效')}if(r.latestDate!==undefined&&!day(r.latestDate))throw Error('收益日期无效');}
 if(s.unallocated!==undefined&&decimal(s.unallocated)<0n)throw Error('待识别金额无效');
 if(s.profitSummary!==undefined){
  const p=s.profitSummary;if(!p||typeof p!=='object'||Array.isArray(p))throw Error('基金渠道收益汇总无效');
  for(const key of ['held','cumulative','cumulativeCapital'] as const)if(p[key]!==undefined){const amount=decimal(p[key]!);if(key==='cumulativeCapital'&&amount<0n)throw Error('累计投入本金无效');}
  if(p.principalHistory)validatePrincipalHistory(p.principalHistory,s.asOf,p.cumulativeCapital);
  if(p.held!==undefined&&decimal(s.unallocated??'0')===0n&&s.rows.length&&s.rows.every(r=>r.held!==undefined)){
   const difference=decimal(p.held)-decimal(sumMoney(s.rows.map(r=>r.held!)));if(difference>2000000n||difference< -2000000n)throw Error('渠道持仓收益与逐笔持仓收益不一致');
  }
 }

 if(decimal(s.total)!==decimal(sumMoney([...s.rows.map(r=>r.amount),s.unallocated??'0'])))throw Error('本渠道合计与持仓金额不一致，请先核对跨渠道重复项');
 for(const source of s.sources)if(!source||typeof source.name!=='string'||source.name.length>150||!/^[a-f0-9]{64}$/.test(source.sha256)||source.image!==undefined&&(typeof source.image!=='string'||source.image.length>1040000||!/^data:image\/(jpeg|png);base64,[A-Za-z0-9+/=]+$/.test(source.image)))throw Error('截图来源或指纹无效');
 return s;
}
/** Reconcile one missing holding-profit observation without changing archived originals.
 * Account cumulative profit may include redeemed holdings, so it is never allocated here. */
export function snapshotProfitRows(snapshot:FundSnapshot):FundSnapshotRow[]{
 const missing=snapshot.rows.filter(r=>r.held===undefined);
 if(snapshot.profitSummary?.held===undefined||missing.length!==1||decimal(snapshot.unallocated??'0')!==0n)return snapshot.rows;
 const residual=money(decimal(snapshot.profitSummary.held)-decimal(sumMoney(snapshot.rows.filter(r=>r.held!==undefined).map(r=>r.held!))));
 return snapshot.rows.map(row=>row===missing[0]?{...row,held:residual}:row);
}
/** Only parse JSON values from the publisher's script; never execute downloaded JavaScript. */
export function parseFundNav(body:string,code:string,fetchedMs:number):FundNavHistory{
 if(body.length>1048576||!/^\d{6}$/.test(code)||!Number.isSafeInteger(fetchedMs))throw Error('净值响应无效');
 const read=(name:string)=>{const matches=[...body.matchAll(new RegExp('\\bvar\\s+'+name+'\\s*=\\s*([^;]+);','g'))];if(matches.length!==1)throw Error('净值来源结构变化');return JSON.parse(matches[0][1])};
 if(read('fS_code')!==code)throw Error('净值返回了另一只基金');const name=read('fS_name'),rows=read('Data_netWorthTrend');
 if(typeof name!=='string'||name.length>120||!Array.isArray(rows)||!rows.length||rows.length>20000)throw Error('净值记录不完整');
 let previous='';const today=new Date(fetchedMs+8*3600000).toISOString().slice(0,10);
 const points=rows.map(r=>{if(!Number.isSafeInteger(r.x)||typeof r.y!=='number'||!Number.isFinite(r.y)||r.y<=0)throw Error('净值记录无效');const date=new Date(r.x+8*3600000).toISOString().slice(0,10);if(date<=previous||date>today)throw Error('净值日期重复、倒序或来自未来');previous=date;const nav=String(r.y);decimal(nav);return {date,nav,event:typeof r.unitMoney==='string'?r.unitMoney:''}});
 return {code,name,points,fetchedMs};
}
export function priceSnapshot(row:FundSnapshotRow,snapshot:FundSnapshot,history:FundNavHistory|undefined,through?:string){
 const empty={value:undefined as string|undefined,change:undefined as string|undefined,latest:undefined as string|undefined,held:undefined as string|undefined,cumulative:undefined as string|undefined,date:undefined as string|undefined,latestDate:undefined as string|undefined,reason:''};
 if(!snapshot.unchanged)return {...empty,reason:'持仓有变动，请用最新截图校准'};
 if(!history||history.code!==row.code)return {...empty,reason:'净值尚未取得'};
 const points=history.points.filter(p=>!through||p.date<=through),last=points.at(-1),base=points.find(p=>p.date===row.navDate);
 if(!base||!last||last.date<base.date||through&&last.date!==through)return {...empty,reason:'该净值日期缺少可核对的来源'};
 if(row.nav&&decimal(row.nav)!==decimal(base.nav))return {...empty,reason:'截图净值与行情来源不一致'};
 if(points.some(p=>p.date>base.date&&p.event.trim()))return {...empty,reason:'期间存在分红或份额调整，请重新校准'};
 const n=decimal(last.nav),b=decimal(base.nav),amount=decimal(row.amount),shares=row.shares===undefined?null:decimal(row.shares);
 if(shares!==null){const baseValue=shares*b/scale;if(baseValue-amount>2000000n||amount-baseValue>2000000n)return {...empty,reason:'截图份额、净值与金额不一致'};}
 const value=shares===null?amount*n/b:shares*n/scale,delta=value-amount,prev=points.at(-2);
 const reportedDaily=last.date===base.date&&row.latest!==undefined&&(!row.latestDate||row.latestDate===last.date);
 const daily=reportedDaily?row.latest:prev?money(shares===null?amount*(n-decimal(prev.nav))/b:shares*(n-decimal(prev.nav))/scale):undefined;
 const latestDate=daily===undefined?undefined:reportedDaily?(row.latestDate??last.date):last.date;
 return {value:money(value),change:money(delta),latest:daily,date:last.date,latestDate,held:row.held===undefined?undefined:money(decimal(row.held)+delta),cumulative:row.cumulative===undefined?undefined:money(decimal(row.cumulative)+delta),reason:''};
}
export function calibration(previous:FundSnapshot,next:FundSnapshot,histories:Record<string,FundNavHistory>){
 if(previous.channel!==next.channel)throw Error('校准渠道不一致');
 return next.rows.map(row=>{const old=previous.rows.find(r=>r.code===row.code);const p=old?priceSnapshot(old,previous,histories[row.code],row.navDate):null;return {code:row.code,name:row.name,observed:row.amount,predicted:p?.value,difference:p?.value===undefined?undefined:money(decimal(row.amount)-decimal(p.value)),reason:old?p?.reason:'新增持仓'};});
}
