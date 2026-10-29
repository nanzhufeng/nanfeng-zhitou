import {WorkspaceFormActions} from './WorkspaceFormActions';
import type {ReactNode} from 'react';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {SavedFoundationRecord} from './FoundationHistory';
import './frozen-money-read.css';
import {useEffect,useRef,useState} from "react";
import {DepositReconciliationCard,type DepositView} from "./TermDepositPanel";
import {add,neg,mul,exact,exactText,type MixedFactors} from "./mixedFactorsRead";
import {contributionDetailLabel,contributionIssue,readFrozenContribution,type ContributionReport,type ContributionSource,type ContributionRequest} from "./contributionRead";
import {readFrozenTransferCost,type TransferCostReport} from "./transferCostRead";
import {readFrozenTradeCost,type TradeCostReport} from "./tradeCostRead";
import {readFrozenTermInterest,type TermInterestReport} from "./termInterestRead";
import {readFrozenDividendCash,type DividendCashReport} from "./dividendCashRead";
import {readFrozenInterestCash,type InterestCashReport} from "./interestCashRead";
import {readFrozenFeeTaxCash,type FeeTaxCashReport} from "./feeTaxCashRead";

function FrozenReadAction({busy,label,loading,onClick}:{busy:boolean;label:string;loading:string;onClick:()=>void}){
 return <button disabled={busy} aria-label={busy?loading:label} data-idle-label={label} data-loading-label={loading} onClick={onClick}><span>{busy?loading:label}</span></button>;
}
type FrozenMoneyContext={frozen_id:string;from_ms:number;to_ms:number;report_currency:string};
function frozenReadingDate(value:number){return new Intl.DateTimeFormat('zh-CN',{timeZone:'UTC',year:'numeric',month:'2-digit',day:'2-digit',hour:'2-digit',minute:'2-digit',second:'2-digit',hourCycle:'h23'}).format(new Date(value))+' UTC';}
function FrozenReadingContext({report}:{report:FrozenMoneyContext}){
 return <><WorkspaceRecordFields rows={[["报告币",report.report_currency],["期间起点",frozenReadingDate(report.from_ms)],["期间终点",frozenReadingDate(report.to_ms)]]}/><details><summary>收益冻结标识与完整记录</summary><WorkspaceRecordFields rows={[["收益冻结",report.frozen_id]]}/><SavedFoundationRecord label="完整冻结细项记录" record={report}/></details></>;
}
function FrozenReadItem({title,rows,children}:{title:string;rows:readonly (readonly [string,ReactNode])[];children:ReactNode}){
 return <article className="frozen-money-item"><h5>{title}</h5><WorkspaceRecordFields rows={rows}/><details><summary>本项事实与汇率来源</summary>{children}</details></article>;
}

export function FeeTaxCashResult({report}:{report:FeeTaxCashReport}){
 const known=report.status==="proven_cash_declarations";
 return <section className="frozen-money-read workspace-form-layout" aria-label="冻结的本人费用税款现金声明"><h4>本人声明的费用／税款现金 · {known?"有冻结现金证明":"未知"}</h4>
  <p className="frozen-money-total">已证明声明支出小计：{known?report.total:"未知"} {known?report.report_currency:""}</p><FrozenReadingContext report={report}/>
  <div className="frozen-money-items">{report.items.map(item=><FrozenReadItem key={item.cash_event_id} title={item.category==="fee"?"费用现金":"税款现金"} rows={[["原币支出",`${item.native_amount} ${item.native_currency}`],["报告币金额",`${item.amount} ${report.report_currency}`],["本人来源定位",item.source_ref]]}><p>{item.category==="fee"?"费用":"税款"}现金事件 {item.cash_event_id} · 账户 {item.account} · 本人来源定位 {item.source_ref}；原币支出 {item.native_amount} {item.native_currency}；报告币 {item.amount} {report.report_currency}；FX 观察 {item.fx_observation_ids.join("、")||"同币"}</p></FrozenReadItem>)}</div>
  {report.issue&&<p role="status">该冻结缺本人费用／税款分类、有效负现金根或汇率证明，金额保持未知；空集不表示零支出。</p>}
  <small>只读本人明确分类为费用／税款的现金支出；不证明外部收费方，也不代表期间全部费税。可能与成交或转账费税视角重叠，禁止将这些小计相加，不再加进既有区间盈亏。</small>
 </section>;
}

export function InterestCashResult({report}:{report:InterestCashReport}){
 const known=report.status==="proven_cash_declarations";
 return <section className="frozen-money-read workspace-form-layout" aria-label="冻结的本人利息现金声明"><h4>本人声明的利息现金 · {known?"有冻结现金证明":"未知"}</h4>
  <p className="frozen-money-total">已证明声明利息现金小计：{known?report.total:"未知"} {known?report.report_currency:""}</p><FrozenReadingContext report={report}/>
  <div className="frozen-money-items">{report.items.map(item=><FrozenReadItem key={item.cash_event_id} title={"利息现金"} rows={[["原币到账",`${item.native_amount} ${item.native_currency}`],["报告币金额",`${item.amount} ${report.report_currency}`],["本人来源定位",item.source_ref]]}><p>现金事件 {item.cash_event_id} · 账户 {item.account} · 本人来源定位 {item.source_ref}；原币到账 {item.native_amount} {item.native_currency}；报告币 {item.amount} {report.report_currency}；FX 观察 {item.fx_observation_ids.join("、")||"同币"}</p></FrozenReadItem>)}</div>
  {report.issue&&<p role="status">该冻结缺本人利息分类、有效现金根或汇率证明，金额保持未知。</p>}
  <small>只读当前冻结期间内本人明确分类的利息现金到账；不证明银行或发行方来源，可与已结清定存净利息重叠，禁止将两项相加，也不再加进既有区间盈亏。</small>
 </section>;
}

