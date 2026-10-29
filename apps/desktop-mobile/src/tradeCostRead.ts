import type {ContributionSource} from "./contributionRead";

export type TradeCostItem={trade_id:string;account:string;at_ms:number;native_currency:string;native_fee:string;native_tax:string;report_currency:string;amount:string;fx_observation_ids:string[];fx_context_ids:string[]};
export type TradeCostReport={version:string;frozen_id:string;from_ms:number;to_ms:number;report_currency:string;status:"proven_trades"|"unknown";total?:string;items:TradeCostItem[];issue?:string};
export type TradeCostRequest=(operation:Record<string,unknown>)=>Promise<{portfolio_return_trade_fee_tax_cost?:TradeCostReport}|null>;

export async function readFrozenTradeCost(source:ContributionSource,request:TradeCostRequest):Promise<TradeCostReport>{
 const response=await request({action:"portfolio_return_trade_fee_tax_cost",id:source.id});
 const report=response?.portfolio_return_trade_fee_tax_cost;
 if(!report)throw new Error("冻结成交费税读取未返回结果");
 const expected=source.report.draft.query;
 if(report.version!=="frozen-confirmed-trade-fee-tax-v1"||report.frozen_id!==source.id||report.from_ms!==expected.from_ms||report.to_ms!==expected.summary.at_ms||report.report_currency!==expected.summary.currency){
  throw new Error("成交费税与所选收益冻结的标识、期间或币种不一致");
 }
 if(report.status==="unknown"&&(report.total!==undefined||report.items.length!==0)||report.status==="proven_trades"&&(report.total===undefined||report.items.length===0)){
  throw new Error("成交费税证明状态与金额不一致");
 }
 return report;
}
