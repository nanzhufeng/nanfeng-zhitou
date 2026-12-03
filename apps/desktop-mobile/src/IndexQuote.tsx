import type {PublicChart} from './publicMarket';
import './index-quote.css';
export type IndexQuoteData={name:string;value:string;change?:string;changeAmount?:string;tone?:'up'|'down';points?:{x:number;y:number}[]};
export function indexQuote(name:string,quote?:PublicChart):IndexQuoteData{
 const delta=quote?.changeAmount===undefined?undefined:Number(quote.changeAmount);
 return {name,value:quote?Number(quote.price).toFixed(2):'—',change:quote?.change,changeAmount:delta!==undefined&&Number.isFinite(delta)?(delta>0?'+':'')+delta.toFixed(2):undefined,tone:quote?.change?quote.change.startsWith('-')?'down':'up':undefined,points:quote?.series.map(p=>({x:p.x*180,y:60-(p.value-quote.range.min)/(quote.range.max-quote.range.min)*50}))};
}
export function IndexQuote({quote}:{quote:IndexQuoteData}){
 const points=quote.points?.filter(p=>Number.isFinite(p.x)&&Number.isFinite(p.y));const valid=points&&points.length>1;
 const coordinates=valid?points.map(p=>`${p.x},${p.y}`).join(' '):'';
 return <div className={`index-quote${quote.tone?' is-'+quote.tone:''}`}><span className="index-quote-name">{quote.name}</span><strong className="index-quote-price">{quote.value}</strong><div className="index-quote-change"><span>{quote.changeAmount??'—'}</span><span>{quote.change||'—'}</span></div>{valid?<svg className="index-quote-trend" viewBox="0 0 180 70" preserveAspectRatio="none" role="img" aria-label={`${quote.name}走势`}><line x1="0" x2="180" y1="64" y2="64" stroke="#d8d8d8" strokeDasharray="3 3" vectorEffect="non-scaling-stroke"/><polygon points={`0,68 ${coordinates} 180,68`} fill="currentColor" opacity=".06"/><polyline points={coordinates} fill="none" stroke="currentColor" strokeWidth="1.6" strokeLinejoin="round" vectorEffect="non-scaling-stroke"/></svg>:<div className="index-quote-empty">暂无走势</div>}</div>;
}
