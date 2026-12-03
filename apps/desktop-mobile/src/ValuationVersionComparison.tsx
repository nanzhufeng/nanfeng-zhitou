import {useState} from "react";
import {valuationForecastPeriod} from "./valuationCalculationPresentation";

type Publication=Record<string,any>;
const modelName:Record<string,string>={price_earnings:"P/E",equity_free_cash_flow_multiple:"股权 P/FCF",fcff_forward_multiple:"EV/FCFF",fcff_dcf:"FCFF DCF"};
const text=(value:unknown)=>typeof value==="string"&&value.trim()!==""?value:"未记录";
const time=(value:unknown)=>typeof value==="number"&&Number.isSafeInteger(value)&&Math.abs(value)<=8.64e15?new Date(value).toISOString():"未记录";
const values=(publication:Publication)=>publication.calculation?.status?.status==="computed"?publication.calculation.status.details:null;
const list=(items:unknown)=>Array.isArray(items)?items.join("；"):"未记录";
const candidate=(item:Publication):Publication=>item.frozen_candidate??{};
const direct=(item:Publication)=>["price_earnings","equity_free_cash_flow_multiple"].includes(candidate(item).model);
const enterprise=(item:Publication)=>["fcff_forward_multiple","fcff_dcf"].includes(candidate(item).model);
const unitNames:Record<string,string>={units:"基础单位",thousands:"千",millions:"百万"};
const unit=(value:unknown)=>typeof value==="string"?unitNames[value]??value:"未记录";
const moneyUnit=(c:Publication)=>`${c.monetary_unit==="units"?"":unit(c.monetary_unit)+" "}${text(c.currency)}`;
const amount=(item:Publication,key:string)=>{const c=candidate(item);return c[key]==null||c[key]===""?"未记录":`${text(c[key])} ${moneyUnit(c)}`};
const shares=(item:Publication,key:string)=>{const c=candidate(item);return c[key]==null||c[key]===""?"未记录":`${text(c[key])} ${c.share_unit==="units"?"":unit(c.share_unit)}股`};
const rate=(value:unknown)=>value==null||value===""?"未记录":`${text(value)}（十进制）`;
const forecast=(item:Publication)=>{const period=valuationForecastPeriod(candidate(item));return period?`${period.start} — ${period.end}`:"未提供完整有效的起止时间"};
const applicabilityNames:Record<string,string>={normalized_positive_non_financial:"常态正盈利非金融企业",financial_business:"金融企业",unstable_or_negative:"盈利不稳定或为负",unknown:"未知"};
type ComparisonRow=[string,(publication:Publication)=>string];
function inputRows(publications:Publication[]):ComparisonRow[]{
 const rows:ComparisonRow[]=[
  ["预测期间（UTC）",forecast],
  ["币种",item=>text(candidate(item).currency)],
  ["模型适用性",item=>applicabilityNames[candidate(item).applicability]??text(candidate(item).applicability)],
  ["适用性依据",item=>text(candidate(item).applicability_reason)],
  ["理想安全边际",item=>rate(candidate(item).ideal_margin)],
  ["吸引力安全边际",item=>rate(candidate(item).attractive_margin)],
 ];
 for(const [model,label] of [["price_earnings","每股盈利"],["equity_free_cash_flow_multiple","每股自由现金流"]])if(publications.some(p=>candidate(p).model===model)){
  ["Bear","Base","Bull"].forEach((name,index)=>rows.push([`${name} ${label}与倍数`,item=>{const c=candidate(item),s=c.per_share_scenarios?.[index];return c.model!==model?"不适用":`${text(s?.value)} ${text(c.currency)}／股 × ${text(s?.multiple)} 倍`}]));
 }
 if(publications.some(enterprise)){
  rows.push(["金额单位",item=>enterprise(item)?unit(candidate(item).monetary_unit):"不适用"],["股数单位",item=>enterprise(item)?unit(candidate(item).share_unit):"不适用"]);
  for(const [label,key] of [["超额现金","excess_cash"],["有息债务","interest_bearing_debt"]])rows.push([label,item=>enterprise(item)?amount(item,key):"不适用"]);
  for(const [label,key] of [["基础股数","basic_shares"],["增量稀释股数","incremental_dilution"]])rows.push([label,item=>enterprise(item)?shares(item,key):"不适用"]);
 }
 rows.push(["净现金／股本桥",item=>{if(direct(item))return "不适用（直接每股模型）";const v=values(item);return !enterprise(item)||v?.net_cash==null||v?.diluted_shares==null?"未记录":`净现金 ${text(v.net_cash)} ${text(v.currency)}；稀释后股本 ${text(v.diluted_shares)} 股`}]);
 if(publications.some(p=>candidate(p).model==="fcff_forward_multiple"))["Bear","Base","Bull"].forEach((name,index)=>rows.push([`${name} FCFF 与倍数`,item=>{const c=candidate(item),s=c.scenarios?.[index];return c.model!=="fcff_forward_multiple"?"不适用":`${text(s?.fcff)} ${moneyUnit(c)} × ${text(s?.multiple)} 倍`}]));
 if(publications.some(p=>candidate(p).model==="fcff_dcf")){
  rows.push(["折现率（WACC）",item=>candidate(item).model==="fcff_dcf"?rate(candidate(item).dcf?.discount_rate):"不适用"]);
  ["Bear","Base","Bull"].forEach((name,index)=>rows.push(
   [`${name} 年度 FCFF 路径`,item=>{const c=candidate(item),path=c.dcf?.scenarios?.[index]?.annual_fcff;return c.model!=="fcff_dcf"?"不适用":Array.isArray(path)&&path.length?`${path.map(text).join(" → ")}（${moneyUnit(c)}）`:"未记录"}],
   [`${name} 永续增长率`,item=>candidate(item).model==="fcff_dcf"?rate(candidate(item).dcf?.scenarios?.[index]?.terminal_growth):"不适用"],
  ));
 }
 return rows;
}

