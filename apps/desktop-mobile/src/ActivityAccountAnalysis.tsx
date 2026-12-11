import type {ActivityBound} from './brokerActivity';
import {useState,type ReactNode} from 'react';
import {BrokerAssetPageView} from './BrokerAssetPageView';
import {WorkspaceSectionHeading} from './WorkspaceSectionHeading';
import {WorkspaceSectionTabs} from './WorkspaceSectionTabs';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {AnalysisMoney} from './AnalysisMoney';
import {brokerChineseName} from './brokerHoldingIdentity';
import {SecurityDisplayName} from './SecurityDisplayName';
import {activityInstrumentForSymbol} from './brokerActivity';
import {assetMoney} from './assetMoney';
import './account-analysis.css';
import './activity-account-analysis.css';
export function ActivityBrokerSummary({source,masked,onMask,actions}:{source:ActivityBound;masked:boolean;onMask:()=>void;actions:ReactNode}){
 const r=source.report;return <BrokerAssetPageView name="盈透" totalLabel="盈透账户" total={r.nav.Total.closing} totalCurrency={r.currency} currency={r.currency} scopeLabel={r.period+' 月末'} masked={masked} onMask={onMask} sourceNavigation={null} accountAssets={r.nav.Total.closing} holdings={r.nav.Stock?.closing} cash={r.nav.Cash?.closing} cashLabel="报表月末净现金" profitLabel="持仓浮动盈亏" priceLabel="月末价格 / 成本" actions={actions}
 rows={r.positions.map(p=>{const instrument=activityInstrumentForSymbol(r,p.symbol);return {id:p.symbol+':'+p.currency,name:instrument?.description?.trim()||p.symbol,symbol:p.symbol,venue:instrument?.listing_exchange??undefined,currency:p.currency,quantity:p.quantity,marketValue:p.value+' '+p.currency,price:p.close_price+' '+p.currency,cost:'成本 '+p.cost_basis+' '+p.currency,profit:p.unrealized_profit,today:'—',weight:'—'}})}
 sourceDetails={<details><summary>月度资产来源</summary><p>活动账单 {r.period} · 月末原报值；之后交易与今日涨跌未计入。</p></details>}/>;
}
export function ActivityAccountAnalysis({source,masked,onBack}:{source:ActivityBound;masked:boolean;onBack:()=>void}){
 const [tab,setTab]=useState('收益情况'),[selected,setSelected]=useState('');const r=source.report,currency=r.currency;
 const money=(v:string,change=false,c=currency)=><AnalysisMoney amount={masked?'••••':assetMoney(v)} currency={c} change={change&&!masked?v:undefined}/>;
 const row=r.stock_profit.find(p=>p.symbol===selected);const name=(symbol:string)=>brokerChineseName({symbol,name:activityInstrumentForSymbol(r,symbol)?.description?.trim()||symbol});
 return <section className="account-analysis activity-account-analysis" data-navigation-depth="detail" data-kind="broker" aria-label="活动账单账户分析">
 <WorkspaceSectionHeading title={row?name(row.symbol):'账户分析'} onBack={row?()=>setSelected(''):onBack} backLabel={row?'返回个股盈亏':'返回盈透账户'}/>
 {!row&&<WorkspaceSectionTabs className="analysis-main-tabs" label="账户分析页签" items={['收益情况','资产情况','个股盈亏']} value={tab} onChange={setTab}/>}
 <div className="activity-period-caption">{r.period} · 月度活动账单</div>
 {row?<section className="analysis-card analysis-security-detail"><h3>期间盈亏 {money(row.total_profit,true)}</h3><WorkspaceRecordFields rows={[
 ['期初数量',masked?'••••':row.prior_quantity],['期末数量',masked?'••••':row.current_quantity],['持仓变动',money(row.position_profit,true)],['交易变动',money(row.transaction_profit,true)],['佣金',money(row.commission)],['其他',money(row.other,true)],['原件行',String(row.source.line)],
 ]}/><p>月度按市值计价（MTM），不等于逐笔已实现盈亏。</p></section>:tab==='收益情况'?<>
 <section className="analysis-card activity-monthly-hero"><h3>月度时间加权收益率</h3><strong className="analysis-monthly-return"><AnalysisMoney amount={masked?'••••':(r.reported_twr_percent_text??r.reported_twr_percent+'%')} change={masked?undefined:r.reported_twr_percent}/></strong><p>按源账单打印精度</p></section>
 <WorkspaceRecordFields rows={[["期初净资产",money(r.nav.Total.opening)],["期末净资产",money(r.nav.Total.closing)],["资产变动",money(r.nav.Total.change,true)]]}/>
 <p>资产变动含资金流，不能直接当作投资收益。每日涨跌尚缺每日净资产和资金流原件。</p>
 </>:tab==='资产情况'?<>
 <section className="analysis-card activity-monthly-hero"><h3>月末净资产</h3><strong>{money(r.nav.Total.closing)}</strong></section>
 <WorkspaceRecordFields rows={Object.entries(r.nav).filter(([key])=>key!=='Total').map(([key,n])=>[({Cash:'现金',Stock:'股票资产','Interest Accruals':'应计利息','Dividend Accruals':'应计股息'} as Record<string,string>)[key]??key,money(n.closing)])}/>
 <h3>月末持仓</h3>{r.positions.map(p=><article className="activity-position-row" key={p.symbol+':'+p.currency}><span><SecurityDisplayName name={name(p.symbol)} symbol={p.symbol}/><small>{masked?'••••':p.quantity} 股</small></span><span>{money(p.value,false,p.currency)}<small>浮动盈亏 {money(p.unrealized_profit,true,p.currency)}</small></span></article>)}
 <details><summary>报表持仓明细</summary>{r.positions.map(p=><section key={p.symbol+':'+p.currency}><h4>{name(p.symbol)}</h4><WorkspaceRecordFields rows={[["数量",masked?'••••':p.quantity],["合约乘数",masked?'••••':p.multiplier],["单位成本",money(p.cost_price,false,p.currency)],["持仓成本",money(p.cost_basis,false,p.currency)],["月末价格",money(p.close_price,false,p.currency)],["原件行",String(p.source.line)]]}/></section>)}</details>
 </>:<section className="analysis-card analysis-list-card"><p>期间盈亏 · 月度按市值计价（MTM）</p><div className="analysis-profit-list">{r.stock_profit.map(p=><button type="button" className="analysis-profit-row" aria-label={name(p.symbol)} key={p.symbol} onClick={()=>setSelected(p.symbol)}><span><SecurityDisplayName name={name(p.symbol)} symbol={p.symbol}/><small>{p.symbol}</small></span><span><strong>{money(p.total_profit,true)}</strong><small>月度期间盈亏</small></span></button>)}</div></section>}
 <details className="analysis-info analysis-source-details"><summary>原件与口径</summary><p>{source.archive.name} · v{source.archive.version}</p><p>{source.archive.sha256}</p><p>本人明确绑定的账户来源；原件真实性未认证，不自动记账。日期为原报月份。</p>{r.issues.map(issue=><p key={issue}>{issue}</p>)}</details>
 </section>;
}
