import {sumStatementAmounts} from './brokerStatement';
export type PrincipalHistory={start_date:string;through_date?:string;opening:string;flows:{date:string;amount:string}[]};
const date=(s:unknown):s is string=>typeof s==='string'&&/^\d{4}-\d{2}-\d{2}$/.test(s)&&Number.isFinite(Date.parse(s+'T00:00:00Z'))&&new Date(s+'T00:00:00Z').toISOString().slice(0,10)===s;
/** Input consistency only; investment performance remains owned by Rust. */
export function validatePrincipalHistory(h:PrincipalHistory,asOf:string,principal?:string){
 const money=(v:unknown):v is string=>typeof v==='string'&&/^-?\d{1,14}(?:\.\d{1,8})?$/.test(v);
 if(!h||!date(h.start_date)||!date(asOf)||h.start_date>asOf||!money(h.opening)||Number(h.opening)<=0||!Array.isArray(h.flows)||h.flows.length>2000||h.through_date!==undefined&&(!date(h.through_date)||h.through_date<h.start_date||h.through_date>new Date().toISOString().slice(0,10)))throw Error('请核对本金起点、金额及明细覆盖日期。');
 let previous=h.start_date;for(const f of h.flows){if(!date(f.date)||f.date<=h.start_date||f.date<previous||f.date>(h.through_date??asOf)||!money(f.amount))throw Error('请按日期填写每笔本金投入或取出。');previous=f.date;}
 if(asOf<=(h.through_date??asOf)&&(!principal||!money(principal)||!/^0(?:\.0+)?$/.test(sumStatementAmounts([h.opening,...h.flows.filter(f=>f.date<=asOf).map(f=>f.amount),'-'+principal]))))throw Error('本金起点及逐笔投入与已确认本金合计不一致。');
}
