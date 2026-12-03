import {useEffect,useState} from 'react';
import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import {ResearchTextBody} from './ResearchTextBody';
import type {SecArchivePresentation} from './secArchivePresentation';

export function ResearchSecArchive({fact,archive,text,reading}:{fact:Record<string,unknown>;archive:SecArchivePresentation;text:string;reading:boolean}){
 const [verified,setVerified]=useState<{fact:Record<string,unknown>;ok:boolean}|null>(null),[raw,setRaw]=useState(false);
 useEffect(()=>{let active=true;setRaw(false);void crypto.subtle.digest('SHA-256',Uint8Array.from(fact.document as number[])).then(bytes=>{if(active)setVerified({fact,ok:[...new Uint8Array(bytes)].map(b=>b.toString(16).padStart(2,'0')).join('')===fact.document_sha256})},()=>{if(active)setVerified({fact,ok:false})});return()=>{active=false}},[fact]);
 if(verified?.fact!==fact)return null;
 if(!verified.ok)return <p role="alert">归档校验值不一致，无法展示披露摘要。请核对来源与原件详情。</p>;
 return <section aria-label="SEC披露档案核对">
  <WorkspaceRecordFields rows={[["公司",archive.company],["SEC登记代码",archive.ticker],["SEC公司编号",archive.cik],["最新申报期间",archive.period],["申报类型",archive.form],["申报编号",archive.accession],["申报日期",archive.filed]]}/>
  {archive.listingBinding&&<><WorkspaceRecordFields rows={[["所用上市线",`${archive.listingBinding.exchange_code} · ${archive.listingBinding.venue}`],["交易币种",archive.listingBinding.trading_currency],["报告币种",archive.listingBinding.reporting_currency],["每股口径",archive.listingBinding.per_share_basis==='ordinary share'?'普通股':archive.listingBinding.per_share_basis]]}/><p>本档案未换汇，也未换算为 ADS 每股数据。</p></>}
  <p>此档案保存 SEC 官方接口的多期披露数据，包含 {archive.concepts.length} 个字段；{archive.issuerInline?'同时保存阿里官网完整年报。':'不是财报全文。'}不包含分析师预期。财务数值沿报表、指标与每股现金页面的期间和口径读取。</p>
  <details><WorkspaceDisclosureSummary>官方来源与字段</WorkspaceDisclosureSummary>
   <WorkspaceRecordFields rows={[["申报目录",archive.submissionsUrl]]}/>
   {archive.listingBinding&&<WorkspaceRecordFields rows={[["上市线口径来源",archive.listingBinding.source_url],["每份 ADS 对应普通股",String(archive.listingBinding.ads_ordinary_ratio)],["口径来源归档指纹",archive.listingBinding.source_sha256]]}/>}
   {archive.issuerInline&&<section><h4>阿里年度报告</h4><WorkspaceRecordFields rows={[["官方原件",archive.issuerInline.url],["原始HTML校验值",archive.issuerInline.sha256],...Object.values(archive.issuerInline.fields).map(f=>[f.label,f.tag] as [string,string])]}/><p>资本支出含土地使用权；股权激励采用费用总额，包含现金及非现金结算，不等同于经营现金流中的权益结算调整。</p></section>}
   {archive.concepts.map(c=><section key={c.tag}><h4>{c.label}</h4><WorkspaceRecordFields rows={[["字段",c.tag],["原单位",c.units.join('、')],["官方来源",c.url]]}/></section>)}
  </details>
  <details onToggle={e=>setRaw(e.currentTarget.open)}><WorkspaceDisclosureSummary>原始机器档案</WorkspaceDisclosureSummary>{raw&&<ResearchTextBody text={text} reading={reading}/>}</details>
 </section>;
}
