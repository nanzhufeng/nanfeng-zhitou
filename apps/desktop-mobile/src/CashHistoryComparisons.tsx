import {EpsCashComparisonView} from './EpsHistoryView';
import type {EpsHistory} from './epsHistoryRead';
import {useEffect,useState} from 'react';
import {FinancialHistoryPlot} from './FinancialHistoryPlot';
import {WorkspaceSectionTabs} from './WorkspaceSectionTabs';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {cashHistoryPresentation} from './cashHistoryPresentation';
import {cashStatusNames,type CashHistory} from './cashQualityRead';
import './cash-history-comparisons.css';
import './financial-source-sections.css';
import {CashGrowthSummary} from './CashGrowthSummary';
import type {CashGrowth} from './cashGrowthRead';
export function CashHistoryComparisons({history,years,onYears,error,growth=null,growthError='',epsHistory=null,epsHistoryError=''}:{history:CashHistory|null;years:string;onYears:(value:string)=>void;error:string;growth?:CashGrowth|null;growthError?:string;epsHistory?:EpsHistory|null;epsHistoryError?:string}){
 const data=cashHistoryPresentation(history,years),[page,setPage]=useState(0);useEffect(()=>setPage(0),[history,years]);
 const amountReady=data.amounts.some(p=>p.values.some(v=>v!==null)),sharesReady=data.shares.some(p=>p.values[0]!==null);
 const revenueCapexReady=data.revenueCapex.some(p=>p.values.some(v=>v!==null));
 const missing=error||(!history?'请先按上方口径读取现金质量。':'所选范围暂无可比资料。');
 const comparable=data.rows.every(r=>r.incomeComparable),visible=data.rows.slice(page*20,page*20+20);
 return <section className="cash-history-comparisons financial-source-block" aria-label="现金流与股数历史">
  <details className="cash-comparison-disclosure financial-source-disclosure"><summary>现金流与股数历史</summary><div>
  <header><span>{data.currency||'币种待读取'} · {history?({annual:'年度',quarter:'季度',ttm:'TTM'} as const)[history.points.at(-1)!.outcome.window]:'期间待读取'}</span><WorkspaceSectionTabs label="现金历史对照年限" items={['3年','5年']} value={years} onChange={onYears}/></header>
  <div className="cash-comparison-charts">
   <EpsCashComparisonView history={epsHistory} cash={history} years={years} error={epsHistoryError}/>
   <section aria-label="营收与现金资本支出历史"><h4>营收与现金资本支出 <small>{data.currency||'币种待读取'}</small></h4><ul className="cash-comparison-legend"><li className="is-teal">营收</li><li className="is-purple">现金资本支出</li></ul><div className="financial-history-frame">{revenueCapexReady?<FinancialHistoryPlot points={data.revenueCapex} from={data.from} to={data.to} unit={data.currency} label="营收与现金资本支出" mode="bar" series={[{label:'营收',tone:'teal'},{label:'现金资本支出',tone:'purple'}]}/>:<p role="status">{missing}</p>}</div><p className="cash-comparison-note">现金资本支出按支出金额列示；缺失不补零。</p></section>
   <section aria-label="现金流与利润历史"><h4>现金流与利润 <small>{data.currency||'币种待读取'}</small></h4><ul className="cash-comparison-legend"><li className="is-teal">经营现金流</li><li className="is-purple">自由现金流</li><li className="is-gray">净利润</li></ul><div className="financial-history-frame">{amountReady?<FinancialHistoryPlot points={data.amounts} from={data.from} to={data.to} unit={data.currency} label="现金流与利润" mode="bar" series={[{label:'经营现金流',tone:'teal'},{label:'自由现金流',tone:'purple'},{label:'净利润',tone:'gray'}]}/>:<p role="status">{missing}</p>}</div><p className="cash-comparison-note">同一报告币单位；负值保留、缺失不补零。{!comparable?'净利润口径不可比，不绘制利润柱。':''}</p></section>
   <section aria-label="同期稀释加权股数历史"><h4>同期稀释加权股数 <small>股</small></h4><ul className="cash-comparison-legend"><li className="is-teal">同期稀释加权平均股数</li></ul><div className="financial-history-frame">{sharesReady?<FinancialHistoryPlot points={data.shares} from={data.from} to={data.to} unit="股" label="同期稀释加权股数" series={[{label:'稀释加权平均股数',tone:'teal'}]}/>:<p role="status">{missing}</p>}</div><p className="cash-comparison-note">沿同一股份与拆股口径；断档断线，不用期末股数替代。</p></section>
  </div>
  <CashGrowthSummary growth={growth} years={years} error={growthError}/>
  <details className="cash-comparison-data"><summary>查看对照原始数</summary>{!data.rows.length?<p>{missing}</p>:<><p className="cash-comparison-note">金额：{data.currency}；股数：股。与图表共用同一次读取结果。</p><ol>{visible.map(r=><li key={r.date}><header><strong>{r.date}</strong><small>{cashStatusNames[r.status]}{r.periodGap?' · 前期断档':''}</small></header><WorkspaceRecordFields metrics rows={[["营收",r.revenue??'—'],["现金资本支出",r.capex??'—'],["经营现金流",r.operating??'—'],["自由现金流",r.freeCash??'—'],["净利润",r.incomeComparable?r.income??'—':'口径不可比'],["稀释加权股数",r.shares??'—']]}/></li>)}</ol>{data.rows.length>20&&<WorkspaceFormActions><button type="button" disabled={page===0} onClick={()=>setPage(p=>p-1)}>上一页</button><span>第 {page+1} 页</span><button type="button" disabled={(page+1)*20>=data.rows.length} onClick={()=>setPage(p=>p+1)}>下一页</button></WorkspaceFormActions>}</>}</details>
  </div></details>
 </section>;
}
