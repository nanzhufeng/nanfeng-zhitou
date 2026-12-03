import {WorkspaceSectionHeading} from './WorkspaceSectionHeading';
import {WorkspaceIcon} from './WorkspaceIcon';
import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import {researchBranch} from './researchPresentation';
import type {Security} from './Ledger';
import type {ResearchStudy} from './researchStudyIndex';
import type {ResearchSourceChoice} from './researchStudyIndex';
import {ResearchSelect} from './ResearchSelect';
import {CompanyName} from './ResearchIndexView';
import './research-detail.css';
import {WorkspaceFormActions} from './WorkspaceFormActions';
type SavedDraft={id:string;branch:string;title:string};
export function ResearchDetailScope({securities,entity,onEntity,studies,selectedStudy,onStudy,drafts,busy,readonly,onNew,query,onQuery,sources,sourceQuery,onSourceQuery,branch,onBranch,onRefresh,canRefresh,pending,onAcceptPending,onCancelPending,sourceTitle,onBack}:{securities:Security[];entity:string;onEntity:(value:string)=>void;studies:ResearchStudy[];selectedStudy:string;onStudy:(value:string)=>void;drafts:SavedDraft[];busy:boolean;readonly:boolean;onNew:()=>void;query:string;onQuery:(value:string)=>void;sources:ResearchSourceChoice[];sourceQuery:string;onSourceQuery:(value:string)=>void;branch:string;onBranch:(value:string)=>void;onRefresh:()=>void;canRefresh:boolean;pending?:{name:string;fromDirectory:boolean}|null;onAcceptPending:()=>void;onCancelPending:()=>void;sourceTitle?:string;onBack?:()=>void}){
 const security=securities.find(item=>item.instrument===entity);
 return <section className="research-detail-scope workspace-form-layout" aria-label="公司研究选择">
  <WorkspaceSectionHeading title="公司研究" onBack={onBack} backLabel="返回研究索引" className="research-scope-heading" actions={<button type="button" aria-label="新建研究" title="新建研究" disabled={busy||readonly||!security} onClick={onNew}><WorkspaceIcon name="plus"/></button>}/>
  {security&&<div className="research-scope-company"><CompanyName name={security.name} symbol={security.symbol}/></div>}
  {pending&&<div className="research-scope-pending" role="status" aria-label={pending.fromDirectory?'公司研究交接':'自选研究交接'}><p>准备读取：{pending.name}</p><WorkspaceFormActions><button type="button" disabled={busy} onClick={onAcceptPending}>{pending.fromDirectory?'读取此公司研究':'读取此自选研究'}</button><button type="button" disabled={busy} onClick={onCancelPending}>留在当前研究</button></WorkspaceFormActions></div>}
  <details className="research-selection-options" key={`${security?.catalog??'none'}:${security?.instrument??'none'}`} open={!security}><WorkspaceDisclosureSummary>切换公司与研究</WorkspaceDisclosureSummary>
  <div className="research-scope-fields">
   <label>公司<ResearchSelect label="研究证券" value={entity} disabled={busy} onValueChange={onEntity}><option value="">请选择公司</option>{securities.map(item=><option key={item.instrument} value={item.instrument}>{item.symbol} · {item.name}</option>)}</ResearchSelect></label>
   <label>研究<ResearchSelect label="已有研究" value={selectedStudy} disabled={busy||!security} onValueChange={onStudy}><option value="">请选择已有研究</option>{studies.map(study=><option key={`${study.thesisId}:${study.branch}`} value={`${study.thesisId}:${study.branch}`}>{study.title} · {researchBranch(study.branch)}</option>)}{drafts.length>0&&<optgroup label="本机未提交草稿">{drafts.map(draft=><option key={`${draft.id}:${draft.branch}`} value={`${draft.id}:${draft.branch}`}>{draft.title||'未命名草稿'} · {researchBranch(draft.branch)}</option>)}</optgroup>}</ResearchSelect></label>
  </div>
  <details className="research-scope-options"><WorkspaceDisclosureSummary>筛选与分支</WorkspaceDisclosureSummary><div><label>研究标题<input aria-label="筛选已有研究" value={query} onChange={event=>onQuery(event.target.value)}/></label><label>原文来源<ResearchSelect label="筛选研究来源" value={sourceQuery} onValueChange={onSourceQuery} disabled={busy||!security||!sources.length&&!sourceQuery}><option value="">全部来源</option>{sourceQuery&&!sources.some(source=>source.key===sourceQuery)&&<option value={sourceQuery} disabled>原来源当前未找到</option>}{sources.map(source=><option key={source.key} value={source.key}>{source.label}</option>)}</ResearchSelect></label><label>研究分支<input aria-label="当前研究分支" value={branch} disabled={busy} onChange={event=>onBranch(event.target.value)}/></label><button type="button" disabled={busy||!canRefresh} onClick={onRefresh}>读取研究报告</button></div><p>公开或普通资料保存在本机；私人账单与资产使用独立入口。</p></details>
  </details>
  {sourceTitle&&<p className="research-scope-source">来自产业观察：{sourceTitle}</p>}
  {security&&studies.length===0&&<p>{readonly?"此恢复资料中没有匹配的已保存研究，可调整筛选或返回当前资料。":"当前公司没有匹配的已保存研究，可新建研究或调整筛选。"}</p>}
 </section>;
}
