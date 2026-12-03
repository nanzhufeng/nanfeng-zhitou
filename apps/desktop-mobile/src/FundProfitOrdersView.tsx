import {useEffect,useLayoutEffect,useRef,useState} from 'react';
import type {CurrencyReport} from './CurrencySummaryPanel';
import type {LedgerResponse} from './Ledger';
import {WorkspacePageHeading} from './WorkspacePageHeading';
import {WorkspaceIcon} from './WorkspaceIcon';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {useMobileBack} from './mobileBack';
import {verifiedProfitOrders,type FundProfitOrderPage} from './fundProfitOrderRead';
import './fund-profit-orders.css';

export function FundProfitOrdersView({summary,groupId,masked,request,onBack,backLabel='返回收益来源'}:{summary:CurrencyReport;groupId:string;masked:boolean;request:(operation:Record<string,unknown>)=>Promise<LedgerResponse|undefined>;onBack:()=>void;backLabel?:string}){
 const root=useRef<HTMLDialogElement>(null),[offset,setOffset]=useState(0),[retry,setRetry]=useState(0),[page,setPage]=useState<FundProfitOrderPage|null>(null),[busy,setBusy]=useState(true),[error,setError]=useState('');
 const returning=useRef(false);const back=()=>{returning.current=true;onBack()};
 const requestRef=useRef(request);requestRef.current=request;
 const group=summary.fund_portfolio?.rows.find(r=>r.group.id===groupId)?.group;
 useMobileBack(true,back,80);
 useLayoutEffect(()=>{
  const previous=document.activeElement instanceof HTMLElement?document.activeElement:null,main=previous?.closest<HTMLElement>('.investment-main'),scroll=main?.scrollTop??0;
  root.current?.showModal();root.current?.querySelector<HTMLButtonElement>('button')?.focus({preventScroll:true});
  return()=>{root.current?.close();window.requestAnimationFrame(()=>{if(!returning.current||!previous?.isConnected||!previous.checkVisibility({visibilityProperty:true})||previous.matches(':disabled'))return;if(main?.isConnected)main.scrollTop=scroll;previous.focus({preventScroll:true})})};
 },[]);
 useEffect(()=>{let active=true;setBusy(true);setPage(null);setError('');
  void Promise.resolve().then(()=>requestRef.current({action:'fund_profit_order_sources',summary,group_id:groupId,offset})).then(r=>{if(active)setPage(verifiedProfitOrders(summary,groupId,offset,r?.fund_profit_order_sources))}).catch(()=>{if(active)setError('订单来源读取失败，请重试。')}).finally(()=>{if(active)setBusy(false)});
  return()=>{active=false};
 },[summary,groupId,offset,retry]);
 useLayoutEffect(()=>{if(root.current){root.current.scrollTop=0;root.current.querySelector<HTMLButtonElement>('button')?.focus({preventScroll:true})}},[offset,retry]);
 const amount=(v:string|null)=>masked?'••••':v??'未知';
 const kind=(v:string)=>({opening_position:'期初持仓',subscribe:'申购',redeem:'赎回',cash_dividend:'现金分红',reinvest_dividend:'分红再投资'} as Record<string,string>)[v]??'订单类型待核对';
 const date=(v:number|null)=>v===null?'未知':new Date(v).toLocaleString('zh-CN');
 return <dialog ref={root} data-viewport-surface="page" className="fund-profit-orders-page workspace-form-layout" aria-label="基金收益订单来源" onCancel={e=>{e.preventDefault();back()}}>
  <WorkspacePageHeading title="收益订单来源" backLabel={backLabel} onBack={back}/>
  <section className="fund-profit-order-scope"><h2>{group?.label??'范围基金'}</h2><p>估值时点 {date(summary.query.at_ms)} · 只展示本次来源前缀中的订单及确认，包含更正链；申请金额不当作确认金额。</p></section>
  <section className="fund-profit-order-records" aria-label="收益计算订单" aria-busy={busy}>
   {busy&&<p role="status">正在读取订单来源…</p>}{error&&<p role="alert">{error}</p>}{error&&<WorkspaceFormActions><button type="button" onClick={()=>setRetry(v=>v+1)}>重新读取订单来源</button></WorkspaceFormActions>}
   {page&&!page.rows.length&&<p role="status">该估值来源前缀内没有基金订单记录。</p>}
   {page?.rows.map(({order,confirmations,lifecycle},index)=><article key={order.id}><details className="fund-profit-order-disclosure" open={index===0}><summary><span><strong>{kind(order.kind)}</strong><small>申请时点 {date(order.order_date_ms)}</small></span><span>{({pending:'待确认',confirmed:'已确认',terminated:'已终止'} as Record<string,string>)[lifecycle]}<WorkspaceIcon name="arrow"/></span></summary><dl><div><dt>申请金额</dt><dd>{amount(order.requested_amount)} {order.currency}</dd></div><div><dt>申请份额</dt><dd>{amount(order.requested_shares)}</dd></div></dl>
    {confirmations.map(c=><section key={c.id} className="fund-profit-order-confirmation"><h3>独立确认 · {date(c.confirmation_date_ms)}</h3><dl><div><dt>确认金额</dt><dd>{amount(c.confirmed_value)} {order.currency}</dd></div><div><dt>确认份额</dt><dd>{amount(c.confirmed_shares)}</dd></div><div><dt>确认净值</dt><dd>{amount(c.confirmed_nav)} {order.currency}</dd></div><div><dt>净值日期</dt><dd>{date(c.nav_date_ms)}</dd></div></dl><small>来源声明，外部未核验。</small></section>)}
    {!confirmations.length&&<p>本次前缀内尚无独立确认，不以申请推定成交或持仓。</p>}
    <details><summary>来源记录</summary><p>订单 {order.id}{order.reverses&&<> · 更正原订单 {order.reverses}</>}</p><p>原来源指纹 {order.source_fingerprint}</p>{confirmations.map(c=><p key={c.id}>确认 {c.id} · 来源指纹 {c.evidence_fingerprint}</p>)}</details>
   </details></article>)}
   {page&&<WorkspaceFormActions className="fund-profit-order-pagination"><button type="button" disabled={busy||offset===0} onClick={()=>setOffset(Math.max(0,offset-20))}>上一页</button><button type="button" disabled={busy||page.next_offset===null} onClick={()=>page.next_offset!==null&&setOffset(page.next_offset)}>下一页</button><span>已读取 {offset+page.rows.length} / {page.total} 条</span></WorkspaceFormActions>}
  </section>
 </dialog>;
}
