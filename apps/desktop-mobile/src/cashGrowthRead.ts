import {cashCanonical,cashDecimal,cashQueryKey,cashSeriesKey,checkedCashOutcome,type CashOutcome,type CashQuery,type CashView} from './cashQualityRead';
export type CashGrowthMetric={state:'available'|'missing'|'non_positive'|'near_zero'|'not_comparable'|'arithmetic';transition:'unknown'|'positive'|'turned_positive'|'turned_negative'|'non_positive'|'to_zero'|'zero';base:string|null;current:string|null;absolute_change:string|null;total_percent:string|null;annual_percent:string|null};
export type CashGrowthComparison={years:1|3|5;intervals:number;status:'available'|'insufficient_history'|'period_gap'|'source_unavailable';source_status:CashOutcome['status']|null;baseline_end:string|null;points:CashOutcome[];free_cash:CashGrowthMetric;shares:CashGrowthMetric;per_share:CashGrowthMetric;intermediate_non_positive:boolean;intermediate_missing:boolean};
export type CashGrowth={algorithm:'cash-growth-v1';comparisons:CashGrowthComparison[]};
const object=(v:unknown):v is Record<string,any>=>!!v&&typeof v==='object'&&!Array.isArray(v);
const fields=['base','current','absolute_change','total_percent','annual_percent'] as const;
export const growthMetricNames:Record<CashGrowthMetric['state'],string>={available:'已核对',missing:'字段不足',non_positive:'零或负值，未比较',near_zero:'期初接近零',not_comparable:'期间不可比',arithmetic:'数值超出精度范围'};
export const growthTransitionNames:Record<CashGrowthMetric['transition'],string>={unknown:'待读取',positive:'两期为正',turned_positive:'转正',turned_negative:'转负',non_positive:'仍为负',to_zero:'归零',zero:'两期为零'};
export const growthStatusNames:Record<CashGrowthComparison['status'],string>={available:'可比期间已核对',insufficient_history:'完整期间资料不足',period_gap:'期间不连续，未比较',source_unavailable:'来源状态无法核实'};
/** Presentation rounding only; never round a nonzero percentage into a displayed zero. */
export function compactGrowthPercent(value:string):string{
 if(!cashDecimal(value))throw Error('百分比显示值无效');
 const negative=value.startsWith('-'),[whole,fraction='']=value.replace(/^-/,'').split('.');if(fraction.length<=4)return value;
 let coefficient=BigInt(whole+fraction.slice(0,4));if(fraction[4]>='5')coefficient++;
 if(coefficient===0n)return value;
 const text=coefficient.toString().padStart(5,'0'),rounded=(text.slice(0,-4)+'.'+text.slice(-4)).replace(/\.?0+$/,'');
 return (negative?'-':'')+rounded;
}
function metric(v:unknown,status:CashGrowthComparison['status']):v is CashGrowthMetric{
 if(!object(v)||!Object.hasOwn(growthMetricNames,v.state)||!Object.hasOwn(growthTransitionNames,v.transition)||!fields.every(k=>v[k]===null||cashDecimal(v[k])))return false;
 if(status!=='available')return v.state==='not_comparable'&&v.transition==='unknown'&&fields.every(k=>v[k]===null);
 if(v.state==='available')return fields.every(k=>v[k]!==null)&&v.transition==='positive';
 if(v.total_percent!==null||v.annual_percent!==null)return false;
 if(v.state==='missing')return v.absolute_change===null&&v.transition==='unknown';
 if(v.state==='non_positive'||v.state==='near_zero')return v.base!==null&&v.current!==null&&v.absolute_change!==null&&v.transition!=='unknown';
 return v.state==='arithmetic';
}
export function checkedCashGrowth(result:unknown,query:CashQuery,view:CashView,current:CashOutcome):CashGrowth{
 const fail=()=>{throw Error('增长回执与期间、读取时点或原始来源不一致。')};
 if(!object(result)||!object(result.cash_growth))return fail();const {query:echo,growth:g}=result.cash_growth;
 if(!object(echo)||cashQueryKey(echo as CashQuery)!==cashQueryKey(query)||!object(g)||g.algorithm!=='cash-growth-v1'||!Array.isArray(g.comparisons)||g.comparisons.length!==3)return fail();
 const ends=[...new Set([...view.snapshots.filter(p=>cashSeriesKey(p.series)===cashSeriesKey(query.series)&&p.period.kind===(query.window==='annual'?'annual':'independent_quarter')&&p.period.end<=query.period_end&&p.observed_ms<=query.as_of_ms&&p.recorded_ms<=query.known_ms).map(p=>p.period.end),query.period_end])].sort().slice(query.window==='annual'?-6:-21);
 for(let i=0;i<3;i++){
  const c=g.comparisons[i],years=[1,3,5][i],intervals=years*(query.window==='annual'?1:4),expected=ends.slice(-intervals-1);
  if(!object(c)||c.years!==years||c.intervals!==intervals||!Object.hasOwn(growthStatusNames,c.status)||!Array.isArray(c.points)||c.points.length!==expected.length||typeof c.intermediate_non_positive!=='boolean'||typeof c.intermediate_missing!=='boolean')return fail();
  const points=c.points.map((o:unknown,j:number)=>{const at={...query,period_end:expected[j]};return checkedCashOutcome({cash_quality:{query:at,outcome:o}},at,view)});
  if(cashCanonical(points.at(-1))!==cashCanonical(current))return fail();
  const blocked=points.find(p=>!['ready','partial'].includes(p.status));
  let gap=points.some((p,j)=>j>0&&(!p.inputs.at(-1)||Date.parse(p.inputs.at(-1)!.period.start)!==Date.parse(points[j-1].period_end)+86400000));
  if(!blocked&&query.window!=='annual')for(let j=1;j<points.length;j+=4){const block=points.slice(j,j+4),days=block.reduce((sum,p)=>sum+(Date.parse(p.inputs.at(-1)!.period.end)-Date.parse(p.inputs.at(-1)!.period.start))/86400000+1,0);if(days<350||days>380)gap=true;}
  const status=points.length!==intervals+1?'insufficient_history':blocked?'source_unavailable':gap?'period_gap':'available';
  if(c.status!==status||c.baseline_end!==(points.length===intervals+1?points[0].period_end:null)||c.source_status!==(status==='source_unavailable'?blocked!.status:null)||!['free_cash','shares','per_share'].every(k=>metric(c[k],c.status)))return fail();
  if(status!=='available'){if(c.intermediate_non_positive||c.intermediate_missing)return fail();continue;}
  const middle=points.slice(1,-1),nonPositive=middle.some(p=>p.values?.free_cash!==null&&p.values?.free_cash!==undefined&&(/^-/.test(p.values.free_cash)||/^0(?:\.0+)?$/.test(p.values.free_cash))),missing=middle.some(p=>p.values?.free_cash==null||p.values?.diluted_shares==null);
  if(c.intermediate_non_positive!==nonPositive||c.intermediate_missing!==missing)return fail();
 }
 return g as CashGrowth;
}
