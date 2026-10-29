import {add,neg,mul,exact,equal,same,coverageSourceRefs,distributionCoverageRefs,validateGeneralFundFactors,type MixedFactors,type PeriodCoverage} from './mixedFactorsRead';
import type {ContributionReport,SecurityAttribution} from './contributionRead';
import {ADDITIVE_CORRECTION_VERSION,validatePaidDividendCorrections} from './paidDividendCorrectionRead';
export type GeneralFactors={version:string;frozen_id:string;source_fingerprint:string;opening_prefix:string;closing_prefix:string;accounts:SecurityAttribution|null;funds:MixedFactors|null;term_sources:string[];price:string|null;nav:string|null;dividend:string|null;interest:string|null;fee:string|null;tax:string|null;fx:string|null;total:string|null;issue:string|null};
type TermView={terms:{id:string;context:{owner:string;account:string;currency:string}};settlement?:{id:string;settled_ms:string;interest:string;tax:string;penalty:string};projection:{outstanding_principal:string;net_interest?:string};funding_cash:unknown;receipt_cash?:unknown};
type Side={fingerprint:string;cursor:unknown;query:{at_ms:number};rows:{account:string;currency:string;term_deposit_principal?:string|null;issues:string[]}[];fund_portfolio?:{scope:{id:string;owner:string;groups:unknown[]};rows:{group:{id:string;account:string;catalog:string;fund:string};sources:string[];currency:string;value:string;confirmed_shares:string;nav:{nav:string;observation_id:string};converted:unknown}[]}};
type Source={id:string;owner:string;general_factor_version?:string|null;period_coverage?:PeriodCoverage;report:{draft:{query:{from_ms:number;summary:{at_ms:number;known_ms:number;currency:string}}};sources:{fingerprint:string;opening:Side;closing:Side};result:{money_pnl:string}}};
const fields=['price','nav','dividend','interest','fee','tax','fx','total'] as const;
const decimal=(v:unknown):v is string=>typeof v==='string'&&/^-?\d+(\.\d+)?$/.test(v);
const sum=(vs:(string|null|undefined)[])=>vs.reduce((a,v)=>add(a,exact(v)),exact('0'));
const prefix=(raw:string,v:unknown)=>{try{return same(JSON.parse(raw),v);}catch{return false;}};
export async function validateGeneralFactors(g:GeneralFactors|undefined,selected:unknown,report:ContributionReport):Promise<void>{
 const f=selected as Source;
 const fail=():never=>{throw Error('一般混合因素与所选冻结的版本、分项或完整来源不一致');};
 if(!f.general_factor_version){if(g)fail();return;}
 const independent=f.general_factor_version==='frozen-general-mixed-factors-v4-independent-entitlements';
 const termOnly=f.general_factor_version==='frozen-general-mixed-factors-v5-term-only';
 const settlementFees=independent||f.general_factor_version==='frozen-general-mixed-factors-v3-settlement-fees';
 const capital=settlementFees||f.general_factor_version==='frozen-general-mixed-factors-v2-capital-boundaries';
 if((!capital&&!termOnly&&f.general_factor_version!=='frozen-general-mixed-factors-v1')||!g||g.version!==f.general_factor_version||g.frozen_id!==f.id)fail();
 const v=g!,q=f.report.draft.query,s=f.report.sources,c=f.period_coverage;
 if(!s||v.source_fingerprint!==s.fingerprint||!prefix(v.opening_prefix,s.opening.cursor)||!prefix(v.closing_prefix,s.closing.cursor)||!Array.isArray(v.term_sources))fail();
 if(v.issue){if(fields.some(k=>v[k]!=null)||v.accounts||v.funds)fail();return;}
 const a=v.accounts,b=v.funds,scope=s.closing.fund_portfolio?.scope;
 if(!a||!b||!c||!scope||c.owner!==f.owner||scope.owner!==f.owner||c.scope_id!==scope.id||c.source_fingerprint!==s.fingerprint||c.from_ms!==q.from_ms||c.to_ms!==q.summary.at_ms||c.known_ms!==q.summary.known_ms||!c.complete_period_declared||!c.evidence.trim()||!same(c.source_refs,independent?distributionCoverageRefs(b,s):coverageSourceRefs(s))||fields.some(k=>!decimal(v[k])))fail();
 const accounts=a!,funds=b!;
 if(termOnly&&(scope!.groups.length!==0||funds.items.length!==0||accounts.trades.length!==0||!equal(exact(funds.total),exact('0'))))fail();
 const componentTotal=(kind:string)=>sum(report.components.filter(i=>i.component_id.startsWith(kind)).map(i=>i.money_contribution));
 if(report.components.some(i=>!i.component_id.startsWith('account:')&&!i.component_id.startsWith('fund:'))||!equal(componentTotal('account:'),exact(accounts.total))||!equal(componentTotal('fund:'),exact(funds.total)))fail();
 validatePaidDividendCorrections(f,accounts.version,accounts.paid_dividend_corrections,accounts.cash);
 if(!['frozen-security-cash-additive-v1',ADDITIVE_CORRECTION_VERSION].includes(accounts.version)||accounts.frozen_id!==f.id||accounts.from_ms!==q.from_ms||accounts.to_ms!==q.summary.at_ms||accounts.currency!==q.summary.currency||accounts.issue||!Array.isArray(accounts.cash)||!Array.isArray(accounts.trades)||!Array.isArray(accounts.costs)||!equal(sum([accounts.price,accounts.dividend,accounts.interest,accounts.fee,accounts.tax,accounts.fx]),exact(accounts.total)))fail();
 if(funds.version!==(termOnly?'frozen-term-only-empty-fund-component-v1':independent?'frozen-general-fund-component-factors-v4-independent-entitlements':settlementFees?'frozen-general-fund-component-factors-v3-settlement-fees':capital?'frozen-general-fund-component-factors-v2':'frozen-fund-cash-factors-v1')||funds.frozen_id!==f.id||funds.from_ms!==q.from_ms||funds.to_ms!==q.summary.at_ms||funds.known_ms!==q.summary.known_ms||funds.currency!==q.summary.currency||funds.source_fingerprint!==s.fingerprint||funds.opening_source_fingerprint!==s.opening.fingerprint||funds.closing_source_fingerprint!==s.closing.fingerprint||!prefix(funds.opening_prefix,s.opening.cursor)||!prefix(funds.closing_prefix,s.closing.cursor)||!same(funds.coverage,c)||funds.issue||funds.coverage_status!=='human_declared_complete_period'||funds.items.length!==(s.opening.fund_portfolio?.rows.length??0)+(capital?s.opening.rows.length:0))fail();
 if(capital){
  await validateGeneralFundFactors(funds,f,funds.total);
  for(const item of funds.items){
   const component=report.request.components?.filter(i=>i.component_id===item.id);
   if(component?.length!==1)fail();
   const legs=item.capital_legs??[],flows=component![0].external_flows??[];
   const bound=flows.filter(flow=>legs.some(l=>flow.flow_id===`${l.cash_flow_id}${item.fund?`:receipt:${l.receipt_id}:${item.id}`:`:cash:${item.account}`}`));
   if(bound.length!==legs.length)fail();
   for(const l of legs){
    const id=`${l.cash_flow_id}${item.fund?`:receipt:${l.receipt_id}:${item.id}`:`:cash:${item.account}`}`,matches=flows.filter(flow=>flow.flow_id===id);
    if(matches.length!==1||matches[0].amount!==l.conversion.amount||matches[0].at_ms!==l.at_ms||matches[0].report_currency!==q.summary.currency)fail();
   }
  }
 }
 const ids=new Set<string>();
 for(const i of capital?[]:funds.items){
  if(!i.fund||ids.has(i.id)||(i.capital_legs?.length??0)>0||(i.reinvestment_legs?.length??0)>0||i.distribution)fail();ids.add(i.id);
  for(const side of ['opening','closing'] as const){
   const e=i[side],row=s[side].fund_portfolio?.rows.find(r=>`fund:${r.group.id}`===i.id),fx=e.conversion;
   if(!row||row.group.account!==i.account||row.group.catalog!==i.catalog||row.group.fund!==i.fund||row.currency!==i.native_currency||row.value!==e.native||row.confirmed_shares!==e.units||row.nav.nav!==e.nav||row.nav.observation_id!==e.nav_observation||!same(row.sources,e.source_refs)||!same(row.converted,fx)||fx.issue||fx.request.owner!==f.owner||fx.request.base!==i.native_currency||fx.request.quote!==q.summary.currency||fx.request.at_ms!==(side==='opening'?q.from_ms:q.summary.at_ms)||fx.request.known_ms!==q.summary.known_ms||fx.request.amount!==e.native||fx.native_amount!==e.native)fail();
   const rate=exact(i.native_currency===q.summary.currency?'1':fx.rate);
   if(rate.n<=0n||!equal(mul(exact(e.units),exact(e.nav)),exact(e.native))||!equal(mul(exact(e.native),rate),exact(fx.amount)))fail();
  }
  const ra=exact(i.native_currency===q.summary.currency?'1':i.opening.conversion.rate),rb=exact(i.native_currency===q.summary.currency?'1':i.closing.conversion.rate);
  if(!equal(exact(i.opening.units),exact(i.closing.units))||!equal(exact(i.nav_change),mul(add(exact(i.closing.native),neg(exact(i.opening.native))),rb))||!equal(exact(i.fx_change),mul(exact(i.opening.native),add(rb,neg(ra))))||!equal(exact(i.total),sum([i.nav_change,i.fx_change])))fail();
 }
 const earningItems=funds.items.filter(i=>!!i.fund);
 if(!equal(exact(funds.nav_change),sum(earningItems.map(i=>i.nav_change)))||!equal(exact(funds.fx_change),sum(earningItems.map(i=>i.fx_change)))||!equal(exact(funds.total),sum(earningItems.map(i=>i.total))))fail();
 const termCash=new Map<string,TermView>();const seen=new Set<string>();
 if(v.term_sources.length!==s.opening.rows.length+s.closing.rows.length)fail();
 for(const raw of v.term_sources){
  let t:{account:string;at_ms:number;prefix:unknown;deposits:TermView[]};try{t=JSON.parse(raw);}catch{fail();}
  const side=t!.at_ms===q.from_ms?s.opening:t!.at_ms===q.summary.at_ms?s.closing:undefined,row=side?.rows.find(r=>r.account===t!.account),key=`${t!.account}:${t!.at_ms}`;
  if(!side||!row||seen.has(key)||!same(t!.prefix,side.cursor)||!Array.isArray(t!.deposits)||row.issues.length)fail();seen.add(key);
  if(!equal(sum(t!.deposits.map(d=>d.projection.outstanding_principal)),exact(row!.term_deposit_principal??'0')))fail();
  for(const d of t!.deposits){if(d.terms.context.owner!==f.owner||d.terms.context.account!==t!.account||d.terms.context.currency!==row!.currency)fail();if(side===s.closing&&d.settlement)termCash.set(d.settlement.id,d);}
 }
 for(const cash of accounts.cash){
  if(!s.closing.rows.some(r=>r.account===cash.account&&r.currency===cash.currency)||cash.at_ms<=q.from_ms||cash.at_ms>q.summary.at_ms||!cash.source)fail();
  if(cash.id.startsWith('term:')){
   const [,id,kind]=cash.id.split(':'),view=termCash.get(id),settlement=view?.settlement;
   const amount=settlement?(kind==='interest'?settlement.interest:kind==='tax'?settlement.tax:kind==='penalty'?settlement.penalty:undefined):undefined;
   if(!settlement||!amount||cash.kind!==(kind==='interest'?'Interest':kind==='tax'?'Tax':'Fee')||cash.at_ms!==Number(settlement.settled_ms)||!same(JSON.parse(cash.source),view)||!equal(exact(cash.amount),kind==='interest'?exact(amount):neg(exact(amount))))fail();
  }
 }
 // Validate the source owners' exact proof identities; never produce replacement amounts.
 const full=f as Source&{report:{sources:{flows:{id:string;account:string;amount:string;source:string}[]};draft:{choices:{id:string;kind:{kind:string;category:string;source_ref:string;not_transfer_confirmed:boolean}}[]}}};
 const richer=(side:Side)=>side.rows as (Side['rows'][number]&{cash:string;holdings:string;converted_cash:{rate:string|null};security_positions:{position:Record<string,unknown>;action_report?:{inputs:{trades:Record<string,unknown>[]}}}[];markets:{query:{catalog:string};instrument:{id:string};value:string}[]})[];
 const rates=new Map<string,ReturnType<typeof exact>>();let accountFx=exact('0');
 for(const row of richer(s.opening)){
  const closing=richer(s.closing).find(r=>r.account===row.account);if(!closing)fail();
  const ra=exact(row.currency===q.summary.currency?'1':row.converted_cash.rate),rb=exact(row.currency===q.summary.currency?'1':closing!.converted_cash.rate);rates.set(row.account,rb);
  const external=report.request.components?.find(i=>i.component_id===`account:${row.account}`)?.external_flows??[];
  let carry=exact('0');for(const flow of external){
   const leg=capital?funds.items.find(i=>i.id===`account:${row.account}`)?.capital_legs?.find(l=>flow.flow_id===`${l.cash_flow_id}:cash:${row.account}`):undefined;
   const raw=full.report.sources.flows.find(i=>i.id===(leg?.cash_flow_id??flow.flow_id));
   if(!raw||raw.account!==row.account||(leg&&(flow.at_ms!==leg.at_ms||flow.amount!==leg.conversion.amount||raw.amount!==leg.native)))fail();
   carry=add(carry,add(mul(exact(raw!.amount),rb),neg(exact(flow.amount))));
  }
  accountFx=add(accountFx,add(mul(sum([row.cash,row.holdings,row.term_deposit_principal??'0']),add(rb,neg(ra))),carry));
 }
 if(!equal(accountFx,exact(accounts.fx)))fail();
 const tradeOrder=['id','owner','account','catalog','instrument','listing','listing_revision','side','quantity','execution_price','fee','tax','currency','trade_ms','settlement_ms','recorded_ms','source','dedup_id','source_version','reverses'];
 for(const side of [s.opening,s.closing])for(const row of richer(side))for(const view of row.security_positions){
  const p=view.position,ts=accounts.trades.filter(t=>t.account===p.account&&t.catalog===p.catalog&&t.instrument===p.instrument&&Number(t.recorded_ms)<=q.summary.known_ms).sort((a,b)=>String(a.id).localeCompare(String(b.id)));
  if(view.action_report){if(!same(ts,view.action_report.inputs.trades.slice().sort((a,b)=>String(a.id).localeCompare(String(b.id)))))fail();}
  else {
   if(p.cost_basis_version!=='moving-average-v2-scale16-final-residual')fail();
   const ordered=ts.map(t=>Object.fromEntries(tradeOrder.map(k=>[k,t[k]])));
   const bytes=new TextEncoder().encode(JSON.stringify([p.cost_basis_version,p.as_of_ms,q.summary.known_ms,ordered]));
   const hash=Array.from(new Uint8Array(await crypto.subtle.digest('SHA-256',bytes)),b=>b.toString(16).padStart(2,'0')).join('');
   if(hash!==p.input_fingerprint)fail();
  }
 }
 const reversed=new Set(accounts.trades.filter(t=>t.reverses!=null&&Number(t.trade_ms)<=q.summary.at_ms).map(t=>t.reverses));
 const activeCosts=accounts.trades.filter(t=>t.reverses==null&&!reversed.has(t.id)&&Number(t.trade_ms)>q.from_ms&&Number(t.trade_ms)<=q.summary.at_ms);
 if(activeCosts.length!==accounts.costs.length)fail();
 for(const cost of accounts.costs){const t=activeCosts.find(t=>t.id===cost.id);if(!t||['account','catalog','instrument','currency','fee','tax','source'].some(k=>t[k]!==cost[k as keyof typeof cost])||Number(t.trade_ms)!==cost.at_ms)fail();}
 let price=exact('0');for(const item of report.security_pnl?.items??[]){
  if(item.issue)fail();
  for(const side of ['opening','closing'] as const){
   const row=richer(s[side]).find(r=>r.account===item.account),p=item[side]?.position;
   if(!row||!p||!row.security_positions.some(v=>same(v.position,p)))fail();
   const native=item[side] as typeof item.opening&{price:string|null};
   const position=p as typeof p&{settled_quantity:string;unsettled_quantity:string};
   const zero=equal(add(exact(position.settled_quantity),exact(position.unsettled_quantity)),exact('0'));
   if(zero){if(native?.price!=null||native?.market_ids.length!==0||native?.post_action_quote_id!=null)fail();}
   else if(!row!.markets.some(m=>m.query.catalog===item.catalog&&m.instrument.id===item.instrument&&m.value===native?.price))fail();
  }
  price=add(price,mul(exact(item.security_pnl),rates.get(item.account)!));
 }
 const cashParts={Dividend:exact('0'),Interest:exact('0'),Fee:exact('0'),Tax:exact('0')};
 for(const cost of accounts.costs){const rate=rates.get(cost.account);if(!rate)fail();const fee=mul(exact(cost.fee),rate!),tax=mul(exact(cost.tax),rate!);price=add(price,add(fee,tax));cashParts.Fee=add(cashParts.Fee,neg(fee));cashParts.Tax=add(cashParts.Tax,neg(tax));}
 const cashIds=new Set<string>();
 for(const cash of accounts.cash){
  // The existing mixed-factor protocol remains limited to its four cash kinds.
  if(cash.kind==='PaymentInLieu')return fail();
  const rate=rates.get(cash.account);if(!rate||cashIds.has(cash.id)||!Object.hasOwn(cashParts,cash.kind))fail();cashIds.add(cash.id);
  if(!cash.id.startsWith('term:')){const flow=full.report.sources.flows.find(i=>i.id===cash.id),choice=full.report.draft.choices.find(i=>i.id===cash.id)?.kind;
   if(!flow||!choice||choice.kind!=='within'||!choice.not_transfer_confirmed||cash.kind.toLowerCase()!==choice.category||cash.amount!==flow.amount||cash.source!==`${choice.source_ref}:${flow.source}`)fail();}
  cashParts[cash.kind]=add(cashParts[cash.kind],mul(exact(cash.amount),rate!));
 }
 if(!equal(price,exact(accounts.price))||!equal(cashParts.Dividend,exact(accounts.dividend))||!equal(cashParts.Interest,exact(accounts.interest))||!equal(cashParts.Fee,exact(accounts.fee))||!equal(cashParts.Tax,exact(accounts.tax)))fail();
 if(v.price!==accounts.price||v.nav!==funds.nav_change||v.interest!==accounts.interest||!equal(exact(v.fx),sum([accounts.fx,funds.fx_change]))||!equal(exact(v.dividend),sum([accounts.dividend,funds.dividend??'0']))||!equal(exact(v.fee),sum([accounts.fee,funds.fee??'0']))||!equal(exact(v.tax),sum([accounts.tax,funds.tax??'0']))||!equal(exact(v.total),sum(fields.filter(k=>k!=='total').map(k=>v[k])))||v.total!==f.report.result.money_pnl||v.total!==report.total_money_contribution)fail();
}
