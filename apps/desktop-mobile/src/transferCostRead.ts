import type {ContributionSource} from "./contributionRead";

export type TransferCostItem={debit_id:string;credit_id:string;at_ms:number;native_currency:string;native_fee:string;native_tax:string;report_currency:string;amount:string;fx_observation_ids:string[];fx_context_ids:string[]};
export type TransferCostReport={version:string;frozen_id:string;from_ms:number;to_ms:number;report_currency:string;status:"proven_pairs"|"unknown";total?:string;items:TransferCostItem[];issue?:string};
export type TransferCostRequest=(operation:Record<string,unknown>)=>Promise<{portfolio_return_transfer_fee_tax_cost?:TransferCostReport}|null>;

export async function readFrozenTransferCost(source:ContributionSource,request:TransferCostRequest):Promise<TransferCostReport>{
 const response=await request({action:"portfolio_return_transfer_fee_tax_cost",id:source.id});
 const report=response?.portfolio_return_transfer_fee_tax_cost;
 if(!report)throw new Error("冻结转账费税读取未返回结果");
 const expected=source.report.draft.query;
 if(report.frozen_id!==source.id||report.from_ms!==expected.from_ms||report.to_ms!==expected.summary.at_ms||report.report_currency!==expected.summary.currency){
  throw new Error("转账费税与所选收益冻结的标识、期间或币种不一致");
 }
 if(report.status==="unknown"&&(report.total!==undefined||report.items.length!==0)||report.status==="proven_pairs"&&(report.total===undefined||report.items.length===0)){
  throw new Error("转账费税证明状态与金额不一致");
 }
 return report;
}
