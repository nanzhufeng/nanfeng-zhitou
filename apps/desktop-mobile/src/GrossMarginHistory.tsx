import './gross-margin-history.css';
import {useState} from 'react';
import type {FinancialHistory} from './financialHistoryRead';
import {FinancialHistoryPlot} from './FinancialHistoryPlot';
import {grossMarginBasisNames,grossMarginStatusNames} from './GrossMarginValue';
export function GrossMarginHistory({history}:{history:FinancialHistory}){
 const [years,setYears]=useState('3年'),from=years==='3年'?history.three_year_from:history.from;
 const points=history.points.filter(p=>p.period_end>from);
 if(!points.some(p=>p.result.gross_margin?.status==='available'))return null;
 return <div className="cash-history-view gross-margin-history" aria-label="毛利率历史"><h4>毛利率历史</h4>
  <div className="gross-margin-ranges" role="group" aria-label="毛利率历史范围">{['3年','5年'].map(value=><button key={value} type="button" aria-pressed={years===value} onClick={()=>setYears(value)}>{value}</button>)}</div>
  <div className="financial-history-frame"><FinancialHistoryPlot points={points.map(p=>({date:p.period_end,gapBefore:p.gap_before,values:[p.result.gross_margin?.percent??null]}))} series={[{label:'毛利率',tone:'teal'}]} from={from} to={history.to} unit="%" label="毛利率历史"/></div>
  <p className="cash-comparison-note">单位：% · 缺失期间不补值</p><details className="gross-margin-data"><summary>查看毛利率历史数据</summary><div className="gross-margin-table"><table><caption>同一报告币、期间口径与两个读取时点</caption><thead><tr><th>期间截至</th><th>毛利率</th><th>口径</th></tr></thead><tbody>{points.map(p=>{const g=p.result.gross_margin;return <tr key={p.period_end}><td>{p.period_end}</td><td>{g?.percent==null?'—':`${g.percent}%`}</td><td>{g?.basis?grossMarginBasisNames[g.basis]:g?grossMarginStatusNames[g.status]:'缺少同源数据'}</td></tr>})}</tbody></table></div></details>
 </div>;
}
