import {WorkspaceContentHeading} from './WorkspaceContentHeading';
import {WorkspaceFormSection} from './WorkspaceFormSection';
import {WorkspaceConfirmDialog} from './WorkspaceConfirmDialog';
import {useMobileBack} from './mobileBack';
import './ai-settings-layout.css';
import {useContext,useEffect,useRef,useState} from "react";
import type {LedgerResponse,Security} from "./Ledger";
import type {ValuationView} from "./ValuationPanel";
import {AiServiceConfiguration,ServiceSettingsContext,type ExternalConfiguration} from './AiServiceConfiguration';
type Value=Record<string,any>;
export type AiView={tasks:Value[];facts:{kind:string;value:Value}[]};
export type AiPreview={token:string;prepared_ms:number;command:Value;review_fingerprint:string;additions:Value[];report:Value};
import { aiTaskStateNames as states } from "./aiTaskStateNames";
const modes=[['auto_quick','AUTO快速 · Pro'],['auto_standard','AUTO标准 · Pro → Sol'],['auto_deep','AUTO深度 · Sol → Opus（需风险）'],['manual_quick','手动快速 · Pro'],['manual_standard','手动标准 · Sol'],['manual_deep','手动深度 · Sol → Opus'],['manual_extreme','手动极致 · Opus → Fable']];
const riskOptions=[['trade_or_position','交易或仓位判断'],['valuation_or_buy_price','新估值或买入价'],['material_change','重大变化'],['conflicting_evidence','证据冲突'],['multi_company_or_industry','跨公司或产业比较']];
const Json=({value}:{value:unknown})=><pre style={{whiteSpace:"pre-wrap",overflowWrap:"anywhere",maxHeight:440,overflow:"auto"}}>{JSON.stringify(value,null,2)}</pre>;
const checkStyle={width:"auto",minHeight:0};
export function AiPanel({readonly,settingsReadonly=readonly,securities,request,liveOnly=false}:{liveOnly?:boolean;readonly:boolean;settingsReadonly?:boolean;securities:Security[];request:(o:Record<string,unknown>)=>Promise<LedgerResponse>}){
 const [entity,setEntity]=useState(""),[valuation,setValuation]=useState(""),[sources,setSources]=useState<ValuationView|null>(null),[view,setView]=useState<AiView|null>(null),[mode,setMode]=useState('auto_standard'),[risks,setRisks]=useState<string[]>([]),[p0,setP0]=useState(false),[privateAllowed,setPrivateAllowed]=useState(false),[purpose,setPurpose]=useState(liveOnly?'公司研究与风险分析':'本地合成固定版本的解释与风险审阅'),[budget,setBudget]=useState('3'),[reservation,setReservation]=useState('1'),[selected,setSelected]=useState(''),[outcome,setOutcome]=useState('succeeded'),[costKind,setCostKind]=useState('unknown'),[amount,setAmount]=useState('0.1'),[raw,setRaw]=useState(''),[reason,setReason]=useState(''),[unknownCause,setUnknownCause]=useState('process_interrupted'),[duplicate,setDuplicate]=useState(false),[decision,setDecision]=useState('accept_candidate'),[preview,setPreview]=useState<AiPreview|null>(null),[checked,setChecked]=useState(false),[busy,setBusy]=useState(false),[message,setMessage]=useState('');
 const task=view?.tasks.find(t=>t.task.id===selected);const attempt=task?.stages.flatMap((s:Value)=>s.attempts).at(-1);const unresolved=!!attempt&&!view?.facts.some(f=>f.kind==='finished'&&f.value.command.attempt_id===attempt.id);const security=securities.find(s=>s.instrument===entity);const valuations=sources?.facts.filter(f=>f.kind==='publication').map(f=>f.value)??[];
 const [sendPreview,setSendPreview]=useState<Value|null>(null);
 const [externalNew,setExternalNew]=useState(liveOnly),[configured,setConfigured]=useState<ExternalConfiguration|null>(null);
 const serviceStore=useContext(ServiceSettingsContext),scope=serviceStore?.scope;
 const active=useRef(true),generation=useRef(0),pending=useRef(0),requestRef=useRef(request);requestRef.current=request;
 const currentScope=useRef(scope);currentScope.current=scope;
 const currentToken=useRef<string|undefined>(undefined);currentToken.current=preview?.token??sendPreview?.token;
 useEffect(()=>{active.current=true;return()=>{active.current=false;generation.current++;if(currentToken.current)void requestRef.current({action:'ai_send_cancel',token:currentToken.current}).catch(()=>{})}},[]);
 function clearSend(){setSendPreview(null)}
 function cancelSend(){
  if(!sendPreview||pending.current)return;
  clearSend();void run({action:'ai_send_cancel',token:sendPreview.token});
 }
 useEffect(()=>{setCostKind('unknown');setAmount('');setDuplicate(false);setReason('')},[selected]);
 useEffect(()=>{generation.current++;if(preview||sendPreview)void run({action:'ai_send_cancel',token:preview?.token??sendPreview?.token});setPreview(null);setChecked(false);clearSend()},[mode,risks,p0,configured,externalNew,valuation,privateAllowed,purpose,budget,reservation,selected,scope]);
 async function run(o:Record<string,unknown>){const expected=generation.current,expectedScope=scope;pending.current++;setBusy(true);setMessage('');try{const r=await request(o) as LedgerResponse&{ai_send_preview?:Value};
  if(!active.current||generation.current!==expected||currentScope.current!==expectedScope){const token=r.ai_preview?.token??r.ai_send_preview?.token;if(token&&(o.action==='ai_prepare'||o.action==='ai_send_prepare'))void request({action:'ai_send_cancel',token}).catch(()=>{});return;}
  if(r.ai_view)setView(r.ai_view);if(r.valuation_view)setSources(r.valuation_view);if(r.ai_preview){clearSend();setPreview(r.ai_preview);setChecked(false)}if(r.ai_send_preview){setPreview(null);setChecked(false);setSendPreview(r.ai_send_preview)}if(o.action==='ai_send_confirm'||o.action==='ai_send_cancel'){clearSend()}if(o.action==='ai_confirm'){if(r.ai_view&&preview?.command.kind==='create'&&o.publish)setSelected(preview.report.task.id);setPreview(null);setChecked(false);clearSend()}return r}catch(e){if(active.current&&generation.current===expected&&currentScope.current===expectedScope){setPreview(null);setChecked(false);clearSend();setMessage(String(e))}}finally{pending.current--;if(active.current&&currentScope.current===expectedScope)setBusy(pending.current>0)}}
 const prepare=(command:Value)=>run({action:'ai_prepare',command});
 const external=task?.task.privacy.local_only===false;
 const confirmingSend=external&&!readonly&&!!sendPreview&&sendPreview.task_id===selected;
 useMobileBack(confirmingSend,cancelSend,1100);
 const cost=()=>costKind==='unknown'?{kind:'unknown'}:{kind:costKind,amount};
 function template(){if(!task||!attempt)return;const route=task.task.include_preparation?[task.task.plan.preparation_stage,...task.task.plan.stages]:task.task.plan.stages;const role=route[attempt.stage_index].role;const content=role==='background_evidence'||role==='evidence_only'?{kind:'evidence_summary',summary:'人工本地合成资料摘要，不是投资判断'}:role==='independent_review'||role==='extreme_review'?{kind:'review',agreements:['合成证据有来源'],disputes:['假设需要持续复核'],omitted_risks:['成本变化'],number_corrections:['仅建议，不修改正式数字'],confidence_explanation:'合成测试，不是校准概率'}:{kind:'analysis',thesis:'本地合成候选结论，不能直接发布',counter_arguments:['合成成本压力'],invalidation_conditions:['后续证据不支持假设']};setRaw(JSON.stringify({schema_version:task.task.plan.schema_version,citations:task.task.inputs.map((i:Value)=>i.anchor),numeric_claims:[],content},null,2))}
 return <details aria-label="本地AI主判断链"><summary>{liveOnly?'AI 分析任务':'AI 服务与模型 · 冻结任务与候选审阅'}</summary><label>AI输入证券<select aria-label="AI输入证券" value={entity} disabled={busy} onChange={e=>{setEntity(e.target.value);setSources(null);setValuation('')}}><option value="">选择规范实体</option>{securities.map(s=><option key={s.instrument} value={s.instrument}>{s.symbol}</option>)}</select></label><button disabled={busy} onClick={async()=>{await run({action:'ai_view'});if(security)await run({action:'valuation_view',selection:{catalog:security.catalog,entity}})}}>读取AI任务与本地估值</button>
 {!settingsReadonly&&<details aria-label="独立AI服务设置"><summary>{liveOnly?'分析模式与模型':'服务设置 · 无需证券或估值'}</summary><fieldset disabled={busy}>
 <label>任务模式<select aria-label="AI任务模式" value={mode} disabled={busy} onChange={e=>{setConfigured(null);setMode(e.target.value)}}>{modes.map(([v,l])=><option value={v} key={v}>{l}</option>)}</select></label><p>高风险优先于AUTO快速/标准。Fable只允许手动极致；资料处理阶段仅提取证据。</p>
 {riskOptions.map(([v,l])=><label key={v}><input style={checkStyle} type="checkbox" checked={risks.includes(v)} disabled={busy} onChange={e=>{setConfigured(null);setRisks(e.target.checked?[...risks,v]:risks.filter(x=>x!==v))}}/>{l}</label>)}
 <label><input style={checkStyle} type="checkbox" checked={p0} disabled={busy} onChange={e=>{setConfigured(null);setP0(e.target.checked)}}/>包含P0 Flash资料处理</label>
 <AiServiceConfiguration compact={liveOnly} mode={mode} risks={risks} includePreparation={p0} onChange={setConfigured}/></fieldset></details>}
 {!readonly&&sources&&<details><summary>创建冻结AI任务</summary>
 <label>输入正式估值版本<select aria-label="AI估值版本" value={valuation} disabled={busy} onChange={e=>setValuation(e.target.value)}><option value="">选择精确版本及其Thesis</option>{valuations.map(v=><option key={v.id} value={v.id}>{v.id} · v{v.version}</option>)}</select></label>
 {!liveOnly&&<label><input style={checkStyle} type="checkbox" aria-label="新任务使用外部AI服务" checked={externalNew} disabled={busy} onChange={e=>setExternalNew(e.target.checked)}/>为本次新任务选用已保存的外部服务配置（创建不会发送）</label>}
 {externalNew&&!configured&&<p>请先在「AI与服务」配置任务所需的模型。</p>}
 <label>任务目的<input aria-label="AI任务目的" value={purpose} disabled={busy} onChange={e=>setPurpose(e.target.value)}/></label><label>任务预算 USD<input aria-label="AI合成预算" value={budget} disabled={busy} onChange={e=>setBudget(e.target.value)}/></label><label>每次阶段预留 USD<input aria-label="AI阶段预留" value={reservation} disabled={busy} onChange={e=>setReservation(e.target.value)}/></label>
 <label><input style={checkStyle} type="checkbox" aria-label="允许本地AI读取研究估值" checked={privateAllowed} disabled={busy} onChange={e=>setPrivateAllowed(e.target.checked)}/>{externalNew?'允许新任务选用证据摘录及私有研究/估值假设；实际外发须另行确认':'允许本地任务读取所选证据及私有研究/估值假设；资料不出设备'}</label>
 <button disabled={busy||!valuation||!privateAllowed||!purpose.trim()||externalNew&&!configured} onClick={()=>void prepare({kind:'create',valuation_id:valuation,mode,risks,include_preparation:p0,purpose,budget,reservation,allow_private:privateAllowed,...(externalNew?{external:configured}:{})})}>预览创建AI任务</button></details>}
 {view&&<><label>已冻结任务<select aria-label="AI任务选择" value={selected} disabled={busy} onChange={e=>{setSelected(e.target.value);setRaw('');setReason('');setDuplicate(false);setPreview(null);setChecked(false);clearSend();void run({action:'ai_send_cancel'})}}><option value="">选择任务</option>{view.tasks.map(t=><option key={t.task.id} value={t.task.id}>{t.task.purpose} · {states[t.state]??t.state} · {t.task.id}</option>)}</select></label>{task&&<section aria-label="AI任务报告"><h3>{states[task.state]??task.state}</h3><p>任务 {task.task.id} · 输入指纹 {task.task.source_fingerprint}</p><p>{external?'已记录费用（可能含本人估算）':'已记录合成费用'} {task.known_cost} USD · 未知费用尝试 {task.unknown_cost_attempts.length} · 剩余 {task.remaining_budget??'未知'}。{external?'实际模型和用量见同尝试安全回执，未报告用量仍未知。':'实际token用量与模型未核验。'}</p><p>冻结模式 {task.task.plan.requested_mode} → {task.task.plan.effective_mode}；{task.task.plan.stages.map((s:Value)=>s.display_model).join(' → ')}</p><details><summary>完整冻结路由／风险／隐私／预算与输入版本</summary><Json value={task.task}/></details>{task.stages.map((s:Value)=><details key={s.stage_id}><summary>阶段 {s.index} · {s.role} · 尝试 {s.attempts.length} · {s.completed?'候选已验证':'未完成'}</summary><Json value={s}/></details>)}<details><summary>安全结果／费用／审阅事实</summary><Json value={view.facts.filter(f=>f.value.task_id===selected||f.kind==='task'&&f.value.id===selected)}/></details>
 {!readonly&&<>
 {!external&&<button disabled={busy} onClick={()=>void prepare({kind:'begin',task_id:selected})}>预览推进下一AI阶段</button>}
 <label>处理理由<input aria-label="AI处理理由" value={reason} disabled={busy} onChange={e=>setReason(e.target.value)}/></label>
 {attempt&&<details><summary>{external?'调用结果未知与费用核对':'本地合成结果与费用审阅'}</summary><p>精确尝试 {attempt.id} · {external?`冻结实际模型 ${attempt.provider.model_id}，不自动重发`:'实际模型未知 · 不发provider请求'}</p>
 {unresolved&&<><p>此尝试已持久化但未有终态；不会自动重发。</p><label>未知结果原因<select aria-label="AI结果未知原因" value={unknownCause} disabled={busy} onChange={e=>setUnknownCause(e.target.value)}><option value="process_interrupted">进程中断</option><option value="timed_out">超时</option></select></label><button disabled={busy||!reason.trim()} onClick={()=>void prepare({kind:'reconcile_unknown',task_id:selected,attempt_id:attempt.id,cause:unknownCause,reason})}>预览登记结果未知</button></>}
 {!external&&<select aria-label="AI合成结果状态" value={outcome} disabled={busy} onChange={e=>setOutcome(e.target.value)}>{['succeeded','unavailable','failed','result_unknown','invalid_output'].map(v=><option key={v} value={v}>{v}</option>)}</select>}
 <select aria-label="AI费用状态" value={costKind} disabled={busy} onChange={e=>setCostKind(e.target.value)}><option value="unknown">未知，不能当零</option><option value="reported">{external?'本人核对服务账单reported':'人工合成reported'}</option><option value="estimated">{external?'本人明确估算estimated':'人工合成estimated'}</option></select><input aria-label="AI费用金额" value={amount} disabled={busy||costKind==='unknown'} onChange={e=>setAmount(e.target.value)}/>
 {!external&&<><button disabled={busy} onClick={template}>填写当前阶段合成候选</button><textarea aria-label="AI合成结果JSON" rows={10} value={raw} disabled={busy} onChange={e=>setRaw(e.target.value)}/><button disabled={busy} onClick={()=>void prepare({kind:'finish',task_id:selected,attempt_id:attempt.id,outcome,raw,cost:cost()})}>预览保存合成结果</button></>}
 <button disabled={busy||costKind==='unknown'||!reason.trim()} onClick={()=>void prepare({kind:'resolve_cost',task_id:selected,attempt_id:attempt.id,cost:cost(),reason})}>预览明确未知费用</button><label><input style={checkStyle} type="checkbox" checked={duplicate} disabled={busy} onChange={e=>setDuplicate(e.target.checked)}/>接受可能重复费用，明确允许同一阶段重试</label><button disabled={busy||!duplicate||!reason.trim()} onClick={()=>void prepare({kind:'retry',task_id:selected,attempt_id:attempt.id,accepts_possible_duplicate_charge:duplicate,reason})}>预览授权AI重试</button></details>}
 <select aria-label="AI候选审阅决定" value={decision} disabled={busy} onChange={e=>setDecision(e.target.value)}><option value="accept_candidate">仅接受候选</option><option value="needs_evidence">需补证据</option><option value="reject_candidate">拒绝候选</option></select><button disabled={busy||!reason.trim()} onClick={()=>void prepare({kind:'review',task_id:selected,decision,reason})}>预览审阅AI候选</button><button disabled={busy||!reason.trim()} onClick={()=>{clearSend();void prepare({kind:'cancel',task_id:selected,reason})}}>预览取消AI任务</button></>}
 {external&&!readonly&&<button disabled={busy||task.next_stage==null} onClick={()=>{
  if(!pending.current)void run({action:'ai_send_prepare',task_id:selected});
 }}>发送给 AI</button>}
 {confirmingSend&&sendPreview&&<WorkspaceConfirmDialog label="确认发送给 AI" title="发送给 AI" onCancel={cancelSend} actions={<>
  <button disabled={busy} onClick={cancelSend}>取消发送</button>
  <button disabled={busy} onClick={()=>{
   if(!pending.current)void run({action:'ai_send_confirm',token:sendPreview.token,confirmed:true});
  }}>{busy?'发送中…':'确认发送'}</button>
 </>}>
  <p>{sendPreview.provider.provider} · {sendPreview.provider.model_id}<br/>{sendPreview.provider.endpoint}</p>
  <p>{sendPreview.disclosure}</p>
  <p>本阶段预留 {sendPreview.reservation} USD，实际费用由服务商结算。</p>
  <details><summary>请求详情</summary>
   <p>资料 {sendPreview.input_bytes} 字节 · 阶段 {sendPreview.stage_index} · 凭据版本 {sendPreview.credential.version}</p>
   <p>输入指纹 {sendPreview.input_fingerprint}</p>
  </details>
 </WorkspaceConfirmDialog>}
 </section>}</>}
 {preview&&!readonly&&<section aria-label="AI动作预览"><h3>冻结AI动作预览 · 尚未写入</h3><p>动作 {preview.command.kind} · 将进入 {states[preview.report.state]??preview.report.state}。{preview.report.task.privacy.local_only?'仅本地合成，不调用API。':'本动作只保存冻结计划或安全审阅事实，外发需单独授权。'}候选不正式发布。</p><Json value={preview}/><label><input style={checkStyle} type="checkbox" aria-label="确认冻结AI动作" checked={checked} disabled={busy} onChange={e=>setChecked(e.target.checked)}/>本人已审阅冻结路由、输入/隐私、费用状态和本次动作，确认继续</label><button disabled={busy||!checked} onClick={()=>void run({action:'ai_confirm',token:preview.token,publish:true,confirmed:checked})}>确认执行本地AI动作</button><button disabled={busy} onClick={()=>void run({action:'ai_confirm',token:preview.token,publish:false,confirmed:false})}>取消AI动作预览</button></section>}{message&&<p role="status">{message}</p>}</details>
}
