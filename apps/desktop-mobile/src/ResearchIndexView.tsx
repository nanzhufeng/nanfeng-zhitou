import {useId} from 'react';
import {WorkspaceListToolbar,WorkspaceListEmpty,WorkspaceListQuery} from './WorkspaceListLayout';
import {ResearchIndexFilter} from './ResearchIndexFilter';
import {ResearchIndexHeader,ResearchWorkspaceTools,useResearchWorkspaceTools} from './ResearchWorkspaceTools';
import {WorkspaceIcon} from './WorkspaceIcon';
import {CompanyLogo} from './CompanyLogo';
import {SecurityDisplayName} from './SecurityDisplayName';
import {SecurityMarketCode} from './SecurityMarketCode';

export type ResearchIndexItem={id:string;name:string;symbol:string;venue?:string;title:string;subtitle:string;evidence:number|null;status:string;date:string;dateTitle?:string;empty?:boolean;onOpen:(trigger?:HTMLButtonElement)=>void};
export type RecentResearchItem={id:string;name:string;symbol:string;time:string;title:string;onOpen:(trigger?:HTMLButtonElement)=>void};
export {CompanyLogo} from './CompanyLogo';
export function CompanyName({name,symbol,subtitle,venue,singleLine=false}:{name:string;symbol:string;subtitle?:string;venue?:string;singleLine?:boolean}){
 return <span className="research-company-identity"><CompanyLogo name={name} symbol={symbol} venue={venue}/><span><SecurityDisplayName name={name} symbol={symbol} venue={venue} layout={singleLine?'single-line':'full'}/>{venue&&subtitle===undefined?<SecurityMarketCode symbol={symbol} venue={venue}/>:<small>{subtitle??symbol}</small>}</span></span>;
}

/** Visual structure is shared by the approved-layout preview and real ordinary records. */
export function ResearchIndexView({filterOpen,onFilter,query,onQuery,onNew,onTasks,onRead,loading,items}:{filterOpen:boolean;onFilter:()=>void;query:string;onQuery:(query:string)=>void;onNew:(trigger?:HTMLButtonElement)=>void;onTasks?:(trigger:HTMLButtonElement)=>void;onRead?:()=>void;loading:boolean;items:ResearchIndexItem[];recent?:RecentResearchItem[]}){
 const summaryId=useId();
 const tools=useResearchWorkspaceTools();
 if(tools)return <section className="research-directory-view research-index-redesigned" aria-label="公司研究索引">
  <ResearchIndexHeader title="公司研究" action={<button className="research-index-primary" type="button" onClick={event=>onNew(event.currentTarget)}><WorkspaceIcon name="plus"/>新建研究</button>}>
   {query.trim()&&<div className="research-index-scope"><span>搜索 · {query.trim()}</span><button type="button" onClick={()=>onQuery('')}>清除筛选</button></div>}
  </ResearchIndexHeader>
  <ResearchWorkspaceTools view="research">
   <WorkspaceListQuery label="筛选研究" value={query} onChange={onQuery} placeholder="公司、代码或研究主题"/>
   {onTasks&&<button type="button" onClick={event=>{onTasks(tools.trigger()??event.currentTarget);tools.close()}}>AI任务记录</button>}
   {onRead&&<button type="button" disabled={loading} onClick={()=>{tools.close();onRead()}}>重新读取研究</button>}
  </ResearchWorkspaceTools>
  {items.length?<div className="research-index-list" role="group" aria-label="研究公司目录" aria-busy={loading}>{items.map((item,index)=>
   <button className="research-index-list-row research-directory-row research-index-row" type="button" key={item.id} data-empty-research={item.empty||undefined} aria-label={`查看${item.name}研究`} aria-describedby={`${summaryId}-${index}`} onClick={event=>item.onOpen(event.currentTarget)}>
    <CompanyName name={item.name} symbol={item.symbol} venue={item.venue} singleLine/>
    <span className="research-index-row-copy" id={`${summaryId}-${index}`}><strong>{item.title}</strong><small>{item.status}{item.date!=='—'&&` · ${item.date}`}</small></span>
    <WorkspaceIcon name="arrow"/>
   </button>
  )}</div>:<WorkspaceListEmpty className="research-directory-empty" icon="search"><p>{loading?'正在读取本机研究…':query?'没有匹配的研究。':'暂无公司研究。'}</p></WorkspaceListEmpty>}
 </section>;

 return <section className="research-directory-view" aria-label="公司研究索引">
  <WorkspaceListToolbar className="research-directory-toolbar">
   <div className="research-directory-actions"><button type="button" onClick={event=>onNew(event.currentTarget)}><WorkspaceIcon name="plus"/><span>新建研究</span><WorkspaceIcon name="arrow"/></button><ResearchIndexFilter open={filterOpen} query={query} onChange={onQuery} onToggle={onFilter}/>{onTasks&&<button type="button" className="research-ai-records" onClick={event=>onTasks(event.currentTarget)}><WorkspaceIcon name="holdings"/><span>AI任务记录</span></button>}</div>
  </WorkspaceListToolbar>
  <div className="research-directory-table" role="table" aria-label="研究公司目录" aria-busy={loading}>
   <div className="research-directory-columns" role="row"><span role="columnheader">公司</span><span role="columnheader">研究主题</span><span role="columnheader">资料</span><span role="columnheader">状态</span><span role="columnheader">最近记录</span></div>
   {items.map((item,index)=><button className="research-directory-row research-index-row" type="button" key={item.id} data-empty-research={item.empty||undefined} aria-label={`查看${item.name}研究`} aria-describedby={`${summaryId}-${index}`} onClick={event=>item.onOpen(event.currentTarget)}>
    <CompanyName name={item.name} symbol={item.symbol} venue={item.venue} singleLine/><span className="research-index-information"><span className="research-topic"><strong>{item.title}</strong><small>{item.subtitle}</small></span><span className="research-evidence"><WorkspaceIcon name="file"/>{item.evidence===null?'—':`${item.evidence}条`}</span><span className="research-status-cell"><span className="research-directory-state">{item.status}</span></span><span className="research-directory-date" title={item.dateTitle}>{item.date}<WorkspaceIcon name="arrow"/></span></span><span hidden id={`${summaryId}-${index}`}>{`研究主题：${item.title}；${item.subtitle}；资料：${item.evidence===null?'未提供':item.evidence+'条'}；状态：${item.status}；最近记录：${item.dateTitle??(item.date==='—'?'未提供':item.date)}`}</span>
   </button>)}
   {!items.length&&<WorkspaceListEmpty className="research-directory-empty" icon="search"><p>{loading?'正在读取本机研究…':query?'没有匹配的研究。':'暂无公司研究。可新建研究，或从自选进入。'}</p></WorkspaceListEmpty>}
  </div>

 </section>;
}
