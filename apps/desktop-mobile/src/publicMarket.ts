import type {OrdinarySecurity} from './ordinaryWatchlistStore';
import {invoke,isTauri} from '@tauri-apps/api/core';
import {marketRefresh,chartRefreshMs} from './marketRefresh.ts';
export type PublicQuote={price:string;change:string;direction:'up'|'down';time:string;source:string;fetchedMs?:number;open?:string;previousClose?:string;high?:string;low?:string;chartKey?:string};
export type PublicMarketFacts={name?:string;exchange?:string;volume?:number;week52High?:number;week52Low?:number};
export type PublicSessionQuote={session:'pre'|'post';price:string;change:string;time:number;source:string};
export type PublicDailyClose={date:string;value:number|null};
export type PublicChart={symbol:string;currency:string;price:string;change:string;changeAmount?:string;time:number;fetchedMs:number;source:string;dailyHistory?:PublicDailyClose[];frequency?:'daily_close';tradingDate?:string;facts?:PublicMarketFacts;sessions?:Partial<Record<'pre'|'post',PublicSessionQuote>>;series:{x:number;value:number;time:number;open?:number;high?:number;low?:number}[];range:{min:number;max:number}};
export function marketSourceLabel(values:Record<string,PublicChart>){const names=[...new Set(Object.values(values).map(v=>v.source.split(' · ')[0]))];return names.length?names.join(' / ')+' · 参考行情，可能延迟':undefined;}
const object=(v:unknown):Record<string,unknown>=>v&&typeof v==='object'&&!Array.isArray(v)?v as Record<string,unknown>:{};
const str=(v:unknown)=>typeof v==='string'?v:'';
const num=(v:unknown)=>typeof v==='number'&&Number.isFinite(v)?v:undefined;
export function chartSymbol(e:Pick<OrdinarySecurity,'symbol'|'venue'>){
 const s=e.symbol.toUpperCase();
 if(e.venue==='HK'){const raw=s.replace(/\.HK$/,'');if(/^\d{1,5}$/.test(raw))return String(Number(raw)).padStart(4,'0')+'.HK';}
 if(e.venue==='CN'){const raw=s.replace(/\.(SS|SH|SZ|BJ)$/,'');if(/^\d{6}$/.test(raw))return raw+(/\.(SS|SH)$/.test(s)?'.SS':s.endsWith('.SZ')?'.SZ':s.endsWith('.BJ')||/^[48]|^92/.test(raw)?'.BJ':/^[569]/.test(raw)?'.SS':'.SZ');}
 return e.venue==='US'&&/^[A-Z]+\.[A-Z]$/.test(s)?s.replace('.','-'):s;
}
export function quoteKey(e:Pick<OrdinarySecurity,'symbol'|'venue'>){
 const s=chartSymbol(e);if(e.venue==='HK'&&/^\d{4,5}\.HK$/.test(s))return 'hk'+s.split('.')[0].padStart(5,'0');
 if(e.venue==='CN'&&/^\d{6}\.(SS|SZ|BJ)$/.test(s))return ({SS:'sh',SZ:'sz',BJ:'bj'} as Record<string,string>)[s.split('.')[1]]+s.split('.')[0];
 return e.venue==='US'&&/^[A-Z][A-Z0-9._-]{0,23}$/.test(s)?'us'+s.replaceAll('-','.'):'';
}
export function parseSearch(body:string):OrdinarySecurity[]{
 const table=object(object(JSON.parse(body)).QuotationCodeTable);if(table.Status!==0||!Array.isArray(table.Data))throw Error('证券搜索暂不可用，请重试。');
 const result:OrdinarySecurity[]=[],seen=new Set<string>();
 for(const value of table.Data.slice(0,32)){
  const r=object(value),code=str(r.Code).toUpperCase(),name=str(r.Name),type=str(r.Classify);
  const venue=type==='HK'?'HK':type==='UsStock'?'US':['AStock','Fund'].includes(type)?'CN':'';
  if(!venue||!name.trim()||name.length>80||!code||!/^[A-Z0-9.^_-]{1,24}$/.test(code))continue;
  if(venue==='HK'&&!/^\d{1,5}$/.test(code)||venue==='CN'&&!/^\d{6}$/.test(code))continue;
  const symbol=chartSymbol({symbol:code,venue}),currency=venue==='HK'?'HKD':venue==='CN'?'CNY':'USD';
  const kind=type==='Fund'||str(r.TypeUS)==='5'||/ETF/i.test(name)?'etf':'stock';
  const id=`${venue}:${symbol}:${currency}:${kind}`;if(seen.has(id))continue;seen.add(id);result.push({id,symbol,name,venue,currency,kind});
 }
 return result.slice(0,12);
}
export function parseQuotes(body:string,keys:string[],fetchedMs=Date.now()):Record<string,PublicQuote>{
 const allowed=new Set(keys),result:Record<string,PublicQuote>={};
 for(const match of body.matchAll(/v_([A-Za-z0-9._]+)="([^"\r\n]*)";/g)){
  const key=match[1],f=match[2].split('~');if(!allowed.has(key)||f.length<35)continue;
  if(!/^\d+(\.\d+)?$/.test(f[3])||!(Number(f[3])>0)||!/^[-+]?\d+(\.\d+)?$/.test(f[32])||!/^\d{4}[-/\d].{8,22}$/.test(f[30]))continue;
  const positive=(s:string)=>/^\d+(\.\d+)?$/.test(s)&&Number(s)>0?s:undefined;
  const qualified='us'+f[2],chartKey=key.startsWith('us')&&qualified.startsWith(key+'.')&&/\.(OQ|N|A|AM|P|O|Z)$/.test(qualified)?qualified:undefined;
  const stamp=f[30].replace(/\D/g,''),time=stamp.length===14?marketEpoch(stamp.slice(0,8),stamp.slice(8),key.startsWith('us')):NaN;
  if(!Number.isFinite(time)||time*1000>fetchedMs+300_000)continue;
  result[key]={price:f[3],change:(Number(f[32])>0?'+':'')+f[32]+'%',direction:Number(f[32])<0?'down':'up',time:f[30],source:'腾讯财经 · 参考报价',fetchedMs,open:positive(f[5]),previousClose:positive(f[4]),high:positive(f[33]),low:positive(f[34]),chartKey};
 }
 return result;
}
export function parseChart(body:string,symbol:string,fetchedMs:number,range='1mo'):PublicChart{
 if(body.trimStart().startsWith('DATE,'))return parseCboeChart(body,symbol,fetchedMs,range);
 if(object(JSON.parse(body)).code!==undefined)return parseTencentChart(body,symbol,fetchedMs,range);
 const chart=object(object(JSON.parse(body)).chart);if(chart.error||!Array.isArray(chart.result)||chart.result.length!==1)throw Error('此证券的走势暂不可用。');
 const row=object(chart.result[0]),meta=object(row.meta);if(str(meta.symbol).toUpperCase()!==symbol.toUpperCase())throw Error('行情返回的证券不一致。');
 const price=num(meta.regularMarketPrice),time=num(meta.regularMarketTime),currency=str(meta.currency);if(price===undefined||price<=0||time===undefined||time<=0||time*1000>fetchedMs+300000)throw Error('行情价格或时间无法核实。');
 const timestamps=Array.isArray(row.timestamp)?row.timestamp:[],quotes=object(row.indicators).quote,close=object(Array.isArray(quotes)?quotes[0]:null).close;
 const data=timestamps.slice(0,4096).flatMap((t,i)=>{const v=Array.isArray(close)?num(close[i]):undefined;return typeof t==='number'&&Number.isSafeInteger(t)&&t>0&&t*1000<=fetchedMs+300000&&v!==undefined&&v>0?[{time:t,value:v}]:[];});
 if(data.some((p,i)=>i>0&&p.time<=data[i-1].time))throw Error('走势时间顺序无效。');
 const first=data[0]?.time??0,last=data.at(-1)?.time??0,series=data.map(p=>({...p,x:last>first?(p.time-first)/(last-first):0}));
 const values=series.map(p=>p.value);let min=values.length?Math.min(...values):price,max=values.length?Math.max(...values):price;if(min===max){min-=Math.abs(min)*.01;max+=Math.abs(max)*.01;}
 // chartPreviousClose is the start-of-range baseline for multi-day charts,
 // so it must never be presented as the previous trading day's close.
 const previous=num(meta.previousClose)??(meta.range==='1d'?num(meta.chartPreviousClose):undefined),pct=previous&&previous>0?(price-previous)/previous*100:undefined;
 const positive=(v:unknown)=>{const n=num(v);return n!==undefined&&n>0?n:undefined},text=(v:unknown)=>{const s=str(v);return s&&s.length<=160&&!/[\u0000-\u001f]/.test(s)?s:undefined};
 const facts={name:text(meta.longName)??text(meta.shortName),exchange:text(meta.exchangeName),volume:positive(meta.regularMarketVolume),week52High:positive(meta.fiftyTwoWeekHigh),week52Low:positive(meta.fiftyTwoWeekLow)};
 return {symbol,currency,price:String(price),time,fetchedMs,source:'Yahoo Finance · 参考行情，可能延迟',facts,changeAmount:previous&&previous>0?(price-previous).toFixed(2):undefined,change:pct===undefined?'':(pct>0?'+':'')+pct.toFixed(2)+'%',series,range:{min,max}};
}
export function tencentSymbol(symbol:string):string{
 const indices:Record<string,string>={'^HSI':'hkHSI','^GSPC':'usINX','^IXIC':'usIXIC','^DJI':'usDJI','^HSCE':'hkHSCEI','HSTECH.HK':'hkHSTECH'};
 if(indices[symbol])return indices[symbol];
 if(/^\d{4,5}\.HK$/.test(symbol))return 'hk'+symbol.split('.')[0].padStart(5,'0');
 if(/^\d{6}\.(SS|SZ|BJ)$/.test(symbol))return ({SS:'sh',SZ:'sz',BJ:'bj'} as Record<string,string>)[symbol.split('.')[1]]+symbol.split('.')[0];
 return /^[A-Z][A-Z0-9.-]{0,23}$/.test(symbol)?'us'+symbol.replaceAll('-','.'):'';
}
export function marketEpoch(date:string,time:string,us:boolean):number{
 const d=date.replaceAll('-',''),t=time.replaceAll(':','');if(!/^\d{8}$/.test(d)||!/^\d{4}(\d{2})?$/.test(t))return NaN;
 if(+t.slice(0,2)>23||+t.slice(2,4)>59||+(t.slice(4,6)||0)>59)return NaN;
 const base=Date.UTC(+d.slice(0,4),+d.slice(4,6)-1,+d.slice(6,8),+t.slice(0,2),+t.slice(2,4),+(t.slice(4,6)||0));
 const valid=new Date(base);if(valid.getUTCFullYear()!==+d.slice(0,4)||valid.getUTCMonth()+1!==+d.slice(4,6)||valid.getUTCDate()!==+d.slice(6,8))return NaN;
 const fmt=new Intl.DateTimeFormat('en-US',{timeZone:us?'America/New_York':'Asia/Shanghai',year:'numeric',month:'2-digit',day:'2-digit',hour:'2-digit',minute:'2-digit',second:'2-digit',hourCycle:'h23'});
 let value=base;for(let i=0;i<2;i++){const p=Object.fromEntries(fmt.formatToParts(value).map(p=>[p.type,p.value]));const wall=Date.UTC(+p.year,+p.month-1,+p.day,+p.hour,+p.minute,+p.second);value=base-(wall-value);}return value/1000;
}
export function parseTencentChart(body:string,symbol:string,fetchedMs:number,range:string):PublicChart{
 const root=object(JSON.parse(body)),base=tencentSymbol(symbol),data=object(root.data),keys=Object.keys(data).filter(k=>k===base||base.startsWith('us')&&k.startsWith(base+'.')&&/\.(OQ|N|A|AM|P|O|Z)$/.test(k));
 if(root.code!==0||keys.length!==1||!base)throw Error('此证券的走势暂不可用。');
 const key=keys[0],row=object(data[key]),qt=object(row.qt),fields=Array.isArray(qt[key])?qt[key] as unknown[]:Array.isArray(qt[base])?qt[base] as unknown[]:[];
 const positive=(v:unknown)=>{const n=typeof v==='string'&&/^\d+(\.\d+)?$/.test(v)?Number(v):num(v);return n!==undefined&&n>0?n:undefined};
 const price=positive(fields[3]),rawTime=str(fields[30]).replace(/[^0-9]/g,''),time=rawTime.length===14?marketEpoch(rawTime.slice(0,8),rawTime.slice(8),key.startsWith('us')):NaN;
 if(price===undefined||!Number.isFinite(time)||time*1000>fetchedMs+300000)throw Error('行情价格或时间无法核实。');
 let points:{time:number;value:number;open?:number;high?:number;low?:number}[]=[];
 if(range==='1d'){
  const minute=object(row.data);if(!Array.isArray(minute.data))throw Error('分时走势暂不可用。');
  points=minute.data.slice(0,1500).flatMap(v=>{const parts=str(v).trim().split(/\s+/),value=positive(parts[1]),t=marketEpoch(str(minute.date),parts[0],key.startsWith('us'));return value!==undefined&&Number.isFinite(t)&&t*1000<=fetchedMs+300000?[{time:t,value}]:[]});
 }else if(/^m(5|15|30|60)$/.test(range)){
  const rows=row[range];if(!Array.isArray(rows)||!/^s[hz]|^bj/.test(key))throw Error('此证券暂不支持分钟K线。');
  points=rows.slice(-500).map(v=>{if(!Array.isArray(v))throw Error('分钟K线格式无效。');const stamp=str(v[0]),t=marketEpoch(stamp.slice(0,8),stamp.slice(8),false),open=positive(v[1]),value=positive(v[2]),high=positive(v[3]),low=positive(v[4]);if(!/^\d{12}$/.test(stamp)||!Number.isFinite(t)||open===undefined||value===undefined||high===undefined||low===undefined||high<Math.max(open,value)||low>Math.min(open,value))throw Error('分钟K线开高低收字段无效。');return {time:t,open,value,high,low}});
 }else{
  const period=range==='kmonth'?'month':range==='5y'||range==='kweek'?'week':'day',values=row['qfq'+period]??row[period];if(!Array.isArray(values))throw Error('历史走势暂不可用。');
  points=values.slice(-500).flatMap(v=>{if(!Array.isArray(v))return [];const value=positive(v[2]),open=positive(v[1]),high=positive(v[3]),low=positive(v[4]),t=marketEpoch(str(v[0]),'0000',key.startsWith('us'));if(range.startsWith('k')&&(open===undefined||high===undefined||low===undefined||value===undefined||high<Math.max(open,value)||low>Math.min(open,value)))throw Error('K线开高低收字段不完整或无效。');return value!==undefined&&Number.isFinite(t)?[{time:t,value,open,high,low}]:[]});
  const days=({'1mo':31,'3mo':93,'6mo':186,'1y':366,'5y':1830,'kday':366,'kweek':1830,'kmonth':11000} as Record<string,number>)[range];if(!days)throw Error('行情期间无效。');
  const end=points.at(-1)?.time??time;points=points.filter(p=>p.time>=end-days*86400);
 }
 if(!points.length||points.some((p,i)=>p.time*1000>fetchedMs+300000||i>0&&p.time<=points[i-1].time))throw Error('走势日期或顺序无法核实。');
 const start=points[0].time,end=points.at(-1)!.time,series=points.map(p=>({...p,x:end>start?(p.time-start)/(end-start):0})),values=points.flatMap(p=>[p.value,...((range.startsWith('k')||/^m(5|15|30|60)$/.test(range))?[p.high??p.value,p.low??p.value]:[])]);let min=Math.min(...values),max=Math.max(...values);if(min===max){min*=.99;max*=1.01;}
 const previous=positive(fields[4]),pct=previous?(price-previous)/previous*100:undefined;
 const sessions:Partial<Record<'pre'|'post',PublicSessionQuote>>={};
 if(key.startsWith('us')){const pan=object(row.pandata),session=pan.tag==='before'?'pre':pan.tag==='after'?'post':undefined,last=positive(pan.last),stamp=str(pan.time).replace(/[^0-9]/g,''),t=stamp.length===14?marketEpoch(stamp.slice(0,8),stamp.slice(8),true):NaN,clock=Number(stamp.slice(8,12));const supplied=typeof pan.pct==='string'&&/^-?\d+(\.\d+)?$/.test(pan.pct)?Number(pan.pct):undefined;const net=typeof pan.netchange==='string'&&/^-?\d+(\.\d+)?$/.test(pan.netchange)?Number(pan.netchange):undefined,sessionBase=last&&net!==undefined?last-net:undefined;
  if(session&&last&&Number.isFinite(t)&&t>=time-4*86400&&t*1000<=fetchedMs+300000&&supplied!==undefined&&sessionBase!==undefined&&sessionBase>0&&Math.min(Math.abs(sessionBase-price),Math.abs(sessionBase-(previous??0)))<Math.max(.02,sessionBase*.00001)&&Math.abs(supplied-(last-sessionBase)/sessionBase*100)<.03&&(session==='pre'?clock>=400&&clock<930:clock>=1600&&clock<=2001)){const season=new Intl.DateTimeFormat('en-US',{timeZone:'America/New_York',timeZoneName:'short'}).formatToParts(t*1000).find(p=>p.type==='timeZoneName')?.value;if(pan.season===season)sessions[session]={session,price:String(last),change:(supplied>0?'+':'')+supplied.toFixed(2)+'%',time:t,source:'腾讯财经 · '+(session==='pre'?'盘前':'盘后')+'延迟报价'};}
 }
 return {symbol,currency:key.startsWith('us')?'USD':key.startsWith('hk')?'HKD':'CNY',price:String(price),changeAmount:previous?(price-previous).toFixed(2):undefined,change:pct===undefined?'':(pct>0?'+':'')+pct.toFixed(2)+'%',time,fetchedMs,source:range==='1d'?'腾讯财经 · 分时参考行情，可能延迟':/^m(5|15|30|60)$/.test(range)?'腾讯财经 · 分钟K线来源原始价，可能延迟':'腾讯财经 · 前复权参考走势，可能延迟',sessions,series,range:{min,max},facts:{name:str(fields[1])||undefined}};
}
export function parseCboeChart(body:string,symbol:string,fetchedMs:number,range:string):PublicChart{
 if(!['^VIX','^VXN'].includes(symbol))throw Error('波动率指数身份无效。');
 const days=({'1mo':31,'3mo':93,'6mo':186,'1y':366,'5y':1830,'kday':366,'kweek':1830,'kmonth':11000} as Record<string,number>)[range];if(!days)throw Error('此来源提供日收盘行情。');
 const lines=body.trim().split(/\r?\n/);if(lines.shift()?.trim()!=='DATE,OPEN,HIGH,LOW,CLOSE')throw Error('指数来源格式无效。');
 if(lines.length>20000)throw Error('指数历史记录过多。');
 // The CSV supplies a trading date, not an exchange quote timestamp. Midnight is
 // an internal calendar anchor only; the UI must never display it as source time.
 const all=lines.map(line=>{const f=line.split(','),d=f[0]?.match(/^(\d{2})\/(\d{2})\/(\d{4})$/),date=d?`${d[3]}-${d[1]}-${d[2]}`:'',time=d?marketEpoch(date,'0000',true):NaN,raw=f[4]?.trim(),value=raw===''||raw==='.'?null:raw&&/^\d+(\.\d+)?$/.test(raw)?Number(raw):NaN;return {date,time,value}});
 if(all.some((p,i)=>!Number.isFinite(p.time)||p.value!==null&&(!Number.isFinite(p.value)||p.value<=0)||p.time*1000>fetchedMs+300000||i>0&&p.time<=all[i-1].time))throw Error('指数日期或数值无法核实。');
 const rows=all.filter((p):p is {date:string;time:number;value:number}=>p.value!==null);if(rows.length<2)throw Error('指数有效收盘样本不足。');
 const last=rows.at(-1)!,previous=rows.at(-2)!,points=rows.filter(p=>p.time>=last.time-days*86400),start=points[0].time,values=points.map(p=>p.value);let min=Math.min(...values),max=Math.max(...values);if(min===max){min*=.99;max*=1.01;}const pct=(last.value-previous.value)/previous.value*100;
 return {symbol,currency:'指数点',price:String(last.value),changeAmount:(last.value-previous.value).toFixed(2),change:(pct>0?'+':'')+pct.toFixed(2)+'%',time:last.time,fetchedMs,source:'Cboe · 官方日收盘指数',frequency:'daily_close',tradingDate:last.date,dailyHistory:all.map(({date,value})=>({date,value:value??null})),series:points.map(p=>({...p,x:last.time>start?(p.time-start)/(last.time-start):0})),range:{min,max}};
}
export type PublicRankingScope='CN'|'HK'|'US'|'SECTORS_CN';
export type PublicRankingRow={code:string;name:string;price:number;change:number};
function parseSinaRankings(body:string,scope:PublicRankingScope):PublicRankingRow[]|null{
 const text=body.trim(),numeric=(v:unknown)=>{if(typeof v==='number')return Number.isFinite(v)?v:undefined;if(typeof v==='string'&&v.length<=32&&/^-?\d+(\.\d+)?$/.test(v)){const n=Number(v);return Number.isFinite(n)?n:undefined;}return undefined;};
 let input:unknown;const sectors=scope==='SECTORS_CN';
 if(sectors&&text.startsWith('var ')){const match=text.match(/^var S_Finance_bankuai_sinaindustry\s*=\s*(\{[\s\S]*\})\s*;?$/);if(!match)throw Error('板块来源格式无效。');input=JSON.parse(match[1]);}
 else if(scope==='US'&&(text.startsWith('/*')||text.startsWith('var '))){const clean=text.replace(/^\/\*<script>location\.href='\/\/sina\.com';<\/script>\*\/\s*/,''),match=clean.match(/^var rank=\((\{[\s\S]*\})\);?$/);if(!match)throw Error('美股排行格式无效。');const root=object(JSON.parse(match[1]));if(!/^\d+$/.test(str(root.count))||!Array.isArray(root.data))throw Error('美股排行无法核对。');input=root.data;}
 else if((scope==='CN'||scope==='HK')&&text.startsWith('['))input=JSON.parse(text);
 else return null;
 const rows:PublicRankingRow[]=[],seen=new Set<string>();
 const add=(code:string,name:string,price:number|undefined,change:number|undefined)=>{if(!code||seen.has(code)||!name.trim()||name.length>160||/[\u0000-\u001f]/.test(name)||price===undefined||price<=0||change===undefined||change< -100)return;seen.add(code);rows.push({code,name,price,change});};
 if(sectors){const data=object(input),entries=Object.entries(data);if(!entries.length)throw Error('板块排行暂无内容。');for(const [key,value] of entries.slice(0,512)){const f=str(value).split(',');if(!/^new_[a-z0-9]{2,20}$/.test(key)||f[0]!==key||!/^\d+$/.test(f[2]??'')||Number(f[2])<=0)continue;add(key,f[1],numeric(f[3]),numeric(f[5]));}}
 else{if(!Array.isArray(input))throw Error('市场排行格式无效。');for(const item of input.slice(0,100)){const row=object(item),symbol=str(row.symbol),code=scope==='CN'?str(row.code):symbol,name=scope==='US'?str(row.cname)||str(row.name):str(row.name);const valid=scope==='CN'?/^[03689]\d{5}$/.test(code)&&/^(sh|sz|bj)\d{6}$/.test(symbol)&&symbol.slice(2)===code:scope==='HK'?/^\d{5}$/.test(code)&&Number(code)>0:/^[A-Z0-9][A-Z0-9._-]{0,23}$/.test(code)&&['NASDAQ','NYSE','AMEX'].includes(str(row.market));if(valid)add(code,name,numeric(scope==='CN'?row.trade:scope==='HK'?row.lasttrade:row.price),numeric(scope==='US'?row.chg:row.changepercent));}if(input.length&&!rows.length)throw Error('市场排行返回内容无法核对。');}
 if(sectors&&!rows.length)throw Error('板块排行返回内容无法核对。');
 return rows.sort((a,b)=>b.change-a.change||a.code.localeCompare(b.code)).slice(0,10);
}
export function rankingSourceLabel(body:string){return body.trimStart().startsWith('{')?'东方财富':'新浪财经';}
export function parseRankings(body:string,scope:PublicRankingScope):PublicRankingRow[]{
 if(body.length>1048576)throw Error('市场排行响应过大。');const sina=parseSinaRankings(body,scope);if(sina)return sina;
 const root=object(JSON.parse(body)),data=object(root.data);
 if(root.rc!==0||!Number.isInteger(data.total)||Number(data.total)<0||!Array.isArray(data.diff))throw Error('市场排行暂不可用。');
 const rows:PublicRankingRow[]=[],seen=new Set<string>();
 for(const raw of data.diff.slice(0,20)){
  const row=object(raw),code=str(row.f12),name=str(row.f14),price=num(row.f2),change=num(row.f3),market=num(row.f13);
  const valid=scope==='CN'?/^[0368]\d{5}$/.test(code)&&[0,1].includes(market??-1):scope==='HK'?/^\d{5}$/.test(code)&&[116,128].includes(market??-1):scope==='US'?/^[A-Z0-9][A-Z0-9._-]{0,23}$/.test(code)&&[105,106,107].includes(market??-1):/^BK\d{4}$/.test(code)&&market===90;
  if(!valid||!name.trim()||name.length>80||price===undefined||price<=0||change===undefined||change< -100||seen.has(code))continue;
  seen.add(code);rows.push({code,name,price,change});
 }
 if(Number(data.total)>0&&!rows.length)throw Error('市场排行返回内容无法核对。');
 return rows.slice(0,10);
}
type Request={action:'search'|'quotes'|'chart'|'tencentChart'|'rankings'|'treasury'|'treasuryFed'|'creditSpread'|'putCall';query?:string;symbols?:string[];symbol?:string;range?:string};
const cache=new Map<string,{at:number;value:string;fetchedMs:number}>(),pending=new Map<string,Promise<{body:string;fetchedMs:number}>>();
let running=0;const queue:(()=>void)[]=[];
async function limited<T>(call:()=>Promise<T>,priority=false){
 if(running>=3)await new Promise<void>(r=>priority?queue.unshift(r):queue.push(r));else running++;
 try{return await call()}finally{const next=queue.shift();if(next)next();else running--}
}
export async function publicMarketRequest(request:Request,force=false){
 if(!isTauri())throw Error('请在南枫智投应用内连接行情。');
 if(request.action==='chart'){
  let symbol=tencentSymbol(request.symbol??'');
  if(symbol){
   if(symbol.startsWith('us')&&!['usINX','usIXIC','usDJI'].includes(symbol)&&request.range!=='1d'){
    const quote=await publicMarketRequest({action:'quotes',symbols:[symbol]},force),resolved=parseQuotes(quote.body,[symbol])[symbol]?.chartKey;
    if(!resolved)throw Error('此证券的历史代码尚无法核实。');symbol=resolved;
   }
   request={action:'tencentChart',symbol,range:request.range};
  }
 }
 const key=JSON.stringify(request),old=cache.get(key),ttl=request.action==='quotes'?marketRefresh.quotes:request.action==='search'?marketRefresh.search:request.action==='rankings'?(request.symbol==='SECTORS_CN'?marketRefresh.sectors:marketRefresh.rankings):['treasury','treasuryFed','creditSpread','putCall'].includes(request.action)?marketRefresh.daily:chartRefreshMs([request.symbol??''],request.range??'1mo');
 if(!force&&old&&Date.now()-old.at<ttl)return {body:old.value,fetchedMs:old.fetchedMs};
 const existing=pending.get(key);if(existing)return existing;
 const call=limited(async()=>{const r=await invoke<{body:string;fetchedMs:number}>('public_market_request',{request});if(typeof r?.body!=='string'||r.body.length>1048576||!Number.isSafeInteger(r.fetchedMs))throw Error('行情响应无法读取。');if(cache.size>=128)cache.delete(cache.keys().next().value!);cache.set(key,{at:Date.now(),value:r.body,fetchedMs:r.fetchedMs});return r;},request.action==='quotes'||request.action==='search').finally(()=>pending.delete(key));pending.set(key,call);return call;
}
export const marketIndices={hsi:'^HSI',sp500:'^GSPC',csi300:'000300.SS',vix:'^VIX',vxn:'^VXN',nasdaq:'^IXIC',dow:'^DJI',hscei:'^HSCE',hstech:'HSTECH.HK',sse:'000001.SS',szse:'399001.SZ'} as const;
