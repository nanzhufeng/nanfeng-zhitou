import {analysisCurrency} from './analysisLabels';
import {compareAnalysisDecimal} from './accountAnalysis';
/** Keep an amount and its currency together throughout account analysis. */
export function AnalysisMoney({amount,currency,change}:{amount:string;currency?:string;change?:string|null}){
 // Only an explicit return/P&L/change value carries a direction. Balances,
 // principal, trades and costs stay neutral regardless of their numeric sign.
 const value=(change??'').replaceAll(',','').replace(/^\+/,'');
 const sign=/^-?\d+(?:\.\d+)?$/.test(value)?compareAnalysisDecimal(value,'0'):null;
 const tone=sign==null?'is-neutral':sign>0?'is-gain':sign<0?'is-loss':'is-flat';
 return <span className={'analysis-money '+tone}><span>{amount}</span>{currency&&amount!=='••••'&&<> <small>{analysisCurrency(currency)}</small></>}</span>;
}
