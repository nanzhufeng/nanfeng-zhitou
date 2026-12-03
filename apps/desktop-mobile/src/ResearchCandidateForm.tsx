import {WorkspaceFormSection} from './WorkspaceFormSection';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import './research-candidate-form.css';
import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import {useEffect,useRef,useState} from 'react';
import type {OriginalScope} from './researchOriginalDraft';
import {prepareCandidateDraft,type CandidateInput} from './researchCandidateDraft';
import {applyResearchTemplate,researchTemplates} from './researchTemplates';
import {usePrivateCandidateCheckpoint,type CandidateCheckpoint} from './PrivateCandidateCheckpoint';
import {ResearchSelect} from './ResearchSelect';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {researchBranch} from './researchPresentation';
const fields=[['valueDrivers','价值驱动'],['assumptions','关键假设'],['risks','风险'],['invalidationConditions','失效条件'],['catalysts','催化剂'],['monitoringMetrics','监控指标']] as const;
export function ResearchCandidateForm({scope,thesisId,branch,facts,fingerprints,disabled,onPrepared,onEdit,onDraftChange,onCheckpoint,onRecoveredPending,storageKind='private'}:{scope:OriginalScope;thesisId:string;branch:string;facts:{kind:string;fact:Record<string,any>}[];fingerprints?:Record<string,string>;disabled:boolean;onPrepared:(payload:Record<string,unknown>)=>void;onEdit:()=>void;onDraftChange?:(dirty:boolean)=>void;onCheckpoint?:(checkpoint:CandidateCheckpoint|null)=>void;onRecoveredPending?:(fact:Record<string,any>)=>void;storageKind?:'ordinary'|'private'}){
 const [input,setInput]=useState<CandidateInput>({title:'',body:'',timeHorizon:'',valueDrivers:'',assumptions:'',risks:'',invalidationConditions:'',catalysts:'',monitoringMetrics:'',links:[]});
 const [templateKey,setTemplateKey]=useState('');
 const [building,setBuilding]=useState(false),[message,setMessage]=useState('');
 const generation=useRef(0);useEffect(()=>()=>{generation.current++;},[]);
 const checkpoint=usePrivateCandidateCheckpoint({...scope,thesis_id:thesisId,branch},input,restored=>{if(restored.links.some(link=>!facts.some(row=>row.kind==='evidence'&&row.fact.id===link.id)))throw Error('草稿证据已变化，未自动回填。');setInput(restored);},payload=>{if(storageKind==='ordinary'){const f=payload.fact;if(f.base_publication!==null&&!facts.some(row=>row.kind==='publication'&&row.fact.id===f.base_publication&&row.fact.frozen_candidate.thesis_id===thesisId&&row.fact.frozen_candidate.branch===branch))throw Error('原基础正式版本无法核对，未恢复候选。');if(f.evidence.some((e:any)=>!facts.some(row=>row.kind==='evidence'&&row.fact.id===e.anchor.evidence_id)||fingerprints?.[e.anchor.evidence_id]!==e.anchor.fingerprint))throw Error('原候选证据指纹无法核对，未恢复候选。');}onRecoveredPending?.(payload)},storageKind);
 useEffect(()=>{onCheckpoint?.({...checkpoint.checkpoint,discardUncommitted:discard,verifySaved:async()=>{if(building||templateKey)throw Error('研究候选仍在准备或模板选择尚需核对，未切换。');if(!checkpoint.checkpoint.verifySaved)throw Error('普通候选检查点不可核实，未切换。');await checkpoint.checkpoint.verifySaved();}});return()=>onCheckpoint?.(null)},[onCheckpoint,checkpoint.ready,building,templateKey]);
 const dirty=Boolean(templateKey||building||input.links.length||Object.entries(input).some(([key,value])=>key!=='links'&&Boolean(value)));
 useEffect(()=>{onDraftChange?.(dirty)},[dirty,onDraftChange]);
 useEffect(()=>()=>{onDraftChange?.(false)},[onDraftChange]);
 const evidence:Record<string,any>[]=facts.filter(row=>row.kind==='evidence').map(row=>({...row.fact,reference_fingerprint:fingerprints?.[row.fact.id]}));
 const base=facts.filter(row=>row.kind==='publication'&&row.fact.frozen_candidate.thesis_id===thesisId&&row.fact.frozen_candidate.branch===branch).map(row=>row.fact).sort((a,b)=>b.version-a.version)[0];
 function edit(next:CandidateInput){generation.current++;setInput(next);setMessage('');setBuilding(false);onEdit();}
 async function discard(){if(building)throw Error('研究候选仍在准备，未丢弃。');await checkpoint.discard();generation.current++;setInput({title:'',body:'',timeHorizon:'',valueDrivers:'',assumptions:'',risks:'',invalidationConditions:'',catalysts:'',monitoringMetrics:'',links:[]});setTemplateKey('');onEdit();setMessage('已明确丢弃本次普通候选草稿；已保存研究和正式版本保持。');}
 function stance(id:string,value:string){const links=input.links.filter(link=>link.id!==id);if(value)links.push({id,stance:value as CandidateInput['links'][number]['stance']});edit({...input,links});}
 function adoptTemplate(){try{const next=applyResearchTemplate(input,templateKey);edit(next);setMessage('已填入所选公司的监控指标结构；标题、正文、判断与证据立场均未代填。');}catch(error){setMessage(String(error));}}
 async function prepare(){
  const attempt=++generation.current;setBuilding(true);setMessage('');onEdit();
  try{
   const payload=await prepareCandidateDraft(input,{scope,thesisId,branch,basePublication:base?.id??null,evidence},crypto.randomUUID().replaceAll('-',''),Date.now());
   if(attempt===generation.current){onPrepared(payload);setMessage('已生成研究候选待核对内容，尚未保存或发布。请沿下方原授权入口保存；正式版本仍需另行预览并人工确认。');}
  }catch(error){if(attempt===generation.current)setMessage(String(error));}
  finally{if(attempt===generation.current)setBuilding(false);}
 }
 return <details className="research-candidate-form workspace-form-layout" aria-label="本人研究候选录入"><WorkspaceDisclosureSummary>填写本人研究候选与证据立场</WorkspaceDisclosureSummary>
  <p className="research-candidate-context">{base?`基于正式版本 ${base.version}`:'首版候选'} · {researchBranch(branch)}。保存后仍须另行预览并人工确认发布。</p>
  <fieldset aria-label="研究内容与依据" disabled={disabled||building||!checkpoint.ready}>
   <WorkspaceFormSection title="研究内容">
   <label>研究标题<input aria-label="候选研究标题" value={input.title} onChange={e=>edit({...input,title:e.target.value})}/></label>
   <label>研究时间范围<input aria-label="候选研究时间范围" value={input.timeHorizon} onChange={e=>edit({...input,timeHorizon:e.target.value})}/></label>
   <label className="research-candidate-body">研究正文<textarea aria-label="候选研究正文" rows={6} value={input.body} onChange={e=>edit({...input,body:e.target.value})}/></label>
   </WorkspaceFormSection>
   <details className="research-candidate-template" aria-label="可选公司指标模板"><WorkspaceDisclosureSummary>公司指标模板（可选）</WorkspaceDisclosureSummary>
   <WorkspaceFormSection title="指标模板">
   <label>公司指标模板<ResearchSelect label="公司研究指标模板" value={templateKey} disabled={disabled||building||!checkpoint.ready} onValueChange={setTemplateKey}><option value="">不使用模板</option>{researchTemplates.map(template=><option key={template.key} value={template.key}>{template.company}</option>)}</ResearchSelect></label>
   <WorkspaceFormActions><button type="button" disabled={!templateKey||Boolean(input.monitoringMetrics.trim())} onClick={adoptTemplate}>仅填监控指标</button></WorkspaceFormActions>
   <small>模板只提供指标名称，不含数值、多空结论、估值或操作建议；已有本人指标时不会覆盖。</small>
   </WorkspaceFormSection></details>
   <WorkspaceFormSection title="判断与跟踪">
   <small>下列各组均必填，每行一项；不替你补充假设或删除反证。</small>
   {fields.map(([key,label])=><label key={key}>{label}<textarea aria-label={'候选'+label} rows={2} value={input[key]} onChange={e=>edit({...input,[key]:e.target.value})}/></label>)}
   </WorkspaceFormSection>
   <WorkspaceFormSection title="引用证据">
   <p>逐条选择引用立场；默认“不引用”，支持／反证／中性不表示来源已经独立核验。</p>
   {!evidence.length&&<p>请先保存证据，再填写研究候选。</p>}
   {evidence.map(row=><label key={row.id}>{row.title}<ResearchSelect label={'候选证据立场 '+row.id} value={input.links.find(link=>link.id===row.id)?.stance??''} disabled={disabled||building||!checkpoint.ready} onValueChange={value=>stance(row.id,value)}><option value="">不引用</option><option value="support">支持</option><option value="counter">反证</option><option value="neutral">中性</option></ResearchSelect></label>)}
   </WorkspaceFormSection>
   <WorkspaceFormActions><button type="button" disabled={!input.links.length} onClick={()=>void prepare()}>{building?'正在准备研究候选…':'生成研究候选待核对内容'}</button></WorkspaceFormActions>
  </fieldset>
  {storageKind!=='ordinary'&&<details className="research-editing-technical" aria-label="候选研究范围与版本标识"><WorkspaceDisclosureSummary>研究范围与版本标识</WorkspaceDisclosureSummary><WorkspaceRecordFields rows={[["研究标识",thesisId],["分支",branch],["基础正式版本",base?String(base.version):'首版候选'],["正式版本标识",base?.id??'尚无正式版本']]}/></details>}
  {message&&<p role="status">{message}</p>}
  {checkpoint.notice&&<p role="status">{checkpoint.notice}</p>}
  {storageKind==='ordinary'&&!checkpoint.ready&&<button type="button" disabled={building||disabled} onClick={checkpoint.retry}>重读普通候选草稿</button>}
  {storageKind==='ordinary'&&dirty&&checkpoint.ready&&<button type="button" disabled={building||disabled} onClick={()=>void discard().catch(error=>setMessage(String(error)))}>丢弃普通候选草稿</button>}
 </details>;
}
