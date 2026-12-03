import {AccountBenchmarkIssues} from './AccountBenchmarkIssues';
import {AnalysisDisclosure} from './AnalysisDisclosure';
import {useState,useEffect} from 'react';
import {accountBenchmarks,type BenchmarkComparison,type RateBounds} from './accountAnalysis';
export type RiskReference={sampling?:string;interval_ms?:number;per_interval:string;source:string};
export type RiskReferenceDraft=Pick<RiskReference,'per_interval'|'source'>;
export type ReportedDailyRisk={source_sha256:string;origin_date:string;source_dates:number[];samples:number;annualized:boolean;mean_return:RateBounds|null;volatility:RateBounds|null;issues:string[]};
export type AccountRisk={reported_daily?:ReportedDailyRisk;sampling?:string;calendar_sources?:string[];samples:number;from_ms:number|null;to_ms:number|null;interval_ms:number|null;annualized:boolean;volatility:RateBounds|null;sharpe:RateBounds|null;beta:{id:string;value:RateBounds|null;issue:string|null}[];reference:RiskReference|null;issues:string[]};
export function AccountRiskPanel({value,masked,reference,onReference,draft,onDraft,benchmarkIssues,onBenchmarkRetry,benchmarks=[]}:{value?:AccountRisk|null;benchmarks?:BenchmarkComparison[];benchmarkIssues?:Record<string,string>;onBenchmarkRetry?:()=>void;masked:boolean;reference?:RiskReference;draft?:RiskReferenceDraft;onDraft?:(v:RiskReferenceDraft)=>void;onReference:(v:RiskReference|undefined)=>void}){
 const [localRate,setRate]=useState(reference?.per_interval??''),[localSource,setSource]=useState(reference?.source??''),[error,setError]=useState('');useEffect(()=>{setRate(reference?.per_interval??'');setSource(reference?.source??'');setError('')},[reference?.per_interval,reference?.source]);
 const rate=draft?.per_interval??localRate,source=draft?.source??localSource;
 function edit(next:RiskReferenceDraft){if(onDraft)onDraft(next);else{setRate(next.per_interval);setSource(next.source)}setError('')}
 function clear(){edit({per_interval:'',source:''});onReference(undefined)}
 const show=(v:RateBounds|null|undefined,percentage=false)=>masked?'••••':!v?'—':percentage?new Intl.NumberFormat('zh-CN',{style:'percent',maximumFractionDigits:3}).format(Number(v.lower)):new Intl.NumberFormat('zh-CN',{maximumFractionDigits:4}).format(Number(v.lower));
 function apply(){if(!value?.interval_ms&&value?.sampling!=='trading_sessions'){setError('请先取得完整且等长的风险来源区间，再设置对应参考收益。');return}if(!/^-?\d{1,10}(?:\.\d{1,12})?$/.test(rate)||!source.trim()){setError('请填写参考收益及其来源或明确假设。');return}setError('');onReference({...(value.sampling?{sampling:value.sampling}:{}),...(value.interval_ms?{interval_ms:value.interval_ms}:{}),per_interval:rate,source:source.trim()})}
 const readable=(text:string)=>text.replace(/\bSharpe\b/g,'夏普比率').replace(/\bBeta\b/g,'贝塔系数');
 const benchmarkName=(id:string)=>accountBenchmarks.find(b=>b.id===id)?.name??id;
 const issues=[...new Set([...(value?.issues??[]),...(value?.beta.flatMap(b=>b.issue?[benchmarkName(b.id)+'：'+b.issue]:[])??[])].map(readable))];
 const reported=value?.reported_daily;
 const sourceMode=!!reported&&!value?.volatility;
 const sourceReady=sourceMode&&!!reported.volatility;
 const primaryIssue=sourceMode?(reported.issues[0]):value&&value.samples<20&&issues.length?'统计区间不足，暂不能计算风险指标。':issues[0];
 const secondaryIssues=sourceMode?[...new Set([...reported.issues.slice(1),...issues])]:primaryIssue!==issues[0]?issues:issues.slice(1);
 return <section className="analysis-card" aria-label="账户风险统计">
  <div className="analysis-section-title"><h3>账户风险</h3><span>{sourceMode?reported.samples:value?.samples??0} 个{sourceMode?'原报日期':'统计区间'}</span></div>
  <dl className="analysis-metrics"><div><dt>{sourceMode?'原报每日收益波动':'区间收益波动'}</dt><dd>{show(sourceMode?reported.volatility:value?.volatility,true)}</dd></div><div><dt>夏普比率</dt><dd>{show(value?.sharpe)}</dd></div></dl>
  {sourceMode&&<details className="analysis-secondary"><AnalysisDisclosure>原报每日收益口径</AnalysisDisclosure><p>券商所报每日时间加权收益的样本标准差，不年化；仅统计本次所选原报日期，不推断缺失日期或交易日。</p><p>来源收益率未作本软件算法认证；不替代本软件认证收益、夏普比率或指数关联。</p><dl className="analysis-metrics"><div><dt>原报每日平均收益</dt><dd>{show(reported.mean_return,true)}</dd></div></dl>{!masked&&<><p className="analysis-source-fingerprint">{reported.source_sha256}</p>{reported.source_dates.length>0&&<p>{new Date(reported.source_dates[0]).toISOString().slice(0,10)} 至 {new Date(reported.source_dates.at(-1)!).toISOString().slice(0,10)}</p>}</>}{!sourceReady&&<p>每日收益值完整且至少20个原报日期后计算。</p>}</details>}
  <AccountBenchmarkIssues issues={benchmarkIssues} onRetry={onBenchmarkRetry}/>
  {primaryIssue&&<p className="analysis-empty-copy" role="status">{primaryIssue}</p>}
  {!!secondaryIssues.length&&<details className="analysis-secondary"><AnalysisDisclosure><span>统计缺口详情</span><small>{secondaryIssues.length} 项</small></AnalysisDisclosure>{secondaryIssues.map(issue=><p key={issue} role="status">{issue}</p>)}</details>}
  {!!value?.beta.length&&<details className="analysis-secondary"><AnalysisDisclosure>指数关联</AnalysisDisclosure><dl className="analysis-metrics">{value.beta.map(b=><div key={b.id}><dt>贝塔系数 · {benchmarkName(b.id)}</dt><dd>{show(b.value)}</dd></div>)}</dl></details>}
  <details className="analysis-secondary"><AnalysisDisclosure>{sourceMode?'软件核对口径':'统计来源与口径'}</AnalysisDisclosure><p>{value?.sampling==='trading_sessions'?'每个交易区间':value?.interval_ms?'每区间 '+(value.interval_ms/86400000)+' 天':'区间尚未完整'} · 不年化</p><p>至少20个连续、同口径且收益已核对的区间；跨休市日期须有对应来源，缺证据不推断。波动采用样本标准差。指数日期与币种须一致，缺汇率或指数方差为零时不计算贝塔系数。夏普比率使用本人明确选择的同区间无风险参考收益；缺失不当作零。</p>{benchmarks.map(b=><p key={b.id}>{benchmarkName(b.id)}：{b.source||b.issue||'来源缺失'}</p>)}{value?.from_ms!=null&&value.to_ms!=null&&<p>{new Date(value.from_ms).toISOString().slice(0,10)} 至 {new Date(value.to_ms).toISOString().slice(0,10)}</p>}</details>
  {!!value?.calendar_sources?.length&&<details className="analysis-secondary"><AnalysisDisclosure><span>交易日历来源</span><small>{value.calendar_sources.length} 条</small></AnalysisDisclosure>{value.calendar_sources.map((source,i)=><p className="analysis-source-fingerprint" key={i}>{source}</p>)}</details>}
  {!masked&&<details className="analysis-secondary analysis-source-form"><AnalysisDisclosure>无风险参考收益</AnalysisDisclosure><p>每个统计区间的小数，0.0001 表示 0.01%；仅用于风险比较。</p><fieldset><label>每区间参考收益<input aria-label="每区间无风险参考收益" inputMode="decimal" value={rate} onChange={e=>edit({per_interval:e.target.value,source})}/></label><label>来源或明确假设<input aria-label="无风险参考来源" value={source} onChange={e=>edit({per_interval:rate,source:e.target.value})}/></label></fieldset><div className="analysis-source-actions"><button type="button" onClick={apply}>应用参考收益</button><button type="button" onClick={clear}>清除参考收益</button></div>{error&&<p role="alert">{error}</p>}</details>}
 </section>;

}
