import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import './staged-purchase.css';
import './workspace-record.css';
export type PurchaseTranche={allocation:string;max_price:string;condition:string};
export type StagedPurchaseRule={version:"price-budget-tranches-v1";tranches:PurchaseTranche[]};
export type PurchaseTrancheBudget=PurchaseTranche&{amount:string};
export type PurchaseTrancheExecution={tranche:number;amount:{planned:string|null;actual:string|null;status:string};current:{quantity:string;gross:string;fee:string;tax:string;currency:string}|null;current_trade_ids:string[];above_price_cap_trade_ids:string[];issues:string[]};
export type FundPurchaseTrancheExecution={tranche:number;value:{planned:string|null;actual:string|null;status:string};current:{shares:string;value:string;currency:string}|null;current_confirmation_ids:string[];above_nav_cap_confirmation_ids:string[];issues:string[]};
const emptyRow=():PurchaseTranche=>({allocation:"",max_price:"",condition:""});

export function StagedPurchaseEditor({rule,currency,onChange}:{rule:StagedPurchaseRule|null|undefined;currency:string;onChange:(rule:StagedPurchaseRule|null)=>void}) {
  const labels={allocation:"预算比例",max_price:"价格上限",condition:"执行前验证条件"};
  return <details className="staged-purchase-editor workspace-form-layout" aria-label="分批买入规则"><WorkspaceDisclosureSummary>分批买入规则（可选）</WorkspaceDisclosureSummary>
    <label className="review-check"><input aria-label="启用分批计划" type="checkbox" checked={!!rule} onChange={event=>onChange(event.target.checked?{version:"price-budget-tranches-v1",tranches:[emptyRow(),emptyRow()]}:null)}/>启用本人声明的分批买入规则</label>
    <p>买入或加仓需引用已确认估值。每批比例使用 0–1，合计为 1。</p>
    {rule&&<><div className="staged-tranche-grid">{rule.tranches.map((row,index)=><fieldset className="staged-tranche" key={index}><legend>第 {index+1} 批</legend>
      {(["allocation","max_price","condition"] as const).map(key=><label className={key==='condition'?'staged-condition':undefined} key={key}>{labels[key]}{key==='max_price'&&currency?`（${currency}）`:''}<input aria-label={`分批 ${index+1} ${labels[key]}`} value={row[key]} inputMode={key==="condition"?"text":"decimal"} onChange={event=>onChange({...rule,tranches:rule.tranches.map((item,i)=>i===index?{...item,[key]:event.target.value}:item)})}/></label>)}
      <WorkspaceFormActions><button type="button" disabled={rule.tranches.length<=2} onClick={()=>onChange({...rule,tranches:rule.tranches.filter((_,i)=>i!==index)})}>移除第 {index+1} 批</button></WorkspaceFormActions>
    </fieldset>)}</div><WorkspaceFormActions><button type="button" disabled={rule.tranches.length>=10} onClick={()=>onChange({...rule,tranches:[...rule.tranches,emptyRow()]})}>增加一批</button></WorkspaceFormActions></>}
    <details className="staged-rule-basis"><WorkspaceDisclosureSummary>预算与执行口径</WorkspaceDisclosureSummary><p>比例基于总计划成交金额；金额由原计算程序精确拆分，不含费税。价格达到上限仍须核对验证条件，不自动下单或确认批次完成。</p></details>
  </details>;
}

export function StagedPurchaseView({rule,rows,currency}:{rule:StagedPurchaseRule|null|undefined;rows?:PurchaseTrancheBudget[]|null;currency:string}) {
  if(!rule)return null;
  return <section className="staged-purchase-view workspace-record-body" aria-label="分批计划预算"><h4>本人分批买入规则</h4>
    <div className="ledger-table" tabIndex={0} role="region" aria-label="分批预算表，可横向滚动"><table><caption>计划金额不含费税；不是可执行订单</caption>
      <thead><tr><th scope="col">批次</th><th scope="col">总预算比例</th><th scope="col">计划金额（{currency}）</th><th scope="col">价格上限（{currency}）</th><th scope="col">执行前验证条件</th></tr></thead>
      <tbody>{rule.tranches.map((row,index)=><tr key={index}><th scope="row">第 {index+1} 批</th><td><span className="staged-cell-label">总预算比例</span>{row.allocation}</td><td><span className="staged-cell-label">计划金额（{currency}）</span>{rows?.[index]?.amount??"未提供计算结果"}</td><td><span className="staged-cell-label">价格上限（{currency}）</span>{row.max_price}</td><td className="staged-condition"><span className="staged-cell-label">执行前验证条件</span>{row.condition}</td></tr>)}</tbody>
    </table></div><p>比例为十进制原值，0.25 表示 25%。价格达到上限不等于允许买入；现金、仓位、研究结论与各批条件仍须重新核对。批次成交仅按人工关联归属，不自动分配或认证完成。</p>
  </section>;
}

