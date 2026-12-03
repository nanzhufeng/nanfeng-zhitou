import {useEffect,useLayoutEffect,useRef,useState} from 'react';
import {invoke,isTauri} from '@tauri-apps/api/core';
import {checkedSearchCatalog,matchingStoredSecurities,mergeSearchSecurities} from './localSecuritySearch';
import type {OrdinarySecurity} from './ordinaryWatchlistStore';
import {quoteKey} from './publicMarket';
import {searchSecuritiesByName} from './securityNameSearch';
import {usePublicQuotes} from './usePublicMarket';
import {WorkspaceIcon} from './WorkspaceIcon';
import {CompanyLogo} from './CompanyLogo';
import deleteIcon from './assets/material/delete-outline.svg';
import closeIcon from './assets/material/close.svg';
import './security-search.css';
const historyKey=(namespace?:string)=>`nanfeng.security-search-history.v1:${namespace??'guest'}`;
function readHistory(namespace?:string):string[]{try{const value=JSON.parse(localStorage.getItem(historyKey(namespace))??'[]');return Array.isArray(value)?[...new Set(value.filter((v):v is string=>typeof v==='string'&&!!v.trim()&&v.length<=80))].slice(0,12):[];}catch{return [];}}
// Fixed discovery shortcuts, not a measured popularity ranking. Prices always
// come from the existing public quote reader, never from the reference image.
const discoverySecurities:OrdinarySecurity[]=[
 ['0700.HK','腾讯控股','HK'],['1810.HK','小米集团-W','HK'],
 ['9992.HK','泡泡玛特','HK'],['1919.HK','中远海控','HK'],
 ['0883.HK','中国海洋石油','HK'],['9988.HK','阿里巴巴-W','HK'],
 ['BRK-A','伯克希尔哈撒韦-A','US'],['9926.HK','康方生物','HK'],
].map(([symbol,name,venue])=>({id:`${venue}:${symbol}:${venue==='US'?'USD':'HKD'}:stock`,symbol,name,venue,currency:venue==='US'?'USD':'HKD',kind:'stock'}));
function HistoryChip({term,editing,onActivate,onSearch,onDelete}:{term:string;editing:boolean;onActivate:()=>void;onSearch:()=>void;onDelete:()=>void}){
 const timer=useRef<ReturnType<typeof setTimeout>|null>(null),origin=useRef({x:0,y:0}),held=useRef(false);
 const stop=()=>{if(timer.current!==null)clearTimeout(timer.current);timer.current=null;};
 useEffect(()=>stop,[]);
 return <li className={editing?'is-editing':''}><button type="button" className="history-term" title={term} onPointerDown={e=>{if(e.button!==0||!e.isPrimary)return;stop();held.current=false;origin.current={x:e.clientX,y:e.clientY};timer.current=setTimeout(()=>{timer.current=null;held.current=true;onActivate()},550)}} onPointerMove={e=>{if(Math.hypot(e.clientX-origin.current.x,e.clientY-origin.current.y)>10)stop()}} onPointerUp={stop} onPointerCancel={stop} onPointerLeave={stop} onContextMenu={e=>{e.preventDefault();stop();onActivate()}} onClick={()=>{if(held.current){held.current=false;return}if(!editing)onSearch()}}>{term}</button>{editing&&<button type="button" className="history-delete" aria-label={`删除搜索记录 ${term}`} onClick={onDelete}><span><img src={closeIcon} alt=""/></span></button>}</li>;
}
export function SecuritySearchAdd({namespace,active,entries,disabled,onAdd,onClose,onOpen,queryRequest}:{namespace?:string;active:boolean;entries:OrdinarySecurity[];disabled:boolean;onAdd:(security:OrdinarySecurity)=>Promise<boolean>;onClose:()=>void;onOpen?:(security:OrdinarySecurity)=>void;queryRequest?:{query:string;revision:number}}){
 const [query,setQuery]=useState(''),[revision,setRevision]=useState(0),[state,set]=useState<{namespace?:string;query:string;rows:OrdinarySecurity[];loading:boolean;error:string}>({namespace,query:'',rows:[],loading:false,error:''}),input=useRef<HTMLInputElement>(null),scope=useRef(namespace);scope.current=namespace;
 const [catalog,setCatalog]=useState<{namespace:string;rows:OrdinarySecurity[]}|null>(null);
 useEffect(()=>{if(!active||!namespace||!isTauri())return;let current=true;setCatalog(null);void invoke('ordinary_research_action',{request:{namespace,security:null,operation:{action:'accounts'}}}).then(reply=>{const rows=checkedSearchCatalog(reply);if(current)setCatalog({namespace,rows})}).catch(()=>{if(current)setCatalog(null)});return()=>{current=false}},[active,namespace,revision]);
 const [history,setHistory]=useState(()=>({namespace,items:readHistory(namespace)})),[historyError,setHistoryError]=useState('');
 const [historyEditing,setHistoryEditing]=useState(false),[historyCollapsed,setHistoryCollapsed]=useState(false);
 const historyList=useRef<HTMLUListElement>(null);
 const historyItems=history.namespace===namespace?history.items:[];
 useLayoutEffect(()=>{const list=historyList.current;if(!list)return;const update=()=>{const top=list.firstElementChild?.getBoundingClientRect().top??0;for(const item of Array.from(list.children)){const hidden=historyCollapsed&&item.getBoundingClientRect().top>top+1;(item as HTMLElement).inert=hidden;if(hidden)item.setAttribute('aria-hidden','true');else item.removeAttribute('aria-hidden')}};update();const observer=new ResizeObserver(update);observer.observe(list);for(const item of Array.from(list.children))observer.observe(item);return()=>observer.disconnect()},[historyCollapsed,historyItems,query,active]);
 useEffect(()=>{setHistory({namespace,items:readHistory(namespace)});setHistoryError('');setHistoryEditing(false);setHistoryCollapsed(false);},[namespace]);
 useEffect(()=>{setHistoryEditing(false)},[active,query]);
 useEffect(()=>{if(!historyEditing)return;const outside=(e:PointerEvent)=>{if(!(e.target instanceof Element)||!e.target.closest('.security-search-history li'))setHistoryEditing(false)};const escape=(e:KeyboardEvent)=>{if(e.key==='Escape')setHistoryEditing(false)};document.addEventListener('pointerdown',outside,true);document.addEventListener('keydown',escape);return()=>{document.removeEventListener('pointerdown',outside,true);document.removeEventListener('keydown',escape)}},[historyEditing]);
 function saveHistory(items:string[]){if(scope.current!==namespace)return;try{localStorage.setItem(historyKey(namespace),JSON.stringify(items));setHistory({namespace,items});setHistoryError('');}catch{setHistoryError('无法保存搜索记录，请检查本机存储。');}}
 function remember(term=query){const q=term.trim().slice(0,80);if(q)saveHistory([q,...readHistory(namespace).filter(item=>item.toLocaleLowerCase()!==q.toLocaleLowerCase())].slice(0,12));}
 useEffect(()=>{setQuery('');set({namespace,query:'',rows:[],loading:false,error:''});},[namespace]);
 useEffect(()=>{if(active)input.current?.focus({preventScroll:true});},[active]);
 useEffect(()=>{if(queryRequest)setQuery(queryRequest.query.slice(0,80));},[queryRequest?.revision,namespace]);
 useEffect(()=>{if(!active)return;let current=true;const q=query.trim();if(!q){set({namespace,query:'',rows:[],loading:false,error:''});return;}set({namespace,query:q,rows:[],loading:true,error:''});const timer=setTimeout(()=>{void searchSecuritiesByName(q,revision>0).then(rows=>{if(current)set({namespace,query:q,rows,loading:false,error:''});}).catch(e=>{if(current)set({namespace,query:q,rows:[],loading:false,error:typeof e==='string'?e:e instanceof Error?e.message:'搜索失败，请检查网络后重试。'});});},300);return()=>{current=false;clearTimeout(timer)}},[query,revision,active,namespace]);
 const localRows=active&&namespace?matchingStoredSecurities(mergeSearchSecurities(catalog?.namespace===namespace?catalog.rows:[],entries),query):[];
 const rows=active?mergeSearchSecurities(localRows,state.namespace===namespace&&state.query===query.trim()?state.rows:[]).slice(0,12):[],quotes=usePublicQuotes(rows,active&&rows.length>0);
 const discovery=usePublicQuotes(discoverySecurities,active&&!query.trim());
 return <section data-navigation-depth="detail" className={`security-search-add ${query.trim()?'has-query':'is-discovery'}`} aria-label="搜索添加自选" hidden={!active}><form onSubmit={e=>{e.preventDefault();remember();setRevision(v=>v+1)}}><label className="security-search-field"><WorkspaceIcon name="search"/><input ref={input} type="search" aria-label="搜索证券名称或代码" placeholder="请输入股票或基金名称/代码" value={query} maxLength={80} onChange={e=>setQuery(e.target.value)}/></label><button type="button" className="security-search-cancel" aria-label="返回自选" onClick={onClose}>取消</button></form>
  {!query.trim()&&<><section className="security-search-history" aria-label="历史搜索"><header><h3>历史搜索</h3>{historyItems.length>0&&<button type="button" className="history-collapse" aria-expanded={!historyCollapsed} aria-controls="security-search-history-items" onClick={()=>{setHistoryCollapsed(v=>!v);setHistoryEditing(false)}}>{historyCollapsed?'展开':'收起'}</button>}</header>{historyItems.length?<><ul ref={historyList} id="security-search-history-items" className={historyCollapsed?'is-collapsed':''}>{historyItems.map(term=><HistoryChip key={`${namespace}:${term}`} term={term} editing={historyEditing} onActivate={()=>setHistoryEditing(true)} onSearch={()=>{remember(term);setQuery(term);setRevision(v=>v+1)}} onDelete={()=>saveHistory(historyItems.filter(item=>item!==term))}/>)}</ul><button type="button" className="history-clear" onClick={()=>{saveHistory([]);setHistoryEditing(false)}}><img src={deleteIcon} alt=""/>清空历史记录</button></>:<p>暂无搜索记录</p>}</section>
  <section className="security-search-discovery" aria-label="热门股票" title="固定参考名单，非热度排名；腾讯财经参考报价，可能延迟"><h3>热门股票</h3><div className="security-discovery-grid">{discoverySecurities.map(e=>{const quote=discovery.quotes[quoteKey(e)],change=quote?Number.parseFloat(quote.change):NaN;return <button type="button" key={e.id} className="security-discovery-item" aria-label={`查看行情 ${e.symbol} · ${e.name}`} title={quote?`${e.symbol} · ${quote.source} · ${quote.time}，可能延迟`:`${e.symbol} · 报价暂不可用`} disabled={!onOpen} onClick={()=>{remember(e.name);onOpen?.(e)}}><span>{e.name}</span><small className={change>0?'is-up':change<0?'is-down':''}>{quote?`${quote.price} (${quote.change})`:'—'}</small></button>})}</div>{discovery.error&&<p className="security-discovery-error workspace-form-layout" role="status">{Object.keys(discovery.quotes).length?'部分报价暂不可用，已保留上次数据。':'报价暂不可用。'}<button type="button" className="security-search-retry" onClick={discovery.refresh}>重试</button></p>}</section></>}
  {historyError&&<p role="status">{historyError}</p>}
  {query.trim()&&state.namespace===namespace&&state.query===query.trim()&&state.loading&&!rows.length&&<p role="status">正在搜索…</p>}{query.trim()&&state.namespace===namespace&&state.query===query.trim()&&state.error&&<p className="security-search-feedback workspace-form-layout" role={rows.length?'status':'alert'}>{rows.length?'联网搜索暂不可用，仍可查看本机已有证券。':state.error}<button type="button" className="security-search-retry" onClick={()=>setRevision(v=>v+1)}>重试</button></p>}{query.trim()&&!state.loading&&!state.error&&!rows.length&&<p role="status">未找到证券，请检查名称或代码。</p>}
  <div className="security-search-results">{rows.map(e=>{const followed=entries.some(x=>quoteKey(x)===quoteKey(e)),quote=quotes.quotes[quoteKey(e)],change=quote?Number.parseFloat(quote.change):NaN,direction=change>0?'up':change<0?'down':'flat';return <article key={e.id} data-search-symbol={e.symbol}>
   <button type="button" className="security-search-identity" aria-label={`查看行情 ${e.symbol} · ${e.name}`} title={e.name} onClick={()=>{remember();onOpen?.(e)}} disabled={!onOpen}><span className="security-search-logo"><CompanyLogo name={e.kind==='etf'?e.symbol:e.name} symbol={e.symbol} venue={e.venue} kind={e.kind}/></span><span className="security-search-copy"><strong>{e.name}</strong><small className="security-search-meta"><span className={`security-search-market market-${e.venue.toLowerCase()}`}>{e.venue}</span><span className="security-search-code">{e.symbol}</span></small></span></button>
   <div className={`security-search-price is-${direction}`} title={quote?`${quote.source}，可能延迟；报价时间 ${quote.time}`:quotes.loading?'正在读取报价':quotes.error||'报价暂不可用'}>{quote?.price??'—'}<small>{quote?.change??'—'}</small></div>
   <button type="button" className="security-search-follow" disabled={disabled||followed} aria-label={`${followed?'已添加':'添加'}${e.name}`} title={followed?'已添加自选':disabled?'当前不可添加':'添加自选'} onClick={async()=>{const own=namespace;if(scope.current!==own)return;remember();await onAdd(e);}}><span className={`security-search-follow-face ${followed?'is-followed':''}`}><WorkspaceIcon name={followed?'check':'plus'}/></span></button>
  </article>})}</div>
  {query.trim()&&<small className="security-search-source-note">本机已有证券与东方财富搜索；腾讯财经参考报价，可能延迟。报价时间可在对应数值的说明中查看。</small>}
 </section>;
}
