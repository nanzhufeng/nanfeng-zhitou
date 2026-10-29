import {WorkspaceRecordFields} from './WorkspaceRecordFields';
export type ReadConversion={amount:string|null;rate:string|null;status:string;observation_ids:string[];context_ids:string[];issue:string|null};
const statuses:Record<string,string>={native_currency:'原币，无需换算',direct:'直接汇率',explicit_path:'明确路径换算',not_available:'不可换算'};
/** Read the supplied conversion. Never calculate, select or repair an FX value. */
export function FinancialConversionRead({value,from,to,label}:{value:ReadConversion|null|undefined;from:string;to:string;label:string}){
 return <section className="financial-conversion-read"><h5>{label}换算</h5><WorkspaceRecordFields rows={[["报告币金额",`${value?.amount??"未知"} ${to}`],["币种方向",`${from} → ${to}`],["汇率",value?.rate??"未知"],["换算状态",value?statuses[value.status]??"未知状态":"未提供换算结果"]]}/>{value?.issue&&<p role="status">换算来源存在缺口，请核对来源。</p>}<details><summary>{label}换算来源</summary><WorkspaceRecordFields rows={[["来源观测",value?.observation_ids.join("、")||"无"],["来源上下文",value?.context_ids.join("、")||"无"],["原始状态",value?.status??"未提供"],["原始缺口",value?.issue??"未报告"]]}/></details></section>;
}
