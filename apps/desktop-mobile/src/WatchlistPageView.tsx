import type {CSSProperties} from 'react';
import type {OrdinarySecurity} from './ordinaryWatchlistStore';
import {WorkspaceSectionTabs} from './WorkspaceSectionTabs';
import {useEffect,useLayoutEffect,useRef,useState,type ReactNode} from 'react';
import {sortWatchlistRows,type WatchlistSort} from './watchlistSort';
import {WorkspaceModuleHeading} from './WorkspaceModuleHeading';
import {WorkspaceIcon} from './WorkspaceIcon';
import {CompanyLogo} from './CompanyLogo';
import {WatchlistSparkline} from './WatchlistSparkline';
import type {WatchlistSession} from './watchlistSessions';
import './watchlist-confirmed.css';
export type WatchlistVisualRow={extended?:import('./watchlistSessions').WatchlistExtended;id:string;name:string;symbol:string;subtitle:string;kind?:'stock'|'etf';declaration?:OrdinarySecurity;openLabel?:string;removeLabel?:string;price?:string;change?:string;direction?:'up'|'down';points?:{x:number;y:number}[];onOpen:()=>void;onQuickEdit?:()=>void;onRemove?:()=>void;removeDisabled?:boolean};
function WatchlistSessionBadge({session}:{session:WatchlistSession}){
 const label={pre:'盘前',post:'盘后',overnight:'夜盘'}[session];
 return <span className={`watchlist-session-badge is-${session}`} data-session={session} aria-hidden="true">{label}</span>;
}
/** Approximate numeric widths in em so long percentages fit without horizontal scaling. */
function changeTextWidth(change:string){
 return [...change].reduce((width,character)=>{
  if(character==='%')return width+0.96;
  if(character==='％')return width+1.05;
  if(character==='.'||character===',')return width+0.3;
  if(character==='-')return width+0.46;
  if(character==='+'||character==='−')return width+0.68;
  return width+0.59;
 },0);
}
function WatchlistOpenButton({row,active,namespace,children}:{row:WatchlistVisualRow;active:boolean;namespace?:string;children:ReactNode}){
 const hold=useRef<ReturnType<typeof setTimeout>|null>(null),start=useRef<{x:number;y:number}|null>(null),held=useRef(false),edit=useRef(row.onQuickEdit);edit.current=row.onQuickEdit;
 const cancel=()=>{if(hold.current!==null)clearTimeout(hold.current);hold.current=null;start.current=null};
 useEffect(()=>()=>cancel(),[namespace,row.id,active,row.removeDisabled]);
 const openEditor=()=>{cancel();if(!active||!edit.current||row.removeDisabled)return;held.current=true;edit.current()};
 const extendedDescription=row.extended&&(row.extended.price===undefined
  ? `${row.extended.label}暂无报价` : `${row.extended.label}价格 ${row.extended.price}，涨跌幅 ${row.extended.change}`);
 const description=[extendedDescription,row.onQuickEdit&&'长按或按 Shift+F10 快速编辑'].filter(Boolean).join('。');
 return <button type="button" className={`watchlist-quote-row ordinary-watchlist-security${row.extended?' has-extended':''}`} data-security-id={row.id} aria-label={row.openLabel??`查看 ${row.symbol} · ${row.name}`} aria-haspopup={row.onQuickEdit?'dialog':undefined} aria-description={description||undefined}
  onPointerDown={event=>{cancel();held.current=false;if(!active||!row.onQuickEdit||row.removeDisabled||event.button!==0||!event.isPrimary)return;start.current={x:event.clientX,y:event.clientY};hold.current=setTimeout(openEditor,450)}}
  onPointerMove={event=>{if(start.current&&Math.hypot(event.clientX-start.current.x,event.clientY-start.current.y)>10)cancel()}}
  onPointerUp={cancel} onPointerCancel={cancel} onPointerLeave={cancel} onBlur={cancel}
  onContextMenu={event=>{if(row.onQuickEdit){event.preventDefault();if(!held.current)openEditor()}}}
  onKeyDown={event=>{if(row.onQuickEdit&&(event.key==='ContextMenu'||event.shiftKey&&event.key==='F10')){event.preventDefault();openEditor()}}}
  onClick={event=>{if(held.current){event.preventDefault();held.current=false;return;}row.onOpen()}}>{children}</button>;
}
function WatchlistIdentity({name,symbol,subtitle,venue,kind}:{name:string;symbol:string;subtitle:string;venue?:string;kind?:'stock'|'etf'}){
 const nameRef=useRef<HTMLElement>(null);
 useLayoutEffect(()=>{
  const element=nameRef.current;if(!element)return;
  const fit=()=>{element.style.removeProperty('font-size');const size=parseFloat(getComputedStyle(element).fontSize);element.style.whiteSpace='nowrap';const width=element.scrollWidth;element.style.removeProperty('white-space');if(width>element.clientWidth&&element.clientWidth>0)element.style.fontSize=`${Math.max(10,size*element.clientWidth/width)}px`;};
  let frame:number|null=null;
  const observer=new ResizeObserver(()=>{if(frame===null)frame=requestAnimationFrame(()=>{frame=null;fit()})});
  fit();observer.observe(element);return()=>{observer.disconnect();if(frame!==null)cancelAnimationFrame(frame)};
 },[name]);
 return <span className="research-company-identity watchlist-company-identity"><CompanyLogo name={name} symbol={symbol} venue={venue} kind={kind}/><span className="watchlist-company-copy"><strong ref={nameRef}>{name}</strong><small>{subtitle}</small></span></span>;
}
export function WatchlistPageView({market,onMarket,rows,managing,onManage,onAdd,onNotes,onSort,children,state,namespace,active=true,empty=false}:{market:string;onMarket:(value:string)=>void;rows:WatchlistVisualRow[];managing:boolean;onManage:()=>void;onAdd:()=>void;onNotes?:(trigger:HTMLButtonElement)=>void;onSort?:(key:'price'|'change')=>void;children?:ReactNode;state?:ReactNode;namespace?:string;indicatorReadActive?:boolean;active?:boolean;empty?:boolean}){
 const [sorting,setSorting]=useState<{namespace:string|undefined;value:WatchlistSort}>({namespace,value:null});
 const sort=sorting.namespace===namespace?sorting.value:null;
 const sorted=sortWatchlistRows(rows,sort);
 function changeSort(key:'price'|'change'){
  setSorting({namespace,value:sort?.key!==key?{key,direction:'descending'}:sort.direction==='descending'?{key,direction:'ascending'}:null});onSort?.(key);
 }
 return <section className="watchlist-confirmed-page" aria-label="自选列表"><WorkspaceModuleHeading title="自选"/>
  <div className="watchlist-primary-toolbar"><WorkspaceSectionTabs secondary label="自选市场" items={['全部','港股','美股','A股']} value={market} onChange={onMarket}/><div className="watchlist-toolbar-actions"><button type="button" aria-pressed={managing} aria-label={managing?'完成管理':'管理'} onClick={onManage}><WorkspaceIcon name="sliders"/><span className="watchlist-manage-label" data-width-label="完成"><span>{managing?'完成':'管理'}</span></span></button></div></div>
  {state}{children}
  {empty?<div className="watchlist-empty-state"><WorkspaceIcon name="star"/><p>添加你关注的股票</p><button type="button" onClick={onAdd}><WorkspaceIcon name="plus"/>添加自选</button></div>:<div className="watchlist-quotes-table" role="table" aria-label="自选行情"><div className="watchlist-quotes-columns" role="row"><span role="columnheader">名称 / 代码</span><span role="columnheader">走势</span><span role="columnheader" aria-sort={sort?.key==='price'?sort.direction:'none'}><button type="button" aria-pressed={sort?.key==='price'} onClick={()=>changeSort('price')}>最新价<WorkspaceIcon name="sort"/></button></span><span role="columnheader" aria-sort={sort?.key==='change'?sort.direction:'none'}><button type="button" aria-pressed={sort?.key==='change'} onClick={()=>changeSort('change')}>涨跌幅<WorkspaceIcon name="sort"/></button></span></div>
   <div className="ordinary-watchlist-list" aria-label="已关注证券">{sorted.map(row=><article className="watchlist-quote-entry" key={row.id}><WatchlistOpenButton row={row} active={active} namespace={namespace}>
    <WatchlistIdentity name={row.name} symbol={row.symbol} subtitle={row.subtitle} venue={row.declaration?.venue} kind={row.kind??row.declaration?.kind}/>
    <WatchlistSparkline entry={row.declaration} points={row.points} tone={row.direction} active={active}/>
    <span className="watchlist-row-prices">
     <span className={`watchlist-row-price is-${row.direction??'neutral'}`}>{row.price??'—'}</span>
     {row.extended&&<small className="watchlist-extended-price">{row.extended.price??'—'}</small>}
    </span>
    <span className="watchlist-row-change">
     {row.change?<span className={`watchlist-change-pill is-${row.direction??'neutral'}`} aria-label={`日涨跌幅 ${row.change}`}><span className="watchlist-change-value" style={{'--watchlist-change-units':changeTextWidth(row.change)} as CSSProperties}>{row.change}</span></span>:<span>—</span>}
     {row.extended&&<small className="watchlist-extended-change" data-market-session={row.extended.session} aria-label={row.extended.change===undefined?`${row.extended.label}暂无报价`:`${row.extended.label}涨跌幅 ${row.extended.change}`}>{row.extended.change??'—'}<WatchlistSessionBadge session={row.extended.session}/></small>}
    </span>
   </WatchlistOpenButton>{managing&&row.onRemove&&<button type="button" className="ordinary-watchlist-remove" disabled={row.removeDisabled} onClick={row.onRemove} aria-label={row.removeLabel??`移出自选 ${row.symbol}`}>移出自选</button>}</article>)}</div>
  </div>}
  {sort&&<p className="watchlist-sort-status" role="status">{sort.key==='price'?'最新价':'涨跌幅'}{sort.direction==='descending'?'从高到低':'从低到高'} · 未知值置后；再次点击切换顺序。</p>}

 </section>;
}
