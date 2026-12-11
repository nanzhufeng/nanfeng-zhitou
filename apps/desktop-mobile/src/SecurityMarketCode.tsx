import './security-market-code.css';

export function SecurityMarketCode({symbol,venue,className}:{symbol:string;venue?:string;className?:string}){
 const exchangeSuffix=symbol.match(/\.(SH|SZ|HK)$/i)?.[1].toUpperCase();
 const ticker=exchangeSuffix?symbol.slice(0,-3):symbol;
 const label=venue==='US'?'美股':venue==='HK'?'港股':venue==='CN'?'A股':venue;
 const badge=venue==='CN'?(exchangeSuffix==='SH'?'沪':exchangeSuffix==='SZ'?'深':'A'):venue;
 return <small className={className?`security-market-code ${className}`:'security-market-code'}>
  {badge&&<span className="security-market-badge" data-market={venue} role="img" aria-label={label}>{badge}</span>}
  <span className="security-market-ticker">{ticker}</span>
 </small>;
}
