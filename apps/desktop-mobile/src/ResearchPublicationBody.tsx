import {researchBranch,researchTime} from './researchPresentation';
import './research-readable-content.css';
const groups=[['value_drivers','价值驱动'],['assumptions','关键假设'],['risks','风险'],['invalidation_conditions','失效条件'],['catalysts','催化剂'],['monitoring_metrics','监控指标']] as const;

export function ResearchPublicationBody({publication,showHeading=true}:{publication:Record<string,any>;showHeading?:boolean}){
 const candidate=publication.frozen_candidate;
 return <section aria-label={`正式研究正文 ${publication.id}`}>
  {showHeading&&<h3>{candidate.title} · 正式版本 {publication.version}</h3>}
  <p>{!showHeading&&<>正式版本 {publication.version} · </>}分支 {researchBranch(candidate.branch)} · 研究时间范围 {candidate.time_horizon}</p>
  <p>本人发布 {researchTime(publication.confirmed_ms)} · 发布理由：{publication.reason}</p>
  <p style={{whiteSpace:'pre-wrap',overflowWrap:'anywhere'}}>{candidate.body}</p>
  <div className="research-reading-groups">{groups.map(([key,label])=><section key={key} aria-label={`正式研究${label} ${publication.id}`}><h4>{label}</h4>{Array.isArray(candidate[key])&&candidate[key].length>0?<ul>{candidate[key].map((text:string,index:number)=><li key={index} style={{whiteSpace:'pre-wrap',overflowWrap:'anywhere'}}>{text}</li>)}</ul>:<p>此版本未提供可读取的{label}。</p>}</section>)}</div>
  <small>以上为此正式版本冻结的本人研究内容；后续候选和纠错不覆盖。依据见此版本下方冻结来源，原始事实仍可展开核对。</small>
 </section>;
}
