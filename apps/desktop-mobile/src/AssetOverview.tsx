import {LedgerAccountAnalysis} from './AccountAnalysisWorkspace';
import {FundAccountAnalysis} from './AccountAnalysisWorkspace';
import {AssetSourceContext} from './AssetSourceContext';
import {BrokerAssetWorkspace} from './BrokerAssetWorkspace';
import { useContext, useEffect, useRef, useState } from 'react';
import type {CurrencyReport} from './CurrencySummaryPanel';
import type {LedgerResponse} from './Ledger';
import {AssetAnalysisPanel,analysisSectionLabels} from './AssetAnalysisPanel';
import {analysisPeriods,type AnalysisPeriod} from './assetAnalysisRead';
import {AssetPositionsPanel} from './AssetPositionsPanel';
import {useMobileBack} from './mobileBack';
import {WorkspaceIcon} from './WorkspaceIcon';
import {WorkspacePageHeading} from './WorkspacePageHeading';
import {WorkspaceSectionTabs} from './WorkspaceSectionTabs';
import {useAssetMore} from './AssetMoreContext';
import {WorkspaceEntryMenu,WorkspaceMenuAction} from './WorkspaceEntryMenu';
import './workspace-form-layout.css';

const analysisSections = ['收益情况', '资产情况', '个股盈亏', '风险分析'] as const;
export type AssetAnalysisSection=typeof analysisSections[number];
type AnalysisSelection={version:1;section:typeof analysisSections[number];period:AnalysisPeriod};
const defaultAnalysisSelection=():AnalysisSelection=>({version:1,section:'收益情况',period:'今年以来'});
function readAnalysisSelection(owner?:string):AnalysisSelection {
 if(!owner)return defaultAnalysisSelection();
 try {
  const raw=window.localStorage.getItem(`nanfeng.asset-analysis-display.v1:${owner}`);
  if(!raw||raw.length>512)return defaultAnalysisSelection();
  const value=JSON.parse(raw);
  if(!value||typeof value!=='object'||Array.isArray(value)||Object.keys(value).sort().join(',')!=='period,section,version'||value.version!==1
   ||!analysisSections.includes(value.section)||!analysisPeriods.includes(value.period))return defaultAnalysisSelection();
  return {version:1,section:value.section,period:value.period};
 }catch{return defaultAnalysisSelection();}
}
function writeAnalysisSelection(owner:string|undefined,selection:AnalysisSelection){
 if(!owner)return;
 try{window.localStorage.setItem(`nanfeng.asset-analysis-display.v1:${owner}`,JSON.stringify(selection));}catch{/* Display storage failure cannot block analysis or authorize finance. */}
}
function readAnalysisPage(owner?:string):'overview'|'analysis' {
 if(!owner)return 'overview';
 try {
  const raw=window.localStorage.getItem(`nanfeng.asset-analysis-page.v1:${owner}`);
  if(!raw||raw.length>128)return 'overview';
  const value=JSON.parse(raw);
  return value&&typeof value==='object'&&!Array.isArray(value)&&Object.keys(value).sort().join(',')==='page,version'
   &&value.version===1&&(value.page==='overview'||value.page==='analysis')?value.page:'overview';
 }catch{return 'overview';}
}
function writeAnalysisPage(owner:string|undefined,page:'overview'|'analysis'){
 if(!owner)return;
 try{window.localStorage.setItem(`nanfeng.asset-analysis-page.v1:${owner}`,JSON.stringify({version:1,page}));}catch{/* Only UI location; financial authorization stays outside this component. */}
}

