import {ExactOpportunityPriceComparison,type PriceComparison} from './ValuationPriceComparison';
import {OpportunityPriceEvidence} from './OpportunityPriceEvidence';
type Fact=Record<string,any>;
const statuses:Record<string,string>={ready_for_review:'待人工审阅',risk:'风险条件未通过',review:'需要重新审阅',unknown:'未知 · 信息不足',watching:'继续观察'};
const gates:Record<string,string>={price:'价格与买点',freshness:'时效',thesis:'投资逻辑与风险',evidence:'证据质量',financials:'财报处理',cooldown:'冷静期',cash:'现金与预留',liquidity:'流动性',position:'仓位上限',concentration:'集中度',version_review:'版本复核'};
const states:Record<string,string>={pass:'通过',fail:'未通过',unknown:'未知'};
const explanations:Record<string,string>={price:'需要同币种、可核对来源的价格达到该正式版本买点。',freshness:'需要同时核对价格观察与正式估值的有效期。',thesis:'需要核对已冻结投资逻辑的失效条件。',evidence:'需要人工核对声明证据是否完整可靠。',financials:'需要确认最新财报已处理。',cooldown:'需要满足本人声明的冷静期。',cash:'需要可投资现金扣除含费税预算后仍满足最低现金预留。',liquidity:'需要订单预算不超过已声明的可执行流动性。',position:'需要当前和计划后的仓位均满足冻结组合的仓位上限。',concentration:'需要当前和计划后的类别集中度均满足上限。',version_review:'出现新证据、新研究或估值版本时，需要重新审阅。'};
export function opportunityStatusText(state:string):string{return ({ready_for_review:'待人工审阅',risk:'风险条件未通过',review:'需要复核',unknown:'信息不足',watching:'继续观察'} as Record<string,string>)[state]??'状态待核对';}
export const opportunityGateName=(name:string)=>gates[name]??'条件待核对';
export const opportunityGateState=(state:string)=>states[state]??'未知';
export const opportunityGateReason=(gate:{name:string;reason:string})=>/[\u3400-\u9fff]/.test(gate.reason)?gate.reason:explanations[gate.name]??'条件说明待核对，可展开查看原报告。';
export function opportunityRestrictionText(report:Fact):string{
 const conditions:Array<{name:string;state:string}>=Array.isArray(report.gates)?report.gates:[];
 if(!conditions.length)return '未取得条件报告';
 const unresolved=conditions.filter(g=>g.state!=='pass');
 return unresolved.length?unresolved.map(g=>`${gates[g.name]??'条件待核对'} · ${states[g.state]??'未知'}`).join('；'):'原报告条件通过，仍需核对时效';
}
const stamp=(value:unknown)=>typeof value==='number'&&Number.isFinite(value)&&Math.abs(value)<=8.64e15?new Date(value).toISOString():'未知';
const inputs:[string,string][]=[['price','观察价格'],['order_budget','含费税订单预算'],['investable_cash','可投资现金'],['minimum_cash_reserve','最低现金预留'],['liquidity_capacity','可执行流动性'],['portfolio_value','组合价值'],['position_value','所选仓位价值'],['concentration_value','类别集中价值'],['position_limit','仓位上限比例'],['concentration_limit','集中度上限比例']];
export function OpportunityReportReading({report,research,comparisons}:{report:Fact;research:{kind:string;fact:Fact}[];comparisons?:PriceComparison[]}){
 const conditions:Array<{name:string;state:string;reason:string}>=Array.isArray(report.gates)?report.gates:[];
 const restrictions=conditions.filter(g=>g.state!=='pass');
 return <section className="opportunity-report" aria-label={'机会报告 '+report.observation.id}>
  <h3>{statuses[report.status]??'未知 · 报告状态未识别'}</h3>
  <p>历史观察时点 <time>{stamp(report.observation.observed_ms)}</time> · 有效至 <time>{stamp(report.observation.valid_until_ms)}</time>。本报告保留当时条件，不代表当前机会。</p>
  <section aria-label={'机会限制 '+report.observation.id} className="opportunity-restrictions">
   <h4>风险、现金与仓位限制</h4>
   {restrictions.length?<ul>{restrictions.map((g,index)=><li key={index}><strong>{opportunityGateName(g.name)} · {opportunityGateState(g.state)}</strong><p>{opportunityGateReason(g)}</p></li>)}</ul>:<p>{conditions.length?'原报告条件通过，仅供人工审阅；仍须核对时效和来源。':'缺少门禁报告，风险、现金与仓位是否满足未知。'}</p>}
  </section>
  <ExactOpportunityPriceComparison opportunity={report} comparisons={comparisons}/>
  <details><summary>完整条件与人工输入</summary><p>金额币种：{report.observation.currency??'未知'}；比例保留原十进制值。</p><dl className="opportunity-inputs">{inputs.map(([key,label])=><div key={key}><dt>{label}</dt><dd>{report.observation[key]??'未知'}</dd></div>)}</dl><ul>{conditions.map((g,index)=><li key={index}>{gates[g.name]??g.name} · {states[g.state]??'未知'}（{g.name} · {g.state}）：{g.reason}</li>)}</ul><p>人工评估依据：{report.observation.assessment_reason??'未知'}</p></details>
  <details><summary>核对价格、版本与来源</summary><p>估值 {report.valuation.id} · Thesis {report.thesis.id}</p><p>报告指纹 {report.input_fingerprint}</p><OpportunityPriceEvidence opportunity={report} research={research}/></details>
 </section>;
}
