import './research-original-form.css';
import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import {WorkspaceDateTimeField} from './WorkspaceDateTimeField';
import {WorkspaceFormActions} from './WorkspaceFormActions';
import {ResearchSelect} from './ResearchSelect';
import {useContext,useEffect,useRef,useState} from 'react';
import {ResearchImageContext,ResearchImageChooseContext} from './researchImage';
import type {ImageProcessingOptions} from './researchImage';
import {ResearchImageBody} from './ResearchImageBody';
import {ResearchImageRectificationEditor,defaultRectification,rectificationFromDraft,type ImagePreview,type RectificationDraft} from './ResearchImageRectificationEditor';
import {ResearchPdfScanContext,ResearchPdfChooseContext,validatePdfScan,validatePdfCropRequest,validatePdfRectificationRequest,PDF_SCAN_PREVIEW_VERSION,type PdfScanExtraction,type PdfPageCrop} from './researchPdfScan';
import {ResearchPdfCropEditor} from './ResearchPdfCropEditor';
import {ResearchPdfRectificationEditor,type PdfRectificationDraft} from './ResearchPdfRectificationEditor';
import {sha256} from './researchDocx';
import {ResearchPdfScanBody} from './ResearchPdfScanBody';
import {prepareOriginalDraft,readOriginalFile,readOriginalImagePreview,type OriginalInput,type DocumentScope as OriginalScope} from './researchOriginalDraft';
import type {MarketInsight} from './MarketInsightPanel';
import {useOrdinaryMaterialDraft,materialAttachment,materialBytes,type MaterialAttachment,type MaterialCheckpoint,type MaterialSnapshot} from './OrdinaryResearchMaterialDraft';
export function ResearchOriginalForm({scope,seed,disabled,onPrepared,onEdit,onDraftChange,onWorkingChange,purpose='research',ordinaryDraft=false,onCheckpoint,onRecoveredPending}:{scope:OriginalScope;seed?:MarketInsight|null;disabled:boolean;onPrepared:(fact:Record<string,unknown>)=>void;onEdit:()=>void;onDraftChange?:(dirty:boolean)=>void;onWorkingChange?:(working:boolean)=>void;purpose?:'research'|'fund';ordinaryDraft?:boolean;onCheckpoint?:(checkpoint:MaterialCheckpoint|null)=>void;onRecoveredPending?:(pending:NonNullable<MaterialSnapshot['pending']>)=>void}){
 const [input,setInput]=useState<OriginalInput>({sourceKind:'archive',source:'',publishedUtc:'',text:''});
 const [attachment,setAttachment]=useState<MaterialAttachment|null>(null),[needsAttachmentRead,setNeedsAttachmentRead]=useState(false);
 const [building,setBuilding]=useState(false),[message,setMessage]=useState('');
 const generation=useRef(0),fileInput=useRef<HTMLInputElement>(null);
 const recognize=useContext(ResearchImageContext);
 const choose=useContext(ResearchImageChooseContext);
 const [orientationMode,setOrientationMode]=useState('manual');
 const scan=useContext(ResearchPdfScanContext);
 const choosePdf=useContext(ResearchPdfChooseContext);
 const [pdfOrientationMode,setPdfOrientationModeState]=useState('manual');
 const [pdfMode,setPdfMode]=useState('text');
 const [pdfCropMode,setPdfCropModeState]=useState('none');
 const [pdfPreview,setPdfPreviewState]=useState<{document:number[];extraction:PdfScanExtraction;source:string}|null>(null);
 const activePdf=useRef<PdfScanExtraction|null>(null),[readyPdfPages,setReadyPdfPages]=useState<number[]>([]),[pdfRectifications,setPdfRectifications]=useState<PdfRectificationDraft[]>([]);
 function setPdfPreview(value:typeof pdfPreview){activePdf.current=value?.extraction??null;setPdfPreviewState(value);setReadyPdfPages([]);setPdfRectifications([])}
 const [pdfCrops,setPdfCrops]=useState<PdfPageCrop[]>([]);
 const [language,setLanguage]=useState('zh-Hans-CN');
 const [rotation,setRotation]=useState('original'),[scale,setScale]=useState('1');
 const [cropMode,setCropMode]=useState('none'),[crop,setCrop]=useState(['0','0','','']);
 const [imagePreview,setImagePreviewState]=useState<ImagePreview|null>(null),[rectificationDraft,setRectificationDraft]=useState<RectificationDraft>(defaultRectification(1,1));
 const [readyPreview,setReadyPreview]=useState<ImagePreview|null>(null),activeImage=useRef(imagePreview);activeImage.current=imagePreview;
 function setImagePreview(value:ImagePreview|null){activeImage.current=value;setImagePreviewState(value);setReadyPreview(null)}
 function setPdfOrientationMode(value:string){setPdfOrientationModeState(value);setImagePreview(null)}
 function setPdfCropMode(value:string){setPdfCropModeState(value);setImagePreview(null)}
 const scopeKey=JSON.stringify(scope),activeScope=useRef(scopeKey);
 if(activeScope.current!==scopeKey){generation.current++;activeScope.current=scopeKey}
 useEffect(()=>{setInput({sourceKind:'archive',source:'',publishedUtc:'',text:''});setBuilding(false);setMessage('');setRotation('original');setScale('1');setOrientationMode('manual');setCropMode('none');setCrop(['0','0','','']);setPdfPreview(null);setPdfCrops([]);setPdfCropMode('none');setImagePreview(null);onEdit()},[scopeKey]);
 const draft=useOrdinaryMaterialDraft(scope as import('./researchOriginalDraft').OriginalScope,'original',{sourceKind:input.sourceKind,source:input.source,publishedUtc:input.publishedUtc,text:input.text,attachment},saved=>{setInput({sourceKind:saved.sourceKind,source:saved.source,publishedUtc:saved.publishedUtc,text:saved.text});setAttachment(saved.attachment);setNeedsAttachmentRead(Boolean(saved.attachment));setImagePreview(null);setPdfPreview(null);onEdit()}, {},pending=>onRecoveredPending?.(pending),ordinaryDraft&&purpose==='research'&&'catalog' in scope);
 useEffect(()=>{onCheckpoint?.(draft.enabled?{...draft.checkpoint,verifySaved:async()=>{if(building||input.archive||pdfPreview||imagePreview)throw Error('原件处理或预览尚需核对，未切换。');if(!draft.checkpoint.verifySaved)throw Error('原文检查点不可核实，未切换。');await draft.checkpoint.verifySaved();}}:null);return()=>onCheckpoint?.(null)},[draft.enabled,onCheckpoint,draft.checkpoint.markPending,building,input.archive,pdfPreview,imagePreview]);
 const dirty=Boolean(input.source||input.publishedUtc||input.text||input.sourceKind!=='archive'||building||pdfPreview||imagePreview||attachment);
 useEffect(()=>{onDraftChange?.(dirty)},[dirty,onDraftChange]);
 useEffect(()=>{onWorkingChange?.(building)},[building,onWorkingChange]);
 useEffect(()=>()=>{onWorkingChange?.(false)},[onWorkingChange]);
 useEffect(()=>()=>{onDraftChange?.(false)},[onDraftChange]);
 useEffect(()=>()=>{generation.current++;},[]);
 function edit(next:OriginalInput){generation.current++;setInput(next);setMessage('');setBuilding(false);onEdit();}
 function editProcessing(){
  const format=input.archive?.extraction.format;
  // OCR settings do not change manually entered text or DOCX extraction.
  edit(format==='png'||format==='jpeg'||format==='pdf'||imagePreview||pdfPreview?{...input,text:'',archive:undefined,source:''}:input);
 }
 async function selectDirection(q:number){
  const archive=input.archive;if(!archive||!choose||(archive.extraction.format!=='png'&&archive.extraction.format!=='jpeg'))return;
  const original=archive.extraction,attempt=++generation.current;setBuilding(true);setMessage('');onEdit();
  try{
   const extraction=await choose(Uint8Array.from(archive.document),scope,original.image_ocr.candidate_id,q);
   if(extraction.image_ocr.candidate_id!==original.image_ocr.candidate_id||extraction.image_ocr.orientation?.selected_rotation!==q||!extraction.image_ocr.orientation.selection_confirmed||extraction.image_ocr.reviewed)throw new Error('本人方向选择与冻结候选不符。');
   if(attempt===generation.current){setInput(previous=>({...previous,text:extraction.text,archive:{...archive,extraction}}));setMessage('已选择冻结方向候选；仍须对照原图核对全部文字和位置。');}
  }catch(error){if(attempt===generation.current)setMessage(String(error));}finally{if(attempt===generation.current)setBuilding(false)}
 }
 async function selectFile(file:File|undefined){if(!file)return;const attempt=++generation.current;setBuilding(true);setMessage('');onEdit();try{
  const retained=ordinaryDraft?await materialAttachment(file):null;
  const retain=()=>{if(ordinaryDraft){setAttachment(retained);setNeedsAttachmentRead(false)}};

  if(cropMode==='rectification'&&/\.(png|jpe?g)$/i.test(file.name)){
   const preview=await readOriginalImagePreview(file);if(attempt===generation.current){retain();setPdfPreview(null);setPdfCrops([]);setInput(previous=>({...previous,sourceKind:'archive',source:'',text:'',archive:undefined}));setImagePreview(preview);setRectificationDraft(defaultRectification(preview.width,preview.height));setMessage('已读取完整实际原图，尚未识别。请编辑四角、输出尺寸与增强，再明确识别。');}return;
  }
  if(pdfMode==='scan'&&['pages','rectification'].includes(pdfCropMode)&&/\.pdf$/i.test(file.name)){
   if(!scan||file.size<1||file.size>1_048_576||/[\u0000-\u001f\u007f-\u009f]/.test(file.name))throw new Error('扫描PDF预览入口或原件无效。');
   const raw=new Uint8Array(await file.arrayBuffer());if(raw.length!==file.size)throw new Error('PDF原件读取不完整。');
   const extraction=await validatePdfScan(raw,await scan(raw,scope,language,{rotation_quarters:0,scale_divisor:1},false,undefined,true),false);
   if(extraction.parser_version!==PDF_SCAN_PREVIEW_VERSION)throw new Error('裁切预览版本与请求不符。');
   const source=`本地文件 ${file.name} · SHA-256 ${await sha256(raw)}`;
   if(attempt===generation.current){retain();setImagePreview(null);setInput(previous=>({...previous,sourceKind:'archive',source:'',text:'',archive:undefined}));setPdfPreview({document:Array.from(raw),extraction,source});const pages=extraction.pdf_scan.pages.filter(p=>p.kind==='scan_preview');setPdfCrops(pages.map(p=>({number:p.number,crop_bounds:[0,0,p.render_width,p.render_height],rotation_quarters:0,scale_divisor:1})));setPdfRectifications(pages.map(p=>({number:p.number,rectification:defaultRectification(p.render_width,p.render_height),rotation_quarters:0,scale_divisor:1})));setMessage('已读取实际页图；请逐页调整参数，再明确识别。预览不能保存。');}return;
  }
  if(pdfMode==='scan'&&/\.pdf$/i.test(file.name)&&!scan)throw new Error('扫描PDF需要当前身份的本地研究入口。');
  const base={rotation_quarters:rotation==='original'?0:Number(rotation),scale_divisor:Number(scale)};
  const processing:ImageProcessingOptions={...base};
  if(cropMode==='rectangle'&&/\.(png|jpe?g)$/i.test(file.name)){
   if(orientationMode!=='manual'||crop.some(v=>!/^\d+$/.test(v)))throw new Error('裁切须本人指定方向，并输入完整原图像素矩形。');
   const [l,t,r,b]=crop.map(Number);if(![l,t,r,b].every(Number.isSafeInteger)||l>=r||t>=b||r>2048||b>2048)throw new Error('裁切矩形须在原图内，右和下边界不含在内。');
   processing.crop_bounds=[l,t,r,b];
  }
  const selected=await readOriginalFile(file,recognize?{recognize,scope,language,...(orientationMode==='automatic'?{automatic:true,processing:{rotation_quarters:0,scale_divisor:Number(scale)}}:processing.crop_bounds||rotation!=='original'||scale!=='1'?{processing}:{})}:undefined,pdfMode==='scan'&&scan?{recognize:scan,scope,language,processing:pdfOrientationMode==='automatic'?{rotation_quarters:0,scale_divisor:Number(scale)}:base,automatic:pdfOrientationMode==='automatic'}:undefined);
  if(attempt===generation.current){retain();setImagePreview(null);setPdfPreview(null);setPdfCrops([]);setInput(previous=>({...previous,sourceKind:'archive',source:selected.source,text:selected.text,archive:'archive' in selected?selected.archive:undefined}));setMessage('本地原报告已读取，尚未归档。请核对来源、UTC 发布时间与正文，再生成待核对内容。');}
 }catch(error){if(attempt===generation.current)setMessage(String(error));}finally{if(attempt===generation.current)setBuilding(false);}}
 async function selectPdfDirection(page:number,q:number){
  const archive=input.archive;if(!archive||!choosePdf||!('pdf_scan' in archive.extraction))return;
  const original=archive.extraction,attempt=++generation.current;setBuilding(true);setMessage('');onEdit();
  try{const extraction=await validatePdfScan(Uint8Array.from(archive.document),await choosePdf(Uint8Array.from(archive.document),scope,original.pdf_scan.candidate_id,page,q),false);
   if(extraction.pdf_scan.candidate_id!==original.pdf_scan.candidate_id||extraction.pdf_scan.pages[page-1]?.extraction?.image_ocr.orientation?.selected_rotation!==q||extraction.pdf_scan.reviewed)throw new Error('扫描页选择与冻结候选不符。');
   if(attempt===generation.current){setInput(previous=>({...previous,text:extraction.text,archive:{...archive,extraction}}));setMessage('已选择该页冻结方向；全页完成后仍须本人对照核对全文。');}
  }catch(error){if(attempt===generation.current)setMessage(String(error));}finally{if(attempt===generation.current)setBuilding(false)}
 }
 async function recognizePdfCrop(){if(!pdfPreview||!scan)return;const attempt=++generation.current;setBuilding(true);setMessage('');setInput(previous=>({...previous,text:'',source:'',archive:undefined}));onEdit();try{
  const raw=Uint8Array.from(pdfPreview.document);await validatePdfScan(raw,pdfPreview.extraction,false);validatePdfCropRequest(pdfCrops);
  const pages=pdfPreview.extraction.pdf_scan.pages.filter(p=>p.kind==='scan_preview');if(pages.length!==pdfCrops.length)throw new Error('裁切须覆盖每个实际扫描页。');pages.forEach((p,i)=>{const c=pdfCrops[i];if(c.number!==p.number||c.crop_bounds[2]>p.render_width||c.crop_bounds[3]>p.render_height)throw new Error('裁切页号或边界无效。');});
  const extraction=await validatePdfScan(raw,await scan(raw,scope,language,{rotation_quarters:0,scale_divisor:1},false,pdfCrops),false);validatePdfCropRequest(pdfCrops,extraction);
  if(attempt===generation.current){setInput(previous=>({...previous,source:pdfPreview.source,text:extraction.text,archive:{document:pdfPreview.document,extraction}}));setMessage('逐页裁切识别完成；仍须本人核对全部页和三套坐标后明确保存。');}
 }catch(error){if(attempt===generation.current)setMessage(String(error));}finally{if(attempt===generation.current)setBuilding(false)}}
 async function recognizeRectification(){if(!imagePreview||readyPreview!==imagePreview||!recognize)return;const attempt=++generation.current;setBuilding(true);setMessage('');setInput(previous=>({...previous,text:'',source:'',archive:undefined}));onEdit();try{
  const rectification=rectificationFromDraft(imagePreview.width,imagePreview.height,rectificationDraft),raw=Uint8Array.from(imagePreview.document);
  const selected=await readOriginalFile({name:imagePreview.name,size:raw.length,arrayBuffer:async()=>raw.buffer},{recognize,scope,language,processing:{rotation_quarters:rotation==='original'?0:Number(rotation),scale_divisor:Number(scale),rectification}});
  if(attempt===generation.current){setInput(previous=>({...previous,sourceKind:'archive',source:selected.source,text:selected.text,archive:'archive' in selected?selected.archive:undefined}));setMessage('透视与增强识别完成；请对照原图和处理图核对文字与位置，再准备保存。');}
 }catch(error){if(attempt===generation.current)setMessage(String(error));}finally{if(attempt===generation.current)setBuilding(false)}}
 async function recognizePdfRectification(){if(!pdfPreview||!scan||!pdfRectifications.length||readyPdfPages.length!==pdfRectifications.length)return;const attempt=++generation.current;setBuilding(true);setMessage('');setInput(previous=>({...previous,text:'',source:'',archive:undefined}));onEdit();try{
  const raw=Uint8Array.from(pdfPreview.document);await validatePdfScan(raw,pdfPreview.extraction,false);
  const rectifications=pdfRectifications.map(d=>{const p=pdfPreview.extraction.pdf_scan.pages.find(p=>p.number===d.number);if(!p||!readyPdfPages.includes(d.number))throw new Error('全部实际扫描页尚未就绪。');return {number:d.number,rectification:rectificationFromDraft(p.render_width,p.render_height,d.rectification),rotation_quarters:d.rotation_quarters,scale_divisor:d.scale_divisor}});
  validatePdfRectificationRequest(rectifications,pdfPreview.extraction);
  const extraction=await validatePdfScan(raw,await scan(raw,scope,language,{rotation_quarters:0,scale_divisor:1},false,undefined,false,rectifications),false);validatePdfRectificationRequest(rectifications,extraction);
  if(attempt===generation.current){setInput(previous=>({...previous,source:pdfPreview.source,text:extraction.text,archive:{document:pdfPreview.document,extraction}}));setMessage('逐页透视与增强完成；请核对全部页、参数与三套坐标后明确保存。');}
 }catch(error){if(attempt===generation.current)setMessage(String(error));}finally{if(attempt===generation.current)setBuilding(false)}}
 async function prepare(){if(needsAttachmentRead){setMessage('请先明确重新读取恢复的原件，再核对和生成内容。');return}const attempt=++generation.current;setBuilding(true);setMessage('');onEdit();try{
  const fact=await prepareOriginalDraft(input,scope,ordinaryDraft?draft.factId():crypto.randomUUID().replaceAll('-',''),Date.now());
   if(attempt===generation.current){onPrepared(fact);setMessage('');}
 }catch(error){if(attempt===generation.current)setMessage(String(error));}finally{if(attempt===generation.current)setBuilding(false);}}
  return <details aria-label="本人原报告录入" className="workspace-form-layout research-original-form"><WorkspaceDisclosureSummary>{purpose==='fund'?'准备本人基金原件':'归档本人提供的原报告文本'}</WorkspaceDisclosureSummary>
  {draft.enabled&&<>{draft.notice&&<p role="status">{draft.notice}</p>}<WorkspaceFormActions><button type="button" disabled={disabled||building} onClick={draft.reload}>重读普通原件草稿</button><button type="button" disabled={disabled||building} onClick={()=>void draft.discard()}>丢弃普通原件草稿</button></WorkspaceFormActions>{attachment&&<p>本机保留实际原件 {attachment.name} · {materialBytes(attachment).length} 字节 · SHA-256 {attachment.sha256}</p>}{needsAttachmentRead&&attachment&&<button type="button" disabled={disabled||building} onClick={()=>{const bytes=materialBytes(attachment);void selectFile({name:attachment.name,size:bytes.length,arrayBuffer:async()=>bytes.buffer} as File)}}>重新读取恢复的原件</button>}</>}
   <p className="research-original-intro">{purpose==='fund'?'归档当前基金原件，不会确认份额、订单或现金。':'导入原件或填写原文，核对来源与日期后准备保存。'}</p><details className="research-original-help"><WorkspaceDisclosureSummary>资料保存与隐私</WorkspaceDisclosureSummary><p>{purpose==='fund'?'仅准备当前基金归属的本人原件，不生成份额、订单或现金。编辑后撤销待核对内容与授权，失败保留输入；保存结果未确定时须先精确重读，禁止重发。':ordinaryDraft?'原文保存在当前公司的本机研究中；编辑后请重新核对并确认保存。':'仅准备当前证券的原报告，不生成证据、研究结论或成交。编辑后请重新核对和确认保存；切换功能保留输入，保存失败时也会保留。锁定、退出或切换研究证券会丢弃未保存输入；已保存原报告留在当前身份的加密库。'}</p><p>发布时间按 UTC 解释；采集时间采用准备待保存内容时的当前时间。</p></details>
  <fieldset className={ordinaryDraft?"research-original-fields":undefined} disabled={disabled||building}><legend>原报告来源与正文</legend>
   <div aria-label="导入原报告文件" className="research-original-import"><h4>导入原件</h4>
   <WorkspaceFormActions><button type="button" disabled={disabled||building} onClick={()=>fileInput.current?.click()}>选择文件</button></WorkspaceFormActions><input ref={fileInput} style={{display:'none'}} aria-label="选择本地原报告文件" type="file" accept=".txt,.md,.docx,.pdf,.png,.jpg,.jpeg,text/plain,text/markdown,image/png,image/jpeg,application/pdf,application/vnd.openxmlformats-officedocument.wordprocessingml.document" onChange={e=>{const file=e.currentTarget.files?.[0];e.currentTarget.value='';void selectFile(file)}}/><p className="research-original-file-hint">支持文本、文档、PDF 和图片</p>
   <details aria-label="识别与导入选项" className="research-original-options"><WorkspaceDisclosureSummary>识别与导入选项</WorkspaceDisclosureSummary>
   {'account_reference' in scope&&<p>识别候选绑定当前独立账户及配置版本；原件字节、正文和本人方向选择核对后另行授权保存。OCR不会确认基金份额。</p>}
   <label>图像及扫描页本地OCR语言<select aria-label="图像OCR语言" value={language} onChange={e=>{setLanguage(e.target.value);editProcessing()}}><option value="zh-Hans-CN">简体中文（需本机已有）</option><option value="en-US">英语（需本机已有）</option></select></label>
   <label>PDF读取方式<select aria-label="PDF读取方式" value={pdfMode} onChange={e=>{setPdfMode(e.target.value);setImagePreview(null);setPdfPreview(null);setPdfCrops([]);editProcessing()}}><option value="text">文字层（默认旧版本）</option><option value="scan">文字层优先＋扫描页本地OCR</option></select></label>
   {pdfMode==='scan'&&<><label>扫描PDF裁切与透视<select aria-label="扫描PDF裁切方式" value={pdfCropMode} onChange={e=>{setPdfCropMode(e.target.value);setPdfOrientationMode('manual');setPdfPreview(null);setPdfCrops([]);editProcessing()}}><option value="none">不裁切（默认旧版本）</option><option value="pages">先看实际页图，再逐页本人裁切</option><option value="rectification">先看实际页图，再逐页本人透视与增强</option></select></label>{pdfCropMode==='pages'&&<><small>选择PDF先生成完整实际页图，不调用OCR。扫描页默认全图范围，可逐页编辑；文字层和真正空页保持。逐页方向和缩小由下面的每页控件指定。</small>{pdfPreview&&<><ResearchPdfCropEditor preview={pdfPreview.extraction} crops={pdfCrops} onChange={next=>{setPdfCrops(next);editProcessing()}}/><button type="button" disabled={!pdfCrops.length} onClick={()=>void recognizePdfCrop()}>识别本人逐页裁切</button></>}</>}</>}
   {pdfMode==='scan'&&pdfCropMode==='none'&&<><label>扫描PDF方向方式<select aria-label="扫描PDF方向方式" value={pdfOrientationMode} onChange={e=>{setPdfOrientationMode(e.target.value);editProcessing()}}><option value="manual">本人指定（默认旧版本）</option><option value="automatic">逐页四方向试读，再由本人选择</option></select></label><small>所有扫描页和四次试读共用256MiB、CPU5秒和15秒总限额，超限整份失败；不自动选择。成功零字和真正空页保留；含字未决须逐页选择可定位文字，全部完成后核对全文才可归档。每次重选清除核对与保存授权。</small></>}
   <small>扫描模式需先选择再读文件；只对缺文字层的扫描页识别，真正空页及成功零行保留页号。原PDF、渲染图和处理词框冻结，默认未核对；每份1MiB、64页，累计渲染PNG512KiB，超限整份拒绝。所选方向和尺寸也用于扫描页。</small>
   {pdfMode==='scan'&&pdfCropMode==='rectification'&&pdfPreview&&<><ResearchPdfRectificationEditor preview={pdfPreview.extraction} drafts={pdfRectifications} onChange={next=>{setPdfRectifications(next);editProcessing()}} onReady={(preview,page,ready,failed)=>{if(activePdf.current===preview){setReadyPdfPages(previous=>ready?[...previous.filter(n=>n!==page),page]:previous.filter(n=>n!==page));if(!ready&&failed){generation.current++;setInput(previous=>({...previous,text:'',archive:undefined,source:''}));onEdit();}}}}/><button type="button" disabled={!scan||!pdfRectifications.length||readyPdfPages.length!==pdfRectifications.length} onClick={()=>void recognizePdfRectification()}>识别本人逐页透视与增强</button></>}
   {!(pdfMode==='scan'&&pdfCropMode!=='none')&&<><label>单张PNG/JPEG方向方式<select aria-label="单图方向方式" value={orientationMode} onChange={e=>{setOrientationMode(e.target.value);setImagePreview(null);editProcessing()}}><option value="manual">本人指定（默认旧版本）</option><option value="automatic" disabled={cropMode!=='none'}>四方向试读，再由本人选择</option></select></label>
   <label>单张PNG/JPEG裁切与透视<select aria-label="图像OCR裁切" value={cropMode} onChange={e=>{setCropMode(e.target.value);setImagePreview(null);if(e.target.value!=='none')setOrientationMode('manual');editProcessing()}}><option value="none">不裁切（默认旧版本）</option><option value="rectangle">本人指定原图矩形</option><option value="rectification">先看原图，再本人透视与增强</option></select></label>
   {cropMode==='rectification'&&<><small>选择PNG/JPEG只读取完整原图和实际尺寸，不运行OCR；原图成功显示且尺寸一致后，编辑四角、输出尺寸、方向和增强，再明确识别。不与旧矩形裁切或自动方向试读混用。</small>{imagePreview&&<><ResearchImageRectificationEditor preview={imagePreview} draft={rectificationDraft} onChange={next=>{setRectificationDraft(next);editProcessing()}} onReady={(preview,ready)=>{if(activeImage.current===preview){setReadyPreview(ready?preview:null);if(!ready&&input.archive)editProcessing()}}}/><button type="button" disabled={!recognize||readyPreview!==imagePreview} onClick={()=>void recognizeRectification()}>识别本人透视与增强</button></>}</>}
   {cropMode==='rectangle'&&<><small>仅单张PNG/JPEG使用独立裁切版本。先裁切，再按本人指定方向旋转和缩小；坐标为原图像素 [左,上,右,下)，右和下不包含。原图保留，范围外文字不识别；扫描PDF尚不使用此裁切。</small>{['左','上','右','下'].map((label,i)=><label key={label}>裁切{label}边界<input aria-label={`图像裁切${label}`} type="number" min="0" max="2048" step="1" value={crop[i]} onChange={e=>{const value=e.target.value;setCrop(previous=>previous.map((v,j)=>i===j?value:v));editProcessing()}}/></label>)}</>}
   <small>四方向共用受限进程，总限额15秒、CPU5秒、256MiB；完成后冻结四份试读，明确领先才显示启发式推荐，平局或不足保持未决。可用方向仍须本人明确选择并核对全文；推荐不代表准确率。此选项只用于单张PNG/JPEG，扫描PDF使用独立方向方式。</small>
   <label>识别前方向<select aria-label="图像OCR方向" value={rotation} onChange={e=>{setRotation(e.target.value);editProcessing()}}><option value="original">原图（默认）</option><option value="0">明确保持方向</option><option value="1">顺时针90°</option><option value="2">顺时针180°</option><option value="3">顺时针270°</option></select></label>
   <label>识别尺寸<select aria-label="图像OCR缩小" value={scale} onChange={e=>{setScale(e.target.value);editProcessing()}}><option value="1">原尺寸</option><option value="2">旋转后缩小一半</option></select></label>
   <small>{cropMode==='rectification'?'编辑选项后点击“识别本人透视与增强”；保留同一原图预览。':'方向需本人选择，再选择文件识别；'}缩小使用最近邻采样，可能丢失细节。原件保留，处理尺寸、两套词框与原图逆映射一起冻结。改变选项会清除候选和保存授权。</small></>}
   <small>PNG/JPEG及显式扫描PDF只在本机识别，不依赖AI开关或API Key；没有所选语言会失败，不自动切换或安装。单图无旋转元数据，边长至多2048、400万像素。JPEG限8位灰度或三通道基线/渐进编码，拒APP1元数据、多图及未知编码。扫描PDF支持UserUnit=1，拒未知几何、活动内容及附件。</small>
   <small>只在本机读取所选文件；文件名与原字节 SHA-256 写入来源标识。选择后仍须本人核对并明确保存。</small>
  <small>网址只作为来源标识保存，不联网抓取。原件及文字层正文各至多1MiB，扫描正文至多200KB，DOCX累计展开至多4MiB、128项；PDF至多64页，解析失败或超限时不生成部分正文。单图及扫描页四方向试读需显式选择；单图裁切、透视/增强和扫描逐页裁切各使用独立版本。扫描PDF透视/增强、表格/机构模板及金融金额校验尚未完成；旧版doc、宏文档暂不支持。请勿粘贴凭据或无权保存的资料。</small>
   </details></div>
   {seed&&<><p>市场线索“{seed.draft.title}”的来源尚未核验；仅带入网址和已知发布时间，绝不把线索观点当作原文。</p><button type="button" onClick={()=>edit({...input,sourceKind:'url',source:seed.draft.source_url,publishedUtc:seed.draft.published_ms===null?'':new Date(seed.draft.published_ms).toISOString().slice(0,16)})}>采用线索来源（不覆盖已输入正文）</button></>}
   <label>来源类型<ResearchSelect label="原报告来源类型" disabled={disabled||building||Boolean(input.archive)} value={input.sourceKind} onValueChange={value=>edit({...input,sourceKind:value as OriginalInput['sourceKind']})}><option value="archive">本地档案标识</option><option value="url" disabled={'account_reference' in scope}>原始HTTP(S)网址</option></ResearchSelect></label>
   <label>来源<input aria-label="原报告来源" readOnly={Boolean(input.archive)} value={input.source} onChange={e=>edit({...input,source:e.target.value})}/></label>
   <label>原报告发布时间（UTC）<WorkspaceDateTimeField aria-label="原报告UTC发布时间" type={ordinaryDraft?"text":"datetime-local"} placeholder={ordinaryDraft?"YYYY-MM-DDTHH:mm":undefined} autoComplete="off" value={input.publishedUtc} onChange={e=>edit({...input,publishedUtc:e.target.value})}/></label>
   {input.archive&&<p>{input.archive.extraction.format==='png'||input.archive.extraction.format==='jpeg'?'原图和Windows本地OCR快照分别归档；行文字、词坐标和尺寸不允许改写。原图坐标以左上为原点，使用半开像素框；方向与缩小另保处理坐标及逆映射。引擎不报告置信度，识别完整性和准确性仍未知。发现错误请取消候选或另录手工文本，不能把旧框套到修正文。':'pdf_scan' in input.archive.extraction?'PDF原件、每页原文、几何和三套词框冻结；此处只读。文字层优先，扫描成功零行和真正空页分别保留。识别准确性、完整性与资料真实性未知。':input.archive.extraction.format==='pdf'?'PDF原件与文字层正文分别归档；此处只读。支持常见中文及英文文字层，标明实际PDF页号。此默认方式不识别扫描页；保留空文字层页号，不证明图像全文、排版阅读顺序或资料真实性。附件、文档脚本及超限文件拒绝。':'DOCX原件与提取正文分别归档；此处只读。支持主文档段落及表格内段落，不提供Word页码、排版、页眉页脚、脚注或图片。宏、外部关系、域、修订、绘图及其他复杂内容不支持。'}定位与摘要将在保存后显示；正文仍须本人核对。</p>}
   {(input.archive?.extraction.format==='png'||input.archive?.extraction.format==='jpeg')&&<><ResearchImageBody fact={{document:input.archive.document,document_sha256:input.source.slice(-64)}} result={input.archive.extraction}/>{input.archive.extraction.image_ocr.orientation&&<label>本人选择冻结方向<select aria-label="本人选择冻结方向" disabled={!choose} value={input.archive.extraction.image_ocr.orientation.selected_rotation??''} onChange={e=>{if(e.target.value!=='')void selectDirection(Number(e.target.value))}}><option value="">尚未选择</option>{input.archive.extraction.image_ocr.orientation.trials.map(t=><option key={t.rotation_quarters} value={t.rotation_quarters} disabled={!t.extraction}>顺时针{t.rotation_quarters*90}° · {t.extraction?'可核对':t.outcome==='empty'?'成功零字':'方向不适合'}</option>)}</select></label>}<label><input aria-label="本人已核对图像OCR候选" type="checkbox" disabled={Boolean(input.archive.extraction.image_ocr.orientation&&!input.archive.extraction.image_ocr.orientation.selection_confirmed)} checked={input.archive.extraction.image_ocr.reviewed} onChange={e=>{const archive=input.archive!;if(archive.extraction.format==='png'||archive.extraction.format==='jpeg')edit({...input,archive:{...archive,extraction:{...archive.extraction,image_ocr:{...archive.extraction.image_ocr,reviewed:e.target.checked}}}})}}/>本人已对照原图核对全部识别文字及位置；仅归档研究原件，不生成正式证据或论点</label></>}
   <label>本人提供的完整文本<textarea aria-label="原报告正文" readOnly={Boolean(input.archive)} rows={8} value={input.text} onChange={e=>edit({...input,text:e.target.value})}/></label>
   {input.archive&&'pdf_scan' in input.archive.extraction&&<><ResearchPdfScanBody document={input.archive.document} result={input.archive.extraction} onChoose={choosePdf?(page,q)=>void selectPdfDirection(page,q):undefined}/><label><input aria-label="本人已核对扫描PDF候选" type="checkbox" disabled={input.archive.extraction.pdf_scan.pages.some(p=>p.kind==='orientation_pending')} checked={input.archive.extraction.pdf_scan.reviewed} onChange={e=>{const archive=input.archive!;if('pdf_scan' in archive.extraction)edit({...input,archive:{...archive,extraction:{...archive.extraction,pdf_scan:{...archive.extraction.pdf_scan,reviewed:e.target.checked}}}})}}/>本人已对照原PDF核对全部页、文字与三套坐标；只归档原报告，不生成证据或论点</label></>}
   <WorkspaceFormActions><button type="button" disabled={draft.enabled&&!draft.ready} onClick={()=>void prepare()}>{building?'正在准备原报告…':'生成原报告待核对内容'}</button></WorkspaceFormActions>
  </fieldset>

  {message&&<p role="status">{message}</p>}
 </details>;
}
