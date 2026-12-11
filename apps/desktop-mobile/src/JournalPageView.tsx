import {useRef,type ReactNode} from 'react';
import {ResearchIndexHeader,ResearchWorkspaceTools,useResearchWorkspaceTools} from './ResearchWorkspaceTools';
import {WorkspaceListToolbar,WorkspaceListQuery,WorkspaceListEmpty,WorkspaceListFilters} from './WorkspaceListLayout';
import {CompanyName} from './ResearchIndexView';
import {WorkspaceIcon} from './WorkspaceIcon';
import './journal-confirmed.css';

export type JournalIndexRecord={id:string;kind:'log'|'review'|'meeting';title:string;instrument:string;catalog:string;createdMs:number;version:number;state:string;period?:string};
export type JournalIndexStatus={busy:boolean;message:string};

export type JournalRecordKind=JournalIndexRecord['kind'];
const recordFilters=[['all','全部记录'],['log','投资日志'],['review','复盘'],['meeting','会议']] as const;
const recordColumns=['研究对象','记录主题','类型','版本','记录时间'];

export function JournalPageView({
  heading,filter,onFilter,query,onQuery,rows,onRead,onNewLog,onNewReview,onNewRecord,onOpen,onChooseSecurity,busy,readonly,status,relatedName,onClearRelated,
}:{
  heading:ReactNode;
  filter:string;
  onFilter:(filter:string)=>void;
  query:string;
  onQuery:(query:string)=>void;
  rows:(JournalIndexRecord&{name:string;symbol:string;time:string})[];
  onRead:()=>void;
  onNewLog:()=>void;
  onNewReview:()=>void;
  onNewRecord?:(kind:JournalRecordKind,origin:HTMLElement|null)=>void;
  relatedName?:string;
  onClearRelated?:()=>void;
  onOpen:(row:JournalIndexRecord)=>void;
  onChooseSecurity?:()=>void;
  busy:boolean;
  readonly:boolean;
  status?:ReactNode;
}){
  const tools=useResearchWorkspaceTools();
  const createMenu=useRef<HTMLDetailsElement>(null);
  if(tools)return <section className="confirmed-research-page journal-confirmed-page research-index-redesigned" aria-label="日志与会议工作台">
    {heading}
    <ResearchIndexHeader title="日志与会议" action={!readonly&&<details ref={createMenu} className="journal-create-menu" onKeyDown={event=>{if(event.key==='Escape'&&event.currentTarget.open){event.stopPropagation();event.currentTarget.open=false;event.currentTarget.querySelector('summary')?.focus();}}}>
      <summary className="research-index-primary"><WorkspaceIcon name="plus"/>新建记录</summary>
      <div>{([['log','投资日志'],['review','复盘'],['meeting','会议']] as const).map(([kind,label])=><button key={kind} type="button" disabled={busy} onClick={()=>{
        const origin=createMenu.current?.querySelector('summary')??null;
        if(createMenu.current)createMenu.current.open=false;
        onNewRecord?.(kind,origin);
      }}>{label}</button>)}</div>
    </details>}>
      {(relatedName||query.trim()||filter!=='all')&&<div className="research-index-scope">
       <span>{[relatedName,recordFilters.find(([id])=>id===filter&&id!=='all')?.[1],query.trim()].filter(Boolean).join(' · ')}</span>
       {onClearRelated&&<button type="button" onClick={onClearRelated}>查看全部证券</button>}
       {(query.trim()||filter!=='all')&&<button type="button" onClick={()=>{onFilter('all');onQuery('')}}>清除筛选</button>}
      </div>}
    </ResearchIndexHeader>
    <ResearchWorkspaceTools view="journal">
      <WorkspaceListFilters label="记录分类" items={recordFilters} value={filter} onChange={onFilter}/>
      <WorkspaceListQuery label="筛选日志与会议" placeholder="搜索标题、公司或会议期间" value={query} onChange={onQuery}/>
      <button type="button" disabled={busy} onClick={()=>{tools.close();onRead()}}>读取记录</button>
    </ResearchWorkspaceTools>
    {status}
    {rows.length?<div className="research-index-list" role="group" aria-label="日志、复盘与会议记录">{rows.map(row=>
      <button className="research-index-list-row journal-index-row" type="button" key={`${row.kind}:${row.id}`} onClick={()=>onOpen(row)} aria-label={`查看${row.title}`}>
        <CompanyName name={row.name} symbol={row.symbol}/>
        <span className="research-index-row-copy"><strong>{row.title}</strong><small>{[row.state,row.period,row.time].filter(Boolean).join(' · ')}</small></span>
        <WorkspaceIcon name="arrow"/>
      </button>
    )}</div>:<WorkspaceListEmpty className="journal-index-empty" icon="note">
      <p>{busy?'正在读取记录…':query||filter!=='all'?'没有匹配的记录。':'暂无日志、复盘或会议记录。'}</p>
      {onChooseSecurity&&<button type="button" onClick={onChooseSecurity}>从自选选择研究对象</button>}
    </WorkspaceListEmpty>}
  </section>;
  return <section className="confirmed-research-page journal-confirmed-page" aria-label="日志与会议工作台">
    {heading}
    <WorkspaceListToolbar className="journal-page-toolbar">
      <div>
        <button type="button" disabled={busy} onClick={onRead}><WorkspaceIcon name="review"/><span>读取记录</span></button>
        <button type="button" disabled={busy||readonly} onClick={onNewLog}><WorkspaceIcon name="note"/><span>记录日志</span></button>
        <button type="button" disabled={busy||readonly} onClick={onNewReview}><WorkspaceIcon name="book"/><span>复盘与会议</span></button>
      </div>
    </WorkspaceListToolbar>
    <WorkspaceListToolbar className="journal-filter-controls">
      <WorkspaceListFilters label="记录分类" items={recordFilters} value={filter} onChange={onFilter}/>
      <WorkspaceListQuery label="筛选日志与会议" placeholder="搜索标题、公司或会议期间" value={query} onChange={onQuery}/>
    </WorkspaceListToolbar>
    {rows.length>0 ? <div className="journal-index-table" role="group" aria-label="日志、复盘与会议记录">
      <div className="journal-index-columns">{recordColumns.map(label=><span key={label}>{label}</span>)}</div>
      {rows.map(row=><button className="journal-index-row" type="button" key={`${row.kind}:${row.id}`} onClick={()=>onOpen(row)} aria-label={`查看${row.title}`}>
        <CompanyName name={row.name} symbol={row.symbol}/>
        <span className="journal-index-title"><strong>{row.title}</strong>{row.period&&<small>{row.period}</small>}</span>
        <span className="journal-index-type">{row.state}</span>
        <span className="journal-index-version">第{row.version}版</span>
        <span className="journal-index-date"><span className="journal-index-time">{row.time}</span><WorkspaceIcon name="arrow"/></span>
      </button>)}
    </div> : <WorkspaceListEmpty className="journal-index-empty" icon="note">
      <p>{query||filter!=='all'?'没有匹配的记录。':'读取已保存的日志、复盘与会议，或开始记录。'}</p>
      {onChooseSecurity&&<button type="button" onClick={onChooseSecurity}>从自选选择研究对象</button>}
    </WorkspaceListEmpty>}
    {status}
    <p className="journal-history-note">记录保留当时的判断与来源。复盘和会议引用原版本。</p>
  </section>;
}
