import {validateMixedFactors,add,mul,exact,equal,type MixedFactors} from './mixedFactorsRead';
import {validateGeneralFactors,type GeneralFactors} from './generalFactorsRead';
import {ADDITIVE_CORRECTION_VERSION,validatePaidDividendCorrections,validateUnavailablePaidDividendCorrections,validatePaidCorrectionContributionMoney,type PaidDividendCorrection} from './paidDividendCorrectionRead';
export type ContributionDetailKind="external_cash_flow"|"realized"|"unrealized"|"price"|"dividend"|"fee"|"tax"|"fx";
export type ContributionDetail={kind:ContributionDetailKind;amount?:string;issue?:string};
export type AccountFxSplit={version:string;frozen_id:string;from_ms?:number|null;to_ms?:number|null;native_change_at_closing_rate?:string|null;fx_change?:string|null;issue?:string|null;items:{source:{account:string;native_currency:string;report_currency:string;closing?:{rate:string};fx_observation_ids:string[];fx_context_ids:string[]};native_change_at_closing_rate:string;fx_change:string}[]};
export type SecurityPnl={version:string;frozen_id:string;from_ms:number;to_ms:number;issue?:string|null;items:{account:string;catalog:string;instrument:string;currency:string;realized_change?:string|null;unrealized_change?:string|null;security_pnl?:string|null;issue?:string|null;opening?:{position:{account:string;catalog:string;instrument:string;currency:string;as_of_ms:number;input_fingerprint:string};market_ids:string[];post_action_quote_id?:string|null}|null;closing?:{position:{account:string;catalog:string;instrument:string;currency:string;as_of_ms:number;input_fingerprint:string};market_ids:string[];post_action_quote_id?:string|null}|null}[]};
export type SecurityReporting={version:string;frozen_id:string;from_ms:number;to_ms:number;report_currency:string;issue?:string|null;items:{account:string;catalog:string;instrument:string;realized_change:string;unrealized_change:string;security_pnl:string;source:{account:string;native_currency:string;report_currency:string;closing:{rate:string};fx_observation_ids:string[];fx_context_ids:string[]}}[]};
export type PilSecuritySource={catalog:string;instrument:string;listing:string;listing_revision:number;symbol:string;raw_id:string;raw_sha256:string;stable_id:string};
export type PilSecurityIncome={cash_event_id:string;account:string;security:PilSecuritySource;native_currency:string;native_amount:string;amount:string};
export type SecurityAttribution={version:string;frozen_id:string;from_ms:number;to_ms:number;currency:string;cash:{id:string;account:string;currency:string;at_ms:number;amount:string;kind:"Dividend"|"Interest"|"Fee"|"Tax"|"PaymentInLieu";source:string;security?:PilSecuritySource}[];trades:Record<string,unknown>[];costs:{id:string;account:string;catalog:string;instrument:string;currency:string;at_ms:number;fee:string;tax:string;source:string}[];price?:string;dividend?:string;interest?:string;fee?:string;tax?:string;fx?:string;total?:string;issue?:string;payment_in_lieu?:string;payment_in_lieu_items?:PilSecurityIncome[];paid_dividend_corrections?:PaidDividendCorrection[]};
export type ContributionFlow={flow_id:string;at_ms:number;report_currency:string;amount:string};
export type ContributionReport={version:string;request:{report_currency:string;from_ms:number;to_ms:number;components?:{component_id:string;external_flows?:ContributionFlow[]}[]};status:"certified"|"not_available";components:{component_id:string;money_contribution?:string;issue?:string}[];total_money_contribution?:string;details?:ContributionDetail[];account_fx_split?:AccountFxSplit;security_pnl?:SecurityPnl;security_reporting?:SecurityReporting;security_attribution?:SecurityAttribution;mixed_fund_factors?:MixedFactors;general_mixed_factors?:GeneralFactors};
export type ContributionSource={id:string;contribution_version?:string|null;general_factor_version?:string|null;report:{draft:{query:{from_ms:number;summary:{at_ms:number;currency:string}}}}};
export type ContributionRequest=(operation:Record<string,unknown>)=>Promise<{portfolio_return_contribution?:ContributionReport;portfolio_return_transfer_fee_tax_cost?:import("./transferCostRead").TransferCostReport;portfolio_return_trade_fee_tax_cost?:import("./tradeCostRead").TradeCostReport;portfolio_return_settled_term_interest?:import("./termInterestRead").TermInterestReport;portfolio_return_declared_dividend_cash?:import("./dividendCashRead").DividendCashReport;portfolio_return_declared_interest_cash?:import("./interestCashRead").InterestCashReport;portfolio_return_declared_fee_tax_cash?:import("./feeTaxCashRead").FeeTaxCashReport}|null>;

