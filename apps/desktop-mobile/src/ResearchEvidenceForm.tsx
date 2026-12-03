import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import {WorkspaceDateTimeField} from './WorkspaceDateTimeField';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {ResearchSelect} from './ResearchSelect';
import {researchOriginalTitle} from './secArchivePresentation';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import './research-evidence-form.css';
import {useEffect,useRef,useState} from 'react';
import type {OriginalScope} from './researchOriginalDraft';
import {prepareEvidenceDraft,readEvidenceOriginal,type EvidenceInput,type EvidenceOriginal,type EvidencePrior} from './researchEvidenceDraft';
import {parseEvidenceUtc,archivedSelectionOffset} from './researchEvidenceUtc';
import {useOrdinaryMaterialDraft,materialFingerprint,type MaterialCheckpoint,type MaterialSnapshot} from './OrdinaryResearchMaterialDraft';

export function ResearchEvidenceForm({scope,facts,disabled,onPrepared,onEdit,onDraftChange,ordinaryDraft=false,onCheckpoint,onRecoveredPending}:{scope:OriginalScope;facts:{kind:string;fact:Record<string,any>}[];disabled:boolean;onPrepared:(payload:Record<string,unknown>)=>void;onEdit:()=>void;onDraftChange?:(dirty:boolean)=>void;ordinaryDraft?:boolean;onCheckpoint?:(checkpoint:MaterialCheckpoint|null)=>void;onRecoveredPending?:(pending:NonNullable<MaterialSnapshot['pending']>)=>void}){
 const [sourceId,setSourceId]=useState('');
 const [previousId,setPreviousId]=useState('');
 const [input,setInput]=useState({title:'',author:'',kind:'public_fact' as EvidenceInput['kind'],start:0,end:0,locatorLabel:'',from:'',to:'',model:'',promptVersion:''});
 const [building,setBuilding]=useState(false),[message,setMessage]=useState('');
 const generation=useRef(0);
 const [refs,setRefs]=useState<Record<string,string>>({});
 const [recoveredRefs,setRecoveredRefs]=useState<Record<string,string>>({});
 useEffect(()=>{let live=true;const selected=[sourceId,previousId].filter(Boolean);void Promise.all(selected.map(async id=>{const row=facts.find(r=>r.fact.id===id);return row?[id,await materialFingerprint(row.fact)] as const:null})).then(rows=>{if(live)setRefs(Object.fromEntries(rows.filter((r):r is readonly [string,string]=>r!==null)))});return()=>{live=false}},[sourceId,previousId,facts]);
 const draft=useOrdinaryMaterialDraft(scope,'evidence',{sourceId,previousId,...input},(saved,savedRefs)=>{const {sourceId,previousId,...rest}=saved;setSourceId(sourceId);setPreviousId(previousId);setInput(rest);setRecoveredRefs(savedRefs??{});onEdit()},{...refs,...recoveredRefs},pending=>onRecoveredPending?.(pending),ordinaryDraft);
 useEffect(()=>{onCheckpoint?.(draft.enabled?{...draft.checkpoint,verifySaved:async()=>{if(building)throw Error('证据仍在准备，未切换。');if(!draft.checkpoint.verifySaved)throw Error('证据检查点不可核实，未切换。');await draft.checkpoint.verifySaved();}}:null);return()=>onCheckpoint?.(null)},[draft.enabled,onCheckpoint,draft.checkpoint.markPending,building]);
 const dirty=Boolean(sourceId||previousId||input.title||input.author||input.kind!=='public_fact'||input.start||input.end||input.locatorLabel||input.from||input.to||input.model||input.promptVersion||building);
 useEffect(()=>{onDraftChange?.(dirty)},[dirty,onDraftChange]);
 useEffect(()=>()=>{onDraftChange?.(false)},[onDraftChange]);
 useEffect(()=>()=>{generation.current++;},[]);
 const originals=facts.filter(row=>row.kind==='original');
 const original=originals.find(row=>row.fact.id===sourceId)?.fact as EvidenceOriginal|undefined;
 const [read,setRead]=useState<Awaited<ReturnType<typeof readEvidenceOriginal>>|null>(null),[readError,setReadError]=useState('');
 useEffect(()=>{let current=true;setRead(null);setReadError('');if(original)void readEvidenceOriginal(original).then(value=>{if(current)setRead(value)},error=>{if(current)setReadError(String(error))});return()=>{current=false};},[original]);
 function invalidate(){generation.current++;setBuilding(false);setMessage('');onEdit();}
 function edit(next:typeof input){invalidate();setInput(next);}
 function selectSource(id:string){
  invalidate();setSourceId(id);setRecoveredRefs(current=>Object.fromEntries(Object.entries(current).filter(([key])=>key===previousId)));
  const source=originals.find(row=>row.fact.id===id)?.fact;
  setInput({...input,start:0,end:0,locatorLabel:'',from:source?new Date(source.published_ms).toISOString().slice(0,-1):'',to:''});
 }
 async function prepare(){
  const attempt=++generation.current;setBuilding(true);setMessage('');onEdit();
  try{
   if(!original)throw new Error('请选择已归档的原报告。');
   const previous=previousId?facts.find(row=>row.kind==='evidence'&&row.fact.id===previousId)?.fact as EvidencePrior|undefined:null;
   if(previousId&&!previous)throw new Error('被纠错证据已不可用，请重新读取研究报告。');
   for(const [id,fingerprint] of Object.entries(recoveredRefs)){const row=facts.find(r=>r.fact.id===id);if(!row||await materialFingerprint(row.fact)!==fingerprint)throw Error('恢复的原报告或纠错记录已缺失／改变；原输入保留，请重新选择并核对原件。');}
   const payload=await prepareEvidenceDraft({...input,applicableFromMs:parseEvidenceUtc(input.from),applicableToMs:input.to?parseEvidenceUtc(input.to):null},original,scope,ordinaryDraft?draft.factId():crypto.randomUUID().replaceAll('-',''),Date.now(),previous??null);
   if(attempt===generation.current)onPrepared(payload);
  }catch(error){if(attempt===generation.current)setMessage(String(error));}
  finally{if(attempt===generation.current)setBuilding(false);}
 }
 const selectedStart=read?new TextEncoder().encode(read.text.slice(0,input.start)).length:0;
 const selectedEnd=read?new TextEncoder().encode(read.text.slice(0,input.end)).length:0;
 const selectedPositions=read?.positions.filter(p=>p.byte_start<p.byte_end&&p.byte_start<selectedEnd&&p.byte_end>selectedStart)??[];
 const previous=facts.find(row=>row.kind==='evidence'&&row.fact.id===previousId)?.fact;
 return <details className="research-evidence-form workspace-form-layout" aria-label="本人证据录入"><WorkspaceDisclosureSummary>从已归档原报告录入本人证据</WorkspaceDisclosureSummary>
  <p className="research-evidence-intro">选择原报告与片段，填写证据含义；生成后在下方审阅并授权保存。</p>
  {draft.enabled&&<>{draft.notice&&<p role="status">{draft.notice}</p>}<WorkspaceFormActions><button type="button" disabled={disabled||building} onClick={draft.reload}>重读普通证据草稿</button><button type="button" disabled={disabled||building} onClick={()=>void draft.discard()}>丢弃普通证据草稿</button></WorkspaceFormActions></>}
  <fieldset disabled={disabled||building}><legend>来源、选区与证据含义</legend>
   <label>新增或纠错<ResearchSelect popupOnly label="被纠错证据" value={previousId} disabled={disabled||building} triggerContent={previous?.title} onValueChange={value=>{invalidate();setPreviousId(value);setRecoveredRefs(current=>Object.fromEntries(Object.entries(current).filter(([key])=>key===sourceId)));}}><option value="">新增独立记录，不纠错旧证据</option>{facts.filter(row=>row.kind==='evidence').map(row=><option key={row.fact.id} value={row.fact.id}>{row.fact.title} · {row.fact.id}</option>)}</ResearchSelect></label>
   {previousId&&<p>将保存新记录并关联被纠错证据；旧记录与已发布研究保持不变，新版本进入待重评，不自动替换旧引用。请在下方填写完整新版本。</p>}
   <label>已归档原报告<ResearchSelect popupOnly label="证据原报告" value={sourceId} disabled={disabled||building} triggerContent={original?researchOriginalTitle(original):undefined} onValueChange={selectSource}><option value="">请选择原报告</option>{originals.map(row=><option key={row.fact.id} value={row.fact.id}>{researchOriginalTitle(row.fact)} · {row.fact.id}</option>)}</ResearchSelect></label>
   {!originals.length&&<p>请先归档原报告，再在此选择。</p>}
   {sourceId&&!original&&<p role="status">原报告当前缺失或不可读取；恢复输入保留，请核对原资料后重新选择。</p>}
   {Object.entries(recoveredRefs).some(([id,fp])=>refs[id]&&refs[id]!==fp)&&<p role="status">原报告或纠错记录与恢复时指纹不一致；输入保留，请重新选择并核对原件。</p>}
   {readError&&<p role="status">{readError}</p>}
   {read&&<>
    <section className="research-evidence-selection" aria-label="证据原文与选区"><label>只读原文：拖选证据片段<textarea aria-label="证据只读原文" readOnly rows={8} value={read.text.replace(/\r\n?/g,'\n')} onSelect={e=>{const start=archivedSelectionOffset(read.text,e.currentTarget.selectionStart),end=archivedSelectionOffset(read.text,e.currentTarget.selectionEnd);if(start!==input.start||end!==input.end)edit({...input,start,end});}}/></label>
    <WorkspaceFormActions><button type="button" onClick={()=>edit({...input,start:0,end:read.text.length,locatorLabel:'原报告全文'})}>采用原报告全文</button></WorkspaceFormActions>
    <p className="research-evidence-selection-label">{input.end>input.start?'所选片段':'尚未选择片段'}</p>
    <pre aria-label="证据选区预览">{read.text.slice(input.start,input.end)}</pre>
    <details className="research-evidence-reference"><WorkspaceDisclosureSummary>来源与定位详情</WorkspaceDisclosureSummary>
    <WorkspaceRecordFields rows={[["原报告记录号",sourceId],["被纠错证据",previousId||'新增独立记录'],["原件SHA-256",original?.document_sha256??'未提供']]}/>
    {read.reference&&<p>已归档冻结正文 · {read.reference.parser_version} · 原件SHA-256 {read.reference.original_sha256}。提取结果的准确性与完整性未知，请本人对照原件核对。</p>}
    <p>已选字符位置 [{input.start}, {input.end})；保存时严格转换为{read.reference?'派生文字层':'原文'}UTF-8字节位置。</p>
    {read.reference&&<p>来源定位：{selectedPositions.map(p=>`${read.unit} ${p.number}`).join('、')||'尚未选择文字'}</p>}
    </details></section>
   </>}
   <label>定位说明<input aria-label="证据定位说明" value={input.locatorLabel} onChange={e=>edit({...input,locatorLabel:e.target.value})}/></label>
   <label>证据标题<input aria-label="证据标题" value={input.title} onChange={e=>edit({...input,title:e.target.value})}/></label>
   <label>作者<input aria-label="证据作者" value={input.author} onChange={e=>edit({...input,author:e.target.value})}/></label>
   <label>证据类型<ResearchSelect label="证据类型" value={input.kind} disabled={disabled||building} onValueChange={value=>edit({...input,kind:value as EvidenceInput['kind']})}><option value="public_fact">公共事实</option><option value="author_opinion">作者观点</option><option value="model_inference">模型推断</option></ResearchSelect></label>
   <small>分类为本人登记，不代表已经外部核验；不自动推定支持或反证立场。</small>
   <label>适用开始（UTC）<WorkspaceDateTimeField aria-label="证据适用开始UTC" type="datetime-local" step="0.001" value={input.from} onChange={e=>edit({...input,from:e.target.value})}/></label>
   <label>适用结束（UTC，可留空）<WorkspaceDateTimeField aria-label="证据适用结束UTC" type="datetime-local" step="0.001" value={input.to} onChange={e=>edit({...input,to:e.target.value})}/></label>
   <small>均按UTC解释，不使用本机时区。开始默认原报告发布时间，可修改；结束留空表示未指定。</small>
   {input.kind==='model_inference'&&<><label>原模型标识<input aria-label="证据模型标识" value={input.model} onChange={e=>edit({...input,model:e.target.value})}/></label><label>原提示版本<input aria-label="证据提示版本" value={input.promptVersion} onChange={e=>edit({...input,promptVersion:e.target.value})}/></label></>}
   <WorkspaceFormActions><button type="button" disabled={!read||draft.enabled&&!draft.ready} onClick={()=>void prepare()}>{building?'正在准备证据…':'生成证据待核对内容'}</button></WorkspaceFormActions>
  </fieldset>
  <details className="research-evidence-reference"><WorkspaceDisclosureSummary>证据登记与纠错说明</WorkspaceDisclosureSummary><p>手工登记新证据或旧证据的纠错版本，不覆盖旧记录、不调用模型、不发布结论。文本来源继承已归档报告；PDF/DOCX选取已归档的冻结正文和位置，位置不是原二进制偏移，摘录不会新增独立来源。编辑会撤销待核对JSON与授权。</p></details>
  {message&&<p role="status">{message}</p>}
 </details>;
}
