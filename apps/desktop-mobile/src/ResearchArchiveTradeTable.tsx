import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import {useEffect,useRef,useState,type ChangeEvent} from 'react';
import type {ResearchView} from './ResearchPanel';
import type {LedgerResponse} from './Ledger';
import {ArchiveManualRegion,type ManualEvidence,type MissingField,type ManualPage} from './ArchiveManualRegion';
import {isEmptyImage} from './researchImage';
const fields=['reference','symbol','venue','currency','side','quantity','price','fee','tax','trade_utc','settlement_utc','description','gross'];
export type ArchiveMappingRule={id:string;owner:string;source_id:string;institution:string;version:string;columns:string[];saved_by:string;saved_ms:number;seed_original_id:string;seed_original_sha256:string;seed_parser_version:string;seed_preview_fingerprint:string};
function validRule(r:ArchiveMappingRule,owner:string){return !!r&&r.owner===owner&&r.saved_by===owner&&/^[a-f0-9]{64}$/.test(r.id)&&/^[a-f0-9]{32}$/.test(r.seed_original_id)&&/^[a-f0-9]{64}$/.test(r.seed_original_sha256)&&/^[a-f0-9]{64}$/.test(r.seed_preview_fingerprint)&&Number.isSafeInteger(r.saved_ms)&&r.saved_ms>=0&&r.saved_ms<=253402300799999&&[r.source_id,r.institution,r.version,r.seed_parser_version].every(v=>typeof v==='string'&&!!v.trim()&&v.length<=128&&!/[\u0000-\u001f\u007f]/.test(v))&&Array.isArray(r.columns)&&r.columns.length===13&&new Set(r.columns).size===13&&r.columns.every(v=>fields.includes(v));}
function ruleMatches(r:ArchiveMappingRule,t:ArchiveTablePreview['template']){return r.source_id===t.source_id&&r.institution===t.institution&&r.version===t.version&&sameJson(r.columns,t.columns);}
export function ArchiveMappingRuleAudit({rule}:{rule?:ArchiveMappingRule|null}){return rule?<details><WorkspaceDisclosureSummary>本人已保存列规则版本审计</WorkspaceDisclosureSummary><p>模板规则 {rule.id} · 所有者 {rule.owner} · 声明来源 {rule.source_id} · 本人名称 {rule.institution} · 版本 {rule.version}</p><p>保存人 {rule.saved_by} · 时间（UTC）{new Date(rule.saved_ms).toISOString()} · 列顺序 {rule.columns.join(', ')}</p><p>最初样本 {rule.seed_original_id} · 样本SHA-256 {rule.seed_original_sha256} · 样本提取 {rule.seed_parser_version} · 样本预览 {rule.seed_preview_fingerprint}</p><p>最初样本只作规则追溯；当前来源实例的原件、位置、值、理由及核对记录仍以该实例审计为准。</p></details>:null;}
const labels=['原始交易编号','证券代码','市场','币种','买卖方向','数量','成交价','费用','税额','交易时间','交收时间','描述','成交总额'];
type Correction={line:number;field:string;value:string;reason:string};
type FieldSpan={line:number;field:string;byte_start:number;byte_end:number};
type RowRange={line:number;end_line:number};
type OmittedText={line:number;byte_start:number;byte_end:number;raw:string;page:number|null;reason:string};
type OmittedDraft={line:number;start:number;end:number;raw:string;page:number|null;reason:string};
type PageFragment={page:number;byte_start:number;byte_end:number;raw:string;regions:Region[]};
type Region={page?:number|null;original_bounds:number[];processed_bounds:number[]|null;pdf_bounds:number[]|null};
type Cell={field:string;raw:string;value:string;byte_start:number|null;byte_end:number|null;page:number|null;regions:Region[];manual_evidence?:ManualEvidence;page_fragments?:PageFragment[]};
function fragmentKey(line:number,field:string,p:PageFragment){return `${line}:${field}:page:${p.page}:${p.byte_start}:${p.byte_end}`;}
export type ArchiveTablePreview={original_id:string;original_sha256:string;parser_version:string;template:{source_id:string;institution:string;version:string;columns:string[];lines:number[];spans?:FieldSpan[];row_ranges?:RowRange[];missing_fields?:MissingField[];manual_evidence?:ManualEvidence[];omitted_text?:OmittedText[]};corrections:Correction[];rows:{line:number;cells:Cell[];issues:string[]}[];fingerprint:string};
export type ArchiveTableConfirmationAudit={confirmed_by:string;confirmed_ms:number;original_id:string;original_sha256:string;preview_fingerprint:string};
function sameTemplate(a:ArchiveTablePreview['template'],b:ArchiveTablePreview['template']){return a.source_id===b.source_id&&a.institution===b.institution&&a.version===b.version&&a.columns.length===b.columns.length&&a.columns.every((v,i)=>v===b.columns[i])&&a.lines.length===b.lines.length&&a.lines.every((v,i)=>v===b.lines[i])&&sameJson(a.spans??[],b.spans??[])&&sameJson(a.row_ranges??[],b.row_ranges??[])&&sameJson(a.missing_fields??[],b.missing_fields??[])&&sameJson(a.manual_evidence??[],b.manual_evidence??[])&&sameJson(a.omitted_text??[],b.omitted_text??[]);}
function rowRanges(value:string):RowRange[]{
 const rows=value.split(',').map(part=>{if(!/^\s*\d+(?:\s*-\s*\d+)?\s*$/.test(part))throw Error('请填写递增原文行号或连续范围，例如2-4,6-8。');const [line,end=line]=part.split('-').map(Number);return {line,end_line:end}});
 if(!rows.length||rows.length>64||rows.some((r,i)=>!Number.isSafeInteger(r.line)||!Number.isSafeInteger(r.end_line)||r.line<1||r.end_line<r.line||r.end_line-r.line>=64||(i>0&&rows[i-1].end_line>=r.line)))throw Error('成交范围须递增且不重叠，每笔至多64个连续原文行、至多64笔。');return rows;
}
function rowText(text:string,row:RowRange){const source=text.split('\n');if(source[row.end_line-1]===undefined)throw Error('选定范围不在冻结原文中。');return {base:source.slice(0,row.line-1).join('\n').length+(row.line>1?1:0),raw:source.slice(row.line-1,row.end_line).join('\n').replace(/\r$/,'')};}
function sameCorrections(a:Correction[],b:Correction[]){return a.length===b.length&&a.every((c,i)=>c.line===b[i].line&&c.field===b[i].field&&c.value===b[i].value&&c.reason===b[i].reason);}
function sameJson(a:unknown,b:unknown):boolean{if(a===b)return true;if(!a||!b||typeof a!=='object'||typeof b!=='object')return false;if(Array.isArray(a)||Array.isArray(b))return Array.isArray(a)&&Array.isArray(b)&&a.length===b.length&&a.every((v,i)=>sameJson(v,b[i]));const left=a as Record<string,unknown>,right=b as Record<string,unknown>;const keys=Object.keys(left);return keys.length===Object.keys(right).length&&keys.every(k=>Object.hasOwn(right,k)&&sameJson(left[k],right[k]));}
function samePreview(a:ArchiveTablePreview|undefined,b:ArchiveTablePreview){return !!a&&a.original_id===b.original_id&&a.original_sha256===b.original_sha256&&a.parser_version===b.parser_version&&a.fingerprint===b.fingerprint&&sameTemplate(a.template,b.template)&&sameCorrections(a.corrections,b.corrections)&&sameJson(a.rows,b.rows);}
function validAudit(a:ArchiveTableConfirmationAudit|undefined,p:ArchiveTablePreview,owner:string){return !!a&&a.confirmed_by===owner&&a.original_id===p.original_id&&a.original_sha256===p.original_sha256&&a.preview_fingerprint===p.fingerprint&&Number.isSafeInteger(a.confirmed_ms)&&a.confirmed_ms>=0&&a.confirmed_ms<=253402300799999;}
function FieldValue({label,value,multiline,onChange}:{label:string;value:string;multiline:boolean;onChange:(value:string)=>void}){const props={'aria-label':label,value,maxLength:512,onChange:(e:ChangeEvent<HTMLInputElement|HTMLTextAreaElement>)=>onChange(e.target.value)};return multiline?<textarea {...props}/>:<input {...props}/>;}
function CellOrigin({cell}:{cell:Cell}){return cell.byte_start===null?<span style={{color:'#68717c'}}>OCR原文缺失；无UTF-8跨度或OCR词框。{cell.manual_evidence&&<>本人原件区域手工证据：{cell.manual_evidence.page!==null?`原PDF页${cell.manual_evidence.page} · `:''}原图区域 {cell.manual_evidence.original_bounds.join(',')} · 原件SHA-256 {cell.manual_evidence.original_sha256} · 本人值 {cell.manual_evidence.value} · 理由 {cell.manual_evidence.reason}</>}</span>:<span>原文 <span style={{whiteSpace:'pre-wrap'}}>{cell.raw}</span> · UTF-8 [{cell.byte_start}, {cell.byte_end}){cell.page_fragments?.map(p=><span key={p.page}> · 原PDF真页{p.page}片段 <span style={{whiteSpace:'pre-wrap'}}>{p.raw}</span> · UTF-8 [{p.byte_start}, {p.byte_end}){p.regions.map((r,i)=><small key={i}> · 此页原图框 {r.original_bounds.join(',')}{r.processed_bounds?` · 处理框 ${r.processed_bounds.join(',')}`:''}{r.pdf_bounds?` · 原PDF毫点框 ${r.pdf_bounds.join(',')}`:''}</small>)}</span>)}</span>}
export function ArchiveTableSources({preview,audit}:{preview:ArchiveTablePreview;audit?:ArchiveTableConfirmationAudit|null}){
 return <section aria-label="归档表行字段来源">
 <p>稳定声明来源 {preview.template.source_id}</p>{audit&&<p>字段确认人 {audit.confirmed_by} · 确认时间（UTC）{new Date(audit.confirmed_ms).toISOString()}</p>}{preview.template.omitted_text?.map(v=><p key={`${v.line}:${v.byte_start}`}>未作字段原文（行{v.line}）：<span style={{whiteSpace:'pre-wrap'}}>{v.raw}</span> · UTF-8 [{v.byte_start}, {v.byte_end}){v.page!==null?` · PDF页 ${v.page}`:''} · 本人理由：{v.reason}</p>)}
 <p>精确原报告 {preview.original_id} · 原件SHA-256 {preview.original_sha256} · 原提取 {preview.parser_version}</p><p>本人模板 {preview.template.institution} · {preview.template.version}；派生解析 nanfeng-reviewed-archive-trade-table-v1</p>{preview.rows.map(row=>{const end=preview.template.row_ranges?.find(r=>r.line===row.line)?.end_line;return <details key={row.line}><WorkspaceDisclosureSummary>原文行 {row.line}{end&&end!==row.line?`–${end}`:''} · {row.issues.length?'需修正':'字段及金额通过，仍需本人确认'}</WorkspaceDisclosureSummary>{row.issues.map((issue,i)=><p role="alert" key={i}>{issue}</p>)}{row.cells.map(cell=><p key={cell.field}>{labels[fields.indexOf(cell.field)]}：<CellOrigin cell={cell}/> → 核对值 {cell.value}{cell.page!==null?` · PDF页 ${cell.page}`:''}{cell.regions.map((r,i)=><small key={i}> · 原渲染/原图框 {r.original_bounds.join(',')}{r.processed_bounds?` · 处理框 ${r.processed_bounds.join(',')}`:''}{r.pdf_bounds?` · 原PDF毫点框 ${r.pdf_bounds.join(',')}`:''}</small>)}</p>)}</details>})}{preview.corrections.map(c=><p key={c.line+':'+c.field}>本人修正 行{c.line} {labels[fields.indexOf(c.field)]} → {c.value}；理由：{c.reason}</p>)}</section>
}
export function ResearchArchiveTradeTable({view,request,disabled,onDraftChange}:{view:ResearchView;request:(o:Record<string,unknown>)=>Promise<LedgerResponse>;disabled:boolean;onDraftChange?:(dirty:boolean)=>void}){
 const originals=view.facts.filter(f=>f.kind==='original'&&f.fact.scope?.owner===view.scope.owner&&f.fact.scope?.catalog===view.scope.catalog&&f.fact.scope?.entity===view.scope.entity);
 const [id,setId]=useState(''),[sourceId,setSourceId]=useState(''),[institution,setInstitution]=useState(''),[version,setVersion]=useState(''),[lines,setLines]=useState(''),[marked,setMarked]=useState(''),[columns,setColumns]=useState(fields),[corrections,setCorrections]=useState<Correction[]>([]);
 const [preview,setPreview]=useState<ArchiveTablePreview|null>(null),[stale,setStale]=useState(true),[checked,setChecked]=useState<string[]>([]),[busy,setBusy]=useState(false),[error,setError]=useState(''),[saved,setSaved]=useState(''),[uncertain,setUncertain]=useState(false);
 const [savedAudit,setSavedAudit]=useState<ArchiveTableConfirmationAudit|null>(null);
 const [rules,setRules]=useState<ArchiveMappingRule[]>([]),[ruleId,setRuleId]=useState(''),[ruleStatus,setRuleStatus]=useState(''),[templateUncertain,setTemplateUncertain]=useState(false);
 const pendingRule=useRef<ArchiveTablePreview['template']|null>(null);
 const [missing,setMissing]=useState<MissingField[]>([]),[manual,setManual]=useState<ManualEvidence[]>([]);
 const [omitted,setOmitted]=useState<OmittedDraft[]>([]);
 const [regionError,setRegionError]=useState('');
 const generation=useRef(0),alive=useRef(true),inFlight=useRef(false);
 const sourceArea=useRef<HTMLTextAreaElement>(null),selections=useRef<Record<string,{start:number;end:number}>>({});
 useEffect(()=>{alive.current=true;return()=>{alive.current=false;generation.current++}},[]);
 useEffect(()=>{generation.current++;inFlight.current=false;selections.current={};setId('');setSourceId('');setInstitution('');setVersion('');setLines('');setColumns(fields);setMarked('');setPreview(null);setCorrections([]);setChecked([]);setBusy(false);setSaved('');setSavedAudit(null);setUncertain(false);setStale(true);setError('');setRules([]);setRuleId('');setRuleStatus('');setTemplateUncertain(false);pendingRule.current=null;},[view.scope.owner,view.scope.catalog,view.scope.entity]);
 const original=originals.find(f=>f.fact.id===id)?.fact;
 const frozenText=original?String(original.archive_extraction?.text??new TextDecoder().decode(Uint8Array.from(original.document))):'';
 const extraction=original?.archive_extraction;
 const emptyImage=isEmptyImage(extraction);
 const pages:ManualPage[]=extraction?.format==='pdf'?(extraction.pdf_scan?.pages??[]).filter((p:{render_png?:number[]})=>p.render_png?.length).map((p:{number:number;render_png:number[];render_width:number;render_height:number})=>({page:p.number,bytes:p.render_png,width:p.render_width,height:p.render_height})):extraction?.image_ocr&&original?[{page:null,bytes:original.document,width:extraction.image_ocr.width,height:extraction.image_ocr.height}]:[];
 let groupsForMissing:RowRange[]=[];try{groupsForMissing=rowRanges(lines)}catch{}
 useEffect(()=>{setMissing([]);setManual([]);setOmitted([]);setRegionError('')},[id,lines,view.scope.owner,view.scope.catalog,view.scope.entity]);
 useEffect(()=>{onDraftChange?.(Boolean(!saved&&(id||sourceId||institution||version||lines||marked||corrections.length||preview)||uncertain));return()=>onDraftChange?.(false)},[id,sourceId,institution,version,lines,marked,corrections,preview,saved,uncertain,onDraftChange]);
 function edit(){generation.current++;setStale(true);setChecked([]);setSaved('');setSavedAudit(null);setError('');setRuleStatus('')}
 const locked=disabled||busy||uncertain||templateUncertain;
 async function loadRules(){
  if(disabled||busy||inFlight.current||uncertain)return;const ticket=++generation.current;inFlight.current=true;setBusy(true);setError('');
  try{const response=await request({action:'archive_mapping_templates'}) as LedgerResponse&{archive_mapping_templates?:ArchiveMappingRule[]};
   if(!alive.current||ticket!==generation.current)return;const list=response.archive_mapping_templates;
   if(!Array.isArray(list)||list.length>128||list.some(r=>!validRule(r,view.scope.owner))||new Set(list.map(r=>r.id)).size!==list.length||new Set(list.map(r=>JSON.stringify([r.source_id,r.version]))).size!==list.length)throw new Error('模板列表身份或版本回执无法核对。');
   setRules(list);
   if(pendingRule.current){const matched=list.find(r=>r.source_id===pendingRule.current!.source_id&&r.version===pendingRule.current!.version);
    if(matched&&!ruleMatches(matched,pendingRule.current))throw new Error('该模板版本已保存不同列规则；请核对版本。');
    setRuleStatus(matched?'精确回读：本人列规则模板已保存；当前原件仍须逐字段核对。':'精确回读：本版本尚未保存，可以再次明确保存。');setTemplateUncertain(false);pendingRule.current=null;
   }else setRuleStatus(`已读取${list.length}个本人模板版本；原件实例须重新核对。`);
  }catch(e){if(alive.current&&ticket===generation.current)setError(String(e))}finally{if(alive.current&&ticket===generation.current){inFlight.current=false;setBusy(false)}}
 }
 function reuseRule(){if(locked)return;const r=rules.find(v=>v.id===ruleId);if(!r||!validRule(r,view.scope.owner))return;
  edit();selections.current={};setSourceId(r.source_id);setInstitution(r.institution);setVersion(r.version);setColumns([...r.columns]);setLines('');setMarked('');setPreview(null);setCorrections([]);setMissing([]);setManual([]);setOmitted([]);setRegionError('');
  setRuleStatus('已复用列规则；新原件的范围、字段、区域、值和理由须重新建立、预览及核对。');
 }
 async function saveRule(){if(locked||inFlight.current||stale||!preview||preview.rows.some(r=>r.issues.length))return;const p=preview,ticket=++generation.current;inFlight.current=true;setBusy(true);setError('');pendingRule.current=p.template;
  try{const response=await request({action:'archive_mapping_template_save',original_id:p.original_id,template:p.template,corrections:p.corrections,expected_preview:p.fingerprint}) as LedgerResponse&{archive_mapping_template?:ArchiveMappingRule};
   if(!alive.current||ticket!==generation.current)return;const r=response.archive_mapping_template;
   if(!r||!validRule(r,view.scope.owner)||!ruleMatches(r,p.template))throw new Error('模板保存回执无法核对。');
   setRules(current=>[...current.filter(v=>v.id!==r.id),r]);setRuleId(r.id);pendingRule.current=null;setRuleStatus('本人列规则模板已保存，最初样本证据保留；当前原件仍须逐字段核对，尚未保存来源或入账。');
  }catch(e){if(alive.current&&ticket===generation.current){setTemplateUncertain(true);setError(String(e)+' 请读取本人已保存模板精确核对结果，勿重复保存。')}}finally{if(alive.current&&ticket===generation.current){inFlight.current=false;setBusy(false)}}
 }
 function useSelection(field:string){
  if(locked||!sourceArea.current)return;
  const rawOffset=(target:number)=>{let raw=0,display=0;while(display<target&&raw<frozenText.length){if(frozenText[raw]==='\r'&&frozenText[raw+1]==='\n')raw+=2;else raw++;display++;}return raw;};
  const start=rawOffset(sourceArea.current.selectionStart),end=rawOffset(sourceArea.current.selectionEnd);
  const split=(at:number)=>at>0&&at<frozenText.length&&/[\uD800-\uDBFF]/.test(frozenText[at-1])&&/[\uDC00-\uDFFF]/.test(frozenText[at]);
  let groups:RowRange[];try{groups=rowRanges(lines)}catch(e){setError(String(e));return}
  const group=groups.find(r=>{try{const t=rowText(frozenText,r);return start>=t.base&&end<=t.base+t.raw.length}catch{return false}}),line=group?.line;
  if(start===end||split(start)||split(end)||!frozenText.slice(start,end).trim()||!group||line===undefined||(!groups.some(r=>r.end_line>r.line)&&/[\r\n]/.test(frozenText.slice(start,end)))){setError('请在选定成交范围中选择一个完整字段，勿跨行或截断字符；跨行字段须先声明连续范围。');return}
  if(field==='__omitted__'){
   const encoder=new TextEncoder(),a=encoder.encode(frozenText.slice(0,start)).length,b=encoder.encode(frozenText.slice(0,end)).length;
   const page=extraction?.format==='pdf'?extraction.pages?.find((p:{byte_start:number;byte_end:number})=>p.byte_start<=a&&p.byte_end>=b)?.number??null:null;
   if(extraction?.format==='pdf'&&page===null){setError('未作字段原文须完整属于一个冻结PDF真页，请逐页选择。');return}
   if(omitted.length>=256||end-start>4096||omitted.some(v=>v.start<end&&v.end>start)){setError('未作字段原文段超限或重叠，请重新选择。');return}
   edit();setMarked('');setOmitted(current=>[...current,{line,start,end,raw:frozenText.slice(start,end),page,reason:''}].sort((a,b)=>a.line-b.line||a.start-b.start));return;
  }
  edit();selections.current={...selections.current,[`${line}:${field}`]:{start,end}};
  if(missing.length||omitted.length){setMarked('');return}
  if(!groups.every(r=>columns.every(f=>selections.current[`${r.line}:${f}`]))){setMarked('');setError(`已选择行${line} ${labels[fields.indexOf(field)]}；请完成每行13字段后解析。`);return}
  const markedRows:string[]=[];
  for(const group of groups){const n=group.line;let source;try{source=rowText(frozenText,group)}catch(e){setError(String(e));return}const {base,raw}=source;let prior=0;const parts:string[]=[];
   for(const f of columns){const s=selections.current[`${n}:${f}`];if(s.start-base<prior||s.end-base>raw.length||!raw.slice(prior,s.start-base).split('').every(c=>/\s/.test(c))){setError('字段选择顺序重叠或遗漏原文，请重新选择。');setMarked('');return}parts.push(raw.slice(prior,s.end-base));prior=s.end-base;}
   if(raw.slice(prior).trim()){setError('字段选择遗漏行末原文。');setMarked('');return}parts[12]+=raw.slice(prior);markedRows.push(parts.join('|'));
  }setMarked(markedRows.join('\n'));
 }
 async function parse(){
  if(locked||inFlight.current||!original)return;
  if(Object.keys(selections.current).length&&!marked&&!missing.length&&!omitted.length){setError('请先完成全部13字段的原文选择。');return}
  let groups:RowRange[];try{groups=rowRanges(lines)}catch(e){setError(String(e));return}const selected=groups.map(r=>r.line),multiline=groups.some(r=>r.end_line>r.line);
  if(!institution.trim()||!version.trim()||!selected.length||selected.length>64||selected.some((v,i)=>!Number.isSafeInteger(v)||v<1||(i>0&&v<=selected[i-1]))||new Set(columns).size!==13){setError('请填写模板名称、版本及递增原文行号，并确保13列唯一。');return}
  if(!sourceId.trim()){setError('请填写稳定声明来源标识，同一来源跨报告及模板版本沿用。');return}
  if(omitted.some(v=>!v.reason.trim()||v.raw!==frozenText.slice(v.start,v.end)||!groups.some(r=>{const source=rowText(frozenText,r);return r.line===v.line&&v.start>=source.base&&v.end<=source.base+source.raw.length})||columns.some(f=>{const s=selections.current[`${v.line}:${f}`];return s&&s.start<v.end&&s.end>v.start}))){setError('未作字段原文须在当前成交范围内，精确保留原字且不吞并字段；每段填写本人理由。');return}
  const gap=(line:number,start:number,end:number)=>{let at=start;for(const v of omitted.filter(v=>v.line===line&&v.start>=start&&v.end<=end)){if(v.start<at||frozenText.slice(at,v.start).trim())return false;at=v.end;}return !frozenText.slice(at,end).trim()};
  const spans:FieldSpan[]=[];
  if(multiline||missing.length||omitted.length){const encoder=new TextEncoder();for(const group of groups){let text;try{text=rowText(frozenText,group)}catch(e){setError(String(e));return}let prior=text.base;
   for(const field of columns){if(missing.some(m=>m.line===group.line&&m.field===field))continue;const s=selections.current[`${group.line}:${field}`];if(!s||s.start<prior||s.end>text.base+text.raw.length||s.start>=s.end||!gap(group.line,prior,s.start)||frozenText.slice(s.start,s.end).trim()!==frozenText.slice(s.start,s.end)){setError('成交须完整选择13字段或明确声明OCR缺失；所有间隔原文须逐段说明理由，不得重叠或漏字。');return}spans.push({line:group.line,field,byte_start:encoder.encode(frozenText.slice(0,s.start)).length,byte_end:encoder.encode(frozenText.slice(0,s.end)).length});prior=s.end;}
   if(!gap(group.line,prior,text.base+text.raw.length)){setError('字段选择遗漏成交范围末尾原文。');return}
  }}else if(marked){const rows=marked.split('\n'),source=frozenText.split('\n'),encoder=new TextEncoder();if(rows.length!==selected.length){setError('字段划分须与选定原文行逐行对应。');return}
   for(let i=0;i<rows.length;i++){const line=source[selected[i]-1]?.replace(/\r$/,'');const parts=rows[i].split('|');if(line===undefined||parts.length!==13||parts.join('')!==line||parts.some(p=>!p.trim())){setError('请仅在完整原文中插入12个 | 分隔13字段；不得改字、漏字或删除内部空格。');return}let cursor=0;const base=encoder.encode(source.slice(0,selected[i]-1).join('\n')+(selected[i]>1?'\n':'')).length;
    for(let j=0;j<parts.length;j++){const part=parts[j],left=part.length-part.trimStart().length;spans.push({line:selected[i],field:columns[j],byte_start:base+encoder.encode(line.slice(0,cursor+left)).length,byte_end:base+encoder.encode(line.slice(0,cursor+part.trimEnd().length)).length});cursor+=part.length;}
   }
  }
  if(regionError&&manual.length){setError(regionError);return}
  if(manual.some(m=>!m.value.trim()||!m.reason.trim())){setError('已选手工区域须填写本人值及理由。');return}
  const encoder=new TextEncoder(),omittedText=omitted.map(v=>({line:v.line,byte_start:encoder.encode(frozenText.slice(0,v.start)).length,byte_end:encoder.encode(frozenText.slice(0,v.end)).length,raw:v.raw,page:v.page,reason:v.reason}));
  const template={source_id:sourceId.trim(),institution:institution.trim(),version:version.trim(),columns,lines:selected,...(spans.length?{spans}:{}),...(multiline?{row_ranges:groups}:{}),...(missing.length?{missing_fields:missing}:{}),...(manual.length?{manual_evidence:manual}:{}),...(omittedText.length?{omitted_text:omittedText}:{})};const ticket=++generation.current;inFlight.current=true;setBusy(true);setError('');setChecked([]);setStale(true);
  try{const r=await request({action:'archive_trade_table_preview',original_id:id,template,corrections}) as LedgerResponse&{archive_trade_table_preview?:ArchiveTablePreview};
   if(!alive.current||ticket!==generation.current)return;
   const p=r.archive_trade_table_preview;
   if(!p||p.original_id!==id||p.original_sha256!==original.document_sha256||p.parser_version!==(original.archive_extraction?.parser_version??'utf8-original-v1')||!sameTemplate(p.template,template)||!sameCorrections(p.corrections,corrections)||!(/^[a-f0-9]{64}$/.test(p.fingerprint))||p.rows.length!==selected.length||p.rows.some((row,i)=>row.line!==selected[i]||(!row.issues.length&&row.cells.length!==13)||row.cells.length>13||new Set(row.cells.map(c=>c.field)).size!==row.cells.length||row.cells.some(c=>!fields.includes(c.field))))throw new Error('字段预览与当前原件、模板或修正不匹配。');
   setPreview(p);setStale(false);
  }catch(e){if(alive.current&&ticket===generation.current)setError(String(e))}finally{if(alive.current&&ticket===generation.current){inFlight.current=false;setBusy(false)}}
 }
 function correct(line:number,field:string,value:string,reason?:string){edit();setCorrections(current=>{const prior=current.find(c=>c.line===line&&c.field===field);return [...current.filter(c=>c.line!==line||c.field!==field),{line,field,value,reason:reason??prior?.reason??''}].sort((a,b)=>a.line-b.line||a.field.localeCompare(b.field))})}
 const keys=preview?[...preview.rows.flatMap(row=>row.cells.flatMap(cell=>[row.line+':'+cell.field,...(cell.page_fragments??[]).map(p=>fragmentKey(row.line,cell.field,p))])),...(preview.template.omitted_text??[]).map(v=>`${v.line}:omitted:${v.byte_start}:${v.byte_end}`)]:[];
 const ready=Boolean(preview&&!stale&&!preview.rows.some(r=>r.issues.length||r.cells.length!==13)&&keys.length&&checked.length===keys.length&&keys.every(key=>checked.includes(key)));
 async function recover(){if(busy||inFlight.current||disabled||!uncertain||!preview)return;const p=preview,ticket=++generation.current;inFlight.current=true;setBusy(true);setError('');
  try{const r=await request({action:'archive_trade_table_receipt',confirmation:{original_id:p.original_id,original_sha256:p.original_sha256,scope:view.scope,template:p.template,corrections:p.corrections,expected_preview:p.fingerprint,checked}}) as LedgerResponse&{archive_trade_table_preview?:ArchiveTablePreview;archive_trade_table_absent?:boolean;file?:{id:string;raw_sha256:string;parser:string;archive_table?:ArchiveTablePreview;archive_table_confirmation?:ArchiveTableConfirmationAudit}};
   if(!alive.current||ticket!==generation.current)return;
   if(!samePreview(r.archive_trade_table_preview,p))throw new Error('精确候选回读不匹配。');
   if(r.file?.id&&r.file.raw_sha256===p.original_sha256&&r.file.parser==='nanfeng-reviewed-archive-trade-table-v1'&&samePreview(r.file.archive_table,p)&&validAudit(r.file.archive_table_confirmation,p,view.scope.owner)&&r.archive_trade_table_absent===false){setSaved(r.file.id);setSavedAudit(r.file.archive_table_confirmation!);setUncertain(false);setChecked([])}
   else if(!r.file&&r.archive_trade_table_absent===true){setUncertain(false);setError('精确回读确认当前派生来源尚未保存；保留当前字段核对，可再次明确保存。')}
   else throw new Error('来源保存结果仍无法核对。');
  }catch(e){if(alive.current&&ticket===generation.current)setError(String(e))}finally{if(alive.current&&ticket===generation.current){inFlight.current=false;setBusy(false)}}
 }
 async function confirm(){if(locked||inFlight.current||!ready||!preview||!original)return;const p=preview,ticket=++generation.current;inFlight.current=true;setBusy(true);setError('');
  try{const r=await request({action:'archive_trade_table_confirm',confirmation:{original_id:p.original_id,original_sha256:p.original_sha256,scope:view.scope,template:p.template,corrections:p.corrections,expected_preview:p.fingerprint,checked}}) as LedgerResponse&{file?:{id:string;raw_sha256:string;parser:string;archive_table?:ArchiveTablePreview;archive_table_confirmation?:ArchiveTableConfirmationAudit}};
   if(!alive.current||ticket!==generation.current)return;
   if(!r.file?.id||r.file.raw_sha256!==p.original_sha256||r.file.parser!=='nanfeng-reviewed-archive-trade-table-v1'||!samePreview(r.file.archive_table,p)||!validAudit(r.file.archive_table_confirmation,p,view.scope.owner))throw new Error('来源保存回执无法核对。');setSaved(r.file.id);setSavedAudit(r.file.archive_table_confirmation!);setChecked([]);
  }catch(e){if(alive.current&&ticket===generation.current){setUncertain(true);setError(String(e)+' 请到投资终端已保存来源读取结果，勿重复确认。')}}finally{if(alive.current&&ticket===generation.current){inFlight.current=false;setBusy(false)}}
 }
 return <details aria-label="归档成交表字段映射"><WorkspaceDisclosureSummary>归档成交表字段映射与核对</WorkspaceDisclosureSummary><p>使用已保存原文，保留原件；本人命名模板仅是列映射，不代表机构官方适配。每笔13字段、至多64笔；本人可声明连续原文行范围并选择完整字段，每笔至多64个原文行，可跨PDF页。字段自身跨页时保留完整冻结原文及逐真页片段，本人须填写核对值和理由，并逐片段审阅；不自动去换行或拼接。片段须连续覆盖非空真页，页间仅允许冻结空白分隔。非连续字段间的页头或正文须逐段声明“未作字段原文”、填写理由并审阅，原字与真页完整留档；不得静默漏字或将页头猜作字段。跨页缺失字段由本人在成交范围覆盖的可见冻结真页选区，保持两侧已定位字段的页序；不推断缺失字形所在页。不猜测缺列、千分位或金额舍入。</p><label>原报告<select aria-label="表行原报告" value={id} disabled={locked} onChange={e=>{edit();selections.current={};setId(e.target.value);setMarked('');setPreview(null);setCorrections([])}}><option value="">选择精确已归档原件</option>{originals.map(f=><option key={f.fact.id} value={f.fact.id}>{f.fact.id}</option>)}</select></label>
 <label>本人声明来源标识<input aria-label="表行声明来源标识" value={sourceId} maxLength={128} disabled={locked} onChange={e=>{edit();setSourceId(e.target.value)}}/></label><p>同一来源账户跨原件、模板版本沿用此标识；原始交易编号须在该来源账户内唯一，改变证券映射不会生成新交易身份。不同来源分开；此声明未经机构核验，来源变更可能产生近似重复，仍需人工审阅。</p>
 <details><WorkspaceDisclosureSummary>本人列规则模板版本</WorkspaceDisclosureSummary><p>列规则按当前身份加密保存，旧版本不可覆盖；调整列规则时填写新版本。最初样本仅作追溯，不授权其他原件。复用保留当前原报告，清空原件实例的范围、划分、选区、修正及核对。</p>
 <button type="button" disabled={disabled||busy||uncertain} onClick={()=>void loadRules()}>读取本人已保存模板</button><label>已保存本人模板<select aria-label="已保存本人模板" value={ruleId} disabled={locked} onChange={e=>setRuleId(e.target.value)}><option value="">选择来源和版本</option>{rules.map(r=><option key={r.id} value={r.id}>{r.source_id} · {r.institution} · {r.version}</option>)}</select></label>
 <button type="button" disabled={locked||!rules.some(r=>r.id===ruleId)||!original} onClick={reuseRule}>复用所选列规则</button><button type="button" disabled={locked||stale||!preview||preview.rows.some(r=>r.issues.length)} onClick={()=>void saveRule()}>保存本人列规则版本</button>
 <ArchiveMappingRuleAudit rule={rules.find(r=>r.id===ruleId)}/>{ruleStatus&&<p role="status">{ruleStatus}</p>}</details>
 <label>本人模板名称<input aria-label="表行模板名称" value={institution} maxLength={128} disabled={locked} onChange={e=>{edit();setInstitution(e.target.value)}}/></label><label>模板版本<input aria-label="表行模板版本" value={version} maxLength={64} disabled={locked} onChange={e=>{edit();setVersion(e.target.value)}}/></label><label>每笔原文行号或范围（递增，逗号分隔，如2-4,6-8）<input aria-label="表行原文行号" value={lines} disabled={locked} onChange={e=>{edit();selections.current={};setMarked('');setLines(e.target.value)}}/></label>
 {emptyImage&&<p role="status">原图OCR已完成但未识别到文字；原文和词框为空。仅可填写位置1并声明全部13字段缺失，再对照可见原图选区、填写本人值及理由。位置1用于本人声明，不是识别出的原文行；不表示机构证明或原件没有文字。</p>}
 {columns.map((f,i)=><label key={i}>第{i+1}列<select aria-label={`表行第${i+1}列`} value={f} disabled={locked} onChange={e=>{edit();setColumns(current=>current.map((v,j)=>j===i?e.target.value:v))}}>{fields.map((field,j)=><option key={field} value={field}>{labels[j]}</option>)}</select></label>)}
 {original&&<details><WorkspaceDisclosureSummary>冻结原文及行号</WorkspaceDisclosureSummary><pre>{frozenText.split('\n').map((line,i)=>`${i+1}: ${line}`).join('\n')}</pre><textarea aria-label="选择冻结原文字段" ref={sourceArea} value={frozenText} readOnly disabled={locked}/><label>将所选原文用于字段<select aria-label="所选原文字段" value="" disabled={locked} onChange={e=>useSelection(e.target.value)}><option value="">先选择原文，再指定字段</option>{columns.map(f=><option key={f} value={f}>{labels[fields.indexOf(f)]}</option>)}<option value="__omitted__">未作字段原文（须说明理由）</option></select></label>{omitted.map((v,i)=><fieldset key={`${v.line}:${v.start}`} disabled={locked}><legend>未作字段原文 行{v.line} 第{i+1}段</legend><p style={{whiteSpace:'pre-wrap'}}>{v.raw}{v.page!==null?` · PDF页 ${v.page}`:''}</p><label>本人理由<input aria-label={`未作字段原文第${i+1}段理由`} value={v.reason} maxLength={1024} onChange={e=>{edit();setOmitted(current=>current.map((p,j)=>j===i?{...p,reason:e.target.value}:p))}}/></label><button type="button" onClick={()=>{edit();setMarked('');setOmitted(current=>current.filter((_,j)=>j!==i))}}>移除此段声明</button></fieldset>)}</details>}
 {original&&pages.length>0&&groupsForMissing.map(group=><details key={group.line}><WorkspaceDisclosureSummary>行{group.line} OCR缺失字段声明</WorkspaceDisclosureSummary>{columns.map(field=><label key={field}><input type="checkbox" aria-label={`声明缺失行${group.line} ${field}`} disabled={locked} checked={missing.some(m=>m.line===group.line&&m.field===field)} onChange={e=>{edit();delete selections.current[`${group.line}:${field}`];setMarked('');setMissing(current=>e.target.checked?[...current,{line:group.line,field}]:current.filter(m=>m.line!==group.line||m.field!==field));setManual(current=>current.filter(m=>m.line!==group.line||m.field!==field));setCorrections(current=>current.filter(m=>m.line!==group.line||m.field!==field))}}/>{labels[fields.indexOf(field)]} 未识别</label>)}</details>)}
 {original&&<ArchiveManualRegion key={id} pages={pages} sha={original.document_sha256} missing={missing} evidence={manual} disabled={locked} onEdit={edit} onValidity={message=>{setRegionError(message);if(message){edit();setError(message)}}} onChange={e=>{edit();setManual(current=>[...current.filter(m=>m.line!==e.line||m.field!==e.field),e])}}/>}
 <label>本人字段划分（单行可编辑，跨行自动展示）<textarea aria-label="表行字段划分" value={marked} maxLength={200000} readOnly={lines.includes('-')||omitted.length>0} disabled={locked} onChange={e=>{edit();selections.current={};setMarked(e.target.value)}}/></label><p>在冻结原文中选中并指定每笔13个字段；位置自动计算。单行也可复制完整原文，只插入12个 |，保留所有原字及内部空格；跨行须先声明范围，再选择字段。非连续字段的间隔内容逐段选择“未作字段原文”，保留原字、范围及真页，每段填写理由，预览后逐段审阅。字段内换行或OCR错字保留在原文，核对值另附理由修正。任何范围、划分、遗漏原文或理由变更后须重新核对全部字段和遗漏段。</p>
 <button type="button" disabled={locked||!original} onClick={()=>void parse()}>解析并校验当前字段</button>{error&&<p role="alert">{error}</p>}{uncertain&&<button type="button" disabled={busy||disabled} onClick={()=>void recover()}>回读精确派生来源保存结果</button>}
 {preview&&<><ArchiveTableSources preview={preview}/>{stale&&<p role="status">模板或字段已修改，请重新解析；旧确认已撤销。</p>}{preview.rows.map(row=><fieldset key={row.line} disabled={locked}><legend>逐字段核对 原文行{row.line}</legend>{row.cells.map(cell=>{const key=row.line+':'+cell.field,c=corrections.find(c=>c.line===row.line&&c.field===cell.field);return <div key={key}>{cell.byte_start===null?<p style={{color:'#68717c'}}>{labels[fields.indexOf(cell.field)]}：OCR缺失 · 本人核对值 {cell.value||'待补充'}；请在原件区域手工证据中修改值及理由。</p>:<label>{labels[fields.indexOf(cell.field)]} 核对值<FieldValue label={`行${row.line} ${cell.field}核对值`} value={c?.value??cell.value} multiline={/[\r\n]/.test(cell.raw)} onChange={value=>correct(row.line,cell.field,value)}/></label>}{c&&<label>人工修正理由<input aria-label={`行${row.line} ${cell.field}修正理由`} value={c.reason} maxLength={1024} onChange={e=>correct(row.line,cell.field,c.value,e.target.value)}/></label>}<label><input type="checkbox" aria-label={`核对行${row.line} ${cell.field}`} disabled={stale||!!row.issues.length||!!saved} checked={checked.includes(key)} onChange={e=>setChecked(current=>e.target.checked?[...current,key]:current.filter(v=>v!==key))}/>已对照原件核对此字段</label></div>})}</fieldset>)}<button type="button" disabled={locked||!ready||!!saved} onClick={()=>void confirm()}>保存已核对派生来源</button></>}
 {preview?.rows.flatMap(row=>row.cells.flatMap(cell=>(cell.page_fragments??[]).map(p=>{const key=fragmentKey(row.line,cell.field,p);return <label key={key}><input type="checkbox" aria-label={`核对片段行${row.line} ${cell.field} 真页${p.page}`} disabled={locked||stale||!!saved||preview.rows.some(r=>r.issues.length)} checked={checked.includes(key)} onChange={e=>setChecked(current=>e.target.checked?[...current,key]:current.filter(v=>v!==key))}/>已对照原PDF真页{p.page}审阅{labels[fields.indexOf(cell.field)]}片段及本人核对理由：<span style={{whiteSpace:'pre-wrap'}}>{p.raw}</span></label>})))}
 {preview?.template.omitted_text?.map(v=>{const key=`${v.line}:omitted:${v.byte_start}:${v.byte_end}`;return <label key={key}><input type="checkbox" aria-label={`核对遗漏行${v.line} ${v.byte_start}`} disabled={locked||stale||!!saved||preview.rows.some(r=>r.issues.length)} checked={checked.includes(key)} onChange={e=>setChecked(current=>e.target.checked?[...current,key]:current.filter(v=>v!==key))}/>已对照原件审阅未作字段原文及理由：{v.raw}</label>})}
 {saved&&<p role="status">派生来源 {saved} 已保存，尚未入账。请在投资终端“已保存来源”打开此记录，完成账户/证券映射、重复审阅和逐行明确确认。</p>}
 {savedAudit&&<p>字段确认人 {savedAudit.confirmed_by} · 确认时间（UTC）{new Date(savedAudit.confirmed_ms).toISOString()}</p>}
 </details>
}
