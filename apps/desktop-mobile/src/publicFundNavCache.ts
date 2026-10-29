import {parseFundNav,type FundNavHistory} from './fundSnapshot';
const prefix='nanfeng.public-fund-nav.v1:';
// Public publisher responses only. No holdings, balances, owners, grants or images.
export function readPublicFundNav(code:string):FundNavHistory|undefined {
 if(!/^\d{6}$/.test(code))return;
 try{const raw=localStorage.getItem(prefix+code);if(!raw||raw.length>1048800)return;const record=JSON.parse(raw);if(typeof record.body!=='string'||!Number.isSafeInteger(record.fetchedMs)||record.fetchedMs>Date.now()+60000)return;return parseFundNav(record.body,code,record.fetchedMs)}catch{return undefined}
}
export function savePublicFundNav(code:string,response:{body:string;fetchedMs:number}) {try{if(response.body.length<=1048576)localStorage.setItem(prefix+code,JSON.stringify(response))}catch{/* Cache quota does not discard the displayed data. */}}
