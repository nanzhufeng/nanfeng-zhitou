import {parseChart,type PublicChart} from './publicMarket.ts';

export type VolatilityQuote={symbol:string;price:string;change:string;changeAmount?:string;time:number;fetchedMs:number;source:string;delayMinutes:15};
export const isVolatilitySymbol=(symbol:string)=>symbol==='^VIX'||symbol==='^VXN';
export function parseVolatilityQuote(body:string,symbol:string,fetchedMs:number):VolatilityQuote{
 if(!isVolatilitySymbol(symbol))throw Error('波动率指数身份无效。');
 const parsed=parseChart(body,symbol,fetchedMs,'1d');
 if(parsed.frequency==='daily_close')throw Error('盘中报价来源返回了日收盘文件。');
 return {symbol,price:parsed.price,change:parsed.change,changeAmount:parsed.changeAmount,time:parsed.time,fetchedMs,source:'Yahoo Finance · Cboe指数 · 延迟15分钟',delayMinutes:15};
}
export function newerVolatilityQuote(previous:VolatilityQuote|undefined,incoming:VolatilityQuote){
 return previous&&previous.symbol===incoming.symbol&&(previous.time>incoming.time||(previous.time===incoming.time&&previous.fetchedMs>incoming.fetchedMs))?previous:incoming;
}
const tradingDate=(time:number)=>new Intl.DateTimeFormat('en-CA',{timeZone:'America/New_York',year:'numeric',month:'2-digit',day:'2-digit'}).format(time*1000);
/** A dated official close wins over an earlier intraday quote on that same day. */
export function currentVolatilityQuote(chart:PublicChart|undefined){
 const quote=chart?.currentQuote;
 return quote&&quote.symbol===chart?.symbol&&(!chart.tradingDate||tradingDate(quote.time)>chart.tradingDate)?quote:undefined;
}
