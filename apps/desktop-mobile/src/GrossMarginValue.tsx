import type {GrossMargin} from './reportedFinancialsRead';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
export const grossMarginStatusNames={available:'可用',missing:'缺少同源营收或毛利润／营业成本',non_positive_revenue:'营收非正，不计算毛利率',conflicting_profit:'毛利润与营收减成本不一致',invalid_cost:'营业成本为负，需核对原件',overflow:'超出计算精度范围'};
export const grossMarginBasisNames={disclosed_profit:'原件毛利润 ÷ 营收',revenue_less_cost:'（营收 − 营业成本）÷ 营收'};
export function GrossMarginValue({value}:{value?:GrossMargin}){
 if(!value)return null;
 return <WorkspaceRecordFields metrics rows={[["毛利率",value.status==='available'?`${value.percent}%` :grossMarginStatusNames[value.status]],...(value.basis?[["毛利率口径",grossMarginBasisNames[value.basis]] as const] :[])]}/>;
}
