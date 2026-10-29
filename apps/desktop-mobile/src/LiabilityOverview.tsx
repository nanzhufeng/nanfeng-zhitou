import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {FinancialConversionRead} from './FinancialConversionRead';
import './financial-report-read.css';
type Conversion={amount:string|null;rate:string|null;status:string;observation_ids:string[];context_ids:string[];issue:string|null};
export type NetWorthReport={
  currency:string;at_ms:number;known_ms:number;asset_fingerprint:string;
  asset_total:string|null;liability_total:string|null;net_assets:string|null;status:string;
  rows:{account:string;label:string;currency:string;outstanding_principal:string|null;
    accrued_interest:string|null;liability_balance:string|null;converted_liability:Conversion|null;
    history_event_id:string|null;liability_event_ids:string[];issue:string|null}[];
};

const issueText:Record<string,string>={
  liability_history_missing:"缺少本人确认的零负债历史起点，不能把未知负债当作零。",
  liability_history_invalid:"零负债历史修订链无法重放，负债与净资产保持 未知。",
  liability_fx_missing_or_invalid:"缺少可用汇率或精确本地权限证明，跨币负债保持 未知。",
  liability_decimal_limit:"负债金额超出精确计算范围。",
  liability_projection_invalid:"负债历史或事件无法按该时点重放。",
};

export function LiabilityOverview({report,onOpenPortfolio}:{report:NetWorthReport;onOpenPortfolio?:(accountId:string)=>void}){
 const known=report.status==="book_estimate"&&report.net_assets!==null;
 return <section aria-label="范围净资产与负债来源" className="ledger-section financial-report-read workspace-form-layout">
  <h2>范围净资产估算 {known?report.net_assets:"未知"} {report.currency}</h2>
  <WorkspaceRecordFields rows={[["资产",report.asset_total??"未知"],["负债",report.liability_total??"未知"],["业务时点",new Date(report.at_ms).toISOString()],["知识截止",new Date(report.known_ms).toISOString()]]}/>
  <p>只覆盖本次资产汇总所选账户与基金范围，不是完整个人净资产或官方对账结果。负债本金与应计利息来自当前身份的独立负债事实；实际借还款现金须在账户维护中逐项核对。缺历史、汇率或资产估值时不提供净值。</p>
  <details><summary>资产来源指纹</summary><p>{report.asset_fingerprint}</p></details>
  {report.rows.length===0?<p>本次资产范围没有账本账户；不表示其他账户没有负债。</p>:<div className="financial-report-accounts">{report.rows.map(row=><article className="financial-account-read" key={row.account}>
   <h3>{row.label} · {row.currency}</h3>{row.liability_balance===null?<p role="status">负债余额 未知</p>:<><WorkspaceRecordFields rows={[["未偿本金",row.outstanding_principal??"未知"],["应计利息",row.accrued_interest??"未知"],["原币负债",`${row.liability_balance} ${row.currency}`]]}/><FinancialConversionRead label="负债" value={row.converted_liability} from={row.currency} to={report.currency}/></>}
   {row.issue&&<p role="status">{issueText[row.issue]??(/[\u4e00-\u9fff]/.test(row.issue)?row.issue:"负债来源尚无法核对，请展开来源记录查看详情。")}</p>}
   <details><summary>核对负债与汇率来源</summary><WorkspaceRecordFields rows={[["原始缺口",row.issue??"未报告"],["零负债起点",row.history_event_id??"未知"],["负债事件",row.liability_event_ids.join("、")||"无已确认事件"],["换算状态",row.converted_liability?.status??"未知"],["汇率",row.converted_liability?.rate??"无"],["汇率观测",row.converted_liability?.observation_ids.join("、")||"无"],["来源上下文",row.converted_liability?.context_ids.join("、")||"无"]]}/></details>
   {onOpenPortfolio&&<WorkspaceFormActions><button type="button" className="secondary" aria-label={`查看${row.label}负债事实与现金核对`} onClick={()=>onOpenPortfolio(row.account)}>查看该账户负债与现金核对</button></WorkspaceFormActions>}
  </article>)}</div>}
 </section>;
}
