import {isKnownUsCashEquityHoliday,usCashEquitySessionEnds} from './accountBenchmarkMarketCalendar';
import {marketEpoch,marketStamp,quoteKey,type PublicQuote} from './publicMarket';

export type HoldingDay={
 account:string;currency:string;date:string;captured_ms:number;holdings_source:string;
 holdings_value:string;market_movement:string;
};
type Security={symbol:string;venue:string};
type CloseQuote={symbol:string;price:string;previous_close:string;at_ms:number;fetched_ms:number};

const closeWindowMs=18*60*60*1000;

function marketClose(date:string){
 const day=new Date(date+'T00:00:00Z').getUTCDay();
 if(day===0||day===6||isKnownUsCashEquityHoliday(date))return NaN;
 const hour=usCashEquitySessionEnds(date).regularEnd/60;
 return marketEpoch(date.replaceAll('-',''),String(hour)+'0000',true)*1000;
}

export function recentHoldingClose(now:number){
 const stamp=marketStamp(now/1000,true);
 const date=`${stamp.slice(0,4)}-${stamp.slice(4,6)}-${stamp.slice(6,8)}`;
 for(const label of [date,new Date(Date.parse(date)-86400000).toISOString().slice(0,10)]){
  const at=marketClose(label);
  if(at<=now&&now-at<=closeWindowMs)return {date:label,at};
 }
}

export function holdingCloseInput(securities:Security[],quotes:Record<string,PublicQuote>,now:number){
 if(!securities.length||securities.some(security=>security.venue!=='US'))return;
 const closes:CloseQuote[]=[];
 const close=recentHoldingClose(now);
 if(!close)return;
 for(const security of securities){
  const tick=quotes[quoteKey(security)];
  const regular=tick?.regular??(!tick?.session||tick.session==='regular'?tick:undefined);
  if(!regular?.previousClose||typeof regular.fetchedMs!=='number')return;
  const stamp=regular.time.replace(/\D/g,'');
  if(stamp.length!==14)return;
  const at=marketEpoch(stamp.slice(0,8),stamp.slice(8),true)*1000;
  if(!Number.isFinite(at)||at<close.at||at-close.at>=60_000||at>now||regular.fetchedMs<at||
     regular.fetchedMs>now+1000||now-regular.fetchedMs>120000)return;
  closes.push({symbol:security.symbol,price:regular.price,previous_close:regular.previousClose,at_ms:at,fetched_ms:regular.fetchedMs});
 }
 return {date:close.date,quotes:closes};
}

export function validHoldingDays(value:unknown,account:string):value is HoldingDay[]{
 return Array.isArray(value)&&value.every((day,index)=>day?.account===account&&day.currency==='USD'&&
  typeof day.date==='string'&&/^\d{4}-\d{2}-\d{2}$/.test(day.date)&&
  (!index||value[index-1].date<day.date)&&typeof day.market_movement==='string'&&
  /^-?\d+(\.\d+)?$/.test(day.market_movement));
}

export type HoldingCloseSource={account:string;basis_id:string;symbols:string[]};
