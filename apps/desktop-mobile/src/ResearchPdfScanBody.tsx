import {WorkspaceDisclosureSummary} from './WorkspaceDisclosureSummary';
import {useEffect,useState} from 'react';
import {ResearchArchiveMetadata,pdfPageKind,ocrOutcome,imageEnhancement} from './ResearchArchiveMetadata';
import type {PdfScanExtraction,PdfScanPage} from './researchPdfScan';
import type {ImageProcessingOptions} from './researchImage';
import {cropImageRgba} from './researchImage';
import {rectifyImageRgba} from './researchImageRectification';
function ScanPage({page,processing}:{page:PdfScanPage;processing:ImageProcessingOptions}){
 const [render,setRender]=useState(''),[processed,setProcessed]=useState('');
 useEffect(()=>{
  if(!page.render_png.length)return;let active=true;const url=URL.createObjectURL(new Blob([Uint8Array.from(page.render_png)],{type:'image/png'}));setRender(url);setProcessed('');
  const image=document.createElement('img');image.onload=()=>{if(!active||image.naturalWidth!==page.render_width||image.naturalHeight!==page.render_height||!page.processed_width||!page.processed_height)return;const w=page.render_width,h=page.render_height,pw=page.processed_width,ph=page.processed_height,q=page.rectification_processing?.rotation_quarters??page.extraction?.image_ocr.processing?.rotation_quarters??page.crop_processing?.rotation_quarters??processing.rotation_quarters;
   const src=document.createElement('canvas');src.width=w;src.height=h;const ctx=src.getContext('2d');if(!ctx)return;ctx.drawImage(image,0,0);const raw=ctx.getImageData(0,0,w,h),output=new ImageData(pw,ph),[rw,rh]=q%2?[h,w]:[w,h];
   const c=page.crop_processing,r=page.rectification_processing,options={rotation_quarters:q,scale_divisor:r?.scale_divisor??c?.scale_divisor??page.extraction?.image_ocr.processing?.scale_divisor??processing.scale_divisor,processed_width:pw,processed_height:ph,processed_bounds:[],...(r?{rectification:r.rectification}:{}),...(c?{crop_bounds:c.crop_bounds}:{})};output.data.set((r?rectifyImageRgba:cropImageRgba)(raw.data,w,h,options));
   const canvas=document.createElement('canvas');canvas.width=pw;canvas.height=ph;canvas.getContext('2d')?.putImageData(output,0,0);if(active)setProcessed(canvas.toDataURL('image/png'));
  };image.src=url;return()=>{active=false;image.onload=null;URL.revokeObjectURL(url)};
 },[page,processing.rotation_quarters,processing.scale_divisor]);
 const image=page.extraction?.image_ocr,options=image?.processing;
 const overlay=(url:string,w:number,h:number,bounds:number[][],label:string)=><div style={{position:'relative',width:w,maxWidth:'100%'}}><img alt={label} src={url} style={{display:'block',width:'100%',imageRendering:'pixelated'}}/><svg aria-label={`${label}词框`} viewBox={`0 0 ${w} ${h}`} style={{position:'absolute',inset:0,width:'100%',height:'100%'}}>{bounds.map((b,i)=><rect key={i} x={b[0]} y={b[1]} width={b[2]-b[0]} height={b[3]-b[1]} fill="none" stroke="#d76812" strokeWidth="1"><title>{image?.words[i].text}</title></rect>)}</svg></div>;
 return <section aria-label={`扫描PDF页 ${page.number}`}>
  <p>PDF页 {page.number} · {pdfPageKind(page.kind)}</p>
  <p>原PDF CropBox [{page.crop_box_millipoints.join(', ')}] 千分点 · PDF顺时针旋转 {page.rotation_quarters*90}° · UserUnit=1。原页框以左下为原点，顺序 [左, 下, 右, 上]。</p>
  <pre style={{whiteSpace:'pre-wrap'}}>{page.text||'本页无正文；不补字，不生成可引用片段。'}</pre>
  {page.rectification_processing&&<p>冻结本人四角 [{page.rectification_processing.rectification.corners.map(p=>p.join(', ')).join('；')}] · 透视输出 {page.rectification_processing.rectification.width}×{page.rectification_processing.rectification.height} · 增强 {imageEnhancement(page.rectification_processing.rectification.enhancement)} · 本人顺时针 {page.rectification_processing.rotation_quarters*90}° · 缩小 {page.rectification_processing.scale_divisor}。零字页也按这些参数还原，不运行OCR。</p>}
  {render&&<><p>渲染 {page.render_width} × {page.render_height} → 处理 {page.processed_width} × {page.processed_height}；像素框为左上原点 [左, 上, 右, 下)。</p>{overlay(render,page.render_width,page.render_height,image?.words.map(w=>w.bounds)??[],'原页渲染图')}{processed&&overlay(processed,page.processed_width,page.processed_height,options?.processed_bounds??[],'OCR处理图')}</>}
  {image?.words.map((word,i)=><p key={i}>{word.text} · 原PDF [{page.pdf_bounds[i].join(', ')}] 千分点 · 渲染 [{word.bounds.join(', ')}] 像素 · 处理 [{options?.processed_bounds[i].join(', ')}] 像素</p>)}
 </section>;
}
export function ResearchPdfScanBody({document:raw,result,onChoose}:{document:number[];result:PdfScanExtraction;onChoose?:(page:number,q:number)=>void}){
 const [selected,setSelected]=useState(0),[showPdf,setShowPdf]=useState(false);
 useEffect(()=>{setSelected(0);setShowPdf(false)},[raw,result.pdf_scan.candidate_id]);
 const [pdf,setPdf]=useState('');useEffect(()=>{const url=URL.createObjectURL(new Blob([Uint8Array.from(raw)],{type:'application/pdf'}));setPdf(url);return()=>URL.revokeObjectURL(url)},[raw]);
 return <section aria-label="扫描PDF冻结正文"><ResearchArchiveMetadata rows={[['原PDF校验值（SHA-256）',result.pdf_scan.original_sha256],['提取版本',result.parser_version],['实际语言',result.pdf_scan.language]]}/><p>历史只核冻结完整性，不重跑当前引擎。置信度、准确性与识别完整性未知；本人核对不证明资料真实。正文位置为UTF-8字节，原PDF坐标独立保留。</p>
  {pdf&&<details onToggle={e=>setShowPdf(e.currentTarget.open)}><WorkspaceDisclosureSummary>对照原PDF</WorkspaceDisclosureSummary>{showPdf&&<object data={pdf} type="application/pdf" width="100%" height="500"><p>当前视图不支持内嵌PDF；请对照本人选择的原件。</p></object>}</details>}
  <label>逐页图像核对<select aria-label="扫描PDF核对页" value={selected} onChange={e=>setSelected(Number(e.target.value))}><option value={0}>关闭图像预览</option>{result.pdf_scan.pages.map(p=><option key={p.number} value={p.number}>PDF页 {p.number}</option>)}</select></label>
  {result.pdf_scan.pages.map((page,i)=><div key={page.number}><p>PDF页 {page.number} · {pdfPageKind(page.kind)} · 正文UTF-8字节 [{result.pages[i].byte_start}, {result.pages[i].byte_end})</p><pre style={{whiteSpace:'pre-wrap'}}>{page.text||'本页无正文；不补字。'}</pre>{page.extraction?.image_ocr.orientation&&<section aria-label={`PDF页 ${page.number} 冻结方向`}><p>启发式推荐：{page.extraction.image_ocr.orientation.recommended_rotation===null?'未决':`${page.extraction.image_ocr.orientation.recommended_rotation*90}°`}；不是准确率或置信度。本人选择后仍须核对全文。</p>{page.extraction.image_ocr.orientation.trials.map(t=><details key={t.rotation_quarters}><WorkspaceDisclosureSummary>PDF页 {page.number} · 顺时针{t.rotation_quarters*90}° · {ocrOutcome(t.outcome)} · 可读字符{t.readable_characters} · 实际角度{t.angle_millidegrees===null?'未知':`${t.angle_millidegrees/1000}°`}</WorkspaceDisclosureSummary><pre>{t.text||'成功无文字；不补字。'}</pre></details>)}{onChoose&&page.kind!=='ocr_complete_empty'&&<label>PDF页 {page.number} 本人选择方向<select aria-label={`PDF页 ${page.number} 本人选择方向`} value={page.extraction.image_ocr.orientation.selected_rotation??''} onChange={e=>{if(e.target.value!=='')onChoose(page.number,Number(e.target.value))}}><option value="">尚未选择</option>{page.extraction.image_ocr.orientation.trials.map(t=><option key={t.rotation_quarters} value={t.rotation_quarters} disabled={!t.extraction}>顺时针{t.rotation_quarters*90}° · {t.extraction?'可定位文字':ocrOutcome(t.outcome)}</option>)}</select></label>}</section>}{selected===page.number&&<ScanPage page={page} processing={result.pdf_scan.processing}/>}</div>)}
 </section>;
}
