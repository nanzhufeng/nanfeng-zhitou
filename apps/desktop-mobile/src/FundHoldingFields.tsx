import type {FundHolding} from './FundHoldingsPanel';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {formatWorkspaceTime} from './workspaceTime';
/** Original confirmed projection fields only; entitlements never imply received cash. */
export function FundHoldingFields({holding,channel,masked,issue}:{holding:FundHolding;channel:string;masked:boolean;issue:string|null}){
 const p=holding.projection.state==='ready'?holding.projection.projection:undefined;
 const amount=(value:string|undefined,currency=false)=>`${masked?'••••':value??'未知'}${currency?` ${holding.currency}`:''}`;
 return <section className="fund-holding-position" aria-label="基金确认份额与权益"><h3>确认份额与权益</h3>{issue&&<p role="status">{issue}</p>}
  <WorkspaceRecordFields className="fund-holding-position-fields" rows={[["购买渠道",channel],["持仓账户",holding.account_label],["基金代码",holding.fund_code],["确认份额",amount(p?.confirmed_shares)],["账面成本",amount(p?.book_cost,true)],["已实现盈亏",amount(p?.realized_pnl,true)],["现金分红权益",amount(p?.cash_dividend_entitlement,true)],["订单确认净值",amount(p?.confirmed_nav,true)],["净值日期",p?formatWorkspaceTime(p.nav_date_ms):'未知'],["未确认申请",`${holding.pending_orders} 笔`]]}/>
  <p className="fund-holding-basis-note">历史确认净值未作外部核验。未确认申请不增加份额，分红权益不代表现金到账。</p>
  <details className="fund-holding-detail-source"><summary>订单与投影来源</summary><WorkspaceRecordFields rows={[["账户标识",holding.account],["目录",holding.catalog],["基金身份",holding.fund],["精确订单",holding.orders.length?holding.orders.join('、'):'未提供'],["算法版本",p?.version??holding.projection.version??'未知'],["输入指纹",p?.input_fingerprint??'未知'],["原始状态",holding.projection.state],["原始原因",holding.projection.reason??'未提供']]}/></details>
 </section>;
}
