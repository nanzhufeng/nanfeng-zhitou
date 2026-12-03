import {FinancialSourceActions} from './FinancialSourceActions';
import type {ReactNode} from 'react';
import {WorkspaceIcon} from './WorkspaceIcon';
import {WorkspaceSectionTabs} from './WorkspaceSectionTabs';
import './cash-quality-confirmed.css';
export type CashQualityValues={asOf?:string;currency?:string;perShare?:string;perShareUnit?:string;amountUnit?:string;shareUnit?:string;operating?:string;capex?:string;freeCash?:string;dilutedShares?:string;shareCompensation?:string;sbcToFcf?:string;netIncome?:string;cfoToIncome?:string;fcfToIncome?:string};
export function CashQualityView({period,onPeriod,trendYears,onTrendYears,trendMetric,onTrendMetric,values,note,trend,onDetails,onResearch,onReminders}:{period:string;onPeriod:(period:string)=>void;trendYears:string;onTrendYears:(years:string)=>void;trendMetric:string;onTrendMetric:(metric:string)=>void;values?:CashQualityValues;note?:string;trend?:ReactNode;onDetails:()=>void;onResearch:()=>void;onReminders?:(trigger:HTMLButtonElement)=>void}){
 const amountUnit=values?.amountUnit??'单位待读取';
 const metric=(label:string,value:string|undefined,unit:string,tone?:string)=><div key={label}><span>{label}</span><strong className={tone}>{value??'—'}</strong><small>{value!==undefined&&!/^-?\d+(\.\d+)?$/.test(value)?'':unit}</small></div>;
 return <section className="cash-quality-confirmed-view" aria-label="每股现金质量">
  <div className="cash-quality-top"><section className="cash-per-share-panel"><header><h2><WorkspaceIcon name="coins"/>每股现金质量</h2><WorkspaceSectionTabs className="financial-control-tabs" label="现金质量期间" items={['TTM','年度','季度']} value={period} onChange={onPeriod}/></header><p>期间截至 {values?.asOf??'—'} · {values?.currency??'币种待读取'}</p><h3>每股自由现金流<abbr title="同期间自由现金流及稀释加权平均股数口径">ⓘ</abbr></h3><div className="cash-per-share-value"><strong>{values?.perShare??'—'}</strong><span>{values?.perShareUnit??'—'}</span></div></section>
   <section className="cash-per-share-trend"><header><h2>每股趋势</h2><WorkspaceSectionTabs className="financial-control-tabs" label="每股趋势年限" items={['3年','5年']} value={trendYears} onChange={onTrendYears}/><WorkspaceSectionTabs className="financial-control-tabs" label="每股趋势指标" items={['EPS','每股自由现金流']} value={trendMetric} onChange={onTrendMetric}/></header>{trend??<div className="cash-trend-empty" role="status"><WorkspaceIcon name="trend"/><span>暂无可比历史</span></div>}</section></div>
  <section className="cash-flow-composition"><header><h2>现金流构成</h2><span>{amountUnit}</span></header><div className="cash-flow-equation"><div><span>经营现金流</span><strong>{values?.operating??'—'}</strong></div><span className="cash-equation-operator">−</span><div><span>现金资本支出</span><strong>{values?.capex??'—'}</strong></div><span className="cash-equation-operator">=</span><div><span>自由现金流</span><strong>{values?.freeCash??'—'}</strong></div></div></section>
  <div className="cash-quality-bottom"><section><h2>股本与稀释</h2><div className="cash-quality-metric-grid">{metric('同期稀释加权平均股数',values?.dilutedShares,values?.shareUnit??'—')}{metric('股权激励',values?.shareCompensation,amountUnit,'is-purple')}{metric('SBC/FCF',values?.sbcToFcf,'%')}</div></section><section><h2>现金转化</h2><div className="cash-quality-metric-grid">{metric('净利润',values?.netIncome,amountUnit)}{metric('CFO/净利润',values?.cfoToIncome,'倍')}{metric('FCF/净利润',values?.fcfToIncome,'倍')}</div></section></div>
  {note&&<p className="cash-quality-reading-state" role="status">{note}</p>}
  <FinancialSourceActions className="cash-quality-actions" onDetails={onDetails} onResearch={onResearch} onReminders={onReminders}/>
 </section>;
}
