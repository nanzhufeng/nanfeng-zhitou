import {HoldingsCurrencySummary} from './HoldingsCurrencySummary';
import {holdingProfitTotal} from './holdingProfitTotal';
import {type ReactNode,type MouseEvent} from 'react';
import {BrokerAssetSummary} from './BrokerAssetSummary';
import {BrokerHoldingsTable} from './BrokerHoldingsTable';
import {sumStatementAmounts} from './brokerStatement';
import {rawNumber} from './brokerDisplayNumbers';
import './broker-assets-confirmed.css';
import './broker-holdings-grid.css';
export type BrokerHoldingRow={id:string;name:string;symbol:string;venue?:string;currency?:string;quantity:string;quantityDetail?:string;marketValue:string;price:string;priceDetail?:string;cost:string;averageCost?:string;profitPercent?:string;profit:string;profitDetail?:string;today:string;todayDetail?:string;todayPercent?:string;weight:string;weightDetail?:string;onOpen?:(event:MouseEvent<HTMLButtonElement>)=>void};
export function BrokerAssetPageView({name,currency,currencyLabel,cashLabel='账本现金',accountAssetsLabel='资产',holdingsLabel='证券市值',todayLabel='当日盈亏',rowTodayLabel='今日盈亏',total,totalLabel,priceLabel='现价 / 成本',profitLabel='累计盈亏',totalCurrency,scopeLabel,masked,onMask,sourceNavigation,accountAssets,holdings,cash,today,todayRate,actions,rows,status,sourceDetails}:{name:string;currency?:string;currencyLabel?:string;cashLabel?:string;accountAssetsLabel?:string;holdingsLabel?:string;todayLabel?:string;rowTodayLabel?:string;total?:string|null;totalLabel?:string;priceLabel?:string;profitLabel?:string;totalCurrency?:string;scopeLabel:string;masked:boolean;onMask:()=>void;sourceNavigation:ReactNode;accountAssets?:string;holdings?:string|null;cash?:string|null;today?:string;todayRate?:string;actions:ReactNode;rows:BrokerHoldingRow[];status?:ReactNode;sourceDetails?:ReactNode}){
 const currencySummaries=[...new Set(rows.flatMap(row=>row.currency?[row.currency]:[]))].map(unit=>{const group=rows.filter(row=>row.currency===unit),values=group.map(row=>rawNumber(row.marketValue));return {currency:unit,value:values.every(v=>v!==undefined)?sumStatementAmounts(values as string[]):undefined,profit:holdingProfitTotal(rows,unit)}});
 const knownProfits=rows.map(r=>rawNumber(r.profit));
 const profit=rows.length&&rows.every(r=>r.currency===(totalCurrency??currency))&&knownProfits.every(v=>v!==undefined)?sumStatementAmounts(knownProfits as string[]):undefined;
 return <div className="confirmed-broker-page" aria-label={`${name}资产工作区`}>
 <BrokerAssetSummary totalLabel={totalLabel??`${name}资产`} profitLabel={profitLabel} todayLabel={todayLabel} total={total} currency={totalCurrency??currency} today={today} todayRate={todayRate} holdings={holdings} cash={cash} profit={profit} cashLabel={cashLabel} scopeLabel={scopeLabel} masked={masked} onMask={onMask} actions={actions}/>
 {sourceNavigation}
 <BrokerHoldingsTable summary={<div className="holdings-currency-summaries">{currencySummaries.map(summary=><HoldingsCurrencySummary key={summary.currency} {...summary} showProfit masked={masked}/>)}</div>} priceLabel={priceLabel} profitLabel={profitLabel} rows={rows} masked={masked}/>
 {status}{sourceDetails}
 </div>;
}
