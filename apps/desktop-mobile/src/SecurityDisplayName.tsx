import {companyLogoSymbol} from './CompanyLogo';
import './security-display-name.css';

const shortNames=new Map([
 ['CEG',{display:'星座能源',name:/^Constellation\s+Energy\b/i}],
 ['QQQ',{display:'纳指100ETF',name:/^(纳斯达克\s*100(?:指数)?\s*ETF|Invesco\s+QQQ(?:\s+(?:Trust|ETF))?\b)/i}],
 ['QQQM',{display:'纳指100ETF',name:/^(纳斯达克\s*100(?:指数)?\s*ETF|Invesco\s+NASDAQ(?:\s*100\b|$))/i}],
 ['SPY',{display:'标普500ETF',name:/^(标普\s*500(?:指数)?\s*ETF|SPDR\b.*S\s*&\s*P\s*500)/i}],
 ['SGOV',{display:'0–3月美债ETF',name:/^(0\s*[-–—至]\s*3\s*(?:个)?月.*(?:国库券|国债|美债)|iShares\b.*0\s*[-–—]\s*3\s*Month.*Treasury)/i}],
 ['BIL',{display:'1–3月美债ETF',name:/^(?:(?:美国国债|美债)\s*1\s*[-–—至]\s*3\s*(?:个)?月|1\s*[-–—至]\s*3\s*(?:个)?月.*(?:国库券|国债|美债)|SPDR\b.*1\s*[-–—]\s*3\s*Month.*(?:T-Bill|Treasury))/i}],
]);

export function securityShortName({name,symbol,venue}:{name:string;symbol?:string;venue?:string}) {
 const ticker=symbol?companyLogoSymbol(symbol,venue):null;
 const alias=ticker?shortNames.get(ticker):undefined;
 return alias?.name.test(name.trim())?alias.display:undefined;
}

export function SecurityDisplayName({name,symbol,venue,className,layout='responsive'}:{name:string;symbol?:string;venue?:string;className?:string;layout?:'responsive'|'single-line'|'full'}) {
 const shortName=layout==='full'?undefined:securityShortName({name,symbol,venue});
 return <strong className={className?`security-display-name ${className}`:'security-display-name'} data-name-layout={layout} title={name}>
  {shortName&&shortName!==name?<>
   <span className="security-name-full">{name}</span>
   <span className="security-name-short">{shortName}</span>
  </>:name}
 </strong>;
}