export function StagedPurchaseExecutionView({rows,unassigned,frozen=false}:{rows:PurchaseTrancheExecution[]|undefined;unassigned:string[]|undefined;frozen?:boolean}) {
  if(!rows)return null;
  const when=frozen?"当时":"当前";
  const names:Record<string,string>={not_applicable:"本版不是可执行决定",unplanned:"未声明",underfilled:"尚未覆盖",exact:"计划金额相等",overfilled:"超过计划",unavailable:"无法精确比较"};
  return <section aria-label="分批执行复盘"><h4>分批执行复盘（仅人工关联）</h4>
    {rows.map(row=><details key={row.tranche} open><WorkspaceDisclosureSummary>第 {row.tranche} 批 · {names[row.amount.status]??row.amount.status}</WorkspaceDisclosureSummary>
      <p>计划金额 {row.amount.planned??"未知"} · {when}有效成交金额 {row.amount.actual??"未知"} {row.current?.currency}；数量 {row.current?.quantity??"未知"}，费用 {row.current?.fee??"未知"}，税 {row.current?.tax??"未知"}。</p>
      <p>{when}有效成交 ID：{row.current_trade_ids.join("、")||"无"}</p>
      <p>超过本批价格上限的成交：{row.above_price_cap_trade_ids.join("、")||"无"}</p>
      {row.issues.map((issue,index)=><p key={index}>{issue}</p>)}
    </details>)}
    <p>已关联但未指定批次的{when}有效成交：{unassigned?.join("、")||"无"}。</p>
    <p>{frozen?"本次复盘保留当时归属；之后撤回、改批次或金融冲正不会改写本快照。":"撤回关联或金融冲正后不再计入当前批次；原关联仍保留。"}金额相等不表示批次完成、条件满足或决定正确；超价事实也不被隐藏。</p>
  </section>;
}

export function FundStagedPurchaseExecutionView({rows,frozen=false}:{rows:FundPurchaseTrancheExecution[]|undefined;frozen?:boolean}) {
  if(!rows?.length)return null;
  const when=frozen?"当时":"当前";
  const names:Record<string,string>={not_applicable:"本版不是可执行决定",unplanned:"未声明",underfilled:"尚未覆盖",exact:"计划金额相等",overfilled:"超过计划",unavailable:"无法精确比较"};
  return <section aria-label="基金分批执行复盘"><h4>基金分批执行复盘（仅人工关联确认）</h4>
    {rows.map(row=><details key={row.tranche} open><WorkspaceDisclosureSummary>第 {row.tranche} 批 · {names[row.value.status]??row.value.status}</WorkspaceDisclosureSummary>
      <p>计划金额 {row.value.planned??"未知"} · {when}确认金额 {row.value.actual??"未知"} {row.current?.currency}；确认份额 {row.current?.shares??"未知"}。</p>
      <p>{when}有效确认 ID：{row.current_confirmation_ids.join("、")||"无"}</p>
      <p>确认净值超过本批上限：{row.above_nav_cap_confirmation_ids.join("、")||"无"}</p>
      {row.issues.map((issue,index)=><p key={index}>{issue}</p>)}
    </details>)}
    <p>{frozen?"本次复盘保留当时归属；之后撤回或终止不会改写本快照。":"撤回关联或确认失效后不再计入当前批次；原关联仍保留。"}确认金额相等不表示批次完成、条件满足或决定正确；确认净值超上限也不被隐藏。基金确认不是证券成交，不含费用或税。</p>
  </section>;
}
