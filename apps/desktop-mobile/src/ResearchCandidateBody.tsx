import {researchBranch} from './researchPresentation';
import './research-readable-content.css';
const groups=[['value_drivers','价值驱动'],['assumptions','关键假设'],['risks','风险'],['invalidation_conditions','失效条件'],['catalysts','催化剂'],['monitoring_metrics','监控指标']] as const;
export function ResearchCandidateBody({fact,showHeading=true}:{fact:Record<string,any>;showHeading?:boolean}){
 return <article className="research-candidate-reading"><header>{showHeading&&<h3>{fact.title||'未命名候选'}</h3>}<p className="research-reading-meta">候选 · {researchBranch(fact.branch)}{fact.time_horizon&&<> · {fact.time_horizon}</>}</p></header><p className="research-reading-text">{fact.body||'此候选未提供正文。'}</p><div className="research-reading-groups">{groups.map(([key,label])=><section key={key}><h4>{label}</h4>{Array.isArray(fact[key])&&fact[key].length?<ul>{fact[key].map((item:string,i:number)=><li key={i}>{item}</li>)}</ul>:<p className="research-reading-meta">未提供</p>}</section>)}</div></article>;
}
