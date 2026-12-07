import type {PublicSessionQuote} from './publicMarket';
import {isKnownUsCashEquityHoliday,usCashEquitySessionEnds} from './accountBenchmarkMarketCalendar.ts';
export type WatchlistSession = 'pre' | 'post' | 'overnight';
export type WatchlistSessionQuote = Omit<PublicSessionQuote,'session'> & {session:WatchlistSession};
export type WatchlistExtended = {session:WatchlistSession;label:string}&(
 {price:string;change:string}|{price?:never;change?:never}
);
const labels = {pre:'盘前',post:'盘后',overnight:'夜盘'};
const easternClock=new Intl.DateTimeFormat('en-US',{timeZone:'America/New_York',year:'numeric',month:'2-digit',day:'2-digit',weekday:'short',hour:'2-digit',minute:'2-digit',hourCycle:'h23'});
function eastern(now:number){
 const parts=Object.fromEntries(easternClock.formatToParts(now).map(p=>[p.type,p.value]));
 return {date:`${parts.year}-${parts.month}-${parts.day}`,day:parts.weekday,minute:Number(parts.hour)*60+Number(parts.minute)};
}
// One US-market phase for the current clock, shared by every security.
// Regular trading and closed hours keep the existing normal quote presentation.
export function currentWatchlistSession(now=Date.now()):WatchlistSession|undefined{
 const clock=eastern(now);
 if(clock.day==='Sat'||clock.day==='Sun'&&clock.minute<1200||clock.day==='Fri'&&clock.minute>=1200)return;
 const tradingDate=clock.minute>=1200?new Date(Date.parse(clock.date)+86_400_000).toISOString().slice(0,10):clock.date;
 if(isKnownUsCashEquityHoliday(tradingDate))return;
 if(clock.minute<240||clock.minute>=1200)return 'overnight';
 if(clock.minute<570)return 'pre';
 const {regularEnd,postEnd}=usCashEquitySessionEnds(clock.date);
 if(clock.minute>=regularEnd&&clock.minute<postEnd)return 'post';
}
export function selectWatchlistSession(quotes:Partial<Record<WatchlistSession,WatchlistSessionQuote>>|undefined,now=Date.now(),session=currentWatchlistSession(now)):WatchlistExtended|undefined{
 if(!session)return;
 const quote=quotes?.[session];
 if(!quote||quote.session!==session||!Number.isSafeInteger(quote.time)||quote.time<=0||quote.time*1000>now||now-quote.time*1000>=86_400_000||!/^[+-]?\d+(\.\d+)?%$/.test(quote.change))return;
 const price=Number(quote.price);
 if(!Number.isFinite(price)||price<=0)return;
 const clock=eastern(now),stamp=eastern(quote.time*1000),sameDate=stamp.date===clock.date;
 const {regularEnd,postEnd}=usCashEquitySessionEnds(clock.date);
 const inWindow=session==='pre'?sameDate&&stamp.minute>=240&&stamp.minute<570
  :session==='post'?sameDate&&stamp.minute>=regularEnd&&stamp.minute<postEnd
  :clock.minute>=1200?sameDate&&stamp.minute>=1200
  :sameDate&&stamp.minute<240||stamp.minute>=1200&&Date.parse(clock.date)-Date.parse(stamp.date)===86_400_000;
 if(!inWindow)return;
 return {session,label:labels[session],price:quote.price,change:quote.change};
}
export function watchlistExtendedDisplay(quotes:Parameters<typeof selectWatchlistSession>[0],now:number,session:WatchlistSession|undefined){
 return session?(selectWatchlistSession(quotes,now,session)??{session,label:labels[session]}):undefined;
}
