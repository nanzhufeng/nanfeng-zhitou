import type {OrdinarySecurity} from './ordinaryWatchlistStore';
import {securityNameTargets} from './securityNameSearch';
import {quoteKey} from './publicMarket';

/** Read declarations only. No research initialization, watchlist write or identity inference. */
export function checkedSearchCatalog(reply:unknown):OrdinarySecurity[]{
 const rows=(reply as {ordinary_securities?:unknown})?.ordinary_securities;
 if(!Array.isArray(rows))throw Error('本机证券目录暂不可用。');
 const seen=new Set<string>();
 return rows.map(row=>{
  const e=row as OrdinarySecurity;
  if(!e||typeof e.symbol!=='string'||!/^[A-Z0-9.^_-]{1,24}$/.test(e.symbol)||typeof e.name!=='string'||!e.name.trim()||e.name.length>80||!['US','HK','CN'].includes(e.venue)||e.currency!==({US:'USD',HK:'HKD',CN:'CNY'} as Record<string,string>)[e.venue]||!['stock','etf'].includes(e.kind)||e.id!==`${e.venue}:${e.symbol}:${e.currency}:${e.kind}`||seen.has(e.id))throw Error('本机证券目录身份无法核对。');
  seen.add(e.id);const {id,symbol,name,venue,currency,kind}=e;return {id,symbol,name,venue,currency,kind};
 });
}
export function matchingStoredSecurities(rows:OrdinarySecurity[],query:string){
 const q=query.normalize('NFKC').trim().toLocaleLowerCase();if(!q)return [];
 const targets=new Set(securityNameTargets(q).map(t=>t.key));
 return rows.filter(e=>e.name.toLocaleLowerCase().includes(q)||e.symbol.toLocaleLowerCase().includes(q)||targets.has(quoteKey(e))||e.venue==='HK'&&/^\d{1,5}$/.test(q)&&Number(q)===Number(e.symbol.replace(/\.HK$/,'')));
}
export function mergeSearchSecurities(local:OrdinarySecurity[],remote:OrdinarySecurity[]){
 const rows=new Map<string,OrdinarySecurity>();for(const row of [...local,...remote])if(!rows.has(row.id))rows.set(row.id,row);return [...rows.values()];
}