export function ValuationVersionComparison({publications}:{publications:Publication[]}){
 const [leftId,setLeftId]=useState(""),[rightId,setRightId]=useState("");
 if(publications.length<2)return null;
 const left=publications.find(item=>item.id===leftId),right=publications.find(item=>item.id===rightId);
 const rows:ComparisonRow[]=[
  ["估值模型",item=>modelName[item.frozen_candidate?.model]??String(item.frozen_candidate?.model??"未记录")],
  ["估值时点",item=>time(item.frozen_candidate?.as_of_ms)],
  ["候选有效期",item=>time(item.frozen_candidate?.valid_until_ms)],
  ...inputRows([left,right].filter((item):item is Publication=>Boolean(item))),
  ["计算公式版本",item=>text(item.calculation?.formula_version)],
  ["计算状态",item=>values(item)?"已计算":item.calculation?.status?.status==="unknown"?"不可计算："+list(item.calculation.status.details):"未记录"],
  ["正式 Thesis",item=>String(item.frozen_candidate?.thesis?.id??"未记录")],
  ["Thesis 指纹",item=>text(item.frozen_candidate?.thesis?.fingerprint)],
  ["财务证据锚点",item=>item.frozen_candidate?.financial_evidence?.map((anchor:Record<string,unknown>)=>String(anchor.evidence_id??"未记录")).join("；")||"未引用"],
  ["财务证据指纹",item=>item.frozen_candidate?.financial_evidence?.map((anchor:Record<string,unknown>)=>`${text(anchor.evidence_id)}：${text(anchor.fingerprint)}`).join("；")||"未引用"],
  ["Bear / Base / Bull",item=>values(item)?values(item).scenarios.join(" / ")+` ${values(item).currency}／股`:"不可计算"],
  ["公允价值区间",item=>values(item)?values(item).fair_range.join(" — ")+` ${values(item).currency}／股`:"不可计算"],
  ["理想区间",item=>values(item)?values(item).ideal_range.join(" — ")+` ${values(item).currency}／股`:"不可计算"],
  ["吸引力价格",item=>values(item)?String(values(item).attractive_price)+` ${values(item).currency}／股`:"不可计算"],
  ...["Bear","Base","Bull"].map((name,index):ComparisonRow=>[`${name} 敏感性结果`,item=>{const v=values(item),row=v?.sensitivity?.[index];return Array.isArray(row)?`${row.map(text).join(" / ")} ${text(v.currency)}／股`:"未记录"}]),
  ["关键假设",item=>list(item.frozen_candidate?.assumptions)],
  ["主要风险",item=>list(item.frozen_candidate?.risks)],
 ];
 return <section aria-label="估值正式版本比较" className="valuation-version-comparison"><h3>估值正式版本比较</h3><p>请选择两个精确正式版本。数值照录各自冻结的程序结果，差异不会自动更新旧版本或触发交易。</p><label>左侧版本<select aria-label="比较估值左版" value={leftId} onChange={event=>setLeftId(event.target.value)}><option value="">请选择</option>{publications.map(item=><option key={item.id} value={item.id}>v{item.version} · {item.id}</option>)}</select></label><label>右侧版本<select aria-label="比较估值右版" value={rightId} onChange={event=>setRightId(event.target.value)}><option value="">请选择</option>{publications.map(item=><option key={item.id} value={item.id}>v{item.version} · {item.id}</option>)}</select></label>
 {left&&right&&(left.id===right.id?<p role="status">请选择不同的两个正式版本。</p>:<div className="ledger-table" role="region" aria-label="估值版本差异表" tabIndex={0}><table><thead><tr><th scope="col">项目</th><th scope="col">v{left.version} · {left.id}</th><th scope="col">v{right.version} · {right.id}</th></tr></thead><tbody>{rows.map(([label,read])=>{const a=read(left),b=read(right);return <tr key={label}><th scope="row">{label}</th><td>{a}</td><td>{b}{a!==b&&<span aria-label={`${label}发生变化`}> · 已变化</span>}</td></tr>})}</tbody></table></div>)}
 </section>;
}
