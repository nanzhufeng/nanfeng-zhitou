import {useRef} from 'react';
import {useMobileBack} from './mobileBack';
import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {researchTime} from './researchPresentation';
import {readStageCandidate,type CandidateContent} from './aiStageCandidateRead';
import './ai-stage-candidate.css';
function TextList({title,items}:{title:string;items:string[]}){return <section><h5>{title}</h5>{items.length?<ul>{items.map((text,index)=><li key={index}>{text}</li>)}</ul>:<p>未提供</p>}</section>}
function Content({content}:{content:CandidateContent}){
 if(content.kind==='evidence_summary')return <section><h5>资料摘要</h5><p>{content.summary||'未提供'}</p></section>;
 if(content.kind==='analysis')return <><section><h5>分析观点</h5><p>{content.thesis||'未提供'}</p></section><TextList title="反方观点" items={content.counter_arguments}/><TextList title="失效条件" items={content.invalidation_conditions}/></>;
 return <><TextList title="一致意见" items={content.agreements}/><TextList title="分歧" items={content.disputes}/><TextList title="遗漏风险" items={content.omitted_risks}/><TextList title="数字修正" items={content.number_corrections}/><section><h5>置信说明</h5><p>{content.confidence_explanation||'未提供'}</p></section></>;
}
export function AiStageCandidate({report,stage,active,backPriority=55}:{report:unknown;stage:unknown;active:boolean;backPriority?:number}){
 const root=useRef<HTMLDetailsElement>(null),origin=useRef<{scroll:number}|null>(null);
 useMobileBack(active,()=>{const element=root.current;if(!element)return;element.open=false;const main=element.closest('.investment-main');if(main&&origin.current)main.scrollTop=origin.current.scroll;element.querySelector<HTMLElement>(':scope > summary')?.focus({preventScroll:true});},backPriority,()=>Boolean(root.current?.open&&root.current.checkVisibility({visibilityProperty:true})));
 let candidate;try{candidate=readStageCandidate(report,stage);}catch{return <p className="ai-stage-candidate-error" role="alert">阶段候选的引用或字段无法核实，未展示正文。</p>}
 if(!candidate)return null;
 return <details ref={root} className="ai-task-candidate" aria-label="阶段候选" onClickCapture={event=>{const element=root.current;if(element&&!element.open&&(event.target as Element).closest?.('summary')===element.firstElementChild)origin.current={scroll:element.closest('.investment-main')?.scrollTop??0};}} onToggle={event=>{if(event.currentTarget.open&&!origin.current)origin.current={scroll:event.currentTarget.closest('.investment-main')?.scrollTop??0};}}>
  <WorkspaceDisclosureSummary>阶段候选</WorkspaceDisclosureSummary><div className="ai-task-candidate-body"><p className="ai-task-candidate-note">阶段输出仍是候选；正式记录须另行确认。</p><WorkspaceRecordFields rows={[["归档时间",researchTime(candidate.validatedMs)],["引用资料",`${candidate.citations.length} 项`]]}/><Content content={candidate.content}/>
   {candidate.numericClaims.length>0&&<section><h5>数值主张</h5>{candidate.numericClaims.map((claim,index)=><WorkspaceRecordFields key={index} rows={[["数值",claim.value],["单位",claim.unit],["原文摘录",claim.source_excerpt]]}/>)}</section>}
   <details className="ai-candidate-provenance"><WorkspaceDisclosureSummary>引用与归档标识</WorkspaceDisclosureSummary><WorkspaceRecordFields rows={[["候选标识",candidate.id],["尝试标识",candidate.attemptId],["完成标识",candidate.completionId],["输入指纹",candidate.inputFingerprint]]}/>{candidate.citations.map(citation=><WorkspaceRecordFields key={citation.evidence_id+':'+citation.fingerprint} rows={[["证据标识",citation.evidence_id],["来源指纹",citation.fingerprint]]}/>)}</details>
  </div>
 </details>;
}
