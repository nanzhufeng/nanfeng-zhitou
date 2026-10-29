import type {ContributionSource} from "./contributionRead";

export type FeeTaxCashItem={cash_event_id:string;account:string;at_ms:number;category:"fee"|"tax";source_ref:string;native_currency:string;native_amount:string;report_currency:string;amount:string;fx_observation_ids:string[];fx_context_ids:string[]};
export type FeeTaxCashReport={version:string;frozen_id:string;from_ms:number;to_ms:number;report_currency:string;status:"proven_cash_declarations"|"unknown";total?:string;items:FeeTaxCashItem[];issue?:string};
export type FeeTaxCashRequest=(operation:Record<string,unknown>)=>Promise<{portfolio_return_declared_fee_tax_cash?:FeeTaxCashReport}|null>;

const negative=(value:unknown)=>typeof value==="string"&&/^-\d+(?:\.\d+)?$/.test(value)&&!/^-(?:0+(?:\.0+)?)$/.test(value);
const decimalEqual=(left:string,right:string)=>{
 const canonical=(value:string)=>value.replace(/(\.\d*?)0+$/,"$1").replace(/\.$/,"").replace(/^-0+(?=\d)/,"-");
 return canonical(left)===canonical(right);
};

export async function readFrozenFeeTaxCash(source:ContributionSource,request:FeeTaxCashRequest):Promise<FeeTaxCashReport>{
 const response=await request({action:"portfolio_return_declared_fee_tax_cash",id:source.id});
 const report=response?.portfolio_return_declared_fee_tax_cash;
 if(!report)throw new Error("冻结费用税款现金声明读取未返回结果");
 const expected=source.report.draft.query;
 if(report.version!=="frozen-declared-fee-tax-cash-v1"||report.frozen_id!==source.id||report.from_ms!==expected.from_ms||report.to_ms!==expected.summary.at_ms||report.report_currency!==expected.summary.currency){
  throw new Error("费用税款现金声明与所选收益冻结的标识、期间或币种不一致");
 }
 if(!Array.isArray(report.items)||report.status==="unknown"&&(report.total!==undefined||report.items.length!==0)
   ||report.status==="proven_cash_declarations"&&(!negative(report.total)||report.items.length===0)
   ||!(["unknown","proven_cash_declarations"] as unknown[]).includes(report.status)){
  throw new Error("费用税款现金声明证明状态与金额不一致");
 }
 const ids=new Set<string>();
 if(report.items.some(item=>!item||!item.cash_event_id||ids.has(item.cash_event_id)||!ids.add(item.cash_event_id)
   ||!item.account||!item.source_ref||!(["fee","tax"] as unknown[]).includes(item.category)
   ||item.at_ms<=report.from_ms||item.at_ms>report.to_ms||item.report_currency!==report.report_currency
   ||!item.native_currency||!Array.isArray(item.fx_observation_ids)||!Array.isArray(item.fx_context_ids)
   ||!negative(item.native_amount)||!negative(item.amount)
   ||item.native_currency===report.report_currency&&!decimalEqual(item.amount,item.native_amount)
   ||item.native_currency!==report.report_currency&&(!item.fx_observation_ids.length||!item.fx_context_ids.length))){
  throw new Error("费用税款现金声明原始事件或换算证明不一致");
 }
 return report;
}