export function DividendCashResult({report}:{report:DividendCashReport}){
 const known=report.status==="proven_cash_declarations";
 return <section className="frozen-money-read workspace-form-layout" aria-label="冻结的本人分红现金声明"><h4>本人声明的分红现金 · {known?"有冻结现金证明":"未知"}</h4>
  <p className="frozen-money-total">已证明声明现金小计：{known?report.total:"未知"} {known?report.report_currency:""}</p><FrozenReadingContext report={report}/>
  <div className="frozen-money-items">{report.items.map(item=><FrozenReadItem key={item.cash_event_id} title={"分红现金声明"} rows={[["原币到账",`${item.native_amount} ${item.native_currency}`],["报告币金额",`${item.amount} ${report.report_currency}`],["本人来源定位",item.source_ref]]}><p>现金事件 {item.cash_event_id} · 账户 {item.account} · 本人来源定位 {item.source_ref}；原币到账 {item.native_amount} {item.native_currency}；报告币 {item.amount} {report.report_currency}；FX 观察 {item.fx_observation_ids.join("、")||"同币"}</p></FrozenReadItem>)}</div>
  {report.issue&&<p role="status">该冻结缺本人分红分类、有效现金根或汇率证明，金额保持未知。</p>}
  <small>只读当前冻结期间内本人明确分类的有效现金到账；来源类型未经外部发行方验证，不代表全部分红、证券收益或完整归因，不再加进既有区间盈亏。</small>
 </section>;
}

export function TermInterestResult({report}:{report:TermInterestReport}){
 const known=report.status==="proven_settlements";
 return <section className="frozen-money-read workspace-form-layout" aria-label="冻结的已结清定存净利息"><h4>已结清定存净利息 · {known?"有冻结证明":"未知"}</h4>
  <p className="frozen-money-total">已证明定存净利息小计：{known?report.total:"未知"} {known?report.report_currency:""}</p><FrozenReadingContext report={report}/>
  <div className="frozen-money-items">{report.items.map(item=><FrozenReadItem key={item.deposit_id} title={"定存结清净利息"} rows={[["原币利息",item.native_interest],["原币税费",item.native_tax],["原币罚金",item.native_penalty],["原币净利息",`${item.native_net_interest} ${item.native_currency}`],["报告币金额",`${item.amount} ${report.report_currency}`]]}><p>定存 {item.deposit_id} · 结清 {item.settlement_id} · 账户 {item.account}；原币利息 {item.native_interest}、税费 {item.native_tax}、罚金 {item.native_penalty}，净额 {item.native_net_interest} {item.native_currency}；报告币 {item.amount} {report.report_currency}；FX 观察 {item.fx_observation_ids.join("、")||"同币"}</p></FrozenReadItem>)}</div>
  {report.issue&&<p role="status">定存结清来源、现金根或报告币换算证明不足，金额保持未知。</p>}
  <small>仅统计该收益冻结范围与期间内已结清、有现金根证明的定存净利息；不代表全部利息或收益，不与其它子集合计相加，也不再加进既有区间盈亏。</small>
 </section>;
}

export function TradeCostResult({report}:{report:TradeCostReport}){
 const known=report.status==="proven_trades";
 return <section className="frozen-money-read workspace-form-layout" aria-label="冻结的已确认成交费税成本"><h4>已确认成交费税成本 · {known?"有冻结证明":"未知"}</h4>
  <p className="frozen-money-total">已证明成交费税小计：{known?report.total:"未知"} {known?report.report_currency:""}</p><FrozenReadingContext report={report}/>
  <div className="frozen-money-items">{report.items.map(item=><FrozenReadItem key={item.trade_id} title={"成交费税"} rows={[["原币费用",item.native_fee],["原币税费",item.native_tax],["原币币种",item.native_currency],["报告币成本",`${item.amount} ${report.report_currency}`]]}><p>成交 {item.trade_id} · 账户 {item.account}；原币费用 {item.native_fee}、税费 {item.native_tax} {item.native_currency}；报告币成本 {item.amount} {report.report_currency}；FX 观察 {item.fx_observation_ids.join("、")||"同币"}，上下文 {item.fx_context_ids.join("、")||"无"}</p></FrozenReadItem>)}</div>
  {report.issue&&<p role="status">{report.issue==="trade_cost_proof_missing"?"该冻结没有可证明的非零成交费税；不能据此认定费用为零。":"成交费税来源或换算证明不完整，金额保持未知。"}</p>}
  <small>仅统计本冻结成交前缀内、期间和账户范围内的有效原成交费税；不代表期间全部费用或税费，也不与转账费税小计相加，不再加进既有区间盈亏。不会更改冻结收益或金融事实。</small>
 </section>;
}

export function TransferCostResult({report}:{report:TransferCostReport}){
 const known=report.status==="proven_pairs";
 return <section className="frozen-money-read workspace-form-layout" aria-label="冻结的已确认转账费税成本"><h4>已确认跨账户转账费税成本 · {known?"有冻结证明":"未知"}</h4>
  <p className="frozen-money-total">已证明转账费税小计：{known?report.total:"未知"} {known?report.report_currency:""}</p><FrozenReadingContext report={report}/>
  <div className="frozen-money-items">{report.items.map(item=><FrozenReadItem key={item.debit_id} title={"跨账户转账费税"} rows={[["原币费用",item.native_fee],["原币税费",item.native_tax],["原币币种",item.native_currency],["报告币成本",`${item.amount} ${report.report_currency}`]]}><p>借方事件 {item.debit_id} → 贷方事件 {item.credit_id}；原币费用 {item.native_fee}、税费 {item.native_tax} {item.native_currency}；报告币成本 {item.amount} {report.report_currency}；FX 观察 {item.fx_observation_ids.join("、")||"同币／上下文"}，上下文 {item.fx_context_ids.join("、")||"无"}</p></FrozenReadItem>)}</div>
  {report.issue&&<p role="status">{report.issue==="transfer_cost_proof_missing"?"该冻结没有可证明的非零转账费税；不能据此认定费用为零。":"转账费税证明不完整，金额保持未知。"}</p>}
  <small>仅统计本冻结中有原始两端、本人确认和报告币 FX 证明的转账费税；不是期间全部费用或税费，也不拆成费用／税费各自的报告币归因。不会更改冻结收益或金融事实。</small>
 </section>;
}

function FactorProof({children}:{children:ReactNode}){
 return <details className="frozen-factor-proof"><summary>查看完整分解与来源</summary>{children}</details>;
}
function factorAmount(value:string|null|undefined,currency:string){return value==null?"未知":`${value} ${currency}`;}

