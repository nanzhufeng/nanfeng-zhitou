import {marketEpoch,marketStamp,type PublicQuote,type PublicSessions} from './publicMarket.ts';

/** A fetch is not a trade. Select by observed exchange time and retain both bases. */
export function selectPublicQuote(quote:PublicQuote,sessions:PublicSessions={},now=Date.now()):PublicQuote{
 const regular=quote.regular??quote,stamp=regular.time.replace(/\D/g,''),regularTime=stamp.length===14?marketEpoch(stamp.slice(0,8),stamp.slice(8),true):NaN;
 const candidates=Object.values(sessions).filter(q=>Number.isFinite(q.time)&&q.time>regularTime&&q.time*1000<=now+300000&&now-q.time*1000<=4*86400000&&Number(q.price)>0&&q.referencePrice&&Number(q.referencePrice)>0);
 const latest=candidates.sort((a,b)=>b.time-a.time)[0];
 if(!latest)return {...regular,session:'regular',sessions};
 // Postmarket's segment comparison uses today's close; its full trading-day
 // comparison still uses the previous close. Premarket/overnight start a new day.
 const reference=latest.session==='post'?regular.previousClose:latest.referencePrice;
 const change=reference&&Number(reference)>0?(Number(latest.price)-Number(reference))/Number(reference)*100:undefined;
 return {...regular,regular,sessions,session:latest.session,sessionChange:latest.change,price:latest.price,time:marketStamp(latest.time,true),source:latest.source,fetchedMs:latest.fetchedMs??regular.fetchedMs,previousClose:reference,change:change===undefined?'':(change>0?'+':'')+change.toFixed(2)+'%',direction:change!==undefined&&change<0?'down':'up'};
}

export function quoteOnCurrentMarketDate(quote:PublicQuote,us:boolean,now:number){
 return quote.time.replace(/\D/g,'').slice(0,8)===marketStamp(now/1000,us).slice(0,8);
}

export function quoteSessionLabel(session:PublicQuote['session']){
 return session==='pre'?'盘前':session==='post'?'盘后':session==='overnight'?'夜盘':'常规盘';
}
