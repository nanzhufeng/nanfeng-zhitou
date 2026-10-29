import {OpportunityPriceEvidence} from "./OpportunityPriceEvidence";
import {ExactOpportunityPriceComparison,type PriceComparison} from "./ValuationPriceComparison";
type Source={kind:string;value:Record<string,any>};
type CurrentView={facts:{kind:string;value:Record<string,any>}[];reports:Record<string,any>[];research:{kind:string;fact:Record<string,any>}[];price_comparisons?:PriceComparison[]};
export type CurrentValuationLookup={valuation_id:string;view:CurrentView|null;failed:boolean;invalid_scope?:boolean};
const time=(value:unknown)=>typeof value==="number"&&Number.isFinite(value)&&Math.abs(value)<=8.64e15?new Date(value).toISOString():"未提供";
const status:Record<string,string>={ready_for_review:"可供人工复核",risk:"风险条件未通过",review:"需要重新审阅",watching:"继续观察",unknown:"信息不足"};
const scopeOf=(source:Source)=>source.value?.frozen_candidate?.scope as Record<string,unknown>|undefined;

function CurrentValuationRead({source,lookup}:{source:Source;lookup?:CurrentValuationLookup}){
 const frozen=source.value;
 if(!lookup||lookup.valuation_id!==frozen.id)return null;
 if(lookup.invalid_scope)return <section aria-label="当前估值读取状态" role="status"><h5>冻结估值缺少可读取范围</h5><p>此历史引用中的正式估值没有可用的 catalog/entity 范围，不能猜测证券或以其他估值替代。冻结引用和原估值均保持不变。</p></section>;
 if(lookup.failed||!lookup.view)return <section aria-label="当前估值读取状态" role="status"><h5>当前估值读取未完成</h5><p>暂时无法读取当前正式估值与机会状态；请稍后重试或确认当前身份工作区。冻结历史引用和原估值均未改写。</p></section>;
 const view=lookup.view;
 const current=view.facts.find(item=>item.kind==="publication"&&item.value.id===frozen.id)?.value;
 if(!current)return <section aria-label="当前估值读取状态" role="status"><h5>当前正式估值未在本工作区读取到</h5><p>当前身份工作区没有与冻结估值 ID 相同的正式版本；它可能属于另一工作区或当前不可读链路。不能以较新估值、当前机会或空值补写历史引用。</p></section>;
 const frozenCandidate=frozen.frozen_candidate,currentCandidate=current.frozen_candidate,frozenScope=frozenCandidate?.scope,currentScope=currentCandidate?.scope;
 const sameScope=["owner","catalog","entity"].every(key=>typeof frozenScope?.[key]==="string"&&frozenScope[key]===currentScope?.[key]);
 if(typeof frozenCandidate?.valuation_id!=="string"||currentCandidate?.valuation_id!==frozenCandidate.valuation_id||current.version!==frozen.version||!sameScope)return <section aria-label="当前估值读取状态" role="status"><h5>当前估值版本、根或范围与冻结引用不一致</h5><p>当前同 ID 正式估值的冻结根、版本或 owner/catalog/entity 范围不一致；不能以该读取结果代入当前机会、价格证据或情景比较。</p></section>;
 const root=current.frozen_candidate?.valuation_id;
 const newer=typeof root==="string"?view.facts.filter(item=>item.kind==="publication"&&item.value.frozen_candidate?.valuation_id===root&&item.value.id!==current.id&&Number(item.value.version)>Number(current.version)):[];
 const reports=view.reports.filter(report=>report.valuation?.id===current.id);
 return <section aria-label="当前正式估值与机会状态" role="status"><h5>当前正式估值与机会状态（只读）</h5><p>已用现有估值读取入口核对精确版本 {current.id}；以下是当前状态，不替代复盘形成时的冻结估值。</p><p>当前同 ID 估值：第 {current.version??"未提供"} 版 · 确认于 {time(current.confirmed_ms)}。</p>{newer.length?<p>当前读取另有同一估值根的较新正式版本：{newer.map(item=>`${item.value.id}（第 ${item.value.version??"未提供"} 版）`).join("、")}。它们只提示后续复核需要，不会迁移或改写本复盘引用。</p>:<p>当前读取未发现同一估值根的较新正式版本；这不代表没有外部新资料或后续判断。</p>}<p>基于该精确估值的当前机会观察：{reports.length?reports.map(report=>`${report.observation?.id??"未提供"}（${status[report.status]??report.status??"未提供"}）`).join("、"):"当前读取未发现"}。未发现不等于机会条件通过、失效或没有市场变化。</p>{reports.map((report,index)=>{const id=typeof report.observation?.id==="string"?report.observation.id:"未提供";return <details key={`${id}-${index}`}><summary>当前机会观察 · {id} · {status[report.status]??report.status??"未提供"}</summary><p>以下来源仍只属于当前同 ID 机会报告，不改写冻结估值、历史决定或复盘。</p><ExactOpportunityPriceComparison opportunity={report} comparisons={view.price_comparisons}/><OpportunityPriceEvidence opportunity={report} research={view.research}/></details>})}</section>;
}

/** Read-only review trace: frozen valuation -> current exact publication -> current opportunity reports. */
export function ReviewValuationSources({sources,lookup,onRead,busy=false}:{sources:Source[];lookup:Record<string,CurrentValuationLookup>;onRead?:(source:Source)=>void;busy?:boolean}){
 if(!sources.length)return <p>未引用正式估值，估值变化未覆盖。</p>;
 return <section aria-label="冻结估值与当前机会"><h4>冻结正式估值与当前机会</h4>{sources.map(source=>{const frozen=source.value,scope=scopeOf(source),canRead=typeof scope?.catalog==="string"&&typeof scope?.entity==="string";return <details key={frozen.id}><summary>正式估值 · {frozen.id} · {time(frozen.confirmed_ms)}</summary><p>这是历史引用中的精确正式版本；读取当前状态不回填收益、复盘结论、决定或历史机会。</p>{onRead&&<button type="button" disabled={busy} onClick={()=>onRead(source)}>{canRead?"读取当前估值与机会状态":"说明冻结估值范围缺失"}</button>}<CurrentValuationRead source={source} lookup={lookup[frozen.id]}/><details><summary>冻结正式估值原文</summary><pre style={{whiteSpace:"pre-wrap",overflowWrap:"anywhere",maxHeight:320,overflow:"auto"}}>{JSON.stringify(frozen,null,2)}</pre></details></details>})}</section>;
}