export function MixedFactorsResult({report}:{report:MixedFactors}){
 const complete=!report.issue&&report.total!=null;
 return <section className="frozen-money-read frozen-factor-read workspace-form-layout" aria-label="冻结基金现金净值汇率因子">
  <h5>基金与现金 · 净值与汇率因素</h5>
  <p className="frozen-money-total">因素合计：{factorAmount(complete?report.total:null,report.currency)}</p>
  <WorkspaceRecordFields rows={[["基金净值变化",factorAmount(complete?report.nav_change:null,report.currency)],["汇率变化",factorAmount(complete?report.fx_change:null,report.currency)],["分红",factorAmount(complete?report.dividend:null,report.currency)],["费用",factorAmount(complete?report.fee:null,report.currency)],["税款",factorAmount(complete?report.tax:null,report.currency)]]}/>
  {!complete&&<p role="status">金额保持未知。{report.issue==="mixed_period_coverage_missing"?"旧冻结没有本人完整期间声明。":report.issue==="mixed_reinvestment_rights_missing"?"原确认资料缺少独立分红权益，不能从申请或份额倒算。":report.issue==="mixed_period_economic_flow_present"?"期间有经济流，当前静态分解不适用。":"请核对所选冻结的完整来源与范围。"}</p>}
  <p>本人完整期间声明不等于机构认证。这些因素解释同一冻结盈亏，不能与账户贡献或其他小计再次相加。</p>
  {complete&&<div className="frozen-money-items">{report.items.map((item,index)=><article className="frozen-money-item" key={item.id}><h5>{item.fund?`基金分项 ${index+1}`:`现金分项 ${index+1}`}</h5><WorkspaceRecordFields rows={[["原币",item.native_currency],["期初金额",factorAmount(item.opening.native,item.native_currency)],["期末金额",factorAmount(item.closing.native,item.native_currency)],["净值变化",factorAmount(item.nav_change,report.currency)],["汇率变化",factorAmount(item.fx_change,report.currency)],["分项合计",factorAmount(item.total,report.currency)]]}/></article>)}</div>}
  <FactorProof><MixedFactorsOriginalRead report={report}/></FactorProof>
 </section>;
}

export function GeneralFactorsResult({report,currency}:{report:import('./generalFactorsRead').GeneralFactors;currency:string}){
 const complete=!report.issue&&report.total!=null;
 return <section className="frozen-money-read frozen-factor-read workspace-form-layout" aria-label="冻结一般混合因素">
  <h5>证券、基金与定存 · 收益因素</h5>
  <p className="frozen-money-total">因素合计：{factorAmount(complete?report.total:null,currency)}</p>
  <WorkspaceRecordFields rows={([["价格变化",report.price],["基金净值变化",report.nav],["分红",report.dividend],["毛利息",report.interest],["费用",report.fee],["税款",report.tax],["汇率变化",report.fx],["账户小计",report.accounts?.total],["基金小计",report.funds?.total]] as const).map(([label,value])=>[label,factorAmount(complete?value:null,currency)] as const)}/>
  {!complete&&<p role="status">一般混合因素暂不可用，请核对完整期间声明与资产来源。</p>}
  <p>账户与基金是互不重叠的分项，汇率各计一次。定存本金回收不是收益；毛利息与税款分别列示，净息不另加。这些因素解释本次冻结盈亏，不与其他小计再次相加。</p>
  <FactorProof><GeneralFactorsOriginalRead report={report} currency={currency}/></FactorProof>
 </section>;
}

export function ContributionResult({report}:{report:ContributionReport}){
 const currency=report.request.report_currency;
 return <section className="frozen-money-read frozen-factor-read workspace-form-layout" aria-label="账户金额贡献">
  <h4>账户金额贡献 · {report.status==="certified"?"已认证":"暂不可用"}</h4>
  <p className="frozen-money-total">总金额贡献：{report.total_money_contribution??"未完整"} {currency}</p>
  <WorkspaceRecordFields rows={[["报告币",currency],["期间起点",frozenReadingDate(report.request.from_ms)],["期间终点",frozenReadingDate(report.request.to_ms)]]}/>
  <div className="frozen-money-items">{report.components.map((item,index)=><article className="frozen-money-item" key={item.component_id}><h5>{item.component_id.startsWith("fund:")?"基金持仓":"账本账户"} · 分项 {index+1}</h5><WorkspaceRecordFields rows={[["金额贡献",factorAmount(item.money_contribution,currency)]]}/>{item.issue&&<p role="status">{contributionIssue(item.issue)}</p>}<details><summary>分项标识</summary><p>{item.component_id}</p></details></article>)}</div>
  {report.details?.filter(item=>item.issue).map((item,index)=><p role="status" key={`${item.kind}:${index}`}>{contributionDetailLabel(item.kind)}：{contributionIssue(item.issue!)}</p>)}
  <p>分项共同解释这次冻结的金额贡献；因素、独立收入和费税小计不另加一次。缺少来源的维度保持未知。</p>
  {report.general_mixed_factors&&<GeneralFactorsResult report={report.general_mixed_factors} currency={currency}/>}
  {report.mixed_fund_factors&&<MixedFactorsResult report={report.mixed_fund_factors}/>}
  <FactorProof><ContributionOriginalRead report={report}/></FactorProof>
 </section>;
}

