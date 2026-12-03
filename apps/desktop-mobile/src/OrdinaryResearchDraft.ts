import {ordinaryQuestionDraftRequest} from './questionDraft';
import {createContext} from 'react';
import type {DraftScope,DraftSnapshot,DraftReceipt,PrivateDraftClient} from './PrivateCandidateCheckpoint';

// Public ordinary research only. This context is never supplied to identity,
// asset, backup-preview or private research consumers.
export const OrdinaryResearchDraftContext=createContext<PrivateDraftClient|null>(null);
const id=(v:unknown):v is string=>typeof v==='string'&&/^[0-9a-f]{32}$/.test(v);
const fields=['title','body','timeHorizon','valueDrivers','assumptions','risks','invalidationConditions','catalysts','monitoringMetrics'];
const same=(a:any,b:any):boolean=>a===b||Boolean(a&&b&&typeof a==='object'&&typeof b==='object'&&Array.isArray(a)===Array.isArray(b)&&Object.keys(a).length===Object.keys(b).length&&Object.keys(a).every(k=>Object.hasOwn(b,k)&&same(a[k],b[k])));
function scopeValid(v:any):v is DraftScope{return v&&Object.keys(v).sort().join(',')==='branch,catalog,entity,owner,thesis_id'&&[v.owner,v.catalog,v.entity,v.thesis_id].every(id)&&typeof v.branch==='string'&&v.branch===v.branch.trim()&&v.branch.length>0&&new TextEncoder().encode(v.branch).length<=64&&!v.branch.includes('\0');}
function validate(snapshot:any,scope:DraftScope):asserts snapshot is DraftSnapshot|null{
 if(snapshot===null)return;
 if(!snapshot||Object.keys(snapshot).sort().join(',')!=='input,pending_fact,version'||snapshot.version!==1)throw Error('普通候选草稿格式不受支持。');
 const input=snapshot.input;
 if(!input||Object.keys(input).sort().join(',')!==[...fields,'links'].sort().join(',')||fields.some(k=>typeof input[k]!=='string'||input[k].includes('\0')||new TextEncoder().encode(input[k]).length>(k==='body'?32768:8192))||!Array.isArray(input.links)||input.links.length>128||input.links.some((x:any)=>!x||Object.keys(x).sort().join(',')!=='id,stance'||!id(x.id)||!['support','counter','neutral'].includes(x.stance))||new Set(input.links.map((x:any)=>x.id)).size!==input.links.length)throw Error('普通候选输入无法核实。');
 const pending=snapshot.pending_fact;
 if(pending!==null){
  // Only the typed immutable candidate identity is recoverable. Never serialize
  // a preview, confirmation, auth grant, provider token or arbitrary command.
  const f=pending?.fact,allowed=['id','scope','thesis_id','branch','base_publication','title','body','time_horizon','value_drivers','assumptions','risks','invalidation_conditions','catalysts','monitoring_metrics','evidence','author','created_ms'];
  if(!pending||Object.keys(pending).sort().join(',')!=='fact,kind'||pending.kind!=='candidate'||!f||Object.keys(f).sort().join(',')!==allowed.sort().join(',')||!id(f.id)||!same(f.scope,{owner:scope.owner,catalog:scope.catalog,entity:scope.entity})||f.thesis_id!==scope.thesis_id||f.branch!==scope.branch||!f.author||Object.keys(f.author).sort().join(',')!=='kind,user_id'||f.author.kind!=='human'||f.author.user_id!==scope.owner)throw Error('普通候选未决标识范围不匹配。');
  if(!Number.isSafeInteger(f.created_ms)||f.created_ms<0||f.created_ms>253402300799999||!(f.base_publication===null||id(f.base_publication))||['title','body','time_horizon'].some(k=>typeof f[k]!=='string'||f[k].includes('\0'))||['value_drivers','assumptions','risks','invalidation_conditions','catalysts','monitoring_metrics'].some(k=>!Array.isArray(f[k])||f[k].length>256||f[k].some((v:unknown)=>typeof v!=='string'||v.includes('\0')))||!Array.isArray(f.evidence)||f.evidence.length>128||f.evidence.some((e:any)=>!e||Object.keys(e).sort().join(',')!=='anchor,stance'||!['support','counter','neutral'].includes(e.stance)||!e.anchor||Object.keys(e.anchor).sort().join(',')!=='evidence_id,fingerprint'||!id(e.anchor.evidence_id)||typeof e.anchor.fingerprint!=='string'||!/^[0-9a-f]{64}$/.test(e.anchor.fingerprint)))throw Error('普通候选未决内容无法核实。');
  const pairs=[['title','title'],['body','body'],['time_horizon','timeHorizon']];
  const groups=[['value_drivers','valueDrivers'],['assumptions','assumptions'],['risks','risks'],['invalidation_conditions','invalidationConditions'],['catalysts','catalysts'],['monitoring_metrics','monitoringMetrics']];
  const lines=(text:string)=>text.split(/\r?\n/).map(v=>v.trim()).filter(Boolean);
  if(pairs.some(([a,b])=>f[a]!==input[b].trim())||groups.some(([a,b])=>!same(f[a],lines(input[b])))||f.evidence.length!==input.links.length||f.evidence.some((e:any)=>!input.links.some((link:any)=>link.id===e.anchor.evidence_id&&link.stance===e.stance)))throw Error('普通候选未决内容与原输入不一致。');
 }
 if(new TextEncoder().encode(JSON.stringify(snapshot)).length>196608)throw Error('普通候选草稿超过安全范围。');
}
function key(namespace:string){if(!namespace||namespace.length>128||namespace.includes('\0'))throw Error('普通草稿命名空间无效。');return `nanfeng.ordinary-research-drafts.v1:${encodeURIComponent(namespace)}`;}
// Explicitly reviewed JSON remains an existing ordinary input route. Normalize
// that candidate into the same typed editor snapshot, never a second command.
export function ordinaryPendingInput(payload:any,scope:DraftScope):DraftSnapshot['input']{
 const f=payload?.fact;
 if(!f||!['value_drivers','assumptions','risks','invalidation_conditions','catalysts','monitoring_metrics','evidence'].every(k=>Array.isArray(f[k])))throw Error('人工候选JSON无法转换为普通编辑草稿。');
 const input={title:f.title,body:f.body,timeHorizon:f.time_horizon,valueDrivers:f.value_drivers.join('\n'),assumptions:f.assumptions.join('\n'),risks:f.risks.join('\n'),invalidationConditions:f.invalidation_conditions.join('\n'),catalysts:f.catalysts.join('\n'),monitoringMetrics:f.monitoring_metrics.join('\n'),links:f.evidence.map((e:any)=>({id:e?.anchor?.evidence_id,stance:e?.stance}))};
 validate({version:1,input,pending_fact:payload},scope);return input;
}
export function ordinaryResearchDraftClient(namespace:string):PrivateDraftClient{
 const storageKey=key(namespace);
 function read():{clock:number;records:DraftReceipt[]}{
  const raw=window.localStorage.getItem(storageKey);if(raw===null)return {clock:0,records:[]};
  if(new TextEncoder().encode(raw).length>1048576)throw Error('普通草稿存储超过安全范围。');
  const parsed=JSON.parse(raw);
  if(!parsed||Object.keys(parsed).sort().join(',')!=='clock,namespace,records,version'||parsed.version!==1||parsed.namespace!==namespace||!Number.isSafeInteger(parsed.clock)||parsed.clock<0||!Array.isArray(parsed.records)||parsed.records.length>32)throw Error('普通草稿存储范围或版本不匹配。');
  const seen=new Set();for(const r of parsed.records){if(!r||Object.keys(r).sort().join(',')!=='revision,scope,snapshot'||!scopeValid(r.scope)||!Number.isSafeInteger(r.revision)||r.revision<1||r.revision>parsed.clock||r.snapshot===null)throw Error('普通草稿记录无法核实。');const identity=[r.scope.owner,r.scope.catalog,r.scope.entity,r.scope.thesis_id,r.scope.branch].join(':');if(seen.has(identity))throw Error('普通草稿范围重复。');validate(r.snapshot,r.scope);seen.add(identity);}
  return {clock:parsed.clock,records:parsed.records};
 }
 return {scope:`ordinary:${namespace}`,questionRequest:ordinaryQuestionDraftRequest(namespace),list:async()=>read().records.map(r=>({scope:r.scope,revision:r.revision,title:r.snapshot!.input.title,pending:Boolean(r.snapshot!.pending_fact)})),request:async op=>{
  if(!scopeValid(op.scope)||!['read','save'].includes(String(op.action)))throw Error('普通草稿动作或范围无效。');
  const stored=read(),records=stored.records,index=records.findIndex(r=>same(r.scope,op.scope));const previous=index<0?{scope:op.scope,revision:stored.clock,snapshot:null}:records[index];
  if(op.action==='read')return structuredClone(previous);
  if(op.expected_revision!==previous.revision||stored.clock===Number.MAX_SAFE_INTEGER)throw Error('普通草稿版本冲突，请重读原输入。');
  validate(op.snapshot,op.scope);const next={scope:op.scope,revision:stored.clock+1,snapshot:structuredClone(op.snapshot)};
  // A namespace-wide monotonic clock keeps absent scopes versioned. Clearing
  // frees only this confirmed slot; a stale writer cannot resurrect its body.
  if(next.snapshot===null){if(index>=0)records.splice(index,1);}else if(index<0)records.push(next);else records[index]=next;
  if(records.length>32)throw Error('普通草稿数量已达安全上限，请先核对并丢弃旧草稿。');
  const raw=JSON.stringify({version:1,namespace,clock:next.revision,records});if(new TextEncoder().encode(raw).length>1048576)throw Error('普通草稿存储超过安全范围。');
  window.localStorage.setItem(storageKey,raw);
  const after=read(),receipt=after.records.find(r=>same(r.scope,op.scope))??{scope:op.scope,revision:after.clock,snapshot:null};if(!same(receipt,next))throw Error('普通草稿写入后未精确读回。');return structuredClone(receipt);
 }};
}
