import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import {ResearchDocumentBody} from './ResearchDocumentPreview';
import type {ResearchView} from './ResearchPanel';
const groups=[['value_drivers','价值驱动'],['assumptions','关键假设'],['risks','风险'],['invalidation_conditions','失效条件'],['catalysts','催化剂'],['monitoring_metrics','监控指标']] as const;
const text=(value:unknown,fallback:string)=>typeof value==='string'&&value.trim()?value:fallback;
export function ResearchFactReview({raw,view,title="待保存内容"}:{raw:string;view:ResearchView;title?:string}){
 if(!raw)return <p className="research-fact-review-empty">完成原文、证据或候选输入后，准备待保存内容。</p>;
 let payload:{kind:string;fact:Record<string,any>};
 try{payload=JSON.parse(raw);if(!['original','evidence','candidate'].includes(payload.kind)||!payload.fact||typeof payload.fact!=='object')throw Error();}
 catch{return <p role="alert">待保存内容无法核对，请重新准备。</p>;}
 const fact=payload.fact;
 return <section className="research-fact-review" aria-label={title==='待保存内容'?'研究待保存内容':title}><h3>{title}</h3>
  {payload.kind!=='candidate'?<ResearchDocumentBody reading kind={payload.kind} fact={fact}/>:<>
   <h4>{text(fact.title,'未填写标题')}</h4><p className="research-reading-text">{text(fact.body,'未填写正文')}</p><p>研究时间范围：{text(fact.time_horizon,'未填写')}</p>
   <div className="research-reading-groups">{groups.map(([field,label])=><div key={field}><h4>{label}</h4>{Array.isArray(fact[field])&&fact[field].length?<ul>{fact[field].map((value:unknown,index:number)=><li key={index}>{typeof value==='string'?value:'内容待核对'}</li>)}</ul>:<p>未填写</p>}</div>)}</div>
   <h4>关联证据</h4>{Array.isArray(fact.evidence)?fact.evidence.map((link:any,index:number)=>{
    const id=link?.anchor?.evidence_id,record=view.facts.find(row=>row.kind==='evidence'&&row.fact.id===id);
    const matches=record&&view.evidence_fingerprints?.[id]===link?.anchor?.fingerprint;
    const stance=link?.stance==='support'?'支持':link?.stance==='counter'?'反证':link?.stance==='neutral'?'中性':'立场待核对';
    return <details key={index}><WorkspaceDisclosureSummary>{stance} · {record?.fact.title||'原证据待核对'}</WorkspaceDisclosureSummary>{matches?<ResearchDocumentBody reading kind="evidence" fact={record.fact}/>:<p>引用证据版本与当前资料不一致，请重读后重新准备。</p>}</details>;
   }):<p>尚未提供关联证据。</p>}
  </>}
 </section>;
}
