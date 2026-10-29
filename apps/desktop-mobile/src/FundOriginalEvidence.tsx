import {useEffect,useRef,useState} from 'react';
import {ResearchDocumentPreview} from './ResearchDocumentPreview';
import type {FundFile} from './FundPanel';
import type {LedgerResponse} from './Ledger';
import {fundOriginalResult} from './fundOriginalResult';

export function FundOriginalEvidence({file,request}:{file:FundFile;request:(o:Record<string,unknown>)=>Promise<LedgerResponse>}){
 const reference=file.parsed?.original_reference;
 const [open,setOpen]=useState(false),[original,setOriginal]=useState<Record<string,unknown>|null>(null),[error,setError]=useState('');
 const generation=useRef(0);
 useEffect(()=>{setOpen(false);setOriginal(null);setError('');generation.current++;return()=>{generation.current++}},[file.id,file.raw_sha256]);
 async function read(){
  const ticket=++generation.current;setOriginal(null);setError('');
  try{
   const response=await request({action:'fund_original',file_id:file.id});
   if(ticket!==generation.current)return;
   const o=fundOriginalResult(response);
   if(!reference||!o||o.id!==reference.original_id||o.document_sha256!==reference.original_sha256)throw new Error('未返回本次抄录关联的精确原件');
   setOriginal(o);
  }catch(e){if(ticket===generation.current)setError(`原件读取失败，关联尚未核实：${String(e)}`)}
 }
 if(!reference)return null;
 return <details aria-label={`基金关联原件 ${file.id}`} open={open} onToggle={e=>{const expanded=e.currentTarget.open;if(expanded===open)return;setOpen(expanded);if(expanded)void read();else{generation.current++;setOriginal(null);setError('')}}}>
  <summary>查阅关联的加密原件</summary>
  <p>原件ID {reference.original_id} · SHA-256 {reference.original_sha256}</p><p>精确账户 {reference.account_reference} · 本人定位声明：{reference.locator}</p>
  <small>已归档字节关联不证明平台认证、原件真实或抄录准确；基金声明仍须单独预览确认。</small>
  {error?<p role="status">{error}；关闭后重新展开可重读。</p>:original?<ResearchDocumentPreview kind="original" fact={original}/>:<p role="status">正在读取本次关联原件…</p>}
 </details>;
}
