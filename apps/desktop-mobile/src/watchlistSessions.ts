import type {PublicSessionQuote} from './publicMarket';
export type WatchlistSession = 'pre' | 'post' | 'overnight';
export type WatchlistSessionQuote = Omit<PublicSessionQuote,'session'> & {session:WatchlistSession};
export type WatchlistExtended = {session:WatchlistSession;label:string;change:string};
const labels = {pre:'盘前',post:'盘后',overnight:'夜盘'};
function eastern(now:number){
 const parts=Object.fromEntries(new Intl.DateTimeFormat('en-US',{timeZone:'America/New_York',year:'numeric',month:'2-digit',day:'2-digit',weekday:'short',hour:'2-digit',minute:'2-digit',hourCycle:'h23'}).formatToParts(now).map(p=>[p.type,p.value]));
 return {date:`${parts.year}-${parts.month}-${parts.day}`,day:parts.weekday,minute:Number(parts.hour)*60+Number(parts.minute)};
}
export function selectWatchlistSession(quotes:Partial<Record<WatchlistSession,WatchlistSessionQuote>>|undefined,now=Date.now()):WatchlistExtended{
 const clock=eastern(now),closed=clock.day==='Sat'||clock.day==='Sun'&&clock.minute<1200||clock.day==='Fri'&&clock.minute>=1200;
 const session:WatchlistSession=closed?'post':clock.minute<240||clock.minute>=1200?'overnight':clock.minute<960?'pre':'post';
 const quote=quotes?.[session],stamp=quote?.time?eastern(quote.time*1000):null;
 // Regular trading retains today's premarket comparison. Never relabel an
 // after-hours quote as overnight or carry yesterday's premarket into today.
 const valid=quote?.session===session&&Number.isFinite(quote.time)&&quote.time*1000<=now+300000&&now-quote.time*1000<=4*86400000
  &&(closed||stamp?.date===clock.date||session==='overnight'&&clock.minute<240&&now-quote.time*1000<=8*3600000)
  &&/^[+-]?\d+(\.\d+)?%$/.test(quote.change);
 return {session,label:labels[session],change:valid?quote!.change:'—'};
}
