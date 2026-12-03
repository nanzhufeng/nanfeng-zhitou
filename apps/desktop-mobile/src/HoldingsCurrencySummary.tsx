import {assetMoney} from './assetMoney';
import './holdings-currency-summary.css';
const flags:Record<string,string>={CNY:'cn',USD:'us',HKD:'hk'};
/** Display only: keep the caller's currency, valuation and privacy state. */
export function HoldingsCurrencySummary({currency,value,profit,showProfit=false,masked=false}:{currency:string;value?:string|null;profit?:string|null;showProfit?:boolean;masked?:boolean}){
 const flag=flags[currency],known=typeof profit==='string'&&/^[-+]?\d+(?:\.\d+)?$/.test(profit),tone=masked||!known?'':Number(profit)>0?'is-gain':Number(profit)<0?'is-loss':'';
 const profitText=masked?'••••':!known?'—':(Number(profit)>0?'+':'')+assetMoney(profit!).replace(/\B(?=(\d{3})+(?!\d))/g,',');
 return <div className="holdings-currency-summary">{flag&&<img src={`/platform-logos/flag-${flag}.svg`} alt="" aria-hidden="true"/>}<strong>{currency} {masked?'••••':value===undefined||value===null?'—':assetMoney(value)}</strong>{showProfit&&<span className={`holdings-summary-profit ${tone}`} title={`持仓累计盈亏（${currency}）`} aria-label={`持仓累计盈亏 ${profitText} ${currency}`}>{profitText}</span>}</div>;
}
