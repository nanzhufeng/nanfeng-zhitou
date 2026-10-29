import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {pendingComparisonText,pendingTime,type PendingComparison} from './pendingSourceProtocol';
export function FundPendingComparisonFields({value,title='申请金额核对'}:{value:PendingComparison;title?:string}){const c=value.comparison;return <section className="fund-pending-comparison"><h4>{title}</h4><p role="status">{pendingComparisonText(value)}</p><WorkspaceRecordFields rows={[
 ['业务截止',value.cutoff_ms===null?'缺失，无法核对':pendingTime(value.cutoff_ms)],['知识截止',pendingTime(value.known_ms)],
 ...(c.status==='unknown'?[]:[['本地待确认申请金额',c.derived]] as const),...(c.status==='difference'?[["来源声明申请金额",c.stated],["差额（本地减来源）",c.difference]] as const:[])
 ]}/><details className="fund-pending-metadata"><summary>核对口径与来源标识</summary><WorkspaceRecordFields rows={[["申请口径","待确认申购申请金额"],["发布序列",value.knowledge_end],["参与请求",value.pending_order_ids.length?value.pending_order_ids.join('、'):'无参与请求'],["输入指纹",value.input_fingerprint],["算法",value.algorithm],...(c.status==='unknown'?[["原因标识",c.reason]] as const:[])]}/></details></section>}
