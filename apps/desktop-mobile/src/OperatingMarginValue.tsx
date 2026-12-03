import type {OperatingMargin} from './reportedFinancialsRead';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
const statusNames={available:'可用',missing:'缺少同源营业收入或营业利润',non_positive_revenue:'营收非正，不计算营业利润率',overflow:'超出计算精度范围'};
export function OperatingMarginValue({value}:{value?:OperatingMargin}){
 if(!value)return null;
 return <WorkspaceRecordFields metrics rows={[["营业利润率",value.status==='available'?`${value.percent}%`:statusNames[value.status]],...(value.status==='available'?[["营业利润率口径","同原件营业利润 ÷ 营业收入；按所选期间，不年化"] as const]:[])]}/>;
}
