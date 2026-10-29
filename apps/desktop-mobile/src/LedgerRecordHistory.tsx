import {useEffect,useLayoutEffect,useMemo,useRef,useState,type ReactNode} from 'react';
import type {Snapshot} from './Ledger';
import {WorkspaceSectionHeading} from './WorkspaceSectionHeading';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {WorkspaceIcon} from './WorkspaceIcon';
import {useMobileBack} from './mobileBack';
import './ledger-record-history.css';

type Fields=readonly (readonly [string,ReactNode])[];
type Item={key:string;title:string;amount:string;time:string;status:string;fields:Fields;metadata:Fields;source:string;raw?:number[];frozen:string};
type Selection={scope:string;key:string;frozen:string};
type Origin={scroll:number;focus:HTMLButtonElement};
/** Read the existing confirmed snapshot only. No financial arithmetic, transport or writer. */
function records(snapshot:Snapshot,formatTime:(ms:number|string)=>string):Item[]{
 const {account,cash_events,trades}=snapshot;
 const amount=(value:string)=>`${value} ${account.currency}`;
 const items:Item[]=[{key:'opening',title:'账户期初',amount:amount(account.opening),time:formatTime(account.opening_ms),status:'已确认',fields:[['账户',account.label],['原币',account.currency],['期初现金',account.opening],['期初时点',formatTime(account.opening_ms)]],metadata:[['账户标识',account.id]],source:account.evidence,frozen:JSON.stringify(account)}];
 for(const row of cash_events){
  const {event}=row,{action}=event,fact=action.fact,reversed=action.kind==='Reverse';
  const linked=cash_events.some(next=>next.event.action.target===event.id);
  const title=reversed?'现金冲正':action.kind==='Revise'?'现金修订':'现金记录';
  const time=fact?formatTime(fact.effective_ms):'时点未提供';
  const fields:Fields=[['记录类型',title],['原币',account.currency],...(reversed?[['冲正说明','撤回原现金影响，保留原记录；不产生新的收支。'],['原因',action.reason??'未提供']] as const:[['现金变化',fact?amount(fact.amount):'金额口径缺失'],['事件时点',time],['同一时点的顺序',fact?String(fact.order):'未提供']] as const),['后续关联',linked?'有后续修订或冲正，原记录保留':'未发现后续关联记录']];
  items.push({key:`cash:${event.id}`,title,amount:reversed?'保留原记录':fact?amount(fact.amount):'金额口径缺失',time,status:linked?'有后续关联':reversed?'冲正记录':'已确认',fields,metadata:[['事件标识',event.id],['现金根记录',row.root],['修订版本',String(row.revision)],...(action.target?[['原记录标识',action.target]] as const:[]),['原始字节数',String(event.evidence.raw.length)]],source:new TextDecoder().decode(new Uint8Array(event.evidence.raw)),raw:event.evidence.raw,frozen:JSON.stringify(row)});
 }
 for(const trade of trades){
  const security=snapshot.securities.find(item=>item.instrument===trade.instrument);
  const direction=trade.side==='buy'?'买入':trade.side==='sell'?'卖出':'方向待核对';
  const title=trade.reverses?'成交冲销（非新买卖）':`${direction}记录`;
  const linked=trades.some(next=>next.reverses===trade.id);
  const source=snapshot.trade_sources[trade.id]??'';
  const fields:Fields=[['记录类型',title],['证券',security?`${security.symbol} · ${security.name}`:'证券映射缺失'],['原币',account.currency],[trade.reverses?'原成交方向':'交易方向',direction],['数量',trade.quantity],['成交单价',amount(trade.execution_price)],['费用',amount(trade.fee)],['税金',amount(trade.tax)],['交易时点',formatTime(trade.trade_ms)],['交收时点',formatTime(trade.settlement_ms)],['后续关联',linked?'已冲销，原记录保留':'未发现后续冲销记录']];
  items.push({key:`trade:${trade.id}`,title,amount:`数量 ${trade.quantity}`,time:formatTime(trade.trade_ms),status:linked?'已冲销':trade.reverses?'非新买卖':'已确认',fields,metadata:[['事件标识',trade.id],['证券标识',trade.instrument],['上市标识',trade.listing??'未提供'],['原交易方向',trade.side],['来源版本',trade.source_version],...(trade.reverses?[['原成交标识',trade.reverses]] as const:[])],source,frozen:JSON.stringify([trade,source,security])});
 }
 return items;
}

