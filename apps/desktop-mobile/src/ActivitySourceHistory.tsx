import {AnalysisDisclosure} from './AnalysisDisclosure';
import {AnalysisMoney} from './AnalysisMoney';
import {brokerChineseName} from './brokerHoldingIdentity';
import type {ActivityHistory,ActivityOrigin} from './brokerActivity';

const sections:Record<string,string>={'Withholding Tax':'预扣税','Dividends':'分红','Fees':'费用','Deposits & Withdrawals':'存取款','Interest':'利息'};
function Original({source,masked}:{source:ActivityOrigin;masked:boolean}){
 return <details className="analysis-secondary"><AnalysisDisclosure>原件位置与原文</AnalysisDisclosure><p>第 {source.page} 页 · 文本行 {source.line}–{source.end_line}</p>{!masked&&<pre className="analysis-source-original">{source.raw_lines.join('\n')}</pre>}</details>;
}
export function ActivitySourceHistory({history,masked,show,tradesOnly=false}:{history:ActivityHistory;masked:boolean;show:(v?:string|null)=>string;tradesOnly?:boolean}){
 if(!history.trades.length&&(tradesOnly||!history.cash.length))return null;
 return <details className="analysis-secondary analysis-source-history"><AnalysisDisclosure>{tradesOnly?'交易记录':'交易与现金'}</AnalysisDisclosure>
  {history.trades.length>0&&<section aria-label="月报交易原文"><h4>交易</h4>{history.trades.map(t=><details className="analysis-activity-record" key={`${t.source.sha256}:${t.source.page}:${t.source.line}`}><AnalysisDisclosure><span className="analysis-source-identity"><strong>{brokerChineseName({name:t.symbol,symbol:t.symbol})}</strong><small className="analysis-source-time">{t.date_time_as_printed.replace(',', ' ')}</small></span></AnalysisDisclosure>
   <p>{t.category==='Forex'?'外汇':'股票'} · {t.currency} · {t.reported_time_zone==='Eastern Time'?'原报美东时间':'原报未注明时区'}</p>
   <dl className="analysis-metrics">{[['数量',t.quantity],['成交价',t.trade_price],['收盘价',t.close_price],['交易款项',t.proceeds],['佣金／费用',t.commission],['成本基础',t.basis],['原报已实现盈亏',t.realized_profit],['按市值计价盈亏',t.mtm_profit]].map(([label,value])=><div key={label}><dt>{label}</dt><dd><AnalysisMoney amount={show(value)} change={!masked&&label?.includes('盈亏')?value:undefined} currency={label==='数量'?undefined:t.currency}/></dd></div>)}</dl><p>原报代码 {t.codes}</p><Original source={t.source} masked={masked}/>
  </details>)}</section>}
  {!tradesOnly&&history.cash.length>0&&<section aria-label="月报现金原文"><h4>现金</h4>{history.cash.map(c=><details className="analysis-activity-record" key={`${c.source.sha256}:${c.source.page}:${c.source.line}`}><AnalysisDisclosure>{sections[c.section]??'现金变动'} · {c.date_as_printed} · <AnalysisMoney amount={show(c.amount)} currency={c.currency}/></AnalysisDisclosure>{!masked&&<p>{c.description_as_printed}</p>}<Original source={c.source} masked={masked}/></details>)}</section>}

 </details>;
}
