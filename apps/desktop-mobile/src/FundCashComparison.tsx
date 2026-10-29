import type {Comparison} from './FundAccountCash';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
export function fundCashUtc(value:string){const n=Number(value),date=new Date(n);return Number.isSafeInteger(n)&&Number.isFinite(date.getTime())?date.toISOString().replace('T',' ').replace('Z',' UTC'):'时点待核对';}
/** Display the core comparison verbatim; no client reconciliation or inferred cash posting. */
export function FundCashComparison({value,currency,stated,title}:{value:Comparison;currency:string;stated:string;title:string}){
 const money=(n:string)=>`${n} ${currency}`;
 const unknown=value.status==='unknown';
 const reason=unknown?(value.reason==='source_cash_conflict'?'同一截止的来源现金冲突':/[\u3400-\u9fff]/.test(value.reason)?value.reason:'当前账本或来源口径尚不能完整核对'):'';
 return <section className="fund-cash-comparison" aria-label={title}><h4>{title}<span>{value.status==='matched'?'已匹配':value.status==='difference'?'存在差额':'暂不能判定'}</span></h4>
  <WorkspaceRecordFields rows={[["本地已结算现金",unknown?'未知':money(value.derived)],["来源已结算现金",money(value.status==='difference'?value.stated:stated)],...(value.status==='difference'?[["差额（本地减来源）",money(value.difference)]] as const:unknown?[["差额（本地减来源）",'未知']] as const:[])]}/>
  {unknown&&<><p role="status">{reason}；不补零。</p><details><summary>核对原因记录</summary><WorkspaceRecordFields rows={[["原始原因",value.reason]]}/></details></>}
 </section>;
}
