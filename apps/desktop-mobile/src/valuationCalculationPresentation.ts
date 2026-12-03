export type ValuationModel = "fcff_forward_multiple" | "price_earnings" | "equity_free_cash_flow_multiple" | "fcff_dcf";
type Unit = "units" | "thousands" | "millions";
export type ValuationDisplayCandidate = {
  id?:string; model?:ValuationModel; currency?:string|null; monetary_unit?:Unit|null;
  applicability?:string; applicability_reason?:string; as_of_ms?:number;
  forecast_start_ms?:number; forecast_end_ms?:number;
  scenarios?:{fcff:string|null;multiple:string|null}[];
  per_share_scenarios?:{value:string|null;multiple:string|null}[]|null;
  dcf?:{discount_rate:string|null;scenarios:{annual_fcff:string[];terminal_growth:string|null}[]}|null;
  assumptions?:string[]; risks?:string[];
};
export type ValuationDisplayCalculation = {
  formula_version:string;
  status:{status:"unknown";details:string[]}|{status:"computed";details:{
    model:ValuationModel;currency:string;net_cash:string|null;diluted_shares:string|null;
    scenarios:[string,string,string];fair_range:[string,string];ideal_range:[string,string];
    attractive_price:string;sensitivity:[[string,string,string],[string,string,string],[string,string,string]];
  }};
};
const names=["Bear","Base","Bull"];
const unitNames:Record<Unit,string>={units:"",thousands:"千 ",millions:"百万 "};
export const valuationModelNames:Record<ValuationModel,string>={
  fcff_forward_multiple:"FCFF 前瞻倍数",price_earnings:"P/E 直接每股价值",
  equity_free_cash_flow_multiple:"股权 P/FCF",fcff_dcf:"FCFF DCF",
};
const present=(value:unknown):value is string=>typeof value==="string"&&value.trim()!=="";
export type SensitivityAxes={rowTitle:string;columnTitle:string;rows:string[];columns:string[];note:string};

/** Presentation only: the Native calculation owns every matrix value. Never derive prices here. */
export function sensitivityAxes(candidate:ValuationDisplayCandidate|undefined):SensitivityAxes|null {
  if(!candidate?.currency)return null;
  const model=candidate.model;
  if(model==="price_earnings"||model==="equity_free_cash_flow_multiple"){
    const rows=candidate.per_share_scenarios;
    if(rows?.length!==3||!rows.every(row=>present(row.value)&&present(row.multiple)))return null;
    return {
      rowTitle:`${model==="price_earnings"?"每股盈利":"股权自由现金流"}（${candidate.currency}／股）`,
      columnTitle:model==="price_earnings"?"P/E 倍数":"P/FCF 倍数",
      rows:rows.map((row,index)=>`${names[index]} · ${row.value}`),
      columns:rows.map((row,index)=>`${names[index]} · ${row.multiple}`),
      note:"矩阵对角线对应已计算的 Bear/Base/Bull；其他格为交叉假设，不是额外发布的情景。",
    };
  }
  if(!candidate.monetary_unit||!(candidate.monetary_unit in unitNames))return null;
  const unit=`${unitNames[candidate.monetary_unit]}${candidate.currency}`;
  if(model==="fcff_forward_multiple"){
    const rows=candidate.scenarios;
    if(rows?.length!==3||!rows.every(row=>present(row.fcff)&&present(row.multiple)))return null;
    return {
      rowTitle:`FCFF（${unit}）`,columnTitle:"EV/FCFF 倍数",
      rows:rows.map((row,index)=>`${names[index]} · ${row.fcff}`),
      columns:rows.map((row,index)=>`${names[index]} · ${row.multiple}`),
      note:"矩阵对角线对应已计算的 Bear/Base/Bull；每格均使用同一净现金与稀释后股本。",
    };
  }
  if(model==="fcff_dcf"){
    const dcf=candidate.dcf;
    if(!dcf||!present(dcf.discount_rate)||dcf.scenarios.length!==3||!dcf.scenarios.every(row=>row.annual_fcff.length>0&&row.annual_fcff.every(present)&&present(row.terminal_growth)))return null;
    return {
      rowTitle:`FCFF 路径（${unit}）`,columnTitle:"WACC 敏感性",
      rows:dcf.scenarios.map((row,index)=>`${names[index]} · ${row.annual_fcff.join(" → ")}；永续增长率 ${row.terminal_growth}`),
      columns:["WACC − 1 个百分点",`WACC 原值 ${dcf.discount_rate}`,"WACC ＋ 1 个百分点"],
      note:"矩阵中间列对应已计算的 Bear/Base/Bull；左右列由核心按 WACC 加减 1 个百分点计算。利率显示十进制原值（0.1 表示 10%），页面不重算。",
    };
  }
  return null;
}

/** The forecast interval is a frozen input, not an inferred company fiscal year. */
export function valuationForecastPeriod(candidate:ValuationDisplayCandidate|undefined):{start:string;end:string}|null {
  const start=candidate?.forecast_start_ms,end=candidate?.forecast_end_ms;
  if(typeof start!=="number"||typeof end!=="number"||!Number.isSafeInteger(start)||!Number.isSafeInteger(end)||Math.abs(start)>8.64e15||Math.abs(end)>8.64e15||end<=start)return null;
  return {start:new Date(start).toISOString(),end:new Date(end).toISOString()};
}
