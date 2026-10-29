import {useEffect,useRef,useState} from 'react';
import {usePublicCharts} from './usePublicMarket';
import {chartSymbol} from './publicMarket';
import type {OrdinarySecurity} from './ordinaryWatchlistStore';
export function WatchlistSparkline({entry,points,active=true,tone}:{entry?:OrdinarySecurity;points?:{x:number;y:number}[];active?:boolean;tone?:'up'|'down'}){
 const root=useRef<HTMLSpanElement>(null),[inView,setInView]=useState(false);
 useEffect(()=>{const node=root.current;if(!active||!node){setInView(false);return;}if(typeof IntersectionObserver==='undefined'){setInView(node.checkVisibility?.()??true);return;}const observer=new IntersectionObserver(([item])=>setInView(item.isIntersecting&&item.boundingClientRect.width>0),{root:node.closest('.investment-main'),rootMargin:'80px 0px',threshold:0});observer.observe(node);return()=>observer.disconnect();},[active,entry?.id]);
 const symbol=entry?chartSymbol(entry):'',live=usePublicCharts(symbol?[symbol]:[],'1d',active&&inView&&points===undefined&&!!entry),history=live.values[symbol];
 const shown=points??history?.series.map(p=>({x:p.x*184,y:54-(p.value-history.range.min)/(history.range.max-history.range.min)*48}));
 const valid=shown&&shown.length>1&&shown.every(p=>Number.isFinite(p.x)&&Number.isFinite(p.y)),direction=tone??(history?history.change.startsWith('-')?'down':'up':'neutral');
 return <span ref={root} className="watchlist-row-trend" title={history?`${history.source} · ${new Date(history.time*1000).toLocaleString('zh-CN')}`:live.errors[symbol]}>{valid?<svg role="img" className={`watchlist-sparkline is-${direction}`} viewBox="0 0 184 60" preserveAspectRatio="none" aria-label={`${entry?.symbol??'证券'}价格走势`}><polyline points={shown.map(p=>`${p.x},${p.y}`).join(' ')} fill="none" stroke="currentColor" strokeWidth="1.5" strokeLinejoin="round" vectorEffect="non-scaling-stroke"/></svg>:<span>{live.loading&&active&&inView?'读取中':'暂无走势'}</span>}</span>;
}