export function AssetOverview({ accounts, currency, assets, netAssets, liabilities, sourceStatus, current, owner, revision, request, onOpenAccount,onOpenTerminal }: {
  accounts?:{id:string;currency:string;label?:string}[];
  currency?: string; assets: string | null; netAssets: string | null;
  liabilities: string | null; sourceStatus: string;
  current?: CurrencyReport | null; owner?: string; revision?: number;
  request?: (operation:Record<string,unknown>)=>Promise<LedgerResponse>;
  onOpenAccount?: (id:string)=>void;
  onOpenTerminal?: (id:string)=>void;
}) {
  const assetSource=useContext(AssetSourceContext),sharedMore=useAssetMore();
  const [visuals, setVisuals] = useState(()=>({owner,open:readAnalysisPage(owner)==='analysis'}));
  const restoreAnalysis=useRef(visuals.open);
  const [requestedSection,setRequestedSection] = useState<typeof analysisSections[number]|null>(null);
  const mountedOwner=useRef(owner);
  useEffect(()=>{if(mountedOwner.current!==owner){mountedOwner.current=owner;setVisuals({owner,open:false});if(more.current)more.current.open=false;setMoreOpen(false);}},[owner]);
  const more = useRef<HTMLDetailsElement>(null);
  const [moreOpen,setMoreOpen]=useState(false);
  const closeMore=()=>{sharedMore?.close();setMoreOpen(false)};
  useMobileBack(!assetSource&&moreOpen,closeMore,60);
  const analysisOrigin=useRef<{owner:string|undefined;scroller:HTMLElement|null;scroll:number;focus:HTMLElement|null}|null>(null);
  function showAnalysis(open:boolean,section?:typeof analysisSections[number]){
    restoreAnalysis.current=false;
    if(open){const scroller=more.current?.closest<HTMLElement>('.investment-main')??null;analysisOrigin.current={owner,scroller,scroll:scroller?.scrollTop??0,focus:more.current?.querySelector<HTMLElement>('summary')??(document.activeElement instanceof HTMLElement?document.activeElement:null)};}
    setRequestedSection(section??null);
    if(section)writeAnalysisSelection(owner,{...readAnalysisSelection(owner),section});
    if(more.current)more.current.open=false;
    setVisuals({owner,open});writeAnalysisPage(owner,open?'analysis':'overview');
    if(!open){const origin=analysisOrigin.current;window.requestAnimationFrame(()=>{if(!origin||origin.owner!==owner)return;if(origin.scroller?.isConnected)origin.scroller.scrollTop=origin.scroll;if(origin.focus?.isConnected)origin.focus.focus({preventScroll:true});});}
  }
  const analysisOpen=visuals.open&&visuals.owner===owner;
  return <><div className="asset-overview-content" inert={analysisOpen}>{assetSource?<BrokerAssetWorkspace accounts={accounts} source={assetSource} owner={owner} current={current} request={request} assets={assets} currency={currency} more={more} onAnalysis={section=>showAnalysis(true,section)} onOpenAccount={onOpenAccount} onOpenTerminal={onOpenTerminal}/>:<WorkspaceEntryMenu enabled={!sharedMore} active={moreOpen} scope={owner??"overview"} onBack={closeMore} backLabel="返回资产">{([['收益情况','收益分析','trend'],['资产情况','配置分析','asset'],['风险分析','风险分析','shield']] as const).map(([section,label,icon])=><WorkspaceMenuAction key={section} label={label} icon={icon} onOpen={()=>showAnalysis(true,section)}/>)}<div className="asset-reading-layout"><section className="asset-overview asset-reading-overview" aria-label="资产数据概览">
    <header><h2>资产概览</h2><span>{current?'当前读模型 · 所选范围':'来源尚未读取'}</span></header>
    <div className="asset-primary-number"><span>范围资产估算 {currency ? `(${currency})` : ''}</span><strong>{assets ?? (current ? '未核验' : '未读取')}</strong></div>
    <dl className="asset-number-grid"><div><dt>范围净资产</dt><dd>{netAssets ?? '未核验'}</dd></div><div><dt>已核对负债</dt><dd>{liabilities ?? '未核验'}</dd></div></dl>
    <p>{sourceStatus}。范围估算不是完整个人总资产；未读取或缺来源不按零处理。</p>
    <button type="button" className="asset-more-trigger" onClick={event=>sharedMore?sharedMore.open(event.currentTarget):setMoreOpen(true)}><WorkspaceIcon name="more"/><span>更多</span></button>
  </section><section className="asset-account-overview" aria-label="资产账户与币种">
    <header><h2>账户与币种</h2>{current&&<span>{current.rows.length} 个账本账户</span>}</header>
    <p>所选范围按账户原币分别展示；报告币 {currency ?? '未读取'}。缺少行情或汇率时保留未知。</p>
    {current&&<p className="asset-read-time">汇总截至 {new Date(current.query.at_ms).toISOString()}</p>}
    {current ? current.rows.length ? <div className="asset-account-grid">{current.rows.map(row=><article key={row.account}>
      <header><h3>{row.label}</h3><span className="asset-currency">{row.currency}</span></header>
      <dl><div><dt>现金（按交收时点推算）</dt><dd>{row.cash ?? '未核验'} {row.currency}</dd></div><div><dt>持仓估值</dt><dd>{row.holdings ?? '未核验'} {row.currency}</dd></div></dl>
      {row.issues?.length>0&&<p className="asset-source-gap">来源缺口：{row.issues.join('；')}</p>}
      {onOpenAccount&&<button type="button" className="secondary" aria-label={`查看${row.label}账户与来源`} onClick={()=>onOpenAccount(row.account)}>查看账户与来源</button>}
    </article>)}</div> : <p>所选范围没有账本账户；基金范围另在汇总来源中核对。</p> : <p role="status">尚未取得当前范围的账户读模型，未读取不等于余额为零。</p>}
  </section></div>{current&&<AssetPositionsPanel key={`positions:${owner}:${revision}:${current.fingerprint}`} current={current} request={request}/>}</WorkspaceEntryMenu>}</div>
  {analysisOpen&&<AssetVisualizations initialSection={requestedSection} resumeReading={restoreAnalysis.current} owner={owner} key={`analysis:${owner}:${revision}`} current={current} request={request} onBack={() => showAnalysis(false)} />}</>;
}

