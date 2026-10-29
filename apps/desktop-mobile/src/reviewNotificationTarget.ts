import type {LedgerResponse} from './Ledger';
import {validReviewCue} from './SessionNotificationControl';

export async function resolveReviewNotification(value:unknown,request:(o:Record<string,unknown>)=>Promise<LedgerResponse>,now:()=>number=Date.now):Promise<string|null>{
 if(!validReviewCue(value))return null;
 const target=value;
 const view=(await request({action:'investment_review_view'})).investment_review_view;
 const review=view?.history.find(r=>r.id===target.review_id);
 const action=review?.draft.body.actions.find(a=>a.id===target.action_id);
 if(!review||view!.history.some(r=>r.root===review.root&&r.version>review.version)
   ||!action||action.state!=='planned'||action.due_ms!==target.due_ms||target.due_ms>now())return null;
 const response=await request({action:'review_alert_view'}) as LedgerResponse&{review_alert_handling?:{id:string;review_id:string;action_id:string;choice:string;snoozed_until_ms:number|null}[]};
 if(!Array.isArray(response.review_alert_handling))return null;
 const latest=response.review_alert_handling.filter(h=>h.review_id===target.review_id&&h.action_id===target.action_id).at(-1);
 if((latest?.id??target.action_id)!==target.cycle_id||latest?.choice==='close'||latest?.choice==='acknowledge'||latest?.choice==='snooze'&&(latest.snoozed_until_ms??0)>now())return null;
 return target.review_id;
}
