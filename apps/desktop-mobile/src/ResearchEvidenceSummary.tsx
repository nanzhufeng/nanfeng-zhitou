export type EvidenceSetSummary={publication_id:string;evidence_links:number;independent_reports:number;support_links:number;counter_links:number;neutral_links:number};

export function ResearchEvidenceSummary({sets,pending}:{sets:EvidenceSetSummary[];pending:string[]}){
 return <section aria-label="研究证据来源摘要">
  <h3>原报告来源与证据立场</h3>
  <p>按已登记的原报告来源归组，同源转载不增加来源数。此统计不代表来源已经外部核实，也不代表支持结论更可信。</p>
  {sets.length===0?<p>尚无正式发布版本的证据统计；候选未作为正式判断计入。</p>:sets.map(s=><section key={s.publication_id} aria-label={`发布证据统计 ${s.publication_id}`}>
   <h4>正式发布 {s.publication_id}</h4>
   <p>证据引用 {s.evidence_links} 条 · 登记原报告来源 {s.independent_reports} 组</p>
   <p>支持 {s.support_links} 条 · 反证 {s.counter_links} 条 · 中性 {s.neutral_links} 条</p>
   <small>立场按引用计数，不按独立来源计数；同一原报告可以同时包含支持和反证。事实、作者观点与模型推断仍须查看证据正文。</small>
  </section>)}
  <h4>待重评证据</h4>
  {pending.length===0?<p>当前没有待重评证据；不代表不存在外部新资料。</p>:<><p>这些证据尚未纳入当前最新正式版本；不会自动改写原判断。</p><ul>{pending.map(id=><li key={id}>{id}</li>)}</ul></>}
 </section>;
}
