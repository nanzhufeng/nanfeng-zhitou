import {valuationMoney} from './brokerQuoteValuation';
/** Display rounding only. Source values and calculations retain their precision. */
export function assetMoney(value?:string|null){return value!=null&&/^[-+]?\d+(?:\.\d+)?$/.test(value)?valuationMoney(value):value??'—'}
export function assetMoneyText(value:string){return value.replace(/[-+]?\d+(?:\.\d+)?/g,match=>assetMoney(match))}
