import {EpsHistoryView} from './EpsHistoryView';
import type {EpsHistory} from './epsHistoryRead';
import {FinancialHistoryPlot} from './FinancialHistoryPlot';
import {WorkspaceIcon} from './WorkspaceIcon';
import {cashStatusNames,type CashHistory} from './cashQualityRead';
import './cash-history.css';

export function CashHistoryView({history,years,metric,error,epsHistory=null,epsHistoryError=''}:{history:CashHistory|null;years:string;metric:string;error:string;epsHistory?:EpsHistory|null;epsHistoryError?:string}){
 if(metric==='EPS')return <EpsHistoryView history={epsHistory} cash={history} years={years} error={epsHistoryError||error}/>;
 const cutoff=years==='3年'?history?.three_year_from:history?.from;
 const points=history?.points.filter(p=>p.outcome.period_end>cutoff!)??[];
 const available=points.filter(p=>p.outcome.values?.per_share.state==='available');
 const currency=points[0]?.outcome.series.currency??'';
 const message=error||(!history?'请在数据详情核对口径并读取财报历史。':!available.length?'所选范围暂无可比现金流历史。':'');
 return <div className="cash-history-view">
  <div className="cash-history-frame financial-history-frame">{message?<div className="cash-history-message" role="status"><WorkspaceIcon name="trend"/><span>{message}</span></div>:<><FinancialHistoryPlot points={points.map(p=>({date:p.outcome.period_end,gapBefore:p.gap_before,values:[p.outcome.values?.per_share.value??null]}))} series={[{label:'每股自由现金流',tone:'teal'}]} from={cutoff!} to={history!.to} unit={currency+'/股'} label="每股自由现金流"/><p>{currency}/股 · {available.length}个实际期间 · 缺失期间断线{available.length===1?'，单点不连线':''}</p></>}</div>
  <details className="cash-history-data"><summary>查看历史数据</summary>{!points.length?<p>{message}</p>:<table><caption>同一口径、同一读取时点；{currency}/股</caption><thead><tr><th>期间截至</th><th>每股自由现金流</th><th>来源状态</th></tr></thead><tbody>{points.map(p=><tr key={p.outcome.period_end}><td>{p.outcome.period_end}</td><td>{p.outcome.values?.per_share.value??'—'}</td><td>{cashStatusNames[p.outcome.status]}{p.gap_before?' · 前期断档':''}</td></tr>)}</tbody></table>}</details>
 </div>;
}
