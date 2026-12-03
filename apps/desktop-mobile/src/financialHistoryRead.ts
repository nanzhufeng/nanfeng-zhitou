import {cashCanonical} from './cashQualityRead';
import {checkedReportedFinancials,type FinancialRead,type FinancialQuery} from './reportedFinancialsRead';
import type {OrdinaryOverviewData} from './ordinaryOverviewRead';
export type FinancialHistory={from:string;three_year_from:string;to:string;points:{period_end:string;gap_before:boolean;result:FinancialRead}[]};
export function checkedFinancialHistory(reply:any,q:FinancialQuery,data:OrdinaryOverviewData):FinancialHistory|null{
 const fail=()=>{throw Error('财报历史与所选口径或时点不一致。')};
 if(cashCanonical(reply?.reported_financials?.query)!==cashCanonical(q))return fail();
 const h=reply.reported_financials.history;
 if(h===undefined)return null; // Archived receipts from versions before independent history.
 if(q.kind==='year_to_date'){if(h!==null)return fail();return null;}
 const before=(years:number)=>{const year=Number(q.period_end.slice(0,4))-years;if(year<1970)return '1970-01-01';const d=`${year}${q.period_end.slice(4)}`;return new Date(d+'T00:00:00Z').toISOString().slice(0,10)===d?d:`${year}-02-28`};
 if(!h||h.from!==before(5)||h.three_year_from!==before(3)||h.to!==q.period_end||!Array.isArray(h.points)||!h.points.length||h.points.length>64)return fail();
 const ends=[...new Set([...data.cash!.snapshots.filter(p=>cashCanonical(p.series)===cashCanonical(q.series)&&p.period.kind===q.kind&&p.period.end>h.from&&p.period.end<=q.period_end&&p.observed_ms<=q.as_of_ms&&p.recorded_ms<=q.known_ms).map(p=>p.period.end),q.period_end])].sort();
 if(h.points.length!==ends.length)return fail();
 for(let i=0;i<h.points.length;i++){const p=h.points[i];if(!p||p.period_end!==ends[i]||typeof p.gap_before!=='boolean')return fail();const query={...q,period_end:p.period_end};checkedReportedFinancials({reported_financials:{query,result:p.result}},query,data);}
 return h;
}
