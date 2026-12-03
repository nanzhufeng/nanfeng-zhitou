type Rate = {numerator:string;denominator:string;percent:string};
type Scenario = {value:string;safety_margin:Rate;price_change:Rate};
export type PriceComparison = {
  version:string;observation_id:string;observed_ms:number;
  valuation:{id:string;fingerprint:string};
  price_evidence:{evidence_id:string;fingerprint:string}|null;
  report_fingerprint:string;
  status:{status:"unavailable";details:string}|{status:"computed";details:{
    price:string;currency:string;scenarios:[Scenario,Scenario,Scenario];
    upside_to_bull:Rate;drawdown_to_bear:Rate;
  }};
};
type Opportunity=Record<string,any>;
const reasons:Record<string,string> = {
  sourced_price_required:"缺少同币种、可核对来源的有效价格",
  price_or_valuation_expired:"观察价格或正式估值已过有效期",
  version_review_required:"已有新证据或新版本，需要重新审阅",
  valuation_unavailable:"正式估值尚无可计算结果",
  positive_scenario_required:"情景价值必须为正数",
};
const Percent = ({value}:{value:Rate}) => <span title={`精确比例 ${value.numerator}/${value.denominator}`}>{value.percent}%</span>;

export function ValuationPriceComparison({comparison}:{comparison:PriceComparison|undefined}) {
  if (!comparison) return null;
  const state = comparison.status;
  return <section aria-label="价格与估值情景比较">
    <h4>价格与估值情景比较</h4>
    {state.status === "unavailable" ? <p>当前不可用：{reasons[state.details]??"计算超出精确算术容量"}。</p> : <>
      <p>观察价格 {state.details.price} {state.details.currency} · <time dateTime={new Date(comparison.observed_ms).toISOString()}>{new Date(comparison.observed_ms).toISOString()}</time></p>
      <p>Base 安全边际 <Percent value={state.details.scenarios[1].safety_margin}/> · 至 Bull 上涨空间 <Percent value={state.details.upside_to_bull}/> · 至 Bear 潜在回撤 <Percent value={state.details.drawdown_to_bear}/></p>
      <div className="ledger-table" tabIndex={0} role="region" aria-label="情景比较表，可横向滚动"><table><caption>已发布情景与观察价格的比较</caption>
        <thead><tr><th scope="col">情景</th><th scope="col">每股价值（{state.details.currency}）</th><th scope="col">安全边际</th><th scope="col">至该情景价格变化</th></tr></thead>
        <tbody>{state.details.scenarios.map((scenario,index)=><tr key={index}>
          <th scope="row">{["Bear","Base","Bull"][index]}</th><td>{scenario.value}</td>
          <td><Percent value={scenario.safety_margin}/></td><td><Percent value={scenario.price_change}/></td>
        </tr>)}</tbody>
      </table></div>
      <p>安全边际 =（情景价值 − 观察价格）÷ 情景价值；价格变化 =（情景价值 − 观察价格）÷ 观察价格。负值保留；上涨空间和潜在回撤最低为 0。百分比显示至小数点后 6 位，悬停可看精确比例。</p>
      <p>这是已发布假设与观察价格的情景对照，不含分红、费税、时间路径或发生概率；买入条件仍以完整门禁为准。</p>
    </>}
    <details><summary>价格比较来源</summary><p>估值版本 {comparison.valuation.id}</p><p>价格证据 {comparison.price_evidence?.evidence_id??"未提供"}</p><p>报告指纹 {comparison.report_fingerprint}</p></details>
  </section>;
}

/**
 * Shows a comparison only when it remains traceable to this exact opportunity
 * report. Missing or mismatched derived views never stand in for the report.
 */
export function ExactOpportunityPriceComparison({opportunity,comparisons}:{opportunity:Opportunity;comparisons?:PriceComparison[]}) {
  const observationId=typeof opportunity.observation?.id==="string"?opportunity.observation.id:"";
  const comparison=comparisons?.find(item=>item.observation_id===observationId);
  if(!comparison)return <section aria-label={`机会价格比较 ${observationId||"未提供"}`} role="status"><h4>价格与估值情景比较</h4><p>当前读取未返回该精确机会观察的价格比较；不能以其他机会、当前价格或空值补写。</p></section>;
  const evidence=opportunity.observation?.price_evidence;
  const sameEvidence=(left:unknown,right:unknown)=>(left===null&&right===null&&comparison.status.status==="unavailable"&&comparison.status.details==="sourced_price_required")||!!left&&!!right&&typeof left==="object"&&typeof right==="object"&&(left as any).evidence_id===(right as any).evidence_id&&(left as any).fingerprint===(right as any).fingerprint;
  if(comparison.valuation.id!==opportunity.valuation?.id||comparison.valuation.fingerprint!==opportunity.observation?.valuation?.fingerprint||comparison.report_fingerprint!==opportunity.input_fingerprint||!sameEvidence(comparison.price_evidence,evidence))return <section aria-label={`机会价格比较 ${observationId||"未提供"}`} role="status"><h4>价格与估值情景比较</h4><p>当前价格比较与精确机会报告的估值、证据指纹或报告指纹不一致；保留机会与历史引用，不显示可能错属的比较结果。</p></section>;
  return <ValuationPriceComparison comparison={comparison}/>;
}
