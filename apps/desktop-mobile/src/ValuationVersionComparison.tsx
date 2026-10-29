import {useState} from "react";

type Publication=Record<string,any>;
const modelName:Record<string,string>={price_earnings:"P/E",equity_free_cash_flow_multiple:"股权 P/FCF",fcff_forward_multiple:"EV/FCFF",fcff_dcf:"FCFF DCF"};
const time=(value:unknown)=>typeof value==="number"&&Number.isFinite(value)?new Date(value).toLocaleString():"未记录";
const values=(publication:Publication)=>publication.calculation?.status?.status==="computed"?publication.calculation.status.details:null;
const list=(items:unknown)=>Array.isArray(items)?items.join("；"):"未记录";

export function ValuationVersionComparison({publications}:{publications:Publication[]}){
 const [leftId,setLeftId]=useState(""),[rightId,setRightId]=useState("");
 if(publications.length<2)return null;
 const left=publications.find(item=>item.id===leftId),right=publications.find(item=>item.id===rightId);
 const rows:[string,(publication:Publication)=>string][]=[
  ["估值模型",item=>modelName[item.frozen_candidate?.model]??String(item.frozen_candidate?.model??"未记录")],
  ["估值时点",item=>time(item.frozen_candidate?.as_of_ms)],
  ["候选有效期",item=>time(item.frozen_candidate?.valid_until_ms)],
  ["正式 Thesis",item=>String(item.frozen_candidate?.thesis?.id??"未记录")],
  ["财务证据锚点",item=>item.frozen_candidate?.financial_evidence?.map((anchor:Record<string,unknown>)=>String(anchor.evidence_id??"未记录")).join("；")||"未引用"],
  ["Bear / Base / Bull",item=>values(item)?values(item).scenarios.join(" / ")+` ${values(item).currency}／股`:"不可计算"],
  ["公允价值区间",item=>values(item)?values(item).fair_range.join(" — ")+` ${values(item).currency}／股`:"不可计算"],
  ["理想区间",item=>values(item)?values(item).ideal_range.join(" — ")+` ${values(item).currency}／股`:"不可计算"],
  ["吸引力价格",item=>values(item)?String(values(item).attractive_price)+` ${values(item).currency}／股`:"不可计算"],
  ["关键假设",item=>list(item.frozen_candidate?.assumptions)],
  ["主要风险",item=>list(item.frozen_candidate?.risks)],
 ];
 return <section aria-label="估值正式版本比较"><h3>估值正式版本比较</h3><p>请选择两个精确正式版本。数值照录各自冻结的程序结果，差异不会自动更新旧版本或触发交易。</p><label>左侧版本<select aria-label="比较估值左版" value={leftId} onChange={event=>setLeftId(event.target.value)}><option value="">请选择</option>{publications.map(item=><option key={item.id} value={item.id}>v{item.version} · {item.id}</option>)}</select></label><label>右侧版本<select aria-label="比较估值右版" value={rightId} onChange={event=>setRightId(event.target.value)}><option value="">请选择</option>{publications.map(item=><option key={item.id} value={item.id}>v{item.version} · {item.id}</option>)}</select></label>
 {left&&right&&(left.id===right.id?<p role="status">请选择不同的两个正式版本。</p>:<div className="ledger-table" role="region" aria-label="估值版本差异表" tabIndex={0}><table><thead><tr><th scope="col">项目</th><th scope="col">v{left.version} · {left.id}</th><th scope="col">v{right.version} · {right.id}</th></tr></thead><tbody>{rows.map(([label,read])=>{const a=read(left),b=read(right);return <tr key={label}><th scope="row">{label}</th><td>{a}</td><td>{b}{a!==b&&<span aria-label={`${label}发生变化`}> · 已变化</span>}</td></tr>})}</tbody></table></div>)}
 </section>;
}
