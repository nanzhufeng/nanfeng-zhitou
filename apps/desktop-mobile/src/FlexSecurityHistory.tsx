import {useState} from 'react';
import {AnalysisMoney} from './AnalysisMoney';
import {AnalysisDisclosure} from './AnalysisDisclosure';
import {FlexOriginal,type FlexEvidence} from './FlexDailyAmounts';

export type FlexHistoryRecord={date:string;row:FlexEvidence;issues:string[]};
export type FlexContract={date:string;conid:string;symbol:string;description:string;currency:string;asset_category:string;sub_category:string;multiplier:string;security_id:string|null;security_id_type:string|null;row:FlexEvidence};
export type FlexSecurityEvidence={version:string;sha256:string;contracts:FlexContract[];executions:FlexHistoryRecord[];cash:FlexHistoryRecord[];issues:string[]};
export type FlexAccountEvidence={version:string;sha256:string;dates:string[];unlinked_executions:FlexHistoryRecord[];unlinked_cash:FlexHistoryRecord[]};
const labels:Record<string,string>={BUY:'买入',SELL:'卖出',Dividends:'股息','Withholding Tax':'预扣税','Other Fees':'其他费用','Deposits/Withdrawals':'账户存取','Broker Interest Paid':'借款利息','Broker Interest Received':'现金利息'};
function Record({value}:{value:FlexHistoryRecord}){
 const [open,setOpen]=useState(false),a=value.row.attributes,execution=value.row.section==='Trades';
 return <details className="analysis-activity-record" open={open} onToggle={e=>setOpen(e.currentTarget.open)}>
  <summary><strong>{execution?(a.assetCategory==='CASH'?'外汇执行':'证券执行'):'现金记录'} · {labels[a.buySell??a.type??'']??a.buySell??a.type??'原报记录'}</strong><small>报告日期 {value.date}</small></summary>
  {open&&<><dl className="analysis-record-fields">
   {(['dateTime','tradeDate','reportDate','settleDateTarget','settleDate','availableForTradingDate'] as const).filter(k=>a[k]).map(k=><div key={k}><dt>{{dateTime:'原报时刻',tradeDate:'交易日期',reportDate:'报告日期',settleDateTarget:'目标结算日期',settleDate:'结算日期',availableForTradingDate:'可交易日期'}[k]}</dt><dd>{a[k]}</dd></div>)}
   {a.quantity&&<div><dt>原报数量</dt><dd>{a.quantity}</dd></div>}
   {(['tradePrice','tradeMoney','proceeds','netCash','amount','taxes','fifoPnlRealized'] as const).filter(k=>a[k]).map(k=><div key={k}><dt>{{tradePrice:'原币成交价',tradeMoney:'原币成交金额',proceeds:'原币交易收支',netCash:'源报净现金',amount:'原币现金金额',taxes:'原币税款',fifoPnlRealized:'源报FIFO已实现'}[k]}</dt><dd><AnalysisMoney amount={a[k]} currency={a.currency}/></dd></div>)}
   {a.ibCommission&&<div><dt>原报佣金</dt><dd><AnalysisMoney amount={a.ibCommission} currency={a.ibCommissionCurrency}/></dd></div>}
  </dl>{value.issues.map(s=><p key={s}>{s}</p>)}<FlexOriginal row={value.row}/></>}
 </details>;
}
function Contract({value}:{value:FlexContract}){
 const [open,setOpen]=useState(false);
 return <details open={open} onToggle={e=>setOpen(e.currentTarget.open)}><summary>合约 {value.conid} · {value.date}</summary>{open&&<><p style={{overflowWrap:'anywhere'}}>{value.description} · {value.symbol} · {value.sub_category} · {value.currency} · 乘数 {value.multiplier}</p><FlexOriginal row={value.row}/></>}</details>;
}
export function FlexSecurityHistory({value,masked}:{value:FlexSecurityEvidence;masked:boolean}){
 return <section className="analysis-card" aria-label="证券执行与现金来源"><details className="analysis-secondary"><AnalysisDisclosure><span>执行与现金原报</span><small>{value.executions.length} / {value.cash.length} 笔</small></AnalysisDisclosure>{masked?<p>金额与原报明细已隐藏。</p>:<>
  <p>成交、现金和月度MTM分别保留。源报FIFO已实现不代表本软件认证累计收益；修订、取消和配对关系见原文，未合并记账。</p>
  {value.executions.map((r,i)=><Record key={'e'+i} value={r}/>)}{value.cash.map((r,i)=><Record key={'c'+i} value={r}/>)}
  <details><summary>证券合约来源 · {value.contracts.length} 份</summary>{value.contracts.map((c,i)=><Contract key={i} value={c}/>)}</details>
  <p style={{overflowWrap:'anywhere'}}>原件 {value.sha256}</p>
 </>}</details></section>;
}
export function FlexAccountHistory({value,masked}:{value:FlexAccountEvidence;masked:boolean}){
 return <details className="analysis-secondary" aria-label="账户其他执行与现金来源"><AnalysisDisclosure><span>账户其他执行与现金</span><small>{value.unlinked_executions.length} / {value.unlinked_cash.length} 笔</small></AnalysisDisclosure>{masked?<p>金额与原报明细已隐藏。</p>:<><p>外汇及未能唯一关联证券的原记录，不按股票代码或现金摘要推断归属。</p>{value.unlinked_executions.map((r,i)=><Record key={'e'+i} value={r}/>)}{value.unlinked_cash.map((r,i)=><Record key={'c'+i} value={r}/>)}</>}</details>;
}
