import type {LedgerResponse} from './Ledger';
import {validDecisionCue} from './SessionNotificationControl';

// Re-read the original journal version and append-only handling, never trust an OS payload as truth.
export async function resolveDecisionNotification(value:unknown,request:(o:Record<string,unknown>)=>Promise<LedgerResponse>,now:()=>number=Date.now):Promise<string|null>{
 if(!validDecisionCue(value))return null;
 const target=value;
 const view=(await request({action:'typed_decision_view'})).typed_decision_view;
 const decision=view?.decisions.find(d=>d.id===target.decision_id);
 if(!decision||view!.decisions.some(d=>d.root===decision.root&&d.version>decision.version)
   ||!['plan','decision'].includes(decision.draft.body.stage)||decision.draft.body.validation_ms!==target.due_ms||target.due_ms>now())return null;
 const response=await request({action:'decision_alert_view'}) as LedgerResponse&{decision_alert_handling?:{id:string;decision_id:string;choice:string;snoozed_until_ms:number|null}[]};
 if(!Array.isArray(response.decision_alert_handling))return null;
 const latest=response.decision_alert_handling.filter(h=>h.decision_id===target.decision_id).at(-1);
 if((latest?.id??target.decision_id)!==target.cycle_id||latest?.choice==='close'||latest?.choice==='acknowledge'||latest?.choice==='snooze'&&(latest.snoozed_until_ms??0)>now())return null;
 return target.decision_id;
}