export function contributionIssue(reason:string):string{
 if(reason==="frozen_contribution_total_mismatch")return "分项总额与冻结区间盈亏不一致，未认证";
 if(reason==="fund_contribution_flow_allocation_unproven")return "基金申购赎回的分项资金流归属尚未证明";
 const names:Record<string,string>={contribution_request_invalid:"贡献计算范围不完整或超出支持范围",component_id_missing:"缺少账户标识",component_id_duplicate:"账户标识重复",opening_snapshot_missing:"缺少完整期初估值",closing_snapshot_missing:"缺少完整期末估值",opening_snapshot_time_mismatch:"期初估值时间不一致",closing_snapshot_time_mismatch:"期末估值时间不一致",opening_snapshot_currency_mismatch:"期初估值币种不一致",closing_snapshot_currency_mismatch:"期末估值币种不一致",external_flow_id_missing:"缺少外部现金流标识",external_flow_id_duplicate:"外部现金流重复",external_flow_outside_interval:"外部现金流不在本期间",external_flow_currency_mismatch:"外部现金流币种不一致",contribution_decimal_limit:"金额超出精确计算范围",contribution_report_not_available:"该收益冻结本身未完整认证",frozen_return_not_certified:"该收益冻结未形成完整金额收益",frozen_return_dimension_not_preserved:"该收益冻结未保留此维度的严格可加总来源"};
 return reason.split("|").map(code=>names[code]??`未识别的来源问题（${code}）`).join("；");
}

export function contributionDetailLabel(kind:ContributionDetailKind):string{
 return {external_cash_flow:"外部资金流",realized:"已实现",unrealized:"未实现",price:"价格",dividend:"分红",fee:"费用",tax:"税费",fx:"汇率"}[kind];
}