function MixedFactorsOriginalRead({report}:{report:MixedFactors}){
 const complete=!report.issue&&report.total!=null;
 return <section aria-label="冻结基金现金净值汇率因子"><h5>基金与现金 · NAV／FX 因子</h5>
  <p>{complete?"本人完整期间声明条件下的账本估算":"未知：期间声明、经济流或端点来源不足"}</p>
  {complete?<p>NAV 变化 {report.nav_change}；{report.dividend!=null&&<>分红 {report.dividend}；</>}{report.fee!=null&&<>费用 {report.fee}；税款 {report.tax}；</>}汇率变化 {report.fx_change}；合计 {report.total} {report.currency}</p>:<p role="status">金额保持未知。{report.issue==="mixed_period_coverage_missing"?"旧冻结没有本人完整期间声明。":report.issue==="mixed_reinvestment_rights_missing"?"原确认资料缺少独立分红权益，不能从申请或份额倒算。":report.issue==="mixed_period_economic_flow_present"?"期间有经济流，当前静态分解不适用。":"请核对所选冻结的完整来源与范围。"}</p>}
  {report.coverage&&<p>声明者 {report.coverage.owner} · 范围 {report.coverage.scope_id} · 知识截止 {new Date(report.known_ms).toISOString()} · 理由 {report.coverage.evidence}</p>}
  {complete&&report.items.filter(i=>i.distribution).map(i=><section key={`distribution:${i.id}`} aria-label="独立权益端点与原件"><h6>基金 {i.fund} · 独立权益原件</h6>{(['opening','closing'] as const).map(side=><p key={side}>{side==='opening'?'期初':'期末'}份额 NAV 价值 {exactText(mul(exact(i[side].units),exact(i[side].nav)))} {i.native_currency} · 在途净额 {exactText(add(exact(i[side].native),neg(mul(exact(i[side].units),exact(i[side].nav)))))} {i.native_currency} · 两项合计 {i[side].native} {i.native_currency}</p>)}{i.distribution!.originals.map(o=><details key={o.publication.original_id}><summary>分配 {o.publication.rights.distribution_ref} · 毛额 {o.publication.rights.amount} · 累计实际扣费 {o.publication.rights.fee} · 累计实际扣税 {o.publication.rights.tax} {i.native_currency}</summary><p>权益 {new Date(Number(o.publication.rights.effective_ms)).toISOString()} · 披露 {new Date(Number(o.publication.published_ms)).toISOString()} · 当时已知 {new Date(Number(o.publication.known_ms)).toISOString()} · 来源 {o.publication.rights.source}</p><small>原件 {o.publication.original_id} · SHA {o.publication.original_sha256} · 发布 {o.publication.receipt_id} · 前序原件 {o.publication.supersedes_original_id??'首份独立原件'}</small></details>)}{i.distribution!.events.map(e=><p key={e.event_id?`${e.distribution_ref}:${e.event_id}`:`${e.distribution_ref}:${e.kind}`}>{e.kind==='gross'?'本期毛权益':e.reverses?(e.kind==='fee'?'费用冲销回补（正贡献）':'税款冲销回补（正贡献）'):(e.kind==='fee'?'实际扣费（负贡献）':'实际扣税（负贡献）')} {e.amount} {i.native_currency} · 事件 {e.event_id??'旧版单项事件'}{e.reverses&&<> · 被冲销事件 {e.reverses}</>} · 发生 {new Date(e.at_ms).toISOString()} · 换算 {e.conversion.amount} {report.currency} · FX 来源 {e.conversion.observation_ids.join('、')||'同币恒等换算'} · 原件 {e.original_id}{e.original_sha256&&<> · SHA {e.original_sha256}</>}</p>)}{i.distribution!.consumptions.map(p=><p key={p.confirmation_id}>内部再投核销 {p.consumption.net} {i.native_currency} · 实际份额 {p.shares} · NAV {p.nav} · 确认 {new Date(p.consumption.confirmation_ms).toISOString()} · 订单 {p.consumption.order_id} · 确认原件 {p.confirmation_id}</p>)}<small>在途净额和份额价值共同组成端点资产。再投核销是内部转换，本期只计独立发生的毛权益与实际费税。</small></section>)}
  {complete&&report.items.map(i=><div key={i.id}><p>{i.fund?`基金 ${i.fund}`:`现金账户 ${i.account}`} · NAV {i.nav_change}；FX {i.fx_change}；合计 {i.total} {report.currency}</p><small>原币 {i.opening.native} → {i.closing.native} {i.native_currency}；NAV 来源 {[i.opening.nav_observation,i.closing.nav_observation].filter(Boolean).join("、")||"现金无需 NAV"}；FX 观察 {[...i.opening.conversion.observation_ids,...i.closing.conversion.observation_ids].join("、")||"同币恒等换算"}；来源 {[...i.opening.source_refs,...i.closing.source_refs].join("、")}</small>{i.capital_legs?.map(l=><details key={l.receipt_id}><summary>实际申赎 · 份额变化 {l.share_delta} · 本金 {l.native} {i.native_currency}</summary><p>确认 NAV {l.confirmation_nav} · 实际到账 {new Date(l.at_ms).toISOString()} · 换算本金 {l.conversion.amount} {report.currency}</p><small>订单 {l.order_id} · 确认 {l.confirmation_id} · 到账凭据 {l.receipt_id} · 现金流 {l.cash_flow_id} · FX 来源 {l.conversion.observation_ids.join("、")||"同币恒等换算"}</small></details>)}</div>)}
  {complete&&report.items.flatMap(i=>(i.reinvestment_legs??[]).map(l=><details key={l.confirmation_id}><summary>基金 {i.fund} · 独立分红权益 {l.native} {i.native_currency} · 实际新增份额 {l.share_delta}</summary><p>确认 NAV {l.confirmation_nav} · 权益时点 {new Date(l.at_ms).toISOString()} · 再投确认时点 {new Date(l.reinvestment_at_ms??l.at_ms).toISOString()} · 本基金分红合计 {i.dividend} {report.currency} · 明确费用 {l.fee}、税款 {l.tax} · 净再投金额 {JSON.parse(l.confirmation_source).confirmed.preview.confirmation.confirmed_value} {i.native_currency}</p><small>分配编号 {l.distribution_ref} · 订单 {l.order_id} · 独立确认 {l.confirmation_id} · 权益换算 {l.conversion.amount} {report.currency} · FX 来源 {l.conversion.observation_ids.join("、")||"同币恒等换算"}</small><p>权益来源 {JSON.parse(l.confirmation_source).confirmed.preview.file.wire.distribution_rights.source}</p></details>))}
  {complete&&report.items.flatMap(i=>(i.reinvestment_legs??[]).map(l=><div key={`costs:${l.confirmation_id}`}><small>基金 {i.fund} · 分配编号 {l.distribution_ref}</small>{([["扣费",l.fee,l.fee_conversion],["扣税",l.tax,l.tax_conversion]] as const).map(([name,amount,conversion])=>conversion?<p key={name}>{name}时点 {new Date(conversion.request.at_ms).toISOString()} · 实际 {amount} {i.native_currency} · 换算 {conversion.amount} {report.currency} · FX 来源 {conversion.observation_ids.join("、")||"同币恒等换算"}</p>:<p key={name}>{name} {amount} {i.native_currency} · {l.reinvestment_at_ms===undefined?"沿用原同日确认合同":"零金额无独立扣除时点"}</p>)}</div>))}
  <small>声明不等于外部机构完整覆盖认证。完整现金与基金范围支持静态持仓、独立零费本金的同业务时点申赎，以及原确认资料独立提供毛权益、实际费税与净额的内部再投。跨日期再投分列权益与确认时点，非零费税必须有独立扣除日期和对应换算；独立未到账、跨端点权益与其他经济流继续核对来源合同。这些因子解释同一冻结盈亏，不与账户贡献、基金市值或下方独立小计再相加。</small>
 </section>;
}
function GeneralFactorsOriginalRead({report,currency}:{report:import('./generalFactorsRead').GeneralFactors;currency:string}){
 const complete=!report.issue&&report.total!=null;
 return <section aria-label="冻结一般混合因素"><h5>证券、基金与定存 · 收益因素</h5>
  {complete?<><p>价格 {report.price}；基金净值 {report.nav}；分红 {report.dividend}；毛利息 {report.interest}；费用 {report.fee}；税款 {report.tax}；汇率 {report.fx}；合计 {report.total} {currency}</p>
   <p>账户小计 {report.accounts?.total}（汇率 {report.accounts?.fx}）；基金小计 {report.funds?.total}（汇率 {report.funds?.fx_change}）{currency}</p>
   {report.funds?.items.filter(i=>i.distribution).map(i=><section key={`general-distribution:${i.id}`} aria-label="一般组合独立权益来源"><h6>基金 {i.fund} · 独立权益原件</h6>
    {(['opening','closing'] as const).map(side=><p key={side}>{side==='opening'?'期初':'期末'}份额 NAV 价值 {exactText(mul(exact(i[side].units),exact(i[side].nav)))} {i.native_currency} · 在途净额 {exactText(add(exact(i[side].native),neg(mul(exact(i[side].units),exact(i[side].nav)))))} {i.native_currency} · 两项合计 {i[side].native} {i.native_currency}</p>)}
    {i.distribution!.originals.map(o=><details key={o.publication.original_id}><summary>分配 {o.publication.rights.distribution_ref} · 毛额 {o.publication.rights.amount} · 累计实际扣费 {o.publication.rights.fee} · 累计实际扣税 {o.publication.rights.tax} {i.native_currency}</summary><p>权益 {new Date(Number(o.publication.rights.effective_ms)).toISOString()} · 披露 {new Date(Number(o.publication.published_ms)).toISOString()} · 来源 {o.publication.rights.source}</p><small>原件 {o.publication.original_id} · SHA {o.publication.original_sha256} · 发布 {o.publication.receipt_id} · 前序原件 {o.publication.supersedes_original_id??'首份独立原件'}</small></details>)}
    {i.distribution!.events.map(e=><p key={e.event_id??`${e.distribution_ref}:${e.kind}`}>{e.kind==='gross'?'本期毛权益':e.reverses?(e.kind==='fee'?'费用冲销回补（正贡献）':'税款冲销回补（正贡献）'):(e.kind==='fee'?'实际扣费（负贡献）':'实际扣税（负贡献）')} {e.amount} {i.native_currency} · 发生 {new Date(e.at_ms).toISOString()} · 换算 {e.conversion.amount} {currency} · FX 来源 {e.conversion.observation_ids.join('、')||'同币恒等换算'} · 原件 {e.original_id} · 事件 {e.event_id??'旧版单项事件'}{e.reverses&&<> · 被冲销事件 {e.reverses}</>}</p>)}
    {i.distribution!.consumptions.map(p=><p key={p.confirmation_id}>内部再投核销 {p.consumption.net} {i.native_currency} · 实际份额 {p.shares} · NAV {p.nav} · 确认 {new Date(p.consumption.confirmation_ms).toISOString()} · 订单 {p.consumption.order_id} · 确认原件 {p.confirmation_id}</p>)}
    <small>毛权益与独立实际费税按各自发生日换算；申赎费用另按实际结算日计入同一基金费用项。净再投是内部权益转为份额，NAV 只剔除确认本金和净再投，不再加一份净额收益；现金项只作申赎双端证明。</small>
   </section>)}
   <details><summary>证券成交前缀与本期费税来源</summary>{report.accounts?.trades.map(t=><p key={String(t.id)}>成交 {String(t.id)} · {String(t.side)==='buy'?'买入':'卖出'} {String(t.quantity)} · 执行价 {String(t.execution_price)} {String(t.currency)} · 来源 {String(t.source)} · 发生 {new Date(Number(t.trade_ms)).toISOString()} · 当时已知 {new Date(Number(t.recorded_ms)).toISOString()}</p>)}{report.accounts?.costs.map(c=><p key={c.id}>本期成交 {c.id} · 原币费用 {c.fee}、税款 {c.tax} {c.currency} · 来源 {c.source}</p>)}<small>完整成交前缀绑定两端持仓指纹；只有本期有效成交费税进入本次因素，期前成本不重复扣除。原件来源已由存储读取核验，合成材料不证明机构格式准确率。</small></details>
   <details><summary>定存本金与实际结清来源</summary>{report.term_sources.map((raw,index)=>{const t=JSON.parse(raw);return <div key={index}><p>账户 {t.account} · {new Date(t.at_ms).toISOString()}</p>{t.deposits.map((d:DepositView)=><div key={d.terms.id}><p>定存 {d.terms.id} · 在途本金 {d.projection.outstanding_principal} {d.terms.context.currency}{d.settlement&&<> · 实际毛利息 {d.settlement.interest}、税 {d.settlement.tax}、罚金 {d.settlement.penalty} · 结清回执 {d.settlement.receipt_cash_root}</>}</p><DepositReconciliationCard row={d} currency={d.terms.context.currency}/></div>)}</div>})}</details>
   <details><summary>证券与基金因素来源</summary>{report.accounts?.cash.map(c=><p key={c.id}>现金因素 {c.id} · {c.amount} {c.currency} · {new Date(c.at_ms).toISOString()}</p>)}{report.funds?.items.map(i=><div key={i.id}><p>{i.fund?`基金 ${i.fund}`:`现金账户 ${i.account} · 仅作申赎双端本金证明`} · NAV 来源 {[i.opening.nav_observation,i.closing.nav_observation].filter(Boolean).join('、')||'现金无需 NAV'} · FX 观察 {[...i.opening.conversion.observation_ids,...i.closing.conversion.observation_ids].join('、')||'同币'} · 来源 {[...i.opening.source_refs,...i.closing.source_refs].join('、')}</p>{i.capital_legs?.map(l=><details key={l.receipt_id}><summary>确认份额变化 {l.share_delta} · 确认 NAV {l.confirmation_nav} · {l.settlement_fee===undefined?`实际本金 ${l.native}`:`确认本金 ${exactText(mul(exact(l.share_delta),exact(l.confirmation_nav)))}`} {i.native_currency}</summary><p>相反现金腿 {l.cash_component_id} · 基金腿 {l.fund_component_id} · {l.settlement_fee===undefined?'换算本金':'换算净现金边界'} {l.conversion.amount} {currency} · 实际到账 {new Date(l.at_ms).toISOString()}</p>{l.settlement_fee!==undefined&&<><p>实际净现金边界 {l.native} {i.native_currency} · 申赎费用 {l.settlement_fee} {i.native_currency} · 费用发生日 {new Date(l.at_ms).toISOString()} · 费用换算 {exactText(neg(mul(exact(l.settlement_fee),exact(i.native_currency===currency?'1':l.conversion.rate))))} {currency}</p><small>确认本金＝确认份额变化×NAV；基金净现金边界＝有符号确认本金＋费用，现金腿方向相反。费用按实际结算日汇率归入基金费用项，不再扣入 NAV。</small></>}<small>订单 {l.order_id} · 确认 {l.confirmation_id} · 到账凭据 {l.receipt_id} · 现金流 {l.cash_flow_id} · FX 来源 {l.conversion.observation_ids.join('、')||'同币恒等换算'}</small></details>)}</div>)}</details>
  </>:<p role="status">一般混合因素暂不可用，请核对完整期间声明与资产来源。</p>}
  <small>账户与基金是互不重叠的分项，汇率各计一次。定存本金回收不是收益，毛利息与税款分别列示；实际到账净息已包含其中，不另加。本人完整期间声明不等于机构认证，这些因素解释本次冻结盈亏，不与其他小计再次相加。</small>
 </section>;
}
function ContributionOriginalRead({report}:{report:ContributionReport}){
 const currency=report.request.report_currency;
 const additive=report.security_attribution;
 const additiveProven=!!additive&&!additive.issue&&additive.currency===currency&&[additive.price,additive.dividend,additive.interest,additive.fee,additive.tax,additive.fx,additive.total].every(v=>typeof v==="string");
 const additiveKinds=new Set(["price","dividend","fee","tax","fx"]);
 return <section aria-label="账户金额贡献"><h4>账户金额贡献 · {report.status==="certified"?"已认证":"暂不可用"}</h4>
  <p>{new Date(report.request.from_ms).toISOString()} 至 {new Date(report.request.to_ms).toISOString()} · 报告币 {currency}</p>
  <p>总金额贡献：{report.total_money_contribution??"未完整"} {currency}</p>
  {report.general_mixed_factors&&<GeneralFactorsOriginalRead report={report.general_mixed_factors} currency={currency}/>}
  {report.mixed_fund_factors&&<MixedFactorsOriginalRead report={report.mixed_fund_factors}/>}
  {report.components.map(c=><p key={c.component_id}>{c.component_id.startsWith("fund:")?`基金持仓 ${c.component_id.slice(5)}`:c.component_id.startsWith("account:")?`账本账户 ${c.component_id.slice(8)}`:c.component_id}：{c.money_contribution??"未完整"} {currency}{c.issue&&`（${contributionIssue(c.issue)}）`}</p>)}
  {report.request.components?.some(c=>c.external_flows?.length)&&<section aria-label="冻结分项资金流"><h5>分项边界资金流</h5>{report.request.components.map(c=>(c.external_flows??[]).map(flow=><p key={flow.flow_id}>{c.component_id.startsWith("fund:")?`基金持仓 ${c.component_id.slice(5)}`:`账本账户 ${c.component_id.slice(8)}`} · {new Date(flow.at_ms).toISOString()} · {flow.amount} {flow.report_currency} · 来源 {flow.flow_id}</p>))}<small>贡献等于期末减期初再减该分项收到的资金。基金与现金均在范围内时，两端资金流相反、组合外部流为零；基金单独范围的入出资金仅归基金。结算来源标识绑定本次冻结的回执与现金事件。{report.version==="frozen-money-contribution-v3-paired-boundaries"&&" 已核配对转账的本金在账户间作为分项资金流扣除，实际费税留在扣费账户；组合内本金不增加收益。"}</small></section>}
  {report.components.some(c=>c.component_id.startsWith("fund:"))&&<small>基金分项使用本次冻结的两端确认份额、净值及报告币换算；规范结算按冻结回执和范围分配资金流，缺来源或分配不完整拒绝认证，总额与冻结区间盈亏对账。账本账户分项包含现金、证券和定存本金，已到账定存净利息包含在其中，不另加一次。</small>}
  {report.account_fx_split&&<section aria-label="冻结账户原币与汇率拆分"><h5>原币变化与汇率变化 · 期末汇率口径</h5>
    <p>原币变化（按期末汇率）：{report.account_fx_split.native_change_at_closing_rate??"未知"} {currency}；汇率变化：{report.account_fx_split.fx_change??"未知"} {currency}</p>
    {report.account_fx_split.issue?<p role="status">冻结原币、FX 证明或精确对账不足，拆分保持未知。</p>:report.account_fx_split.items.map(item=><p key={item.source.account}>账户 {item.source.account} · 原币 {item.source.native_currency}：原币变化 {item.native_change_at_closing_rate}、汇率变化 {item.fx_change} {currency}；FX 观察 {item.source.fx_observation_ids.join("、")||"同币"}</p>)}
    <small>两项共同解释既有账户金额贡献，不能再次加到盈亏。原币变化还含价格、分红、费税及内部资金流，不是证券价格或因果归因；交叉项计入汇率变化，独立费税与分红小计不相加。</small>
  </section>}
  {report.security_pnl&&<section aria-label="冻结证券原币盈亏"><h5>证券已实现与未实现变化 · 原币</h5>
    {report.security_pnl.issue?<p role="status">该冻结缺少公司行为与证券来源前缀，金额保持未知。</p>:report.security_pnl.items.length===0?<p>该冻结范围没有证券成交持仓来源。</p>:report.security_pnl.items.map(item=><div key={`${item.account}:${item.catalog}:${item.instrument}`}>
      <p>账户 {item.account} · 证券 {item.instrument} · {item.currency}：已实现变化 {item.realized_change??"未知"}；未实现变化 {item.unrealized_change??"未知"}；证券盈亏 {item.security_pnl??"未知"}</p>
      {item.issue?<p role="status">证券端点成本、行情或公司行为来源不足，金额保持未知。</p>:<small>期初成本来源 {item.opening?.position.input_fingerprint}；期末成本来源 {item.closing?.position.input_fingerprint}；行情来源 {[...(item.opening?.market_ids??[]),...(item.closing?.market_ids??[])].join("、")||"零持仓无需报价"}</small>}
    </div>)}
    <small>未实现变化是期末浮盈减期初浮盈；已实现变化沿用移动加权成本并含成交费税。两项仅解释证券子账本原币盈亏，不与分红、费用子集或账户贡献直接相加；不是报告币、独立价格贡献或完整收益归因。</small>
  </section>}
  {report.security_attribution&&<section aria-label="冻结证券现金可加总归因"><h5>证券与现金范围 · 可加总归因</h5>
    {report.security_attribution.issue?<p role="status">该冻结的完整证券、现金分类或范围证明不足，可加总归因保持未知。</p>:<p>
      价格 {report.security_attribution.price}；分红 {report.security_attribution.dividend}；利息 {report.security_attribution.interest}；费用 {report.security_attribution.fee}；税款 {report.security_attribution.tax}；{report.security_attribution.payment_in_lieu!==undefined&&<>PIL 补偿 {report.security_attribution.payment_in_lieu}；</>}汇率 {report.security_attribution.fx}；合计 {report.security_attribution.total} {report.security_attribution.currency}
    </p>}
    {!report.security_attribution.issue&&report.security_attribution.payment_in_lieu_items?.map(item=><div key={item.cash_event_id}><p>证券 {item.security.symbol} · PIL 原币 {item.native_amount} {item.native_currency}；报告币 {item.amount} {report.security_attribution!.currency}</p><small>账户 {item.account} · 规范证券 {item.security.instrument} · 上市线 {item.security.listing} v{item.security.listing_revision} · 原档 {item.security.raw_id} · 原行 {item.security.stable_id} · 现金事件 {item.cash_event_id}</small></div>)}
    {report.security_attribution.payment_in_lieu!==undefined&&<small>PIL 沿原明确证券映射解释正负现金，不证明发行人权益或税务，不按当前持仓分配；不是该证券完整收益率，不再次计入组合盈亏。</small>}
    <small>成交费用和税款已从价格项剥离。证券及现金项采用冻结期末汇率，汇率项承接账户端点与外部资金流的换算差额。分红为本人分类的净现金到账；价格包含成交与估值变化。仅在完整证券与现金范围内核对原收益，不再相加下方独立小计。</small>
  </section>}
  {report.security_reporting&&<section aria-label="冻结证券报告币盈亏"><h5>证券净盈亏 · 期末汇率口径</h5>
    {report.security_reporting.issue?<p role="status">冻结证券或汇率来源不足，报告币金额保持未知。</p>:report.security_reporting.items.map(item=><div key={`${item.account}:${item.catalog}:${item.instrument}`}>
      <p>证券 {item.instrument} · 已实现变化 {item.realized_change}；未实现变化 {item.unrealized_change}；证券净盈亏 {item.security_pnl} {report.security_reporting!.report_currency}</p>
      <small>账户 {item.account} · {item.source.native_currency} → {item.source.report_currency} · 冻结期末汇率 {item.source.closing.rate}；FX 观察 {item.source.fx_observation_ids.join("、")||"同币"}</small>
    </div>)}
    <small>沿用冻结期末汇率换算，证券净盈亏已含成交费税；分红现金另有来源，不与分红、费用子集或账户贡献直接相加。账户汇率变化单列，本视图不是独立价格贡献或完整可加总归因。</small>
  </section>}
  <h5>冻结收益维度边界</h5>
  {additiveProven&&<p>价格、分红、利息、费用、税款与汇率已在上方同冻结的证券与现金范围列示；该证明不扩展为全资产、已实现／未实现的可加总归因或决策因果。</p>}
  {(report.details??[]).filter(detail=>!additiveProven||!additiveKinds.has(detail.kind)).map(detail=><p key={detail.kind}>{contributionDetailLabel(detail.kind)}：{detail.amount??"未知"} {detail.amount!==undefined&&currency}{detail.issue&&`（${contributionIssue(detail.issue)}）`}</p>)}
  {!report.details&&<p>分类边界：未知（该收益冻结未返回分类来源，不以当前数据回填）</p>}
  <small>仅重放该收益冻结中已有的期初、期末与外部现金流；不是收益率、个股／行业／决策因果归因，也不代表完整资产。已实现、未实现、价格、分红、费用、税费与汇率只有冻结来源保存严格可加总事实时才可显示金额。</small>
 </section>;
}

