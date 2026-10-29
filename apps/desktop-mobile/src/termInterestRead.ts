import type {ContributionSource} from "./contributionRead";

export type TermInterestItem={deposit_id:string;settlement_id:string;account:string;settled_ms:number;native_currency:string;native_interest:string;native_tax:string;native_penalty:string;native_net_interest:string;report_currency:string;amount:string;fx_observation_ids:string[];fx_context_ids:string[]};
export type TermInterestReport={version:string;frozen_id:string;from_ms:number;to_ms:number;report_currency:string;status:"proven_settlements"|"unknown";total?:string;items:TermInterestItem[];issue?:string};
export type TermInterestRequest=(operation:Record<string,unknown>)=>Promise<{portfolio_return_settled_term_interest?:TermInterestReport}|null>;

export async function readFrozenTermInterest(source:ContributionSource,request:TermInterestRequest):Promise<TermInterestReport>{
 const response=await request({action:"portfolio_return_settled_term_interest",id:source.id});
 const report=response?.portfolio_return_settled_term_interest;
 if(!report)throw new Error("冻结定存净利息读取未返回结果");
 const expected=source.report.draft.query;
 if(report.version!=="frozen-settled-term-net-interest-v1"||report.frozen_id!==source.id||report.from_ms!==expected.from_ms||report.to_ms!==expected.summary.at_ms||report.report_currency!==expected.summary.currency){
  throw new Error("定存净利息与所选收益冻结的标识、期间或币种不一致");
 }
 if(report.status==="unknown"&&(report.total!==undefined||report.items.length!==0)||report.status==="proven_settlements"&&(report.total===undefined||report.items.length===0)){
  throw new Error("定存净利息证明状态与金额不一致");
 }
 return report;
}
