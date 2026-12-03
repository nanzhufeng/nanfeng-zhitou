import transcript from './alibabaJune2026Reviewed.json';
import {secDigest} from './secAlibabaInline';
import {secIssuerProfile} from './secIssuerProfiles';
import {cashCanonical,checkedCashSnapshot} from './cashQualityRead';
import {financialSupplementId,type FinancialSupplementDraft} from './companyFinancialSupplement';
import type {CashCaptureDraft} from './cashCapture';
import {checkedOrdinaryOverview,type OrdinaryOverviewData} from './ordinaryOverviewRead';
import {ordinarySecurityDeclaration} from './ordinarySecurityIdentity';
import type {OrdinarySecurity} from './ordinaryWatchlistStore';
import {readOrdinaryOverview} from './ordinaryOverviewTransport';
import type {SecInvoke} from './secFinancialCapture';

/** Deliberately one immutable, reviewed issuer PDF. This is not a general PDF parser. */
export const alibabaQuarterSource={sha256:transcript.pdf_sha256,bytes:493574,url:'https://data.alibabagroup.com/ecms-files/1532295521/fa5d65fc-9b3e-4e82-a8fc-4ce1c3e2c407/Alibaba%20Group%20Announces%20June%20Quarter%202026%20Results.pdf',publicationDate:'2026-08-20',availableMs:Date.parse('2026-08-20T16:00:00Z')} as const;
export const supportsAlibabaQuarter=(entry:Pick<OrdinarySecurity,'symbol'|'venue'|'currency'|'kind'>)=>secIssuerProfile(entry)?.cik==='0001577552';
const digest=async(value:unknown)=>(await secDigest(new TextEncoder().encode(cashCanonical(value)))).slice(0,32);
export async function readAlibabaQuarter(raw:Uint8Array){
 if(raw.length!==alibabaQuarterSource.bytes||await secDigest(raw)!==alibabaQuarterSource.sha256)throw Error('此入口仅支持已核对的阿里2026年6月季度官方PDF；文件不匹配，未生成财报候选。');
 const page=(n:number)=>transcript.pages[n-1].text;
 // The complete transcript is tied to the verified PDF above. Select the 2026 RMB
 // column, never US dollars, ADS EPS, adjusted EPS or non-consolidated income.
 const row=(text:string,label:string,scale=true)=>{
  const line=text.split('\n').find(l=>l.trimStart().startsWith(label+' '));
  const cells=line?.slice(line.indexOf(label)+label.length).trim().split(/\s+/);
  const token=cells?.[1];if(!token||!/^\(?\d[\d,]*(?:\.\d+)?\)?$/.test(token))throw Error('阿里季度已核对摘录的列口径无法读取。');
  const s=token.replaceAll(',','').replace(/[()]/g,'');
  return scale?(BigInt(s)*1000000n*(token.startsWith('(')?-1n:1n)).toString():s;
 };
 const income=page(18),flows=page(21),eps=income.split('Earnings per share attributable to ordinary shareholders(1)')[1]?.split('Earnings per ADS')[0],shares=income.split('per ordinary share (million shares)(1)')[1];
 const capex=/capital expenditures of RMB([\d,]+) million/.exec(page(14));
 if(!eps||!shares||!capex||!page(1).includes('August 20, 2026')||!income.includes('Each ADS represents eight ordinary shares.'))throw Error('阿里季度期间或股份口径无法读取。');
 const positiveExpense=(s:string)=>s.startsWith('-')?s.slice(1):s;
 return {pages:transcript.pages,cash:{operating:row(flows,'Net cash provided by operating activities'),cash_capex:(BigInt(capex[1].replaceAll(',',''))*1000000n).toString(),diluted_shares:row(shares,'Diluted'),share_compensation:null,net_income:row(income,'Net income'),revenue:row(income,'Revenue')},values:{total_assets:row(page(19),'Total assets'),total_liabilities:row(page(20),'Total liabilities'),total_equity:row(page(20),'Total shareholders’ equity'),current_assets:row(page(19),'Total current assets'),current_liabilities:row(page(19),'Total current liabilities'),cash_equivalents:row(page(19),'Cash and cash equivalents'),cost_of_revenue:positiveExpense(row(income,'Cost of revenue')),operating_income:row(income,'Income from operations'),income_tax:positiveExpense(row(income,'Income tax expenses')),investing_cash_flow:row(flows,'Net cash provided by (used in) investing activities'),financing_cash_flow:row(flows,'Net cash (used in) provided by financing activities'),basic_eps:row(eps,'Basic',false),diluted_eps:row(eps,'Diluted',false)}};
}
export async function buildAlibabaQuarter(data:OrdinaryOverviewData,raw:Uint8Array,collectedMs:number){
 if(data.loading||!data.security||!supportsAlibabaQuarter(data.security)||!data.cashCaptureAllowed||!data.financialCaptureAllowed||!data.cash||!data.research||!data.financial||!Number.isSafeInteger(collectedMs)||collectedMs<alibabaQuarterSource.availableMs||collectedMs>Date.now())throw Error('当前公司、来源或取得时间不允许记录阿里季度。');
 const read=await readAlibabaQuarter(raw),scope=data.cash.scope;
 const id=await digest(['alibaba-reviewed-quarter-original-v1',scope,alibabaQuarterSource.sha256]);
 const existing=data.research.facts.find(f=>f.kind==='original'&&f.fact.id===id);
 const original=existing??{kind:'original',fact:{id,scope:{...scope},canonical_source:{archive:`阿里2026年6月季度官方PDF · 发布日2026-08-20（香港）；可用边界为次日零时 · ${alibabaQuarterSource.url}`},published_ms:alibabaQuarterSource.availableMs,collected_ms:collectedMs,document:Array.from(raw),document_sha256:alibabaQuarterSource.sha256}};
 if(original.kind!=='original'||cashCanonical(original.fact.scope)!==cashCanonical(scope)||original.fact.document_sha256!==alibabaQuarterSource.sha256||await secDigest(Uint8Array.from(original.fact.document))!==alibabaQuarterSource.sha256||original.fact.published_ms!==alibabaQuarterSource.availableMs||original.fact.collected_ms>collectedMs)throw Error('原季度归档身份或时间冲突，原记录保留。');
 const body={series:{scope:{...scope},currency:'CNY',accounting_basis:'US GAAP unaudited consolidated',share_basis:'diluted weighted-average ordinary shares; HK09988; 8 ordinary per ADS; no conversion',fiscal_definition:'April 1–March 31; independent April–June quarter',provider:'Alibaba Group official quarterly PDF',income_comparable:true},period:{start:'2026-04-01',end:'2026-06-30',fiscal_year:'FY2027 Q1',kind:'independent_quarter' as const},amount_scale:'units' as const,share_scale:'units' as const,...read.cash,source_record:id,document_sha256:alibabaQuarterSource.sha256,observed_ms:original.fact.collected_ms,published_ms:alibabaQuarterSource.availableMs,quality:'available' as const};
 const cash:CashCaptureDraft={id:await digest(['ordinary-cash-capture-v1',body]),...body};
 if(!checkedCashSnapshot({...cash,recorded_ms:collectedMs},scope,collectedMs,[original.fact]))throw Error('阿里季度财报口径校验失败。');
 // Only add fields never present in this source's correction history. A missing
 // field in a later version is an explicit removal, not an invitation to restore it.
 const history=data.financial.supplements.filter(p=>p.draft.cash_snapshot_id===cash.id);
 const previousIds=new Set(history.map(p=>p.draft.previous_id));
 const tips=history.filter(p=>!previousIds.has(p.draft.id));
 if(history.length&&tips.length!==1)throw Error('补充财报更正链不唯一，原记录保留。');
 const prior=tips[0]?.draft;
 const additions=Object.fromEntries(Object.entries(read.values).filter(([field])=>!history.some(p=>Object.hasOwn(p.draft.values,field))));
 const values=prior?{...additions,...prior.values}:read.values;
 const supplementBody={scope:{...scope},cash_snapshot_id:cash.id,previous_id:prior?.id??null,values,eps:prior?prior.eps:{accounting:'reported' as const,unit:'currency_per_share' as const}};
 const supplement:FinancialSupplementDraft=prior&&!Object.keys(additions).length?prior:{id:await financialSupplementId(supplementBody),...supplementBody};
 return {original,cash,supplement};
}
export type AlibabaQuarterPlan=Awaited<ReturnType<typeof buildAlibabaQuarter>>;
/** Confirmation is supplied by the visible review; uncertain writes reread before retry. */
export async function saveAlibabaQuarter(namespace:string,entry:OrdinarySecurity,data:OrdinaryOverviewData,plan:AlibabaQuarterPlan,invoke:SecInvoke,isCurrent:()=>boolean,confirmed:boolean){
 if(!confirmed||!supportsAlibabaQuarter(entry))throw Error('请先核对并确认阿里季度来源。');
 const guard=()=>{if(!isCurrent())throw Error('公司或来源已切换，已停止后续保存。');};
 const security=ordinarySecurityDeclaration(entry);
 const read=async()=>{guard();const next=checkedOrdinaryOverview(namespace,entry,await readOrdinaryOverview({request:{namespace,security}},invoke));guard();return next;};
 // Fresh read binds permissions, current correction chain and first-observed time.
 data=await read();
 const actual=await buildAlibabaQuarter(data,Uint8Array.from(plan.original.fact.document),plan.original.fact.collected_ms);
 if(cashCanonical(actual)!==cashCanonical(plan))throw Error('季度原件或补充更正已变化，请重新核对候选。');
 const sameCash=(p:Record<string,unknown>)=>{const {recorded_ms:_,...body}=p;return cashCanonical(body)===cashCanonical(plan.cash);};
 const stages=[
  {has:(d:OrdinaryOverviewData)=>d.research?.facts.some(f=>cashCanonical(f)===cashCanonical(plan.original)),command:'ordinary_research_action',request:{namespace,security,operation:{action:'research_save',fact:plan.original,authorized:true}}},
  {has:(d:OrdinaryOverviewData)=>d.cash?.snapshots.some(p=>sameCash(p)),command:'ordinary_cash_capture',request:{namespace,security,draft:plan.cash,confirmed:true}},
  {has:(d:OrdinaryOverviewData)=>d.financial?.supplements.some(p=>cashCanonical(p.draft)===cashCanonical(plan.supplement)),command:'ordinary_financial_capture',request:{namespace,security,draft:plan.supplement,confirmed:true}},
 ];
 for(const s of stages){guard();if(s.has(data))continue;try{await invoke(s.command,{request:s.request});}catch(error){data=await read();if(!s.has(data))throw error;}}
 data=await read();if(!stages.every(s=>s.has(data)))throw Error('季度保存结果尚未完整核对，请保留原候选后重读。');return data;
}
