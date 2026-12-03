import type {PublicSessionQuote} from './publicMarket';
export type WatchlistSession = 'pre' | 'post' | 'overnight';
export type WatchlistSessionQuote = Omit<PublicSessionQuote,'session'> & {session:WatchlistSession};
export type WatchlistExtended = {session:WatchlistSession;label:string;change:string};
const labels = {pre:'盘前',post:'盘后',overnight:'夜盘'};
function eastern(now:number){
 const parts=Object.fromEntries(new Intl.DateTimeFormat('en-US',{timeZone:'America/New_York',year:'numeric',month:'2-digit',day:'2-digit',weekday:'short',hour:'2-digit',minute:'2-digit',hourCycle:'h23'}).formatToParts(now).map(p=>[p.type,p.value]));
 return {date:`${parts.year}-${parts.month}-${parts.day}`,day:parts.weekday,minute:Number(parts.hour)*60+Number(parts.minute)};
}
// One US-market phase for the current clock, shared by every security.
// Regular trading and closed hours keep the existing normal quote presentation.
export function currentWatchlistSession(now=Date.now()):WatchlistSession|undefined{
 const clock=eastern(now);
 if(clock.day==='Sat'||clock.day==='Sun'&&clock.minute<1200||clock.day==='Fri'&&clock.minute>=1200)return;
 if(clock.minute<240||clock.minute>=1200)return 'overnight';
 if(clock.minute<570)return 'pre';
 if(clock.minute<960)return;
 return 'post';
}
export function selectWatchlistSession(quotes:Partial<Record<WatchlistSession,WatchlistSessionQuote>>|undefined,now=Date.now()):WatchlistExtended|undefined{
 const session=currentWatchlistSession(now);if(!session)return;
 const quote=quotes?.[session];
 if(!quote||quote.session!==session||!Number.isFinite(quote.time)||quote.time*1000>now+300000||!/^[+-]?\d+(\.\d+)?%$/.test(quote.change))return;
 const clock=eastern(now),stamp=eastern(quote.time*1000),sameDate=stamp.date===clock.date;
 const inWindow=session==='pre'?sameDate&&stamp.minute>=240&&stamp.minute<=570
  :session==='post'?sameDate&&stamp.minute>=960&&stamp.minute<=1200
  :clock.minute>=1200?sameDate&&stamp.minute>=1200
  :sameDate&&stamp.minute<240||!sameDate&&stamp.minute>=1200&&now-quote.time*1000<=8*3600000;
 if(!inWindow)return;
 return {session,label:labels[session],change:quote.change};
}
