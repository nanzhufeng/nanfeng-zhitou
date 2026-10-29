import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import './valuation-reading.css';
import {ResearchPublicationBody} from './ResearchPublicationBody';
import {ResearchPublicationSources} from './ResearchStudySources';
import type {ResearchIndexFact} from './researchStudyIndex';
type Fact=Record<string,any>;

export function ValuationPublicationSources({publication,research,thesisFingerprints,evidenceFingerprints}:{publication:Fact;research:ResearchIndexFact[];thesisFingerprints?:Record<string,string>;evidenceFingerprints?:Record<string,string>}){
 const candidate=publication.frozen_candidate;
 const sameScope=(fact:Fact)=>['owner','catalog','entity'].every(key=>typeof candidate?.scope?.[key]==='string'&&fact.scope?.[key]===candidate.scope[key]);
 const anchor=candidate?.thesis;
 const thesis=research.find(row=>row.kind==='publication'&&row.fact.id===anchor?.id&&sameScope(row.fact.frozen_candidate??{}))?.fact;
 const verified=thesis&&typeof anchor?.fingerprint==='string'&&/^[0-9a-f]{64}$/.test(anchor.fingerprint)&&thesisFingerprints?.[thesis.id]===anchor.fingerprint;
 const selected:Array<{evidence_id:string;fingerprint:string}>=Array.isArray(candidate?.financial_evidence)?candidate.financial_evidence:[];
 const links=verified&&Array.isArray(thesis.frozen_candidate.evidence)?thesis.frozen_candidate.evidence.filter((link:Fact)=>selected.some(a=>a.evidence_id===link.anchor?.evidence_id&&a.fingerprint===link.anchor?.fingerprint&&/^[0-9a-f]{64}$/.test(a.fingerprint)&&evidenceFingerprints?.[a.evidence_id]===a.fingerprint&&research.some(row=>row.kind==='evidence'&&row.fact.id===a.evidence_id&&row.fact.kind==='public_fact'&&sameScope(row.fact)))):[];
 return <section className="valuation-frozen-sources workspace-form-layout" aria-label={`正式估值引用来源 ${publication.id}`}>
  <h4>本估值冻结的研究与财务事实</h4>
  <p>仅核对本次引用的研究版本；后续研究和财务纠错不替换旧引用。</p><details className="valuation-frozen-reference"><WorkspaceDisclosureSummary>研究版本定位</WorkspaceDisclosureSummary><WorkspaceRecordFields rows={[["研究版本编号",anchor?.id??'未提供'],["冻结指纹",anchor?.fingerprint??'未提供']]}/></details>
  {!verified?<p role="status">正式研究的范围或版本指纹尚未核实，来源正文不可用。</p>:<>
   <ResearchPublicationBody publication={thesis}/>
   {selected.length===0&&<p role="status">本估值未提供可定位的财务事实引用。</p>}
   {selected.filter(a=>!links.some((link:Fact)=>link.anchor.evidence_id===a.evidence_id&&link.anchor.fingerprint===a.fingerprint)).map(a=><p role="status" key={a.evidence_id}>财务证据 {a.evidence_id} 的冻结锚点、公共事实类型、范围或领域指纹未能核对，来源正文不可用。</p>)}
   {links.length>0&&<ResearchPublicationSources publication={{...thesis,frozen_candidate:{...thesis.frozen_candidate,evidence:links}}} facts={research} fingerprints={evidenceFingerprints}/>}
  </>}
 </section>;
}
