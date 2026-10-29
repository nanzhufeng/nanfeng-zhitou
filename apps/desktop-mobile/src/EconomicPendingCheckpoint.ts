import {useEffect,useRef,useState} from 'react';
import {same,type EconomicPendingRecovery} from './BrokerMonthEconomicSource';
import {exactKeys} from './brokerCashOrderReview';
import type {PrivateDraftClient} from './PrivateCandidateCheckpoint';
export type EconomicPendingReceipt={owner:string;revision:number;pending:EconomicPendingRecovery|null};
function checked(r:EconomicPendingReceipt,owner:string){
 if(!r||Object.keys(r).sort().join(',')!=='owner,pending,revision'||r.owner!==owner||!Number.isSafeInteger(r.revision)||r.revision<0)throw Error('私人待核对检查点范围或版本未核实。');
 if(r.pending&&(!same(Object.keys(r.pending).sort(),['owner','preview','source'])||r.pending.owner!==owner||!/^[0-9a-f]{64}$/.test(r.pending.source)||!/^[0-9a-f]{32}$/.test(r.pending.preview?.token)||r.pending.preview.order_review&&r.pending.preview.order_review.owner!==owner))throw Error('私人待核对检查点内容未核实。');
 if(r.pending&&(!exactKeys(r.pending.preview,['token','provenance','before_cash','projected_cash',...(r.pending.preview.order_review?['order_review']:[])])||!exactKeys(r.pending.preview.provenance,['raw_id','raw_sha256','parser_version','kind','record','mapping','effective_ms'])))throw Error('私人待核对检查点包含未核实字段。');
 if(r.pending){const p=r.pending.preview.provenance;
 if(['interest','capital_flow','transfer'].includes(p.kind)){
  const m=p.mapping,v=p.record;
  if(!/^[0-9a-f]{64}$/.test(p.raw_id)||!/^[0-9a-f]{64}$/.test(p.raw_sha256)||!p.parser_version||!Number.isSafeInteger(p.effective_ms)||!exactKeys(m,['account','offset_minutes','boundary','security','evidence'])||!/^[0-9a-f]{32}$/.test(m.account)||!Number.isInteger(m.offset_minutes)||m.offset_minutes< -840||m.offset_minutes>840||!m.evidence?.trim()||m.evidence.length>2048||!exactKeys(v,['stable_id','external_id','identity_basis','occurrence','source_type','account','date_time_text','money','description','conid','symbol'])||!/^[0-9a-f]{64}$/.test(v.stable_id)||!v.account||!v.date_time_text||!v.identity_basis||typeof v.occurrence!=='number'||!Number.isSafeInteger(v.occurrence)||v.occurrence<1||!exactKeys(v.money,['amount','currency'])||! /^-?\d+(?:\.\d+)?$/.test(v.money.amount)||! /^[A-Z]{3}$/.test(v.money.currency))throw Error('私人现金检查点完整来源、账户、币种或映射未核实。');
 }
if(!['fee','payment_in_lieu','interest','capital_flow','transfer'].includes(p.kind))throw Error('私人待核对检查点类别未接通。');if((p.kind==='capital_flow'||p.kind==='transfer')&&(p.record.source_type!==(p.kind==='capital_flow'?'Deposits/Withdrawals':'Internal Transfers')||!['internal','external'].includes(p.mapping.boundary)))throw Error('私人资金检查点来源或边界未核实。');if(p.kind==='interest'&&(!['Broker Interest Paid','Broker Interest Received','Bond Interest Paid','Bond Interest Received'].includes(p.record.source_type)||p.mapping.boundary!=='internal'))throw Error('私人利息检查点来源或边界未核实。');if(p.kind==='payment_in_lieu'&&(p.record.source_type!=='Payment In Lieu Of Dividends'||p.mapping.boundary!=='internal'||!p.record.conid||p.record.symbol!==p.mapping.security?.symbol||p.record.money.currency!==p.mapping.security?.currency))throw Error('私人PIL检查点来源或证券范围未核实。');}
 return r;
}
export function useEconomicPendingCheckpoint(client:PrivateDraftClient|undefined,owner:string|undefined,enabled:boolean){
 const key=client?.economicRequest&&owner?client.scope+':'+owner:null;
 const latest=useRef({client,owner,key,enabled});latest.current={client,owner,key,enabled};
 const epoch=useRef(0),active=useRef(false),revision=useRef(0),queue=useRef(Promise.resolve()),authoritative=useRef<EconomicPendingRecovery|null>(null);
 const [state,setState]=useState<{key:string|null;ready:boolean;pending:EconomicPendingRecovery|null;notice:string}>({key:null,ready:!key,pending:null,notice:''});
 useEffect(()=>{
  const generation=++epoch.current;active.current=true;revision.current=0;authoritative.current=null;queue.current=Promise.resolve();
  setState({key,ready:!key,pending:null,notice:key?'正在读取当前身份加密的待核对回执…':''});
  if(key&&enabled&&owner&&client?.economicRequest)void client.economicRequest({action:'read_economic_pending'}).then(r=>{
   if(!active.current||epoch.current!==generation||latest.current.key!==key||!latest.current.enabled)return;
   checked(r,owner);revision.current=r.revision;authoritative.current=r.pending;setState({key,ready:true,pending:r.pending,notice:r.pending?'已恢复原确认标识；仅核对原回执，不恢复入账许可。':''});
  }).catch(()=>{if(active.current&&epoch.current===generation)setState({key,ready:false,pending:null,notice:'私人待核对检查点未能读取，暂不确认现金；旧检查点保留。'});});
  return()=>{active.current=false;epoch.current++;};
 },[key,enabled]);
 const ready=!key||enabled&&state.key===key&&state.ready;
 async function write(pending:EconomicPendingRecovery|null,expectedPending:EconomicPendingRecovery|null=state.pending){
  if(!key)return;
  if(!ready||!owner||!client?.economicRequest)throw Error('私人待核对检查点尚未就绪，未确认现金。');
  const issued=key,generation=epoch.current;
  const current=()=>active.current&&epoch.current===generation&&latest.current.key===issued&&latest.current.enabled;
  const task=queue.current.then(async()=>{
   if(!current())throw Error('身份访问已变化，未发送旧检查点。');
   if(!same(authoritative.current,expectedPending)||pending&&authoritative.current&&!same(authoritative.current,pending))throw Error('原待核对检查点已变化，不能覆盖或清除另一确认标识。');
   const expected=revision.current;
   const r=checked(await latest.current.client!.economicRequest!({action:'save_economic_pending',expected_revision:expected,pending}),owner);
   if(!current()||r.revision!==expected+1||!same(r.pending,pending))throw Error('检查点完整保存回执未核实。');
   revision.current=r.revision;authoritative.current=pending;setState({key:issued,ready:true,pending,notice:pending?'确认前待核对证据已加密保存。':'完整回执和账户已核对，待核对检查点已清除。'});
  });const verified=task.catch(error=>{if(current())setState(previous=>({...previous,ready:false,notice:'检查点保存结果未核实，请重新读取；不会重复发送旧确认。'}));throw error});queue.current=verified.catch(()=>{});return verified;
 }
 async function reload(){
  if(!key||!enabled||!owner||!client?.economicRequest)throw Error('当前身份访问不可用。');
  const issued=key,generation=epoch.current,current=()=>active.current&&epoch.current===generation&&latest.current.key===issued&&latest.current.enabled;
  const task=queue.current.then(async()=>{if(!current())throw Error('身份访问已变化。');const value=checked(await latest.current.client!.economicRequest!({action:'read_economic_pending'}),owner);if(!current())throw Error('身份访问已变化。');revision.current=value.revision;authoritative.current=value.pending;setState({key:issued,ready:true,pending:value.pending,notice:value.pending?'仅恢复原回执标识，不恢复现金确认许可。':'已重读当前检查点；没有待核对标识。'});return value.pending;});
  queue.current=task.then(()=>undefined,()=>undefined);return task;
 }
 return{ready,pending:enabled&&state.key===key?state.pending:null,notice:state.key===key?state.notice:'',write,reload};
}
