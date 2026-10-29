import {TerminalCapabilities} from './TerminalCapabilities';
import {useLayoutEffect,useRef,useState} from 'react';
import type {LedgerResponse} from './Ledger';
import type {TerminalView} from './TerminalPanel';
import {MarketReviewPanel} from './MarketReviewPanel';
import {WorkspaceContentHeading} from './WorkspaceContentHeading';
import {WorkspaceSectionHeading} from './WorkspaceSectionHeading';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import {WorkspaceIcon} from './WorkspaceIcon';
import {useMobileBack} from './mobileBack';

type Position=TerminalView['positions'][number];
type Selection={view:TerminalView;position:Position;index:number;scroll:number};
const qualities:Record<string,string>={estimate:'估算',stale:'过期',missing:'缺失',unknown:'未知',conflict:'冲突',market_closed:'休市',halted:'停牌',last_known:'最后已知',declared_official_realtime:'声明实时，尚待外部核验',declared_official_delayed:'声明延迟，尚待外部核验'};
const coverage:Record<string,string>={partial:'部分覆盖',complete:'完整覆盖',unknown:'覆盖未知'};
const sessions:Record<string,string>={open:'交易中',closed:'休市',halted:'停牌',unknown:'未知',pre_market:'盘前',post_market:'盘后'};
function time(value:number|null){return value!==null&&Number.isFinite(value)&&Number.isFinite(new Date(value).getTime())?new Date(value).toLocaleString('zh-CN',{timeZone:'UTC',hour12:false})+' UTC':'时间待核对'}

export function TerminalReadView({view,readonly,busy,request,refresh,onReadingChange}:{view:TerminalView;readonly:boolean;busy:boolean;request:(r:Record<string,unknown>)=>Promise<LedgerResponse|undefined>;refresh:(preserveReading?:boolean)=>Promise<unknown>;onReadingChange:(reading:boolean)=>void}){
 const root=useRef<HTMLElement>(null);
 const [selection,setSelection]=useState<Selection|null>(null);
 const current=selection?.view===view?selection:null,reading=useRef<Selection|null>(null);reading.current=current;
 useLayoutEffect(()=>{setSelection(null);onReadingChange(false)},[view,onReadingChange]);
 const pendingReturn=useRef<Selection|null>(null);
 function back(){const origin=reading.current;if(!origin||origin.view!==view)return;pendingReturn.current=origin;reading.current=null;setSelection(null);onReadingChange(false)}
 useMobileBack(true,back,90,()=>Boolean(reading.current?.view===view&&root.current?.checkVisibility({visibilityProperty:true})));
 useLayoutEffect(()=>{
  if(!current){const origin=pendingReturn.current;pendingReturn.current=null;if(origin?.view===view&&root.current){const main=root.current.closest('.investment-main');if(main)main.scrollTop=origin.scroll;root.current.querySelectorAll<HTMLButtonElement>('.terminal-position-row')[origin.index]?.focus({preventScroll:true})}return;}
  const heading=root.current?.querySelector<HTMLElement>('h2'),main=root.current?.closest('.investment-main');if(main&&heading){const chrome=document.querySelector('.investment-topbar')?.getBoundingClientRect().bottom??0;main.scrollTop+=heading.getBoundingClientRect().top-chrome-16;heading.focus({preventScroll:true})}
 },[current,view]);
 const position=current?.position;
 return <section ref={root} className="terminal-surface terminal-results" aria-label="终端只读结果">
  {position&&<div className="terminal-position-detail">
   <WorkspaceSectionHeading title={`${position.security?.symbol??'证券映射待核对'} · 持仓与行情`} backLabel="返回终端持仓" onBack={back}/>
   <WorkspaceRecordFields rows={[
    ['证券代码',position.security?.symbol??'映射待核对'],['币种',position.security?.currency??'未提供'],['持仓数量',position.quantity],['账面成本',position.cost],['估算市值',position.estimated_value??'未知'],['官方市值','未知'],
    ['行情质量',position.market&&!position.market.blocked?(qualities[position.market.quality]??'质量待核对'):'失败或未知'],['覆盖范围',coverage[position.market?.coverage??'unknown']??'覆盖待核对'],['市场状态',sessions[position.market?.session_status??'unknown']??'状态待核对'],['行情时点',time(position.market?.effective_ms??null)],['外部来源验证',position.market?.verified_external_source===true?'已验证':'未验证'],
   ]}/>
   {Boolean(position.issue||position.market?.issues.length)&&<p className="terminal-note" role="status">{position.issue??position.market?.issues.join(' / ')}</p>}
   <details className="terminal-provenance"><WorkspaceDisclosureSummary>来源与原始记录</WorkspaceDisclosureSummary>
    {position.market?.records.length?position.market.records.map(record=><WorkspaceRecordFields key={record.request.id} rows={[["来源",record.request.source.name],["采集时间",time(record.request.received_ms)],["原始校验值",record.raw_sha256]]}/>):<p className="terminal-note">尚无可核对的行情来源记录。</p>}
    <details className="terminal-provenance"><WorkspaceDisclosureSummary>查看原始状态标识</WorkspaceDisclosureSummary><pre>{JSON.stringify({quality:position.market?.quality,coverage:position.market?.coverage,session_status:position.market?.session_status},null,2)}</pre></details>
   </details>
   {position.evidence?.map(e=><MarketReviewPanel key={e.input.request.id} evidence={e} readonly={readonly} busy={busy} request={request} refresh={refresh}/>)}
  </div>}
  <div className="terminal-overview" hidden={!!position}>
   <WorkspaceContentHeading title="持仓与行情" description="按原币显示账本与行情估算，缺失数据保持未知。"/>
   <WorkspaceRecordFields rows={[["账户",view.ledger.account.label],["账本现金",`${view.ledger.view.cash} ${view.ledger.account.currency}`],["查询时点",time(view.ledger.as_of_ms)],["已确认交易",`${view.ledger.trades.length} 条`]]}/>
   <div className="terminal-position-list">{view.positions.map((item,index)=><button type="button" key={index} className="terminal-position-row" aria-label={`查看${item.security?.symbol??'未映射证券'}终端持仓`} onClick={()=>{const next={view,position:item,index,scroll:root.current?.closest('.investment-main')?.scrollTop??0};reading.current=next;setSelection(next);onReadingChange(true)}}>
    <span><strong>{item.security?.symbol??'证券映射待核对'}</strong><small>{item.security?.currency??'币种未提供'}</small></span><span><small>数量</small><strong>{item.quantity}</strong></span><span><small>估算市值</small><strong>{item.estimated_value??'未知'}</strong></span><WorkspaceIcon name="arrow"/>
   </button>)}</div>
   {!view.positions.length&&<p className="terminal-note">所选账户暂无持仓。</p>}
   <TerminalCapabilities items={view.capabilities}/>
  </div>
 </section>;
}
