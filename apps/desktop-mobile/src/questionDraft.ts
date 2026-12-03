import type {DraftScope} from './PrivateCandidateCheckpoint';
export type QuestionScope=DraftScope&{question_id:string|null};
export type QuestionInput={body:string;source:string;answer:string;action:string;action_status:string;reason:string;base_id:string;original:Record<string,any>|null};
export type QuestionSnapshot={version:1;input:QuestionInput;pending:Record<string,any>|null};
export type QuestionReceipt={scope:QuestionScope;revision:number;snapshot:QuestionSnapshot|null};
export const exact=(a:any,b:any):boolean=>a===b||Boolean(a&&b&&typeof a==='object'&&typeof b==='object'&&Array.isArray(a)===Array.isArray(b)&&Object.keys(a).length===Object.keys(b).length&&Object.keys(a).every(k=>Object.hasOwn(b,k)&&exact(a[k],b[k])));
const id=(v:any)=>typeof v==='string'&&/^[0-9a-f]{32}$/.test(v);
const keys=(o:any,k:string[])=>o&&typeof o==='object'&&exact(Object.keys(o).sort(),k.sort());
export function validateQuestionScope(s:any):asserts s is QuestionScope{
 if(!keys(s,['owner','catalog','entity','thesis_id','branch','question_id'])||![s.owner,s.catalog,s.entity,s.thesis_id].every(id)||!(s.question_id===null||id(s.question_id))||typeof s.branch!=='string'||!s.branch||s.branch!==s.branch.trim()||new TextEncoder().encode(s.branch).length>64||s.branch.includes('\0'))throw Error('问题草稿范围无法核实。');
}
export function validateQuestionSnapshot(s:any,scope:QuestionScope):asserts s is QuestionSnapshot|null{
 if(s===null)return;validateQuestionScope(scope);const i=s?.input,base={owner:scope.owner,catalog:scope.catalog,entity:scope.entity};
 if(!keys(s,['version','input','pending'])||s.version!==1||!keys(i,['body','source','answer','action','action_status','reason','base_id','original'])||['body','answer','action','reason'].some(k=>typeof i[k]!=='string'||i[k].includes('\0')||new TextEncoder().encode(i[k]).length>16384)||typeof i.source!=='string'||!(i.source===''||id(i.source))||!['none','planned','completed'].includes(i.action_status))throw Error('问题草稿格式无法核实。');
 const question=(q:any)=>keys(q,['id','scope','body','source_fact_id','created_ms'])&&id(q.id)&&exact(q.scope,base)&&typeof q.body==='string'&&q.body.length<=4096&&!q.body.includes('\0')&&(q.source_fact_id===null||id(q.source_fact_id))&&Number.isSafeInteger(q.created_ms)&&q.created_ms>=0&&q.created_ms<=253402300799999;
 if(scope.question_id){if(!question(i.original)||i.original.id!==scope.question_id||i.original.source_fact_id!==(i.source||null)||!id(i.base_id))throw Error('修订草稿原问题不匹配。');}
 else if(i.original!==null||i.base_id!==''||i.answer!==''||i.action!==''||i.reason!==''||i.action_status!=='none')throw Error('新建问题草稿类型不匹配。');
 const p=s.pending;
 if(p!==null){
  if(!p||!id(p.id)||!exact(p.scope,base)||p.body!==i.body.trim()||!Number.isSafeInteger(p.created_ms)||p.created_ms<0||p.created_ms>253402300799999)throw Error('未决问题内容不匹配。');
  if(scope.question_id){if(!keys(p,['id','scope','question_id','previous_id','body','answer','action','action_status','reason','created_ms'])||p.question_id!==scope.question_id||p.previous_id!==i.base_id||p.answer!==i.answer.trim()||p.action!==i.action.trim()||p.action_status!==i.action_status||p.reason!==i.reason.trim())throw Error('未决修订内容不匹配。');}
  else if(!question(p)||p.source_fact_id!==(i.source||null))throw Error('未决问题来源不匹配。');
 }
 if(new TextEncoder().encode(JSON.stringify(s)).length>196608)throw Error('问题草稿过大。');
}
export function ordinaryQuestionDraftRequest(namespace:string){
 const key=`nanfeng.ordinary-question-drafts.v1:${encodeURIComponent(namespace)}`;
 function read(){const raw=window.localStorage.getItem(key);if(raw===null)return {version:1,namespace,clock:0,records:[] as QuestionReceipt[]};if(raw.length>2097152)throw Error('问题草稿存储过大。');const data=JSON.parse(raw);if(!keys(data,['version','namespace','clock','records'])||data.version!==1||data.namespace!==namespace||!Number.isSafeInteger(data.clock)||data.clock<0||!Array.isArray(data.records)||data.records.length>512)throw Error('问题草稿存储无法核实。');const seen=new Set();for(const r of data.records){validateQuestionScope(r.scope);validateQuestionSnapshot(r.snapshot,r.scope);const k=JSON.stringify(r.scope);if(!keys(r,['scope','revision','snapshot'])||!Number.isSafeInteger(r.revision)||r.revision<1||r.revision>data.clock||seen.has(k))throw Error('问题草稿记录无法核实。');seen.add(k);}return data as {version:number;namespace:string;clock:number;records:QuestionReceipt[]};}
 return async(op:Record<string,any>):Promise<QuestionReceipt>=>{
  validateQuestionScope(op.scope);const data=read(),index=data.records.findIndex(r=>exact(r.scope,op.scope)),previous=index<0?{scope:op.scope,revision:0,snapshot:null}:data.records[index];
  if(op.action==='read_question')return structuredClone(previous);
  if(op.action!=='save_question'||op.expected_revision!==previous.revision||data.clock===Number.MAX_SAFE_INTEGER)throw Error('问题草稿版本冲突，请重读。');
  validateQuestionSnapshot(op.snapshot,op.scope);const next={scope:op.scope,revision:++data.clock,snapshot:structuredClone(op.snapshot)};
  if(index<0)data.records.push(next);else data.records[index]=next;
  const raw=JSON.stringify(data);if(data.records.filter(r=>r.snapshot!==null).length>64||data.records.length>512||raw.length>2097152)throw Error('问题草稿存储已满。');window.localStorage.setItem(key,raw);
  const after=read(),receipt=after.records.find(r=>exact(r.scope,op.scope))??{scope:op.scope,revision:after.clock,snapshot:null};if(!exact(receipt,next))throw Error('问题草稿未精确读回。');return structuredClone(receipt);
 };
}
