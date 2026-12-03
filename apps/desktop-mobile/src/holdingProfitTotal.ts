import {sumStatementAmounts} from './brokerStatement';
import {valuationMoney} from './brokerQuoteValuation';
import {rawNumber} from './brokerDisplayNumbers';
/** Sum the same displayed holding rows, in one currency, before final rounding. */
export function holdingProfitTotal(rows:{currency?:string;profit?:string|null}[],currency:string):string|undefined{
 if(!rows.length||rows.some(row=>!row.currency))return undefined;
 const selected=rows.filter(row=>row.currency===currency);if(!selected.length)return undefined;
 const values=selected.map(row=>typeof row.profit==='string'?rawNumber(row.profit):undefined);
 if(values.some(value=>value===undefined))return undefined;
 try{return valuationMoney(sumStatementAmounts(values as string[]));}catch{return undefined;}
}
