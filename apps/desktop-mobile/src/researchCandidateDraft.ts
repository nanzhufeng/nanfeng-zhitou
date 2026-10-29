import type {OriginalScope} from './researchOriginalDraft';
export type CandidateInput={title:string;body:string;timeHorizon:string;valueDrivers:string;assumptions:string;risks:string;invalidationConditions:string;catalysts:string;monitoringMetrics:string;links:{id:string;stance:'support'|'counter'|'neutral'}[]};
export type CandidateContext={scope:OriginalScope;thesisId:string;branch:string;basePublication:string|null;evidence:Record<string,any>[]};
export async function prepareCandidateDraft(input:CandidateInput,context:CandidateContext,id:string,now:number):Promise<Record<string,unknown>>{
 input=structuredClone(input);context=structuredClone(context);
 const validId=(value:string)=>/^[0-9a-f]{32}$/.test(value);
 if(![id,context.thesisId,...Object.values(context.scope)].every(validId)||context.basePublication!==null&&!validId(context.basePublication))throw new Error('研究范围或版本标识无效。');
 if(!Number.isSafeInteger(now)||now<0||now>253402300799999)throw new Error('候选创建时点无效。');
 const encoder=new TextEncoder();
 function text(value:string,max:number){const v=value.trim();if(!v||v.includes('\0')||encoder.encode(v).length>max||new TextDecoder('utf-8',{fatal:true,ignoreBOM:true}).decode(encoder.encode(v))!==v)throw new Error('候选必填文本为空、超限或无法无损编码。');return v;}
 function lines(value:string){const values=value.split(/\r\n?|\n/).map(v=>v.trim()).filter(Boolean);if(!values.length||values.length>128)throw new Error('每组研究要点须填写1至128行。');return values.map(v=>text(v,4096));}
 if(!input.links.length||input.links.length>256||new Set(input.links.map(v=>v.id)).size!==input.links.length)throw new Error('请明确选择1至256条不重复证据。');
 const evidence=[];
 for(const link of [...input.links].sort((a,b)=>a.id<b.id?-1:a.id>b.id?1:0)){
  const source=context.evidence.find(e=>e.id===link.id);
  if(!validId(link.id)||!source||source.scope?.owner!==context.scope.owner||source.scope?.catalog!==context.scope.catalog||source.scope?.entity!==context.scope.entity||!Number.isSafeInteger(source.collected_ms)||source.collected_ms<0||source.collected_ms>now||!['support','counter','neutral'].includes(link.stance))throw new Error('所选证据范围、时点或立场无效。');
  // This read receipt is computed from the typed domain fact before IPC serialization.
  // Native still validates the anchor against its current audited facts on save.
  const fingerprint=source.reference_fingerprint;
  if(typeof fingerprint!=='string'||! /^[0-9a-f]{64}$/.test(fingerprint))throw new Error('证据领域指纹回执缺失或无效，请重新读取研究资料。');
  evidence.push({anchor:{evidence_id:link.id,fingerprint},stance:link.stance});
 }
 return {kind:'candidate',fact:{id,scope:context.scope,thesis_id:context.thesisId,branch:text(context.branch,64),base_publication:context.basePublication,title:text(input.title,512),body:text(input.body,32768),time_horizon:text(input.timeHorizon,256),value_drivers:lines(input.valueDrivers),assumptions:lines(input.assumptions),risks:lines(input.risks),invalidation_conditions:lines(input.invalidationConditions),catalysts:lines(input.catalysts),monitoring_metrics:lines(input.monitoringMetrics),evidence,author:{kind:'human',user_id:context.scope.owner},created_ms:now}};
}
