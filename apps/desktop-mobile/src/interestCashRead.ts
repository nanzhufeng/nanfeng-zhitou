import type {ContributionSource} from "./contributionRead";
import type {DividendCashReport} from "./dividendCashRead";

export type InterestCashReport=DividendCashReport;
export type InterestCashRequest=(operation:Record<string,unknown>)=>Promise<{portfolio_return_declared_interest_cash?:InterestCashReport}|null>;

export async function readFrozenInterestCash(source:ContributionSource,request:InterestCashRequest):Promise<InterestCashReport>{
 const response=await request({action:"portfolio_return_declared_interest_cash",id:source.id});
 const report=response?.portfolio_return_declared_interest_cash;
 if(!report)throw new Error("冻结利息现金声明读取未返回结果");
 const expected=source.report.draft.query;
 if(report.version!=="frozen-declared-interest-cash-v1"||report.frozen_id!==source.id||report.from_ms!==expected.from_ms||report.to_ms!==expected.summary.at_ms||report.report_currency!==expected.summary.currency){
  throw new Error("利息现金声明与所选收益冻结的标识、期间或币种不一致");
 }
 if(report.status==="unknown"&&(report.total!==undefined||report.items.length!==0)||report.status==="proven_cash_declarations"&&(report.total===undefined||report.items.length===0)){
  throw new Error("利息现金声明证明状态与金额不一致");
 }
 return report;
}