export function AssetVisualizations({ onBack, current, request,owner,initialSection,masked=false,resumeReading=false }: { onBack: () => void; current?:CurrencyReport|null; request?:(r:Record<string,unknown>)=>Promise<LedgerResponse>;owner?:string;initialSection?:typeof analysisSections[number]|null;masked?:boolean;resumeReading?:boolean }) {
  // The shared analysis owns its detail/share stack and unsaved-draft guard.
  useMobileBack(!current?.fund_portfolio?.scope.groups.length&&!current?.rows.length, onBack, 100);
  const [selection,setSelection]=useState(()=>({...readAnalysisSelection(owner),...(initialSection?{section:initialSection}:{})}));
  const {section,period}=selection;
  const priorFingerprint = useRef(current?.fingerprint);
  const refreshingAnalysis = priorFingerprint.current != null && priorFingerprint.current !== current?.fingerprint;
  useEffect(() => { priorFingerprint.current = current?.fingerprint; }, [current?.fingerprint]);
  function choose(next:AnalysisSelection){setSelection(next);writeAnalysisSelection(owner,next);}
  const ref = useRef<HTMLElement>(null);
  useEffect(() => {
    const previous = document.activeElement as HTMLElement | null;
    ref.current?.querySelector<HTMLButtonElement>('button')?.focus({preventScroll:true});
    return () => {
      if(!previous?.isConnected)return;
      const details=previous.closest('details');
      if(details&&!details.open)details.querySelector('summary')?.focus({preventScroll:true});
      else previous.focus({preventScroll:true});
    };
  }, []);
  if(current?.fund_portfolio?.scope.groups.length){
    const groups=current.fund_portfolio.scope.groups;
    const accounts=[...new Map(groups.map(g=>[g.account,{id:g.account,label:g.label}])).values()];
    return <div className="asset-visual-backdrop"><section ref={ref} className="asset-visual-page workspace-form-layout" role="dialog" aria-modal="true" aria-label="账户分析"><FundAccountAnalysis key={(owner??'')+current.fingerprint} scope={owner??'fund-ledger'} account={accounts.map(a=>a.id).sort().join(':')} accounts={accounts} ledgerSummary={current} initialTab={initialSection==='风险分析'?'资产情况':initialSection??undefined} resumeReading={resumeReading||refreshingAnalysis} request={request} masked={masked} onBack={onBack}/></section></div>;
  }
  if(current?.rows.length){
    const accounts=current.rows.map(r=>({id:r.account,label:r.label}));
    return <div className="asset-visual-backdrop"><section ref={ref} className="asset-visual-page workspace-form-layout" role="dialog" aria-modal="true" aria-label="账户分析"><LedgerAccountAnalysis key={(owner??'')+current.fingerprint} scope={owner??'security-ledger'} account={accounts.map(a=>a.id).sort().join(':')} accounts={accounts} ledgerSummary={current} initialTab={initialSection==='风险分析'?'资产情况':initialSection??undefined} resumeReading={resumeReading||refreshingAnalysis} request={request} masked={false} onBack={onBack}/></section></div>;
  }
  return <div className="asset-visual-backdrop"><section ref={ref} data-viewport-surface="page" className="asset-visual-page workspace-form-layout" role="dialog" aria-modal="true" aria-label="资产分析" onKeyDown={event => {
    if (event.key === 'Escape') { event.preventDefault(); onBack(); }
    if (event.key !== 'Tab') return;
    const controls = Array.from(ref.current?.querySelectorAll<HTMLElement>('button:not(:disabled), summary, a[href], input:not(:disabled), select:not(:disabled), textarea:not(:disabled), [tabindex="0"]') ?? [])
      .filter(control=>control.checkVisibility({visibilityProperty:true})&&!control.closest('[inert]'));
    const first = controls[0], last = controls.at(-1);
    if (event.shiftKey && document.activeElement === first) { event.preventDefault(); last?.focus(); }
    else if (!event.shiftKey && document.activeElement === last) { event.preventDefault(); first?.focus(); }
  }}>
    <div className="asset-analysis-toolbar">
      <WorkspacePageHeading title={analysisSectionLabels[section]} onBack={onBack} backLabel="返回资产"/>
      <WorkspaceSectionTabs className="asset-analysis-classification" label="资产分析分类" items={analysisSections.map(item=>analysisSectionLabels[item])} value={analysisSectionLabels[section]} onChange={label=>{const next=analysisSections.find(item=>analysisSectionLabels[item]===label);if(next)choose({...selection,section:next});}}/>
      <WorkspaceSectionTabs className="asset-analysis-periods" secondary label="分析时间范围" items={analysisPeriods} value={period} onChange={value=>choose({...selection,period:value as AnalysisPeriod})}/>
    </div>
    <AssetAnalysisPanel owner={owner} current={current} request={request} section={section} period={period}/>
  </section></div>;
}
