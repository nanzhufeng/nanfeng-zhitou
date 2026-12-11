import {buildResearchStudyIndex} from './researchStudyIndex';
import {researchBranch} from './researchPresentation';
import {ResearchPublicationBody} from './ResearchPublicationBody';
import {ResearchPublicationSources} from './ResearchStudySources';
import {OpportunityReportReading,opportunityStatusText} from './OpportunityReportReading';
import {valuationModelNames,type ValuationDisplayCalculation,type ValuationModel} from './valuationCalculationPresentation';
import type {OrdinaryOverviewData} from './ordinaryOverviewRead';

export type SecurityArchivePage='研究'|'估值'|'机会';

export function SecurityArchiveSection({page,data,onOpen,onReload}:{page:SecurityArchivePage;data:OrdinaryOverviewData;onOpen?:()=>void;onReload:()=>void}){
 const {research,valuation,loading}=data;
 const error=page==='研究'?data.researchError:data.valuationError;
 const publications=valuation?.facts.filter(row=>row.kind==='publication').map(row=>row.value)??[];
 const reports=valuation?.reports??[];
 const actions={研究:'进入同证券研究',估值:'查看同证券估值',机会:'查看同证券机会'};
 return <section className="security-overview-card security-archive" aria-label={page}>
  <h2>{{研究:'公开研究',估值:'正式估值',机会:'历史机会观察'}[page]}</h2>
  {loading&&<p role="status">正在读取当前证券资料。</p>}
  {!loading&&error&&<><p role="alert">{error}</p><button type="button" onClick={onReload}>重新核对本机资料</button></>}
  {page==='研究'&&research&&<>
   {!research.facts.length&&<p>尚无已保存研究。</p>}
   {buildResearchStudyIndex(research.facts).studies.map(study=><p key={`${study.thesisId}:${study.branch}`}>{study.title} · {researchBranch(study.branch)}</p>)}
   {research.facts.filter(row=>row.kind==='publication').map(({fact})=><details key={fact.id}>
    <summary>{fact.frozen_candidate.title} · 正式版本 {fact.version}</summary>
    <ResearchPublicationBody publication={fact} showHeading={false}/>
    <ResearchPublicationSources publication={fact} facts={research.facts} fingerprints={research.evidence_fingerprints}/>
   </details>)}
   {research.facts.filter(row=>row.kind==='original'||row.kind==='evidence').map(({kind,fact})=><details key={fact.id}>
    <summary>{kind==='original'?'原文':'证据'} · {fact.title||'未命名'}</summary>
    <p>{fact.canonical_source?.url??fact.canonical_source?.archive??fact.source?.url??fact.source?.archive??'来源未提供'}</p>
   </details>)}
  </>}
  {page==='估值'&&valuation&&<>
   {!publications.length&&<p>尚无正式估值，合理价格与空间未知。</p>}
   {publications.map(version=>{
    const model=version.frozen_candidate?.model as ValuationModel;
    const calculation=version.calculation as ValuationDisplayCalculation|undefined;
    const result=calculation?.status?.status==='computed'?calculation.status.details:null;
    return <details key={version.id}>
     <summary>{valuationModelNames[model]??'模型待核对'} · 正式版本 {version.version}</summary>
     <p>{result?`合理价格区间 ${result.fair_range.join(' – ')} ${result.currency}/股`:'合理价格区间未知。'}</p>
     <p>{version.frozen_candidate?.applicability_reason||'模型适用性依据未提供。'}</p>
    </details>;
   })}
  </>}
  {page==='机会'&&valuation&&<>
   {!reports.length&&<p>尚无已保存机会观察，当前条件未知。</p>}
   {reports.map((report,index)=><details key={report.observation?.id??index}>
    <summary>{opportunityStatusText(report.status)} · 历史观察</summary>
    {report.observation?.id&&report.valuation?.id&&report.thesis?.id
     ?<OpportunityReportReading report={report} research={valuation.research} comparisons={valuation.price_comparisons}/>
     :<p>观察记录的来源或关联版本不完整。</p>}
   </details>)}
  </>}
  {onOpen&&<button type="button" className="security-overview-primary" onClick={onOpen}>{actions[page]}</button>}
 </section>;
}