export function FrozenContribution({source,request}:{source:ContributionSource;request:ContributionRequest}){
 const [report,setReport]=useState<ContributionReport|null>(null),[busy,setBusy]=useState(false),[message,setMessage]=useState("");
 const [cost,setCost]=useState<TransferCostReport|null>(null),[costBusy,setCostBusy]=useState(false),[costMessage,setCostMessage]=useState("");
 const [tradeCost,setTradeCost]=useState<TradeCostReport|null>(null),[tradeBusy,setTradeBusy]=useState(false),[tradeMessage,setTradeMessage]=useState("");
 const [termInterest,setTermInterest]=useState<TermInterestReport|null>(null),[termBusy,setTermBusy]=useState(false),[termMessage,setTermMessage]=useState("");
 const [dividend,setDividend]=useState<DividendCashReport|null>(null),[dividendBusy,setDividendBusy]=useState(false),[dividendMessage,setDividendMessage]=useState("");
 const [interestCash,setInterestCash]=useState<InterestCashReport|null>(null),[interestBusy,setInterestBusy]=useState(false),[interestMessage,setInterestMessage]=useState("");
 const [feeTaxCash,setFeeTaxCash]=useState<FeeTaxCashReport|null>(null),[feeTaxBusy,setFeeTaxBusy]=useState(false),[feeTaxMessage,setFeeTaxMessage]=useState("");
 const generation=useRef(0),costGeneration=useRef(0),tradeGeneration=useRef(0),termGeneration=useRef(0),dividendGeneration=useRef(0),interestGeneration=useRef(0),feeTaxGeneration=useRef(0);
 useEffect(()=>{generation.current++;costGeneration.current++;tradeGeneration.current++;termGeneration.current++;dividendGeneration.current++;interestGeneration.current++;feeTaxGeneration.current++;setReport(null);setMessage("");setBusy(false);setCost(null);setCostMessage("");setCostBusy(false);setTradeCost(null);setTradeMessage("");setTradeBusy(false);setTermInterest(null);setTermMessage("");setTermBusy(false);setDividend(null);setDividendMessage("");setDividendBusy(false);setInterestCash(null);setInterestMessage("");setInterestBusy(false);setFeeTaxCash(null);setFeeTaxMessage("");setFeeTaxBusy(false);return ()=>{generation.current++;costGeneration.current++;tradeGeneration.current++;termGeneration.current++;dividendGeneration.current++;interestGeneration.current++;feeTaxGeneration.current++;};},[source.id]);
 async function read(){const attempt=++generation.current;setBusy(true);setReport(null);setMessage("");try{
   const result=await readFrozenContribution(source,request);if(attempt===generation.current)setReport(result);
  }catch(error){if(attempt===generation.current)setMessage(String(error));}finally{if(attempt===generation.current)setBusy(false);}}
 async function readCost(){const attempt=++costGeneration.current;setCostBusy(true);setCost(null);setCostMessage("");try{
  const result=await readFrozenTransferCost(source,request);if(attempt===costGeneration.current)setCost(result);
 }catch(error){if(attempt===costGeneration.current)setCostMessage(String(error));}finally{if(attempt===costGeneration.current)setCostBusy(false);}}
 async function readTradeCost(){const attempt=++tradeGeneration.current;setTradeBusy(true);setTradeCost(null);setTradeMessage("");try{
  const result=await readFrozenTradeCost(source,request);if(attempt===tradeGeneration.current)setTradeCost(result);
 }catch(error){if(attempt===tradeGeneration.current)setTradeMessage(String(error));}finally{if(attempt===tradeGeneration.current)setTradeBusy(false);}}
 async function readTermInterest(){const attempt=++termGeneration.current;setTermBusy(true);setTermInterest(null);setTermMessage("");try{
  const result=await readFrozenTermInterest(source,request);if(attempt===termGeneration.current)setTermInterest(result);
 }catch(error){if(attempt===termGeneration.current)setTermMessage(String(error));}finally{if(attempt===termGeneration.current)setTermBusy(false);}}
 async function readDividend(){const attempt=++dividendGeneration.current;setDividendBusy(true);setDividend(null);setDividendMessage("");try{
  const result=await readFrozenDividendCash(source,request);if(attempt===dividendGeneration.current)setDividend(result);
 }catch(error){if(attempt===dividendGeneration.current)setDividendMessage(String(error));}finally{if(attempt===dividendGeneration.current)setDividendBusy(false);}}
 async function readInterestCash(){const attempt=++interestGeneration.current;setInterestBusy(true);setInterestCash(null);setInterestMessage("");try{
  const result=await readFrozenInterestCash(source,request);if(attempt===interestGeneration.current)setInterestCash(result);
  }catch(error){if(attempt===interestGeneration.current)setInterestMessage(String(error));}finally{if(attempt===interestGeneration.current)setInterestBusy(false);}}
 async function readFeeTaxCash(){const attempt=++feeTaxGeneration.current;setFeeTaxBusy(true);setFeeTaxCash(null);setFeeTaxMessage("");try{
  const result=await readFrozenFeeTaxCash(source,request);if(attempt===feeTaxGeneration.current)setFeeTaxCash(result);
 }catch(error){if(attempt===feeTaxGeneration.current)setFeeTaxMessage(String(error));}finally{if(attempt===feeTaxGeneration.current)setFeeTaxBusy(false);}}
 return <section className="frozen-reading-workspace workspace-form-layout" aria-label="冻结收益账户贡献读取"><WorkspaceFormActions className="frozen-reading-actions"><FrozenReadAction busy={busy} onClick={()=>void read()} label="读取账户金额贡献" loading="正在读取账户金额贡献…"/>
  <FrozenReadAction busy={costBusy} onClick={()=>void readCost()} label="读取已确认转账费税成本" loading="正在读取转账费税…"/>
  <FrozenReadAction busy={tradeBusy} onClick={()=>void readTradeCost()} label="读取已确认成交费税成本" loading="正在读取成交费税…"/>
  <FrozenReadAction busy={termBusy} onClick={()=>void readTermInterest()} label="读取已结清定存净利息" loading="正在读取定存净利息…"/>
  <FrozenReadAction busy={dividendBusy} onClick={()=>void readDividend()} label="读取本人分红现金声明" loading="正在读取分红现金声明…"/>
  <FrozenReadAction busy={interestBusy} onClick={()=>void readInterestCash()} label="读取本人利息现金声明" loading="正在读取利息现金声明…"/>
  <FrozenReadAction busy={feeTaxBusy} onClick={()=>void readFeeTaxCash()} label="读取本人费用税款现金声明" loading="正在读取费用税款现金声明…"/>
  </WorkspaceFormActions><small>按本次收益冻结读取；只读，不修改复盘或金融事实。</small><details><summary>本次收益冻结标识</summary><WorkspaceRecordFields rows={[["收益冻结",source.id]]}/></details>
  {report&&<ContributionResult report={report}/>} {message&&<p role="status">{message}</p>}
  {cost&&<TransferCostResult report={cost}/>} {costMessage&&<p role="status">{costMessage}</p>}
  {tradeCost&&<TradeCostResult report={tradeCost}/>} {tradeMessage&&<p role="status">{tradeMessage}</p>}
  {termInterest&&<TermInterestResult report={termInterest}/>} {termMessage&&<p role="status">{termMessage}</p>}
  {dividend&&<DividendCashResult report={dividend}/>} {dividendMessage&&<p role="status">{dividendMessage}</p>}
  {interestCash&&<InterestCashResult report={interestCash}/>} {interestMessage&&<p role="status">{interestMessage}</p>}
  {feeTaxCash&&<FeeTaxCashResult report={feeTaxCash}/>} {feeTaxMessage&&<p role="status">{feeTaxMessage}</p>}
 </section>;
}
