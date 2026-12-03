import {quoteOnCurrentMarketDate} from './publicQuoteSelection.ts';
import type {StatementPosition,StatementNav} from './brokerStatement.ts';
import {quoteKey,marketEpoch,type PublicQuote} from './publicMarket.ts';

type Decimal={n:bigint;s:number};
function decimal(value:string):Decimal{
 if(value.length>90||!/^[-+]?\d+(?:\.\d+)?$/.test(value))throw Error('估值数字无效');
 const [whole,part='']=value.replace(/^[-+]/,'').split('.');
 return {n:BigInt(whole+part)*(value.startsWith('-')?-1n:1n),s:part.length};
}
function add(a:Decimal,b:Decimal):Decimal{const s=Math.max(a.s,b.s);return {n:a.n*10n**BigInt(s-a.s)+b.n*10n**BigInt(s-b.s),s}}
function sub(a:Decimal,b:Decimal):Decimal{return add(a,{n:-b.n,s:b.s})}
function mul(a:Decimal,b:Decimal):Decimal{return {n:a.n*b.n,s:a.s+b.s}}
function text(a:Decimal){const n=a.n<0n?-a.n:a.n,d=n.toString().padStart(a.s+1,'0');return (a.n<0n?'-':'')+(a.s?d.slice(0,-a.s)+'.'+d.slice(-a.s):d)}
export function valuationMoney(value:string,places=2){
 const a=decimal(value);if(!Number.isSafeInteger(places)||places<0||places>8)throw Error('金额精度无效');
 if(a.s<=places)return text({n:a.n*10n**BigInt(places-a.s),s:places});
 const divisor=10n**BigInt(a.s-places),abs=a.n<0n?-a.n:a.n;
 return text({n:(abs/divisor+(abs%divisor*2n>=divisor?1n:0n))*(a.n<0n?-1n:1n),s:places});
}
export function valuationWeight(value:string,total:string){
 const a=decimal(value),b=decimal(total);if(b.n<=0n)return '—';
 const numerator=a.n*10n**BigInt(b.s)*10_000n,denominator=b.n*10n**BigInt(a.s);
 return text({n:numerator/denominator,s:2})+'%';
}
/** Require the report's listing exchange as well as currency. USD alone does not identify a US listing. */
export function statementQuoteSecurity(p:StatementPosition):{symbol:string;venue:string}|null{
 if(p.asset_category!=='STK')return null;
 const exchange=p.listing_exchange??'',symbol=p.symbol.toUpperCase();
 if(p.currency==='USD'&&new Set(['NASDAQ','NYSE','AMEX','ARCA','NYSEARCA','NYSEAMERICAN','BATS','IEX','ISLAND','NASDAQ.NMS','NASDAQ.NGS','NASDAQ.NCM']).has(exchange)&&/^[A-Z][A-Z0-9]*(?:[.-][A-Z])?$/.test(symbol))return {symbol,venue:'US'};
 if(p.currency==='HKD'&&new Set(['SEHK','HKEX']).has(exchange)&&/^\d{1,5}(?:\.HK)?$/.test(symbol))return {symbol:symbol.replace(/\.HK$/,''),venue:'HK'};
 if(p.currency==='CNY'&&new Set(['SSE','SHSE','SHH','SZSE','SZE']).has(exchange)&&/^\d{6}(?:\.(?:SS|SH|SZ))?$/.test(symbol)){
  const raw=symbol.split('.')[0],suffix=new Set(['SSE','SHSE','SHH']).has(exchange)?'SS':'SZ';
  if(symbol.includes('.')&&!symbol.endsWith('.'+suffix)&&!(suffix==='SS'&&symbol.endsWith('.SH')))return null;
  return {symbol:raw+'.'+suffix,venue:'CN'};
 }
 return null;
}
export type PositionEstimate={id:string;state:'priced'|'unmapped'|'missing'|'stale'|'invalid';quote?:PublicQuote;marketValue?:string;unrealized?:string;priceMovement?:string;delta?:string;reason?:string};
export function estimatePosition(p:StatementPosition,quotes:Record<string,PublicQuote>,now:number):PositionEstimate{
 const security=statementQuoteSecurity(p),base={id:p.stable_id};
 if(!security)return {...base,state:'unmapped',reason:'交易所尚未匹配，保留报表值'};
 const quote=quotes[quoteKey(security)];if(!quote)return {...base,state:'missing',reason:'暂无匹配报价，保留报表值'};
 const fetched=quote.fetchedMs;
 if(typeof fetched!=='number'||!Number.isFinite(fetched)||fetched>now+300_000||now-fetched>90_000)return {...base,state:'stale',quote,reason:'行情更新已暂停，保留报表值'};
 try{
  const stamp=quote.time.replace(/\D/g,''),time=stamp.length===14?marketEpoch(stamp.slice(0,8),stamp.slice(8),security.venue==='US'):NaN;
  if(!Number.isFinite(time)||time*1000>now+300_000||stamp.slice(0,8)<p.report_date)throw Error('报价时点早于报表或无效');
  const price=decimal(quote.price),quantity=mul(decimal(p.quantity),decimal(p.multiplier));
  if(price.n<=0n)throw Error('报价无效');
  const marketValue=mul(price,quantity),delta=sub(marketValue,decimal(p.position_value));
  const previous=quote.previousClose?decimal(quote.previousClose):null;
  return {...base,state:'priced',quote,marketValue:text(marketValue),delta:text(delta),
   unrealized:p.cost_basis_money==null?undefined:text(sub(marketValue,decimal(p.cost_basis_money))),
   priceMovement:previous&&previous.n>0n&&quoteOnCurrentMarketDate(quote,security.venue==='US',now)?text(mul(sub(price,previous),quantity)):undefined};
 }catch{return {...base,state:'invalid',quote,reason:'报价或证券字段未通过校验，保留报表值'}}
}
export function estimateStatement(positions:StatementPosition[],nav:StatementNav,quotes:Record<string,PublicQuote>,now:number,unsupported=0){
 const rows=positions.map(p=>estimatePosition(p,quotes,now));
 const complete=positions.length>0&&unsupported===0&&rows.every(r=>r.state==='priced');
 const sameCurrency=positions.every(p=>p.currency===nav.base_currency);
 const sum=(values:string[])=>text(values.reduce((acc,v)=>add(acc,decimal(v)),{n:0n,s:0}));
 const grouped:Record<string,string>={};
 positions.forEach((p,i)=>{const v=rows[i].marketValue;if(v!==undefined)grouped[p.currency]=sum([grouped[p.currency]??'0',v])});
 return {rows,priced:rows.filter(r=>r.state==='priced').length,total:positions.length,complete,sameCurrency,byCurrency:grouped,
  holdings:complete&&sameCurrency?sum(rows.map(r=>r.marketValue!)):null,
  netAsset:complete&&sameCurrency?text(add(decimal(nav.ending.amount),decimal(sum(rows.map(r=>r.delta!))))):null,
  priceMovement:complete&&sameCurrency&&rows.every(r=>r.priceMovement!==undefined)?sum(rows.map(r=>r.priceMovement!)):null};
}
