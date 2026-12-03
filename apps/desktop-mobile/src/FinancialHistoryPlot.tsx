import {cashDisplayScale} from './cashAmountPresentation';
import {convertAmountExact} from './brokerDisplayNumbers';
import './financial-history.css';
export type FinancialPlotPoint={date:string;gapBefore:boolean;values:(string|null)[]};
export type FinancialPlotSeries={label:string;tone:'teal'|'purple'|'gray'};
const colors={teal:'#187d70',purple:'#8761ad',gray:'#777'};
const number=(v:string|null)=>v!==null&&/^-?\d+(\.\d+)?$/.test(v)&&Number.isFinite(Number(v))?Number(v):null;
// Tick labels only: coordinates and source titles retain their unscaled values.
export function financialTick(v:number){
 if(v===0)return '0';
 if(Math.abs(v)<0.0001)return v.toExponential(2);
 const decimal=v.toLocaleString('en-US',{useGrouping:false,maximumSignificantDigits:21});
 const scale=cashDisplayScale([decimal]),value=convertAmountExact(decimal,scale.rate);
 return Number(value).toLocaleString('zh-CN',{useGrouping:false,maximumFractionDigits:scale.unit?1:4})+scale.unit;
}
/** Coordinates only. All financial values and missing states come from the checked core receipt. */
export function FinancialHistoryPlot({points,series,from,to,unit,label,mode='line'}:{points:readonly FinancialPlotPoint[];series:readonly FinancialPlotSeries[];from:string;to:string;unit:string;label:string;mode?:'line'|'bar'}){
 const numbers=points.flatMap(p=>p.values.map(number).filter((n):n is number=>n!==null));
 if(!numbers.length)return null;
 const low=Math.min(0,...numbers),high=Math.max(0,...numbers),span=high-low||1;
 const first=Date.parse(from),duration=Date.parse(to)-first||1;
 const x=(date:string)=>48+(Date.parse(date)-first)/duration*364,y=(v:number)=>132-(v-low)/span*112,zero=y(0);
 const xs=points.map(p=>x(p.date)),distance=xs.length>1?Math.min(...xs.slice(1).map((n,i)=>n-xs[i])):60;
 const groupWidth=Math.min(30,Math.max(3,distance*.65)),barWidth=groupWidth/series.length;
 return <svg viewBox="0 0 440 164" role="img" aria-label={`${label}，${unit}，线性同轴零基线，缺失不补值`}>
  <line x1="48" x2="412" y1={zero} y2={zero} className="financial-history-zero"/>
  <text x="40" y={zero+4} textAnchor="end">0</text>
  {[low,high].filter(v=>v!==0&&Math.abs(y(v)-zero)>=14).map(v=><text key={v} className="cash-history-tick" x="40" y={y(v)+4} textAnchor="end">{financialTick(v)}</text>)}
  {series.map((s,index)=>{
   if(mode==='bar')return <g key={s.label} fill={colors[s.tone]}>{points.map((p,i)=>{const value=number(p.values[index]??null);if(value===null)return null;const left=xs[i]-groupWidth/2+index*barWidth,top=y(value),title=`${p.date} ${s.label}：${p.values[index]} ${unit}`;return value===0?<line key={p.date} className="financial-history-bar is-zero" x1={left} x2={left+barWidth-1} y1={zero} y2={zero} stroke={colors[s.tone]} strokeWidth="2"><title>{title}</title></line>:<rect key={p.date} className="financial-history-bar" x={left} y={Math.min(top,zero)} width={Math.max(.5,barWidth-1)} height={Math.abs(top-zero)}><title>{title}</title></rect>})}</g>;
   const segments:string[][]=[],dots:{x:number;y:number;date:string;value:string}[]=[];let segment:string[]=[];
   for(const p of points){const value=number(p.values[index]??null);if(p.gapBefore||value===null){if(segment.length)segments.push(segment);segment=[];}if(value!==null){const a=x(p.date),b=y(value);segment.push(`${a},${b}`);dots.push({x:a,y:b,date:p.date,value:p.values[index]!});}}
   if(segment.length)segments.push(segment);
   return <g key={s.label}>{segments.filter(s=>s.length>1).map((points,i)=><polyline key={i} points={points.join(' ')} fill="none" stroke={colors[s.tone]} strokeWidth="2" vectorEffect="non-scaling-stroke"/>)}{dots.map(p=><circle key={p.date} cx={p.x} cy={p.y} r="3.5" fill={colors[s.tone]}><title>{p.date}：{p.value} {unit}</title></circle>)}</g>;
  })}
  <text x="48" y="158">{from}</text><text x="412" y="158" textAnchor="end">{to}</text>
 </svg>;
}