export async function readFrozenContribution(source:ContributionSource,request:ContributionRequest):Promise<ContributionReport>{
  const response=await request({action:"portfolio_return_contribution",id:source.id});
  if(!response?.portfolio_return_contribution)throw new Error("账户金额贡献读取未返回结果");
  if(source.contribution_version && (source.contribution_version!=="frozen-money-contribution-v3-paired-boundaries"
    || response.portfolio_return_contribution.version!==source.contribution_version))throw new Error("账户贡献算法与所选冻结版本不一致");
  if(!source.contribution_version && response.portfolio_return_contribution.version==="frozen-money-contribution-v3-paired-boundaries")throw new Error("旧冻结未授权配对转移贡献算法");
  const expected=source.report.draft.query,actual=response.portfolio_return_contribution.request;
  const split=response.portfolio_return_contribution.account_fx_split;
  const securities=response.portfolio_return_contribution.security_pnl;
  const reporting=response.portfolio_return_contribution.security_reporting;
  const additive=response.portfolio_return_contribution.security_attribution;
  const mixed=response.portfolio_return_contribution.mixed_fund_factors;
  await validateGeneralFactors(response.portfolio_return_contribution.general_mixed_factors,source,response.portfolio_return_contribution);
  if(mixed)await validateMixedFactors(mixed,source,response.portfolio_return_contribution.total_money_contribution);
  if(additive){
    const correction=additive.version===ADDITIVE_CORRECTION_VERSION;
    if(correction)validatePaidCorrectionContributionMoney(source,response.portfolio_return_contribution);
    const pil=additive.version==="frozen-security-cash-additive-v2-pil"||(correction&&additive.cash.some(c=>c.kind==='PaymentInLieu'));
    if(additive.issue)validateUnavailablePaidDividendCorrections(source,additive);
    else validatePaidDividendCorrections(source,additive.version,additive.paid_dividend_corrections,additive.cash);
    const fields=[additive.price,additive.dividend,additive.interest,additive.fee,additive.tax,additive.fx,additive.total,...(pil?[additive.payment_in_lieu]:[])];
    const pilItems=additive.payment_in_lieu_items??[];
    const validSecurity=(s:PilSecuritySource|undefined)=>!!s&&[s.catalog,s.instrument,s.listing,s.symbol,s.raw_id,s.stable_id].every(v=>typeof v==='string'&&v.length>0)&&Number.isSafeInteger(s.listing_revision)&&s.listing_revision>0&&typeof s.raw_sha256==='string'&&/^[0-9a-fA-F]{64}$/.test(s.raw_sha256);
    const accounts=new Set(split?.items.map(i=>i.source.account));
    const ids=new Set<string>();
    if(!["frozen-security-cash-additive-v1","frozen-security-cash-additive-v2-pil",ADDITIVE_CORRECTION_VERSION].includes(additive.version) || additive.frozen_id!==source.id
      || additive.from_ms!==expected.from_ms || additive.to_ms!==expected.summary.at_ms || additive.currency!==expected.summary.currency
      || !Array.isArray(additive.cash)||!Array.isArray(additive.trades)||!Array.isArray(additive.costs)||!Array.isArray(pilItems)
      || (!pil&&(additive.payment_in_lieu!==undefined||pilItems.length>0))
      || (pil&&!additive.issue&&(pilItems.length===0||pilItems.length!==additive.cash.filter(c=>c.kind==='PaymentInLieu').length))
      || pilItems.some((item,index)=>{
        const cash=additive.cash.find(c=>c.id===item.cash_event_id);
        return !cash||cash.kind!=='PaymentInLieu'||cash.account!==item.account||cash.currency!==item.native_currency||cash.amount!==item.native_amount||!validSecurity(item.security)||!validSecurity(cash.security)
          || ["catalog","instrument","listing","listing_revision","symbol","raw_id","raw_sha256","stable_id"].some(k=>item.security[k as keyof PilSecuritySource]!==cash.security![k as keyof PilSecuritySource])
          || typeof item.amount!=='string'||! /^-?\d+(\.\d+)?$/.test(item.amount)||pilItems.slice(0,index).some(old=>old.cash_event_id===item.cash_event_id);
      })
      || (additive.issue ? fields.some(v=>v!==undefined&&v!==null) : !reporting || !!reporting.issue || !split || !!split.issue
        || additive.total!==response.portfolio_return_contribution.total_money_contribution || additive.fx!==split.fx_change
        || fields.some(v=>typeof v!=="string"||! /^-?\d+(\.\d+)?$/.test(v)))
      || additive.costs.some(c=>{
        const trade=additive.trades.find(t=>t.id===c.id);
        if(ids.has(c.id))return true;ids.add(c.id);
        return !trade || !reporting?.items.some(i=>i.account===c.account&&i.catalog===c.catalog&&i.instrument===c.instrument&&i.source.native_currency===c.currency)
          || ["account","catalog","instrument","currency","fee","tax","source"].some(k=>trade[k]!==c[k as keyof typeof c])
          || Number(trade.trade_ms)!==c.at_ms || c.at_ms<=expected.from_ms || c.at_ms>expected.summary.at_ms;
      }) || additive.cash.some(c=>{
        if(ids.has(c.id))return true;ids.add(c.id);
        return !accounts.has(c.account)|| !c.source || !["Dividend","Interest","Fee","Tax",...(pil?["PaymentInLieu"]:[])].includes(c.kind)
          || (c.kind==='PaymentInLieu'?!validSecurity(c.security):c.security!==undefined)
          || c.at_ms<=expected.from_ms||c.at_ms>expected.summary.at_ms
          || !split?.items.some(i=>i.source.account===c.account&&i.source.native_currency===c.currency);
      }))throw new Error("可加总归因不属于所选冻结或完整来源");
    if(correction&&pil&&!additive.issue){
      // Bind independent PIL to the same immutable source, then check money
      // equality with existing exact arithmetic; do not recompute returns.
      const frozen=source as unknown as {owner:string;report:{sources:{flows:{id:string;owner:string;account:string;currency:string;at_ms:number;amount:string;source:string;proof?:string;fixed_external?:boolean}[];income_classifications:Record<string,string>};draft:{choices:{id:string;kind:{kind:string;category?:string;source_ref?:string;not_transfer_confirmed?:boolean}}[]}}};
      const fail=():never=>{throw new Error('独立代偿股息与所选冻结的来源或精确金额不一致');};
      const flows=frozen.report.sources?.flows,choices=frozen.report.draft.choices;
      if(!Array.isArray(flows)||!Array.isArray(choices))fail();
      for(const item of pilItems){
        const cash=additive.cash.find(c=>c.id===item.cash_event_id)!;
        const matching=flows.filter(f=>f.id===cash.id),selected=choices.filter(c=>c.id===cash.id);
        if(matching.length!==1||selected.length!==1)fail();
        const flow=matching[0],choice=selected[0].kind;
        if(flow.owner!==frozen.owner||flow.account!==cash.account||flow.currency!==cash.currency||flow.at_ms!==cash.at_ms||flow.amount!==cash.amount||flow.fixed_external!==false
          ||frozen.report.sources.income_classifications?.[flow.id]!=='payment_in_lieu'||choice.kind!=='within'||choice.category!=='payment_in_lieu'||!choice.not_transfer_confirmed||!flow.proof||choice.source_ref!==flow.proof
          ||cash.source!==`${choice.source_ref}:${flow.source}`)fail();
        const recorded=JSON.parse(flow.source),evidence=recorded.event?.evidence,raw=evidence?.raw;
        if(!Array.isArray(raw)||raw.some(v=>!Number.isInteger(v)||v<0||v>255)||evidence.source!=='ibkr-flex-economic-event-v1')fail();
        const decoded=JSON.parse(new TextDecoder('utf-8',{fatal:true}).decode(new Uint8Array(raw)));
        // Economic evidence may preserve the original reviewed-order envelope.
        const provenance=decoded.provenance??decoded,security=provenance.mapping?.security;
        if(provenance.kind!=='payment_in_lieu'||provenance.mapping?.account!==cash.account||!security||security.currency!==cash.currency
          ||provenance.raw_id!==cash.security!.raw_id||provenance.raw_sha256!==cash.security!.raw_sha256||provenance.record?.stable_id!==cash.security!.stable_id
          ||choice.source_ref!==`broker-economic:${provenance.raw_id}:${provenance.record?.stable_id}`
          ||['catalog','instrument','listing','symbol'].some(k=>security[k]!==cash.security![k as keyof PilSecuritySource])||security.revision!==cash.security!.listing_revision)fail();
        const rate=split!.items.find(i=>i.source.account===cash.account&&i.source.native_currency===cash.currency)!.source.closing?.rate;
        if(!rate||exact(rate).n<=0n||!equal(exact(item.amount),mul(exact(item.native_amount),exact(rate))))fail();
      }
      const sum=(values:(string|undefined)[])=>values.reduce<ReturnType<typeof exact>>((a,v)=>add(a,exact(v)),exact('0'));
      if(!equal(exact(additive.payment_in_lieu),sum(pilItems.map(i=>i.amount)))
        ||!equal(exact(additive.total),sum([additive.price,additive.dividend,additive.interest,additive.fee,additive.tax,additive.fx,additive.payment_in_lieu])))fail();
    }
  }
  if(reporting){
    const keys=new Set<string>();
    if(reporting.version!=="frozen-security-closing-rate-pnl-v1" || reporting.frozen_id!==source.id
      || reporting.from_ms!==expected.from_ms || reporting.to_ms!==expected.summary.at_ms
      || reporting.report_currency!==expected.summary.currency || !Array.isArray(reporting.items)
      || (reporting.issue ? reporting.items.length!==0 : !securities || !!securities.issue || !split || !!split.issue || split.from_ms!==expected.from_ms || split.to_ms!==expected.summary.at_ms || reporting.items.length!==securities.items.length)
      || reporting.items.some(item=>{
        const key=`${item.account}:${item.catalog}:${item.instrument}`;
        if(keys.has(key))return true;keys.add(key);
        const native=securities?.items.find(n=>n.account===item.account&&n.catalog===item.catalog&&n.instrument===item.instrument);
        const proof=split?.items.find(n=>n.source.account===item.account)?.source;
        const rate=proof?.closing?.rate;
        const equalIds=(a:string[],b:string[])=>Array.isArray(a)&&Array.isArray(b)&&a.length===b.length&&a.every((id,i)=>id===b[i]);
        return !native || !!native.issue || !proof || !item.source || item.source.account!==item.account
          || item.source.native_currency!==native.currency || item.source.report_currency!==expected.summary.currency
          || !rate || item.source.closing?.rate!==rate
          || !equalIds(item.source.fx_observation_ids,proof.fx_observation_ids)
          || !equalIds(item.source.fx_context_ids,proof.fx_context_ids)
          || [item.realized_change,item.unrealized_change,item.security_pnl].some(v=>typeof v!=="string"||! /^-?\d+(\.\d+)?$/.test(v));
      }))throw new Error("证券报告币视图不属于所选冻结、证券或汇率来源");
  }
  if(securities && (securities.version!=="frozen-native-security-pnl-v1" || securities.frozen_id!==source.id || securities.from_ms!==expected.from_ms || securities.to_ms!==expected.summary.at_ms || !Array.isArray(securities.items) || securities.items.some(item=>{
    if(!/^[A-Z]{3}$/.test(item.currency))return true;
    return ([['opening',expected.from_ms],['closing',expected.summary.at_ms]] as const).some(([side,at])=>{
      const p=item[side]?.position;
      return p && (p.account!==item.account || p.catalog!==item.catalog || p.instrument!==item.instrument || p.currency!==item.currency || p.as_of_ms!==at || !p.input_fingerprint);
    });
  })))throw new Error("证券盈亏来源不属于所选冻结或端点范围");
  if(split && (split.frozen_id!==source.id || split.version!=="frozen-account-endpoint-fx-split-v1" || split.items.some(item=>item.source.report_currency!==expected.summary.currency)))throw new Error("原币与汇率拆分不属于所选收益冻结");
  if(actual.from_ms!==expected.from_ms||actual.to_ms!==expected.summary.at_ms||actual.report_currency!==expected.summary.currency){
    throw new Error("账户金额贡献与所选收益冻结的期间或币种不一致");
  }
  if(actual.components){
    const ids=new Set<string>();
    if(!Array.isArray(actual.components)||actual.components.some(component=>
      !response.portfolio_return_contribution!.components.some(c=>c.component_id===component.component_id)
      || (component.external_flows??[]).some(flow=>{
        if(ids.has(flow.flow_id))return true;ids.add(flow.flow_id);
        return !flow.flow_id||flow.at_ms<=expected.from_ms||flow.at_ms>expected.summary.at_ms
          ||flow.report_currency!==expected.summary.currency||! /^-?\d+(\.\d+)?$/.test(flow.amount);
      })))throw new Error("分项资金流不属于所选冻结期间、币种或分项");
  }
  return response.portfolio_return_contribution;
}
