type Data=Record<string,any>;
export type CandidateAnchor={evidence_id:string;fingerprint:string};
export type CandidateContent={kind:'evidence_summary';summary:string}|{kind:'analysis';thesis:string;counter_arguments:string[];invalidation_conditions:string[]}|{kind:'review';agreements:string[];disputes:string[];omitted_risks:string[];number_corrections:string[];confidence_explanation:string};
export type ReadableStageCandidate={id:string;attemptId:string;completionId:string;validatedMs:number;inputFingerprint:string;content:CandidateContent;citations:CandidateAnchor[];numericClaims:{value:string;unit:string;citation:CandidateAnchor;source_excerpt:string}[]};
const object=(value:unknown):value is Data=>value!==null&&typeof value==='object'&&!Array.isArray(value);
const id=(value:unknown)=>typeof value==='string'&&/^[0-9a-f]{32}$/.test(value);
const fingerprint=(value:unknown)=>typeof value==='string'&&/^[0-9a-f]{64}$/.test(value);
const strings=(value:unknown):value is string[]=>Array.isArray(value)&&value.every(item=>typeof item==='string');
const fields=(value:Data,keys:string[])=>Object.keys(value).length===keys.length&&keys.every(key=>Object.hasOwn(value,key));
function required(condition:unknown):asserts condition {if(!condition)throw Error('阶段候选的引用或字段无法核实，未展示正文。');}
function provider(value:unknown){required(object(value)&&typeof value.provider==='string'&&(value.endpoint===null||typeof value.endpoint==='string')&&(value.model_id===null||typeof value.model_id==='string')&&['configured','unconfigured','unverified_placeholder'].includes(value.verification));return [value.provider,value.endpoint,value.model_id,value.verification];}
function candidate(value:unknown,inputs:unknown){
 required(object(value)&&fields(value,['schema_version','citations','numeric_claims','content'])&&value.schema_version==='provider-candidate-v1'&&Array.isArray(value.citations)&&Array.isArray(value.numeric_claims)&&Array.isArray(inputs));
 const anchor=(raw:unknown):CandidateAnchor=>{required(object(raw)&&fields(raw,['evidence_id','fingerprint'])&&id(raw.evidence_id)&&fingerprint(raw.fingerprint)&&inputs.some(input=>object(input)&&object(input.anchor)&&input.anchor.evidence_id===raw.evidence_id&&input.anchor.fingerprint===raw.fingerprint));return {evidence_id:raw.evidence_id,fingerprint:raw.fingerprint};};
 const citations=value.citations.map(anchor);required(new Set(citations.map(item=>item.evidence_id+':'+item.fingerprint)).size===citations.length);
 const numericClaims=value.numeric_claims.map((claim:unknown)=>{required(object(claim)&&fields(claim,['value','unit','citation','source_excerpt'])&&typeof claim.value==='string'&&/^-?\d+(?:\.\d+)?$/.test(claim.value)&&typeof claim.unit==='string'&&typeof claim.source_excerpt==='string');const citation=anchor(claim.citation);required(citations.some(item=>item.evidence_id===citation.evidence_id&&item.fingerprint===citation.fingerprint));return {value:claim.value,unit:claim.unit,citation,source_excerpt:claim.source_excerpt};});
 const c=value.content;required(object(c));let content:CandidateContent;
 if(c.kind==='evidence_summary'){required(fields(c,['kind','summary'])&&typeof c.summary==='string');content={kind:c.kind,summary:c.summary};}
 else if(c.kind==='analysis'){required(fields(c,['kind','thesis','counter_arguments','invalidation_conditions'])&&typeof c.thesis==='string'&&strings(c.counter_arguments)&&strings(c.invalidation_conditions));content={kind:c.kind,thesis:c.thesis,counter_arguments:c.counter_arguments,invalidation_conditions:c.invalidation_conditions};}
 else {required(c.kind==='review'&&fields(c,['kind','agreements','disputes','omitted_risks','number_corrections','confidence_explanation'])&&strings(c.agreements)&&strings(c.disputes)&&strings(c.omitted_risks)&&strings(c.number_corrections)&&typeof c.confidence_explanation==='string');content={kind:c.kind,agreements:c.agreements,disputes:c.disputes,omitted_risks:c.omitted_risks,number_corrections:c.number_corrections,confidence_explanation:c.confidence_explanation};}
 return {content,citations,numericClaims};
}
/** Reads only the completion pinned to this task, stage, attempt and frozen inputs. */
export function readStageCandidate(report:unknown,stage:unknown):ReadableStageCandidate|null{
 required(object(report)&&object(stage));if(stage.completed===null||stage.completed===undefined)return null;
 const r=stage.completed,t=report.task;
 required(report.version==='local-ai-judgment-chain-v1'&&object(t)&&id(t.id)&&Array.isArray(t.bindings)&&fingerprint(report.input_fingerprint)&&Number.isSafeInteger(stage.index)&&stage.index>=0&&id(stage.stage_id)&&Array.isArray(stage.attempts)&&Array.isArray(report.completed_stages)&&Array.isArray(report.stages)&&report.stages.filter((item:any)=>object(item)&&item.stage_id===stage.stage_id).length===1&&object(r));
 required(id(r.id)&&r.task_id===t.id&&r.stage_index===stage.index&&id(r.attempt_id)&&id(r.completion_id)&&r.candidate_only===true&&fingerprint(r.input_fingerprint)&&Number.isSafeInteger(r.validated_ms)&&r.validated_ms>=0);
 const attempts=stage.attempts.filter((a:any)=>object(a)&&a.id===r.attempt_id),bindings=t.bindings.filter((b:any)=>object(b)&&b.stage_id===stage.stage_id),completions=report.completed_stages.filter((c:any)=>object(c)&&c.id===r.id);
 required(attempts.length===1&&bindings.length===1&&completions.length===1);
 // The report fingerprint covers the current full history; stage results pin
 // their own original attempt, before subsequent completions and reviews.
 const a=attempts[0],saved=completions[0];required(a.task_id===t.id&&a.stage_id===stage.stage_id&&a.stage_index===stage.index&&a.input_fingerprint===r.input_fingerprint&&JSON.stringify(provider(a.provider))===JSON.stringify(provider(stage.provider))&&JSON.stringify(provider(bindings[0].provider))===JSON.stringify(provider(stage.provider)));
 required(['id','task_id','stage_index','attempt_id','completion_id','candidate_only','input_fingerprint','validated_ms'].every(key=>saved[key]===r[key]));
 const body=candidate(r.candidate,t.inputs);required(JSON.stringify(body)===JSON.stringify(candidate(saved.candidate,t.inputs)));
 return {id:r.id,attemptId:r.attempt_id,completionId:r.completion_id,validatedMs:r.validated_ms,inputFingerprint:r.input_fingerprint,...body};
}
