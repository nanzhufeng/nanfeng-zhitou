import {valuationForecastPeriod,sensitivityAxes,valuationModelNames,type ValuationDisplayCandidate,type ValuationDisplayCalculation} from "./valuationCalculationPresentation";

export function ValuationCalculationView({candidate,calculation}:{candidate:ValuationDisplayCandidate|undefined;calculation:ValuationDisplayCalculation}) {
  const axes=sensitivityAxes(candidate);
  const state=calculation.status;
  const forecastPeriod=valuationForecastPeriod(candidate);
  if(state.status==="unknown")return <section aria-label="程序估值与敏感性"><h4>估值暂不可计算</h4><p>公式 {calculation.formula_version}</p><ul>{state.details.map((reason,index)=><li key={index}>{reason}</li>)}</ul></section>;
  const values=state.details;
  const asOf=candidate?.as_of_ms===undefined?null:new Date(candidate.as_of_ms);
  const validDate=asOf&&!Number.isNaN(asOf.getTime())?asOf.toISOString():null;
  return <section aria-label="程序估值与敏感性">
    <h4>{valuationModelNames[values.model]} · 程序估值</h4>
    <p>公式 {calculation.formula_version}{validDate&&<> · 估值时点 <time dateTime={validDate}>{validDate}</time></>}</p>
    <p>预测期间（UTC）：{forecastPeriod?<><time dateTime={forecastPeriod.start}>{forecastPeriod.start}</time> — <time dateTime={forecastPeriod.end}>{forecastPeriod.end}</time></>:"未提供完整有效的起止时间"}</p>
    {candidate?.applicability_reason&&<p>适用性依据：{candidate.applicability_reason}</p>}
    <p>公允价值区间 {values.fair_range[0]} — {values.fair_range[1]} {values.currency}／股</p>
    <p>理想建仓区间 {values.ideal_range[0]} — {values.ideal_range[1]} {values.currency}／股；极具吸引力价格 {values.attractive_price} {values.currency}／股</p>
    <p>悲观 {values.scenarios[0]} · 基准 {values.scenarios[1]} · 乐观 {values.scenarios[2]}（{values.currency}／股）</p>
    {values.net_cash!==null&&values.diluted_shares!==null?<p>冻结净现金 {values.net_cash} {values.currency}；稀释后股本 {values.diluted_shares} 股。</p>:<p>直接每股模型，不使用净现金／股本桥。</p>}
    {axes?<>
      <h5>二维敏感性 · {axes.columnTitle}</h5>
      <div className="ledger-table" role="region" tabIndex={0} aria-label="估值敏感性表，可横向滚动"><table>
        <caption>每格为程序计算的每股价值（{values.currency}／股）</caption>
        <thead><tr><th scope="col">{axes.rowTitle}</th>{axes.columns.map((column,index)=><th scope="col" key={index}>{column}</th>)}</tr></thead>
        <tbody>{values.sensitivity.map((row,index)=><tr key={index}><th scope="row" style={{whiteSpace:"normal",minWidth:160}}>{axes.rows[index]}</th>{row.map((value,column)=><td key={column}>{value}</td>)}</tr>)}</tbody>
      </table></div><p>{axes.note}</p>
    </>:<p>缺少完整候选坐标来源，暂不展示敏感性矩阵；可核对原始计算，不推测行列含义。</p>}
    {!!candidate?.assumptions?.length&&<details><summary>关键假设</summary><ul>{candidate.assumptions.map((text,index)=><li key={index}>{text}</li>)}</ul></details>}
    {!!candidate?.risks?.length&&<details><summary>核心风险</summary><ul>{candidate.risks.map((text,index)=><li key={index}>{text}</li>)}</ul></details>}
    <p>区间与矩阵只反映本版本假设，不代表概率或买入许可；正式结果以本人确认发布的版本为准。</p>
  </section>;
}
