import type {TypedDecision,TypedDecisionPreview,ExecutionPreview} from "./TypedDecisionPanel";
import type {SellFollowupPreview,SellFollowupView} from "./SellFollowupPanel";

export function sameJournalValue(left:unknown,right:unknown):boolean{
 if(left===right)return true;
 if(!left||!right||typeof left!=="object"||typeof right!=="object")return false;
 if(Array.isArray(left)||Array.isArray(right))return Array.isArray(left)&&Array.isArray(right)&&left.length===right.length&&left.every((v,i)=>sameJournalValue(v,right[i]));
 const a=left as Record<string,unknown>,b=right as Record<string,unknown>;
 const keys=Object.keys(a);return keys.length===Object.keys(b).length&&keys.every(k=>Object.hasOwn(b,k)&&sameJournalValue(a[k],b[k]));
}

export function matchesDecisionSave(preview:TypedDecisionPreview,saved:TypedDecision){
 return Boolean(saved.id)&&saved.author==="human"&&saved.created_ms>=preview.prepared_ms&&sameJournalValue(saved.draft,preview.draft)&&sameJournalValue(saved.sources,preview.sources);
}

export function matchesExecutionSave(preview:ExecutionPreview,saved:{id:string;created_ms:number;preview:ExecutionPreview}){
 return Boolean(saved.id)&&saved.created_ms>=preview.prepared_ms&&sameJournalValue(saved.preview,preview);
}

export function matchingSellFacts(preview:SellFollowupPreview,view:SellFollowupView){
 const p=preview.prepared,v=p.value;
 if(p.kind==="plan")return view.plans.filter(s=>s.created_ms>=preview.prepared_ms&&sameJournalValue(s.draft,p.value.draft)&&sameJournalValue(s.source,p.value.source)&&sameJournalValue(s.dues,p.value.dues));
 if(p.kind==="plan_revision")return view.plans.filter(s=>s.created_ms>=preview.prepared_ms&&s.revision?.parent===p.value.parent&&s.revision.reason===p.value.reason&&sameJournalValue(s.draft,{...p.value.plan.draft,body:p.value.body})&&sameJournalValue(s.source,p.value.plan.source)&&sameJournalValue(s.dues,p.value.dues));
 if(p.kind==="cancel")return view.cancellations.filter(s=>s.created_ms>=preview.prepared_ms&&s.parent===p.value.parent&&s.reason===p.value.reason);
 return view.reports.filter(s=>s.created_ms>=preview.prepared_ms&&sameJournalValue(s.draft,p.value.draft)&&sameJournalValue(s.sources,p.value.sources));
}

export function sellFactById(view:SellFollowupView,id:string){return [...view.plans,...view.cancellations,...view.reports].find(s=>s.id===id)}
