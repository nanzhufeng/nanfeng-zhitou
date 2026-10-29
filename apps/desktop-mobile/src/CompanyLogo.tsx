import {useState} from 'react';
import {companyLogoCatalog,type CompanyLogoAsset} from './companyLogoCatalog';

const bySymbol=new Map(companyLogoCatalog.flatMap(asset=>asset.symbols.map(symbol=>[symbol,asset] as const)));
const cnExchange=(value:string|undefined)=>value&&['SHA','SSE','SH'].includes(value)?'SS':value&&['SHE','SZSE','SZ'].includes(value)?'SZ':undefined;
const markets:Record<string,string>={US:'US',NASDAQ:'US',NYSE:'US',NYSEARCA:'US',NYSEAMERICAN:'US',AMEX:'US',BATS:'US',HK:'HK',HKG:'HK',HKEX:'HK',CN:'CN',SHA:'CN',SSE:'CN',SH:'CN',SHE:'CN',SZSE:'CN',SZ:'CN'};
/** Exact exchange/ticker aliases only; company names and ETF descriptions never select a mark. */
export function companyLogoSymbol(symbol:string,venue?:string):string|null {
 const venueKey=venue?.trim().toUpperCase();
 if(venueKey&&!markets[venueKey])return null;
 let value=symbol.trim().toUpperCase(),market=venueKey?markets[venueKey]:undefined,exchange=cnExchange(venueKey);
 const prefix=value.match(/^([A-Z]+):(.+)$/);
 if(prefix){const identified=markets[prefix[1]];const prefixExchange=cnExchange(prefix[1]);if(!identified||market&&market!==identified||exchange&&prefixExchange&&exchange!==prefixExchange)return null;market=identified;exchange=prefixExchange??exchange;value=prefix[2];if(/^\d{6}$/.test(value)){if(['SHA','SSE','SH'].includes(prefix[1]))value+='.SS';if(['SHE','SZSE','SZ'].includes(prefix[1]))value+='.SZ';}}
 const hk=value.match(/^(?:HK)?(\d{1,5})\.HK$/);
 if(hk)return market&&market!=='HK'?null:Number(hk[1]).toString().padStart(4,'0')+'.HK';
 const cn=value.match(/^(\d{6})\.(SS|SH|SZ)$/);
 if(cn){const suffix=cn[2]==='SH'?'SS':cn[2];return market&&market!=='CN'||exchange&&exchange!==suffix?null:cn[1]+'.'+suffix;}
 if(market==='HK')return /^\d{1,5}$/.test(value)?Number(value).toString().padStart(4,'0')+'.HK':null;
 if(market==='CN')return /^\d{6}$/.test(value)?value+'.'+(exchange??(/^[023]/.test(value)?'SZ':'SS')):null;
 return value.replace(/\.US$/,'').replace(/^([A-Z]+)[./]([AB])$/,'$1-$2');
}
export function findCompanyLogo(symbol:string,venue?:string,kind?:'stock'|'etf'):CompanyLogoAsset|undefined {
 const key=companyLogoSymbol(symbol,venue),asset=key?bySymbol.get(key):undefined;
 return asset&&(!kind||asset.kind===kind)?asset:undefined;
}
function Monogram({name,symbol}:{name:string;symbol:string}){
 return <span className="research-company-monogram" data-company-logo-fallback="" aria-hidden="true">{Array.from(name.trim())[0]??Array.from(symbol)[0]??'?'}</span>;
}
function LogoImage({asset,name,symbol}:{asset:CompanyLogoAsset;name:string;symbol:string}){
 const [failed,setFailed]=useState(false);
 return failed?<Monogram name={name} symbol={symbol}/>:<img className="company-logo" data-company-logo={asset.id} src={asset.path} alt="" aria-hidden="true" loading="lazy" decoding="async" onError={()=>setFailed(true)}/>;
}
export function CompanyLogo({name,symbol,venue,kind}:{name:string;symbol:string;venue?:string;kind?:'stock'|'etf'}){
 const asset=findCompanyLogo(symbol,venue,kind);
 return asset?<LogoImage key={asset.path} asset={asset} name={name} symbol={symbol}/>:<Monogram name={name} symbol={symbol}/>;
}
