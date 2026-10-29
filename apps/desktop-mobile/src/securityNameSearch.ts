import {companyLogoCatalog} from './companyLogoCatalog';
import {parseSearch,publicMarketRequest,quoteKey} from './publicMarket';
import type {OrdinarySecurity} from './ordinaryWatchlistStore';

// These aliases only expand provider queries. The provider must still return
// a matching market/ticker before a security can be displayed or added.
const aliases:Record<string,string[]>={
 amazon:['amazon.com'],
 alphabet:['google','google alphabet'],meta:['facebook','meta platforms'],tsmc:['taiwan semiconductor','taiwan semiconductor manufacturing'],
 amd:['advanced micro devices'],berkshire:['berkshire hathaway'],jpmorgan:['jp morgan','jpmorgan chase'],
 'bank-america':['bank of america'],unitedhealth:['united health','unitedhealth group'],exxon:['exxon mobil','exxonmobil'],
 'procter-gamble':['procter and gamble','p&g'], 'johnson-johnson':['johnson and johnson','j&j'],
 'coca-cola':['coca cola','coke'],disney:['walt disney'], 'eli-lilly':['eli lilly and company'],
 charter:['charter communications'], 'british-american-tobacco':['british american tobacco','bat'],
 pdd:['pinduoduo','pdd holdings'],jd:['jd.com','jingdong'],byd:['build your dreams'],
 catl:['contemporary amperex technology'],smic:['semiconductor manufacturing international'],
 cmb:['china merchants bank'],icbc:['industrial and commercial bank of china'],ccb:['china construction bank'],
 boc:['bank of china'],agbank:['agricultural bank of china'],hkex:['hong kong exchanges'],
};
const normalized=(text:string)=>text.normalize('NFKC').toLowerCase().trim().replace(/^the\s+/,'').replace(/[.,]/g,' ').replace(/\b(incorporated|inc|corporation|corp|company|co|limited|ltd|plc|holdings|holding|group|nv)\b/g,'').replace(/[^a-z0-9]/g,'');
export function securityNameTargets(query:string){
 if(!/[a-z]/i.test(query)||query.length>80)return [];
 const key=normalized(query);if(!key)return [];
 return companyLogoCatalog.filter(asset=>asset.kind==='stock').flatMap(asset=>{
  const names=[asset.id,...(aliases[asset.id]??[])].map(normalized),symbols=asset.symbols.map(normalized);
  const score=symbols.includes(key)?0:names.includes(key)?1:key.length>=3&&names.some(name=>name.startsWith(key))?2:99;
  return score===99?[]:asset.symbols.map(symbol=>{const venue=symbol.endsWith('.HK')?'HK':/\.(SS|SZ|BJ)$/.test(symbol)?'CN':'US';return {score,symbol,venue,query:symbol.replace(/\.(HK|SS|SZ|BJ)$/,''),key:quoteKey({symbol,venue})}});
 }).sort((a,b)=>a.score-b.score).slice(0,4);
}
type Search=(query:string)=>Promise<OrdinarySecurity[]>;
export async function searchSecuritiesByName(query:string,force=false,search:Search=async value=>parseSearch((await publicMarketRequest({action:'search',query:value},force)).body)){
 const targets=securityNameTargets(query),queries=[...new Set([query,...targets.map(t=>t.query)].map(value=>value.trim()).filter(Boolean))];
 const replies=await Promise.allSettled(queries.map(search)),main=replies[0],verified:OrdinarySecurity[]=[],seen=new Set<string>();
 for(const target of targets){const reply=replies[queries.indexOf(target.query)];if(reply?.status==='fulfilled')for(const row of reply.value)if(row.kind==='stock'&&quoteKey(row)===target.key&&!seen.has(row.id)){seen.add(row.id);verified.push(row);}}
 if(main.status==='fulfilled')for(const row of main.value)if(!seen.has(row.id)){seen.add(row.id);verified.push(row);}
 if(!verified.length&&main.status==='rejected')throw main.reason;
 if(!verified.length){const failed=replies.find(reply=>reply.status==='rejected');if(failed?.status==='rejected')throw failed.reason;}
 return verified.slice(0,12);
}
