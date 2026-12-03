import {useContext,useEffect,useRef,useState} from 'react';
import {PrivateDraftContext} from './PrivateCandidateCheckpoint';
import {validateValuationSnapshot} from './ordinaryValuationCheckpoint';
import {sameValuationDraft as exact} from './valuationDraftReceipt';
type Scope={owner:string;catalog:string;entity:string};
type Snapshot<T>={input:T;candidate:Record<string,any>};
export type ValuationDraftReceipt={scope:Scope;revision:number;snapshot:Snapshot<Record<string,any>>|null};

export function usePrivateValuationCheckpoint<T extends Record<string,unknown>>(scope:Scope,template:T,enabled:boolean,restore:(snapshot:Snapshot<T>)=>void){
 const inherited=useContext(PrivateDraftContext),client=enabled?inherited:null;
 const key=client?JSON.stringify([client.scope,scope]):null;
 const latest=useRef({client,key,restore});latest.current={client,key,restore};
 const generation=useRef(0),revision=useRef(0),authoritative=useRef<Snapshot<T>|null>(null),queue=useRef(Promise.resolve());
 const [state,setState]=useState({key,ready:!client,notice:''});
 const [attempt,setAttempt]=useState(0);
 function check(receipt:ValuationDraftReceipt){
  if(!receipt||!exact(Object.keys(receipt).sort(),['revision','scope','snapshot'])||!exact(receipt.scope,scope)||!Number.isSafeInteger(receipt.revision)||receipt.revision<0)throw Error('估值检查点范围或版本不匹配。');
  if(receipt.snapshot)validateValuationSnapshot(receipt.snapshot,scope,template);
  return receipt;
 }
 useEffect(()=>{
  const epoch=++generation.current;revision.current=0;authoritative.current=null;queue.current=Promise.resolve();
  setState({key,ready:!client,notice:''});
  const current=()=>generation.current===epoch&&latest.current.key===key;
  if(client)void (async()=>{
   if(!client.valuationRequest)throw Error('当前私人估值恢复通道不可用。');
   const receipt=check(await client.valuationRequest({action:'read_valuation',scope}));
   if(!current())return;
   revision.current=receipt.revision;authoritative.current=receipt.snapshot as Snapshot<T>|null;
   if(receipt.snapshot)latest.current.restore(structuredClone(receipt.snapshot as Snapshot<T>));
   setState({key,ready:true,notice:''});
  })().catch(error=>{if(current())setState({key,ready:false,notice:`估值未决输入未恢复：${String(error)}；原记录保留，请重新读取。`})});
  return()=>{generation.current++};
 },[key,attempt]);
 const ready=!client||state.key===key&&state.ready;
 async function write(snapshot:Snapshot<T>|null){
  if(!client)return;
  if(!ready||!client.valuationRequest)throw Error('私人估值检查点尚未就绪，未发送保存。');
  if(snapshot)validateValuationSnapshot(snapshot,scope,template);
  const epoch=generation.current,current=()=>generation.current===epoch&&latest.current.key===key;
  const task=queue.current.then(async()=>{
   if(!current())throw Error('私人估值身份或范围已变化。');
   if(snapshot&&authoritative.current&&!exact(snapshot,authoritative.current))throw Error('原估值候选仍待核对，未覆盖。');
   const expected=revision.current;
   const receipt=check(await client.valuationRequest!({action:'save_valuation',scope,expected_revision:expected,snapshot}));
   if(!current()||receipt.revision!==expected+1||!exact(receipt.snapshot,snapshot))throw Error('私人估值检查点完整回执未核实。');
   revision.current=receipt.revision;authoritative.current=snapshot;
  });
  queue.current=task.catch(()=>{});
  try{await task}catch(error){if(current())setState({key,ready:false,notice:'私人估值检查点保存结果未核实，请重读后核对；不会自动重发候选。'});throw error}
 }
 return{ready,notice:state.key===key?state.notice:'',save:(s:Snapshot<T>)=>write(s),clear:()=>write(null),retry:()=>setAttempt(v=>v+1)};
}
