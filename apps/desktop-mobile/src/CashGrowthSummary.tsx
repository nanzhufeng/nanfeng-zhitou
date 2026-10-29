import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {cashStatusNames} from './cashQualityRead';
import {compactGrowthPercent,growthMetricNames,growthStatusNames,growthTransitionNames,type CashGrowth,type CashGrowthComparison,type CashGrowthMetric} from './cashGrowthRead';
import './cash-growth.css';
const labels=[['free_cash','自由现金流总额'],['shares','稀释加权股数'],['per_share','每股自由现金流']] as const;
export function CashGrowthSummary({growth,years,error}:{growth:CashGrowth|null;years:string;error:string}){
 const prior=growth?.comparisons[0],long=growth?.comparisons.find(c=>c.years===(years==='5年'?5:3));
 const percent=(m:CashGrowthMetric|undefined,annual:boolean,compact=true)=>{if(!m)return '—';if(m.state!=='available')return growthMetricNames[m.state];const raw=(annual?m.annual_percent:m.total_percent)!;return `${compact?compactGrowthPercent(raw):raw}%`};
 const group=(label:string,c:CashGrowthComparison|undefined,annual:boolean)=><section className="cash-growth-group" aria-label={label}>
  <header><h4>{label}</h4><small>{c?.baseline_end??'—'} → {c?.points.at(-1)?.period_end??'—'}</small></header>
  <p className="cash-growth-state" role="status">{c?(c.status==='source_unavailable'&&c.source_status?cashStatusNames[c.source_status]:growthStatusNames[c.status]):'请按上方读取口径核对增长资料。'}</p>
  <WorkspaceRecordFields metrics rows={labels.map(([key,label])=>[label,percent(c?.[key],annual)] as const)}/>
  <p className="cash-growth-note">{c?.intermediate_non_positive||c?.intermediate_missing?`${c.intermediate_non_positive?'中间期间曾非正。':''}${c.intermediate_missing?'中间资料不完整。':''}复合值仅描述端点变化，不作评级。`:'以未舍入原值计算；百分比精简显示，完整精度见原始数。'}</p>
 </section>;
 return <div className="cash-growth-summary" aria-label="现金增长与股数分解">
  {error&&<p role="alert">{error}</p>}
  <div className="cash-growth-groups">{group('同比变化',prior,false)}{group(`${years}复合年增长率`,long,true)}</div>
  <details className="cash-growth-data"><summary>查看增长原始数与公式</summary>
   <p>每股增长 = (1 + 自由现金流总额增长) ÷ (1 + 同口径股数增长) − 1。复合年增长按完整财年计算；季度或TTM同比间隔四个独立季度。跨零、负值或期初接近零不计算常规百分比，保留原值和绝对变化。</p>
   {[prior,long].map((c,i)=><section key={i}><h5>{i?`${years}比较`:'同比比较'} · {c?.baseline_end??'—'} → {c?.points.at(-1)?.period_end??'—'}</h5><div className="cash-growth-originals">{labels.map(([key,label])=>{const m=c?.[key],currency=c?.points.at(-1)?.series.currency??'币种待读取',unit=key==='shares'?'股':key==='per_share'?`${currency}/股`:currency;return <section key={key}><h5>{label} · {unit}</h5><WorkspaceRecordFields rows={[["期初显示值",m?.base??'—'],["期末显示值",m?.current??'—'],["绝对变化",m?.absolute_change??'—'],["期间总变化",percent(m,false,false)],["复合年变化",percent(m,true,false)],["变化状态",m?growthTransitionNames[m.transition]:'待读取']]}/></section>})}</div></section>)}
  </details>
 </div>;
}
