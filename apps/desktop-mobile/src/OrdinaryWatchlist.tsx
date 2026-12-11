import {WatchlistQuickEdit} from './WatchlistQuickEdit';
import {useWatchlistManagement} from './useWatchlistManagement';
import {currentWatchlistManagement,orderedWatchlist} from './watchlistManagementStore';
import {WatchlistManagementPage,type WatchlistManagementTab} from './WatchlistManagementPage';
import {SecuritySearchAdd} from './SecuritySearchAdd';
import {useWatchlistQuotes} from './usePublicMarket';
import {watchlistExtendedDisplay} from './watchlistSessions';
import {quoteKey} from './publicMarket';
import {WorkspaceContentHeading} from './WorkspaceContentHeading';
import { useEffect,useLayoutEffect,useRef,useState } from 'react';
import type { useOrdinaryWatchlist } from './useOrdinaryWatchlist';
import type { WatchlistState } from './SecuritiesWatchlist';
import type { OrdinarySecurity } from './ordinaryWatchlistStore';
import {SecurityOverview,type SecurityOverviewPage} from './SecurityOverview';
import {sameOrdinaryDeclaration} from './ordinarySecurityIdentity';
import {useMobileBack} from './mobileBack';
import {securityBackLayers} from './securityBackLayers';
import {WatchlistPageView} from './WatchlistPageView';

