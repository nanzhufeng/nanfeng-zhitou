import type {MarketInsight} from './MarketInsightPanel';
import {useMobileBack} from './mobileBack';
import './market-observation-handoff.css';
import {researchTime,researchSource} from './researchPresentation';
export function MarketObservationHandoff({insight,active,onReturn,onDismiss}:{insight:MarketInsight;active:boolean;onReturn?:()=>void;onDismiss?:()=>void}){
 useMobileBack(active&&Boolean(onReturn),()=>onReturn?.(),15);
 return <aside className="market-observation-handoff" aria-label="产业观察研究移交">
  <header><span>来自产业观察</span><strong>{insight.draft.title}</strong></header>
  <p className="market-handoff-source">{researchSource({url:insight.draft.source_url})} · 观察于 {researchTime(insight.draft.observed_ms)}</p>
  <details><summary>查看来源</summary><p>{insight.draft.source_url}</p><dl><div><dt>来源发布</dt><dd>{researchTime(insight.draft.published_ms)}</dd></div><div><dt>本人观察</dt><dd>{researchTime(insight.draft.observed_ms)}</dd></div></dl><p>选择公司后核对原文，观察观点单独保留。</p></details>
  <footer>{onReturn&&<button type="button" onClick={onReturn}>返回产业观察</button>}{onDismiss&&<button type="button" onClick={onDismiss}>留在公司研究</button>}</footer>
 </aside>;
}
