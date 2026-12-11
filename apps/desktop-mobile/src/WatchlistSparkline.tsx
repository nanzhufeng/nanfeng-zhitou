import {useEffect,useRef,useState} from 'react';
import {usePublicCharts} from './usePublicMarket';
import {chartSymbol} from './publicMarket';
import {watchlistIntraday} from './watchlistIntraday';
import type {OrdinarySecurity} from './ordinaryWatchlistStore';
export function WatchlistSparkline({entry,points,active=true,tone}:{entry?:OrdinarySecurity;points?:{x:number;y:number}[];active?:boolean;tone?:'up'|'down'}){
 const root=useRef<HTMLSpanElement>(null),[inView,setInView]=useState(false);
 useEffect(()=>{const node=root.current;if(!active||!node){setInView(false);return;}if(typeof IntersectionObserver==='undefined'){setInView(node.checkVisibility?.()??true);return;}const observer=new IntersectionObserver(([item])=>setInView(item.isIntersecting&&item.boundingClientRect.width>0),{root:node.closest('.investment-main'),rootMargin:'80px 0px',threshold:0});observer.observe(node);return()=>observer.disconnect();},[active,entry?.id]);
 const symbol=entry?chartSymbol(entry):'';
 const live=usePublicCharts(symbol?[symbol]:[],'1d',active&&inView&&points===undefined&&!!entry);
 const history=live.chartValues[symbol],session=entry&&history?watchlistIntraday(history,entry.venue,Date.now()):undefined;
 const shown=points??session?.points;
 const valid=shown&&shown.length>1&&shown.every(p=>Number.isFinite(p.x)&&Number.isFinite(p.y));
 const direction=tone??(history?history.change.startsWith('-')?'down':'up':'neutral');
 const stamp=session?.marketStamp;
 const title=history&&session&&stamp?
  `${history.source} · ${session.date} ${stamp.slice(8,10)}:${stamp.slice(10,12)} (${entry?.venue==='US'?'美东':'当地时间'})`:live.errors[symbol];
 return <span ref={root} className="watchlist-row-trend" title={title}>{valid?
  <svg role="img" className={`watchlist-sparkline is-${direction}`} viewBox="0 0 184 60" preserveAspectRatio="none" aria-description={title} aria-label={`${entry?.symbol??'证券'}价格走势`}>
   {session?.referenceY!==undefined&&<line x1="0" x2="184" y1={session.referenceY} y2={session.referenceY} className="watchlist-sparkline-reference" vectorEffect="non-scaling-stroke"/>}
   <polyline points={shown.map(p=>`${p.x},${p.y}`).join(' ')} fill="none" stroke="currentColor" strokeWidth="0.75" strokeLinejoin="round" vectorEffect="non-scaling-stroke"/>
  </svg>:<span>{live.loading&&active&&inView?'读取中':'暂无走势'}</span>}</span>;
}