export function ordinaryHomeState(watchlist: ReturnType<typeof useOrdinaryWatchlist>): WatchlistState {
  const s = watchlist.state;
  return {...s, view:s.view && {revision:s.view.revision, entries:s.view.entries.map(e => ({catalog:'ordinary-local', instrument:e.id, listing:e.id, changed_ms:e.changed_ms, security:{editable:false, kind:e.kind, catalog:'ordinary-local', instrument:e.id, listing:e.id, symbol:e.symbol, name:e.name, venue:e.venue, currency:e.currency, timezone:'', from_ms:0, revision:0}}))}};
}
export function OrdinaryWatchlist({namespace,watchlist,onResearch,onNotes,onReminders,onOpenModule,onDraftChange,active=true,readBlocked=false,retainReadingOrigin=false,managementEntry,searchEntry,onSearchClose}:{namespace?:string;watchlist:ReturnType<typeof useOrdinaryWatchlist>;onResearch:(security:OrdinarySecurity)=>void;onReminders?:(security:OrdinarySecurity,trigger:HTMLButtonElement)=>void;onNotes?:(trigger:HTMLButtonElement)=>void;onOpenModule?:(mode:'valuation'|'opportunities',security:OrdinarySecurity)=>void;onDraftChange?:(dirty:boolean)=>void;active?:boolean;readBlocked?:boolean;retainReadingOrigin?:boolean;managementEntry?:number;searchEntry?:{query:string;revision:number};onSearchClose?:()=>void}) {
  const [selection,setSelection]=useState<{namespace:string|undefined;security:OrdinarySecurity;page:SecurityOverviewPage;fromSearch?:boolean}|null>(null);
  const selected=selection&&selection.namespace===namespace?(selection.fromSearch?selection.security:watchlist.state.view?.entries.find(entry=>sameOrdinaryDeclaration(entry,selection.security))):undefined;
  useEffect(()=>{setSelection(previous=>previous?.namespace===namespace?previous:null)},[namespace]);
  useMobileBack(active&&Boolean(selected),returnToList,securityBackLayers.detail);
  const root=useRef<HTMLElement>(null),reading=useRef<{namespace:string|undefined;security:OrdinarySecurity;scroll:number;focus:HTMLElement|null;fromSearch?:boolean}|null>(null),returning=useRef(false);
  function openSecurity(security:OrdinarySecurity,fromSearch=false){reading.current={namespace,security:{...security},fromSearch,scroll:root.current?.closest('.investment-main')?.scrollTop??0,focus:document.activeElement instanceof HTMLElement?document.activeElement:null};returning.current=false;setSelection({namespace,security:{...security},page:'概览',fromSearch});}
  function returnToList(){returning.current=true;setSelection(null);}
  useLayoutEffect(()=>{
   const previous=reading.current;
   if((!active&&!retainReadingOrigin)||(previous&&previous.namespace!==namespace)){reading.current=null;returning.current=false;return;}
   if(!active||selected)return;
   reading.current=null;const restore=returning.current;returning.current=false;
   if(!restore||!previous||!previous.fromSearch&&!watchlist.state.view?.entries.some(entry=>sameOrdinaryDeclaration(entry,previous.security)))return;
   const element=root.current,main=element?.closest('.investment-main');if(!element||!main)return;main.scrollTop=previous.scroll;
   const target=previous.focus&&element.contains(previous.focus)?previous.focus:[...element.querySelectorAll<HTMLElement>('[data-security-id]')].find(node=>node.dataset.securityId===previous.security.id);
   if(target&&!target.closest('[hidden]')&&!target.matches(':disabled'))target.focus({preventScroll:true});
  },[active,namespace,selected?.id,retainReadingOrigin]);
  const [quick,setQuick]=useState<{namespace:string|undefined;security:OrdinarySecurity;changedMs:number;listRevision:number;layoutRevision:number;pinned:boolean;initialNote:string;note:string;error:string}|null>(null);
  useEffect(()=>{setQuick(previous=>previous?.namespace===namespace?previous:null)},[namespace]);
  const quickEntry=quick&&quick.namespace===namespace?watchlist.state.view?.entries.find(entry=>sameOrdinaryDeclaration(entry,quick.security)&&entry.changed_ms===quick.changedMs):undefined;
  useEffect(()=>{if(quick&&!quickEntry)setQuick(null)},[quick,quickEntry]);
  const [market,setMarket]=useState('全部');
  const [managementTab,setManagementTab]=useState<WatchlistManagementTab|null>(null);
  const managing=managementTab!==null;
  const [addOpen,setAddOpen]=useState(false);
  function closeSearch(){setAddOpen(false);onSearchClose?.();}
  useMobileBack(active&&addOpen&&!selected,closeSearch,securityBackLayers.detail);
  const appliedSearch=useRef<number|null>(null);
  useLayoutEffect(()=>{if(active&&searchEntry&&appliedSearch.current!==searchEntry.revision){appliedSearch.current=searchEntry.revision;setSelection(null);setAddOpen(true)}},[active,namespace,searchEntry?.revision]);
  useLayoutEffect(()=>{
   if(!active||managementEntry===undefined)return;
   reading.current=null;returning.current=false;setSelection(null);setManagementTab('编辑自选');
  },[active,managementEntry]);
  const dirty=!!quick&&quick.note.trim()!==quick.initialNote;
  useEffect(()=>{onDraftChange?.(dirty);},[dirty,onDraftChange]);
  useEffect(()=>()=>onDraftChange?.(false),[onDraftChange]);
  const {state,refresh,setFollowed}=watchlist;
  const management=useWatchlistManagement(namespace??'guest',state.view,watchlist.readonly||state.busy||!!state.error);
  function openQuick(security:OrdinarySecurity){if(!state.view||!management.layout||watchlist.readonly||state.busy||state.error||management.busy||management.error)return;const canonical=state.view.entries.find(entry=>sameOrdinaryDeclaration(entry,security));if(!canonical)return;const current=currentWatchlistManagement(management.layout,state.view),pinned=current.pinned.includes(security.id);setQuick({namespace,security:{...security},changedMs:canonical.changed_ms,listRevision:state.view.revision,layoutRevision:management.layout.revision,pinned,initialNote:current.notes?.[security.id]??'',note:current.notes?.[security.id]??'',error:''})}
  function quickCurrent(){if(!quick||!quickEntry||watchlist.readonly||state.busy||management.busy||state.error||management.error)return false;if(state.view?.revision!==quick.listRevision||management.layout?.revision!==quick.layoutRevision){setQuick(q=>q?{...q,error:'自选已变化，请关闭后重新编辑。'}:q);return false;}return true;}
  async function pinQuick(){if(quickCurrent()&&quick&&await management.save({type:'pin',id:quick.security.id}))setQuick(null)}
  async function saveQuickNote(){if(quickCurrent()&&quick&&await management.save({type:'note',id:quick.security.id,text:quick.note}))setQuick(null)}
  function resetQuickFields(){setQuick(value=>value?{...value,note:value.initialNote}:null)}
  function manageFromQuick(tab:WatchlistManagementTab){setQuick(null);setManagementTab(tab)}
  async function removeQuick(){if(!quickCurrent()||!quick)return;if(await watchlist.removeMany([quick.security.id]))setQuick(null)}
  const [group,setGroup]=useState('');
  const selectedGroup=management.layout?.groups.some(g=>g.id===group)?group:'';
  const arranged=state.view&&management.layout?orderedWatchlist(state.view,management.layout,selectedGroup):state.view?.entries;
  const visible=arranged?.filter(e=> (market==='全部'||(market==='美股'?e.venue==='US':market==='港股'?e.venue==='HK':e.venue==='CN')))??[];
  const quotes=useWatchlistQuotes(visible,active&&!selected&&!managing&&!addOpen);
  const rows=visible.map(e=>{
    const key=quoteKey(e),quote=quotes.quotes[key];
    const regular=quote?.regular??(!quote?.session||quote.session==='regular'?quote:undefined);
    const extended=e.venue==='US'?watchlistExtendedDisplay({...quote?.sessions,overnight:quotes.overnight[key]},quotes.sessionNow,quotes.phase):undefined;
    return {...regular,extended,id:e.id,name:e.name,symbol:e.symbol,kind:e.kind,declaration:e,
      openLabel:`查看 ${e.symbol} · ${e.name} · ${e.venue} · ${e.kind==='etf'?'ETF':'股票'}`,
      removeLabel:`移出自选 ${e.symbol} · ${e.venue} · ${e.kind}`,
      subtitle:`${e.symbol} · ${e.venue==='US'?'美股':e.venue==='HK'?'港股':e.venue==='CN'?'A股':e.venue}`,
      onOpen:()=>openSecurity(e),onQuickEdit:watchlist.readonly?undefined:()=>openQuick(e),
      onRemove:()=>void setFollowed(e,false),removeDisabled:watchlist.readonly||state.busy||!!state.error};
  });
  return <section ref={root} className={`securities-watchlist ordinary-watchlist watchlist-workspace ${selected?'has-overview':''}`} aria-label="证券自选"><div className="ordinary-watchlist-directory" hidden={addOpen||managing}>
    <WatchlistPageView empty={!!state.view&&!state.view.entries.length} active={active&&!selected&&!addOpen&&!managing} onNotes={onNotes} namespace={namespace} market={market} onMarket={value=>setMarket(value===market?'全部':value)} managing={managing} onManage={()=>setManagementTab('编辑自选')} onAdd={()=>setAddOpen(v=>!v)}
     rows={rows}
     state={<>{state.error&&<p role="alert">{state.error}</p>}{state.view&&state.view.entries.length>0&&!visible.length&&<p role="status">没有匹配的自选证券，请调整筛选。</p>}</>}>
      {!!management.layout?.groups.length&&<nav className="watchlist-custom-groups" aria-label="自选分组"><button type="button" aria-pressed={!selectedGroup} onClick={()=>setGroup('')}>全部分组</button>{management.layout.groups.map(g=><button type="button" key={g.id} aria-pressed={selectedGroup===g.id} onClick={()=>setGroup(g.id)}>{g.name}</button>)}</nav>}

    </WatchlistPageView></div>
    {managing&&active&&(state.view&&management.layout?<WatchlistManagementPage key={namespace} initialTab={managementTab} view={state.view} layout={management.layout} visibleIds={visible.map(e=>e.id)} blocked={watchlist.readonly} busy={state.busy||management.busy} error={state.error||management.error} onSave={management.save} onRemove={ids=>watchlist.removeMany(ids)} onRefresh={()=>{refresh();management.refresh()}} onClose={()=>setManagementTab(null)}/>:<section data-viewport-surface="page" className="watchlist-management-page"><button type="button" onClick={()=>setManagementTab(null)}>返回自选</button><p role="alert">{state.error||management.error}</p><button type="button" onClick={()=>{refresh();management.refresh()}}>重试</button></section>)}
      <SecuritySearchAdd queryRequest={searchEntry} namespace={namespace} active={active&&addOpen&&!selected} entries={state.view?.entries??[]} disabled={watchlist.readonly||state.busy||!state.view||!!state.error} onAdd={entry=>setFollowed(entry,true)} onOpen={entry=>openSecurity(state.view?.entries.find(saved=>quoteKey(saved)===quoteKey(entry))??entry,true)} onClose={closeSearch}/>
    {active&&quick&&quickEntry&&management.layout&&<WatchlistQuickEdit entry={quickEntry}
     pinned={quick.pinned} note={quick.note}
     busy={state.busy||management.busy} disabled={watchlist.readonly||!!state.error||!!management.error}
     noteChanged={quick.note.trim()!==quick.initialNote} error={quick.error||state.error||management.error}
     onPin={()=>void pinQuick()}
     onNote={note=>setQuick(q=>q?{...q,note,error:''}:q)}
     onSaveNote={()=>void saveQuickNote()}
     onManage={()=>manageFromQuick('编辑自选')} onManageGroups={()=>manageFromQuick('管理分组')} onReset={resetQuickFields} onRemove={()=>void removeQuick()}
     onRefresh={()=>{refresh();management.refresh()}} onClose={()=>setQuick(null)}/>}
    {selected&&namespace&&<SecurityOverview key={`${namespace}:${selected.id}`} namespace={namespace} entry={selected} initialPage={selection?.page} backLabel={selection?.fromSearch?'返回搜索结果':undefined} active={active} readBlocked={readBlocked} onBack={returnToList} onSearch={()=>{setSelection(null);setAddOpen(true)}} onResearch={onResearch} onReminders={onReminders} onOpenModule={onOpenModule}/>}
  </section>;
}
