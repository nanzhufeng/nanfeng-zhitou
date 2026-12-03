import {convertAmountExact} from './brokerDisplayNumbers';
import {canonicalEarningsDecimal} from './earningsRevisionRead';
import type {CashValues} from './cashQualityRead';
// Exact display scaling only. Query results, snapshots and all arithmetic retain
// the original currency-unit decimals; no floating point or display rounding.
export function cashDisplayScale(values:(string|null)[]){
 const digits=Math.max(1,...values.filter((v):v is string=>v!==null).map(v=>canonicalEarningsDecimal(v).replace('-','').split('.')[0].length));
 return digits>=9?{rate:'0.00000001',unit:'亿'}:digits>=5?{rate:'0.0001',unit:'万'}:{rate:'1',unit:''};
}
export function cashAmountPresentation(values:CashValues,currency:string){
 const amounts=cashDisplayScale([values.operating,values.cash_capex,values.free_cash,values.net_income,values.share_compensation]),shares=cashDisplayScale([values.diluted_shares]);
 const display=(value:string|null,rate:string)=>{if(value===null)return undefined;const scaled=convertAmountExact(value,rate);if(scaled===undefined)throw Error('财报显示数值无法核对。');return canonicalEarningsDecimal(scaled);};
 return {amountUnit:currency+(amounts.unit?` · ${amounts.unit}`:''),shareUnit:shares.unit+'股',operating:display(values.operating,amounts.rate),capex:display(values.cash_capex,amounts.rate),freeCash:display(values.free_cash,amounts.rate),netIncome:display(values.net_income,amounts.rate),shareCompensation:display(values.share_compensation,amounts.rate),dilutedShares:display(values.diluted_shares,shares.rate)};
}

/** Exact presentation of stored report units. Never used as an input to a query or editor. */
export function reportAmountPresentation(values:Record<string,string|null|undefined>,sourceScale:'units'|'thousands'|'millions'|'billions',currency:string){
 const factor={units:'1',thousands:'1000',millions:'1000000',billions:'1000000000'}[sourceScale];
 const normalized=Object.fromEntries(Object.entries(values).map(([key,value])=>{
  if(value==null)return [key,null];
  const amount=convertAmountExact(value,factor);
  if(amount===undefined)throw Error('财报显示数值无法核对。');
  return [key,amount];
 }));
 const selected=cashDisplayScale(Object.values(normalized));
 return {unit:selected.unit+currency,values:Object.fromEntries(Object.entries(normalized).map(([key,value])=>{
  if(value===null)return [key,null];
  const amount=convertAmountExact(value,selected.rate);
  if(amount===undefined)throw Error('财报显示数值无法核对。');
  return [key,canonicalEarningsDecimal(amount)];
 }))};
}
