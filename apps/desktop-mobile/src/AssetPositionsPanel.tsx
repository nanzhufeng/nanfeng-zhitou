import {useEffect,useRef,useState} from 'react';
import {Figures,type LedgerResponse,type Snapshot} from './Ledger';
import type {CurrencyReport} from './CurrencySummaryPanel';

export function AssetPositionsPanel({current,request}:{current:CurrencyReport;request?:(r:Record<string,unknown>)=>Promise<LedgerResponse>}){
 const [snapshots,setSnapshots]=useState<Snapshot[]>([]),[status,setStatus]=useState('正在读取账户持仓…');
 const readRef=useRef(request);readRef.current=request;
 const available=Boolean(request);
 useEffect(()=>{
  let active=true;setSnapshots([]);setStatus('正在读取账户持仓…');
  const read=readRef.current;
  if(!read){setStatus('持仓读取未完成，请重新读取当前身份资产。');return;}
  void(async()=>{
   try{
    const rows:Snapshot[]=[];
    for(const account of current.rows){
     if(!active)return;
     const result=await read({action:'read',account:account.account});
     if(!active)return;
     const snapshot=result.snapshot;
     if(!snapshot||snapshot.account.id!==account.account||snapshot.account.currency!==account.currency||!Number.isSafeInteger(snapshot.as_of_ms))throw Error('ACCOUNT_RECEIPT_MISMATCH');
     rows.push(snapshot);
    }
    if(active){setSnapshots(rows);setStatus(rows.length?'':'所选范围没有已确认的证券账户。');}
   }catch{if(active){setSnapshots([]);setStatus('持仓读取未完成，请重新读取当前身份资产。');}}
  })();
  return()=>{active=false;};
 },[current,available]);
 return <section aria-label="资产持仓" className="ledger-section asset-positions"><h2>账户持仓</h2><p>以下按账户原币展示数量、账面成本与已实现盈亏，各次读取的计算时点分别注明；行情估值与冻结历史另列。</p>{status&&<p role="status">{status}</p>}{snapshots.map(snapshot=><article className="asset-position-account" key={snapshot.account.id}><h3>{snapshot.account.label} · {snapshot.account.currency}</h3><Figures snapshot={snapshot} presentation="cards"/></article>)}</section>;
}
