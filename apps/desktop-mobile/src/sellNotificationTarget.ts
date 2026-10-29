import type {LedgerResponse} from './Ledger';
import {validSellCue} from './SessionNotificationControl';

export async function resolveSellNotification(value:unknown,request:(o:Record<string,unknown>)=>Promise<LedgerResponse>,now:()=>number=Date.now):Promise<string|null>{
 if(!validSellCue(value))return null;
 const target=value;
 const view=(await request({action:'sell_followup_view'})).sell_followup_view;
 const candidate=view?.candidates.find(c=>c.id===target.candidate_id&&c.plan_id===target.plan_id);
 if(!candidate||candidate.due.months!==target.months||candidate.due.due_ms!==target.due_ms
   ||target.due_ms>now()||candidate.status!=='due'||candidate.report_id!==null
   ||!view!.plan_states.some(s=>s.plan_id===target.plan_id&&s.status==='active'))return null;
 const response=await request({action:'sell_alert_view'}) as LedgerResponse&{sell_alert_handling?:{id:string;candidate_id:string;choice:string;snoozed_until_ms:number|null}[]};
 if(!Array.isArray(response.sell_alert_handling))return null;
 const latest=response.sell_alert_handling.filter(h=>h.candidate_id===target.candidate_id).at(-1);
 if((latest?.id??target.candidate_id)!==target.cycle_id||latest?.choice==='close'||latest?.choice==='acknowledge'||latest?.choice==='snooze'&&(latest.snoozed_until_ms??0)>now())return null;
 return target.candidate_id;
}