export function LedgerRecordHistory({snapshot,scope,active,formatTime}:{snapshot:Snapshot;scope:string;active:boolean;formatTime:(ms:number|string)=>string}){
 const items=useMemo(()=>records(snapshot,formatTime),[snapshot,formatTime]),[selection,setSelection]=useState<Selection|null>(null);
 const root=useRef<HTMLDivElement>(null),origin=useRef<Origin|null>(null),returning=useRef(false),previousScope=useRef(scope);
 const selected=active&&selection?.scope===scope?items.find(item=>item.key===selection.key&&item.frozen===selection.frozen):undefined;
 function back(){returning.current=true;setSelection(null);}
 useMobileBack(Boolean(selected),back,85);
 useEffect(()=>{const disclosure=root.current?.closest('details');if(!disclosure)return;const close=()=>{if(!disclosure.open){origin.current=null;returning.current=false;setSelection(null);}};disclosure.addEventListener('toggle',close);return()=>disclosure.removeEventListener('toggle',close);},[]);
 useLayoutEffect(()=>{
  if(!active||previousScope.current!==scope||selection&&!selected){previousScope.current=scope;origin.current=null;returning.current=false;if(selection)setSelection(null);return;}
  const element=root.current,main=element?.closest<HTMLElement>('.investment-main');if(!element||!main)return;
  if(selected){const top=main.querySelector('.investment-topbar')?.getBoundingClientRect().bottom??main.getBoundingClientRect().top;main.scrollTop+=element.getBoundingClientRect().top-top-16;element.querySelector<HTMLElement>('.workspace-section-heading h2')?.focus({preventScroll:true});return;}
  if(!returning.current)return;returning.current=false;const previous=origin.current;origin.current=null;if(!previous)return;main.scrollTop=previous.scroll;
  if(element.contains(previous.focus)&&!previous.focus.closest('[hidden]')&&!previous.focus.disabled)previous.focus.focus({preventScroll:true});
 },[active,scope,selection,selected?.key]);
 return <div className="ledger-record-history" ref={root}>
  <div className="ledger-record-list" role="list" aria-label="账户历史记录" hidden={Boolean(selected)}>{items.map(item=><div role="listitem" key={item.key}><button type="button" className="ledger-record-row" data-record-key={item.key} onClick={event=>{origin.current={scroll:root.current?.closest('.investment-main')?.scrollTop??0,focus:event.currentTarget};returning.current=false;setSelection({scope,key:item.key,frozen:item.frozen});}}><span><strong>{item.title}</strong><small>{item.status}</small></span><span className="ledger-record-amount">{item.amount}</span><time>{item.time}</time><WorkspaceIcon name="arrow"/></button></div>)}</div>
  {selected&&<section className="ledger-record-detail workspace-record-body" aria-label="账户历史明细" key={selected.key}><WorkspaceSectionHeading title={selected.title} onBack={back} backLabel="返回历史记录"/><WorkspaceRecordFields rows={selected.fields}/><details className="ledger-record-source"><summary>原始依据与记录标识</summary><WorkspaceRecordFields rows={selected.metadata}/>{selected.source?<pre>{selected.source}</pre>:<p>未记录原始依据文本。</p>}{selected.raw&&<details><summary>原始字节</summary><pre>{JSON.stringify(selected.raw)}</pre></details>}</details></section>}
 </div>;
}
