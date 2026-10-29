import type {ContributionSource} from "./contributionRead";
import {DECLARED_CORRECTION_VERSION,validatePaidDividendCorrections,validateCorrectionDividendItems,type PaidDividendCorrection} from './paidDividendCorrectionRead';

export type DividendCashItem={cash_event_id:string;account:string;at_ms:number;source_ref:string;native_currency:string;native_amount:string;report_currency:string;amount:string;fx_observation_ids:string[];fx_context_ids:string[]};
export type DividendCashReport={version:string;frozen_id:string;from_ms:number;to_ms:number;report_currency:string;status:"proven_cash_declarations"|"unknown";total?:string;items:DividendCashItem[];issue?:string;paid_dividend_corrections?:PaidDividendCorrection[]};
export type DividendCashRequest=(operation:Record<string,unknown>)=>Promise<{portfolio_return_declared_dividend_cash?:DividendCashReport}|null>;

export async function readFrozenDividendCash(source:ContributionSource,request:DividendCashRequest):Promise<DividendCashReport>{
 const response=await request({action:"portfolio_return_declared_dividend_cash",id:source.id});
 const report=response?.portfolio_return_declared_dividend_cash;
 if(!report)throw new Error("冻结分红现金声明读取未返回结果");
 const expected=source.report.draft.query;
 if(!["frozen-declared-dividend-cash-v1",DECLARED_CORRECTION_VERSION].includes(report.version)||report.frozen_id!==source.id||report.from_ms!==expected.from_ms||report.to_ms!==expected.summary.at_ms||report.report_currency!==expected.summary.currency){
  throw new Error("分红现金声明与所选收益冻结的标识、期间或币种不一致");
 }
 if(report.status==="unknown"&&(report.total!==undefined||report.items.length!==0)||report.status==="proven_cash_declarations"&&(report.total===undefined||report.items.length===0)){
  throw new Error("分红现金声明证明状态与金额不一致");
 }
 if(report.status==='unknown'){
  if(report.paid_dividend_corrections!==undefined&&(!Array.isArray(report.paid_dividend_corrections)||report.paid_dividend_corrections.length!==0)
   ||report.version===DECLARED_CORRECTION_VERSION&&(typeof report.issue!=='string'||!report.issue.trim()))throw new Error('分红现金声明未知状态与来源证明不一致');
  return report;
 }
 validatePaidDividendCorrections(source,report.version,report.paid_dividend_corrections,report.items.map(i=>({id:i.cash_event_id,account:i.account,currency:i.native_currency,at_ms:i.at_ms,amount:i.native_amount,source_ref:i.source_ref,kind:'Dividend'})));
 validateCorrectionDividendItems(source,report);
 return report;
}
