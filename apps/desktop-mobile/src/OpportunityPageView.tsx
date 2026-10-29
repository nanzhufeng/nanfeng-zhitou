import {WorkspaceListToolbar,WorkspaceListQuery,WorkspaceListEmpty,WorkspaceListFilters} from './WorkspaceListLayout';
import type {ReactNode} from 'react';
import {CompanyName} from './ResearchIndexView';
import {WorkspaceIcon} from './WorkspaceIcon';
import './opportunity-confirmed.css';
export const opportunityStatuses=[['all','全部'],['watching','继续观察'],['ready_for_review','待人工审阅'],['review','需要复核'],['risk','风险条件未通过'],['unknown','信息不足']] as const;
export type OpportunityIndexRow={id:string;name:string;symbol:string;state:string;stateLabel:string;conditions:string;version:string;time:string;onOpen:()=>void};
export function OpportunityPageView({heading,entity,onEntity,securities,onRead,onNew,onChooseSecurity,readDisabled,newDisabled,filter,onFilter,query,onQuery,rows,status}:{heading:ReactNode;entity:string;onEntity:(id:string)=>void;securities:{id:string;name:string;symbol:string}[];onRead:()=>void;onNew:()=>void;onChooseSecurity?:()=>void;readDisabled:boolean;newDisabled:boolean;filter:string;onFilter:(value:string)=>void;query:string;onQuery:(value:string)=>void;rows:OpportunityIndexRow[];status?:ReactNode}){
 return <section className="confirmed-research-page opportunity-confirmed-page" aria-label="机会观察工作台">{heading}
  <WorkspaceListToolbar className="opportunity-scope-controls"><label>观察对象<select aria-label="机会观察证券" value={entity} onChange={e=>onEntity(e.target.value)}><option value="">选择公司或基金</option>{securities.map(s=><option key={s.id} value={s.id}>{s.name} · {s.symbol}</option>)}</select></label><div><button type="button" disabled={readDisabled} onClick={onRead}><WorkspaceIcon name="review"/><span>读取观察</span></button><button type="button" disabled={newDisabled} onClick={onNew}><WorkspaceIcon name="plus"/><span>记录观察</span></button></div></WorkspaceListToolbar>
  <WorkspaceListToolbar className="opportunity-filter-controls"><WorkspaceListFilters label="机会观察状态" items={opportunityStatuses} value={filter} onChange={onFilter}/><WorkspaceListQuery label="筛选机会观察" placeholder="搜索公司或观察条件" value={query} onChange={onQuery}/></WorkspaceListToolbar>
  <div className="opportunity-index-table" role="group" aria-label="已保存的机会观察"><div className="opportunity-index-columns">{['观察对象','原报告状态','待核对条件','估值版本','观察时间'].map(label=><span key={label}>{label}</span>)}</div>{rows.map(row=><button className="opportunity-index-row" type="button" key={row.id} onClick={row.onOpen} aria-label={`查看${row.name}机会观察`}><CompanyName name={row.name} symbol={row.symbol}/><span className="opportunity-index-state">{row.stateLabel}</span><span className="opportunity-index-conditions">{row.conditions}</span><span className="opportunity-index-version">{row.version}</span><span className="opportunity-index-date">{row.time}<span aria-hidden="true">›</span></span></button>)}</div>
  {!rows.length&&<WorkspaceListEmpty className="opportunity-index-empty" icon="search"><p>{query||filter!=='all'?'没有匹配的观察记录。':entity?'尚未读取到已保存的观察记录。':'选择公司或基金，查看已保存的机会观察。'}</p>{!securities.length&&onChooseSecurity&&<button type="button" onClick={onChooseSecurity}>从自选选择公司</button>}</WorkspaceListEmpty>}{status}
  <p className="opportunity-history-note">观察记录保留当时条件。查看详情核对时效、来源及未通过条件。</p>
 </section>;
}
